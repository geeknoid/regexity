/// One branch in an ASCII anchored edge/pair alternation.
#[doc(hidden)]
#[derive(Clone, Copy, Debug)]
pub struct AsciiEdgePairAlternative {
    /// ASCII membership of the first scalar.
    pub first_mask: u128,
    /// ASCII membership of the second scalar for pair branches.
    pub second_mask: u128,
    /// `0` start, `1` pair, `2` end, `3` end-or-final-terminator.
    pub kind: u8,
}

/// Lookup table for the unanchored two-byte branches of an edge alternation.
#[doc(hidden)]
#[derive(Clone, Debug)]
pub struct AsciiEdgePairTable {
    seconds: [u128; 128],
}

impl AsciiEdgePairTable {
    /// Build the pair lookup once for a generated matcher.
    #[must_use]
    pub fn new(branches: &[AsciiEdgePairAlternative]) -> Self {
        let mut seconds = [0u128; 128];
        for branch in branches {
            for first in 0u8..=127 {
                if branch.first_mask & (1u128 << first) != 0 {
                    seconds[first as usize] |= branch.second_mask;
                }
            }
        }
        Self { seconds }
    }

    #[inline]
    fn matches(&self, first: u8, second: u8) -> bool {
        first < 0x80 && second < 0x80 && self.seconds[first as usize] & (1u128 << second) != 0
    }
}

fn single_pair_masks(branches: &[AsciiEdgePairAlternative]) -> Option<(u128, u128)> {
    let mut first_mask = 0u128;
    let mut second_mask = None;
    for branch in branches {
        if branch.kind != 1 {
            continue;
        }
        match second_mask {
            None => second_mask = Some(branch.second_mask),
            Some(existing) if existing == branch.second_mask => {}
            Some(_) => return None,
        }
        first_mask |= branch.first_mask;
    }
    let second_mask = second_mask?;
    (first_mask != 0 && second_mask != 0).then_some((first_mask, second_mask))
}

/// Count ASCII two-scalar and independently anchored one-scalar alternatives.
#[doc(hidden)]
#[expect(
    clippy::too_many_lines,
    reason = "keeps adaptive single-second and dense candidate loops in one non-inlined entry point"
)]
#[inline(never)]
#[must_use]
pub fn count_ascii_edge_pairs(
    bytes: &[u8],
    candidates: &crate::helpers::RangeScanner,
    branches: &[AsciiEdgePairAlternative],
    pairs: &AsciiEdgePairTable,
    terminator: u8,
) -> usize {
    if bytes.is_empty() {
        return 0;
    }
    let has_end = branches.iter().any(|branch| branch.kind >= 2);
    let mut state = super::super::count_kernel::ForwardCount::new();
    let mut dense = false;
    let mut candidate_count = 0usize;
    let mut first_candidate = 0usize;
    let single_second = (!has_end)
        .then(|| single_pair_masks(branches))
        .flatten()
        .filter(|&(first_mask, second_mask)| {
            second_mask.is_power_of_two() && first_mask.count_ones() > 2
        });
    while state.from() < bytes.len() {
        let start = if state.from() == 0 || dense {
            state.from()
        } else if let Some((first_mask, second_mask)) = single_second {
            let second_byte = second_mask.trailing_zeros() as u8;
            let disjoint = first_mask & second_mask == 0;
            let mut count = state.finish();
            let mut search = state.from() + 1;
            let mut hits = 0usize;
            let mut first_hit = 0usize;
            while search < bytes.len() {
                let Some(rel) = crate::helpers::simd::memchr(second_byte, &bytes[search..]) else {
                    break;
                };
                let pos = search + rel;
                hits += 1;
                if hits == 1 {
                    first_hit = pos;
                } else if hits == 8 && pos - first_hit <= 64 {
                    let mut at = pos - 1;
                    let limit = bytes.len().saturating_sub(1);
                    let (bulk, next) = crate::helpers::simd::ascii_edge_pair_count(
                        bytes,
                        at,
                        limit,
                        first_mask,
                        second_mask,
                    );
                    count += bulk;
                    at = next;
                    while at < limit {
                        let first = bytes[at];
                        if first < 0x80
                            && (first_mask >> first) & 1 != 0
                            && bytes[at + 1] == second_byte
                        {
                            count += 1;
                            at += 2;
                            continue;
                        }
                        at += 1;
                    }
                    return count;
                }
                let prev = bytes[pos - 1];
                if prev < 0x80 && (first_mask >> prev) & 1 != 0 {
                    count += 1;
                    search = pos + 2;
                } else {
                    search = pos + if disjoint { 2 } else { 1 };
                }
            }
            return count;
        } else {
            let Some(start) = candidates.find(bytes, state.from()) else {
                break;
            };
            candidate_count += 1;
            if candidate_count == 1 {
                first_candidate = start;
            } else if candidate_count == 8 && start - first_candidate <= 64 {
                dense = true;
                if !has_end {
                    let mut count = state.finish();
                    let mut at = start;
                    let limit = bytes.len().saturating_sub(1);
                    if let Some((first_mask, second_mask)) = single_pair_masks(branches) {
                        let (bulk, next) = crate::helpers::simd::ascii_edge_pair_count(
                            bytes,
                            at,
                            limit,
                            first_mask,
                            second_mask,
                        );
                        count += bulk;
                        at = next;
                    }
                    while at < limit {
                        let first = bytes[at];
                        if first < 0x80 {
                            let mask = pairs.seconds[usize::from(first)];
                            if mask != 0 {
                                let second = bytes[at + 1];
                                if second < 0x80 && (mask >> second) & 1 != 0 {
                                    count += 1;
                                    at += 2;
                                    continue;
                                }
                            }
                        }
                        at += 1;
                    }
                    return count;
                }
            }
            start
        };
        let byte = bytes[start];
        if byte >= 0x80 {
            state.reject_byte(start);
            continue;
        }
        let first_bit = 1u128 << byte;
        let mut matched_end = None;
        let edge_position = start == 0
            || start + 1 == bytes.len()
            || (start + 2 == bytes.len() && bytes.get(start + 1) == Some(&terminator));
        if !edge_position {
            if bytes
                .get(start + 1)
                .is_some_and(|&second| pairs.matches(byte, second))
            {
                state.accept_nonempty(start, start + 2);
            } else {
                state.reject_byte(start);
            }
            continue;
        }
        for branch in branches {
            if branch.first_mask & first_bit == 0 {
                continue;
            }
            let first_end = start + 1;
            let accepted = match branch.kind {
                0 => (start == 0).then_some(first_end),
                1 => bytes.get(first_end).and_then(|&second| {
                    (second < 0x80 && branch.second_mask & (1u128 << second) != 0)
                        .then_some(first_end + 1)
                }),
                2 => (first_end == bytes.len()).then_some(first_end),
                3 => (first_end == bytes.len()
                    || (first_end + 1 == bytes.len() && bytes.get(first_end) == Some(&terminator)))
                .then_some(first_end),
                _ => None,
            };
            if accepted.is_some() {
                matched_end = accepted;
                break;
            }
        }
        if let Some(end) = matched_end {
            state.accept_nonempty(start, end);
        } else {
            state.reject_byte(start);
        }
    }
    state.finish()
}
