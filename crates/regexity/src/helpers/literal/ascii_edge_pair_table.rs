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
        self.seconds[first as usize] & (1u128 << second) != 0
    }
}

/// Count ASCII two-scalar and independently anchored one-scalar alternatives.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_ascii_edge_pairs(
    bytes: &[u8],
    candidates: &crate::helpers::RangeScanner,
    branches: &[AsciiEdgePairAlternative],
    pairs: &AsciiEdgePairTable,
    terminator: u8,
) -> usize {
    debug_assert!(bytes.is_ascii());
    if bytes.is_empty() {
        return 0;
    }
    let mut state = super::super::count_kernel::ForwardCount::new();
    let mut dense = false;
    let mut candidate_count = 0usize;
    let mut first_candidate = 0usize;
    while state.from() < bytes.len() {
        let start = if state.from() == 0 || dense {
            state.from()
        } else {
            let Some(start) = candidates.find(bytes, state.from()) else {
                break;
            };
            candidate_count += 1;
            if candidate_count == 1 {
                first_candidate = start;
            } else if candidate_count == 8 && start - first_candidate <= 16 {
                dense = true;
            }
            start
        };
        let byte = bytes[start];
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
                1 => bytes.get(first_end).and_then(|second| {
                    (branch.second_mask & (1u128 << *second) != 0).then_some(first_end + 1)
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
