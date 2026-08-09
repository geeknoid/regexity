use alloc::vec::Vec;

use crate::helpers::case_fold::exceptional_fold_orbit;
/// A Unicode-folded prefix with an ASCII-only fold-stable search anchor.
#[doc(hidden)]
#[derive(Clone, Copy, Debug)]
pub struct FoldedPrefixBranch {
    /// Canonical characters to verify after finding the anchor.
    pub literal: &'static str,
    /// A substring whose entire simple-fold orbit is ASCII.
    pub anchor: &'static str,
    /// Number of characters before the anchor in `literal`.
    pub leading_chars: usize,
    /// Initial UTF-8 bytes of non-ASCII simple-fold variants in `literal`.
    pub unicode_leads: &'static [u8],
}

/// SIMD candidate scanners for a set of folded literal prefixes.
#[doc(hidden)]
#[derive(Debug)]
pub struct FoldedPrefixSearcher {
    branches: Vec<(FoldedPrefixBranch, crate::helpers::CiSubstring)>,
    teddy: Option<crate::helpers::CiTeddy>,
    ascii_teddy: Option<crate::helpers::CiTeddy>,
    ascii_single: Option<crate::helpers::CiSubstring>,
    unicode_leads: Vec<u8>,
    unicode_variants: Option<Vec<memchr::memmem::Finder<'static>>>,
    max_anchor_offset_bytes: usize,
    /// The distinct ASCII punctuation bytes that start the literals, one per
    /// branch, when every branch has one and there are at most three.
    leads: Option<Vec<u8>>,
}

impl FoldedPrefixSearcher {
    /// Build the candidate scanners once for a generated matcher.
    #[must_use]
    pub fn new(branches: &[FoldedPrefixBranch]) -> Self {
        let mut fingerprints = Vec::new();
        let distinct = branches.iter().all(|branch| {
            let Some(&[first, second, third]) = branch.anchor.as_bytes().get(..3) else {
                return false;
            };
            let fingerprint = [
                first.to_ascii_lowercase(),
                second.to_ascii_lowercase(),
                third.to_ascii_lowercase(),
            ];
            if fingerprints.contains(&fingerprint) {
                return false;
            }
            fingerprints.push(fingerprint);
            true
        });
        let teddy = (distinct && branches.len() > 1)
            .then(|| {
                let anchors = branches
                    .iter()
                    .map(|branch| branch.anchor)
                    .collect::<Vec<_>>();
                crate::helpers::CiTeddy::new(&anchors)
            })
            .flatten();
        let ascii_teddy = (branches.len() > 1)
            .then(|| {
                let literals = branches
                    .iter()
                    .map(|branch| branch.literal)
                    .collect::<Vec<_>>();
                crate::helpers::CiTeddy::new(&literals)
            })
            .flatten();
        let ascii_single = branches
            .first()
            .filter(|_| branches.len() == 1)
            .map(|branch| crate::helpers::CiSubstring::new(branch.literal));
        let mut unicode_leads = Vec::new();
        for branch in branches {
            for &lead in branch.unicode_leads {
                if !unicode_leads.contains(&lead) {
                    unicode_leads.push(lead);
                }
            }
        }
        let unicode_variants = branches
            .iter()
            .all(|branch| branch.literal.is_ascii())
            .then(|| {
                let mut variants: Vec<memchr::memmem::Finder<'static>> = Vec::new();
                for character in branches.iter().flat_map(|branch| branch.literal.chars()) {
                    if let Some(orbit) = exceptional_fold_orbit(character) {
                        for &variant in orbit.iter().filter(|character| !character.is_ascii()) {
                            let mut buffer = [0; 4];
                            let encoded = variant.encode_utf8(&mut buffer).as_bytes();
                            if !variants.iter().any(|finder| finder.needle() == encoded) {
                                variants.push(memchr::memmem::Finder::new(encoded).into_owned());
                            }
                        }
                    }
                }
                variants
            });
        Self {
            branches: branches
                .iter()
                .map(|branch| (*branch, crate::helpers::CiSubstring::new(branch.anchor)))
                .collect(),
            teddy,
            ascii_teddy,
            ascii_single,
            unicode_leads,
            unicode_variants,
            max_anchor_offset_bytes: branches
                .iter()
                .map(|branch| branch.leading_chars.saturating_mul(4))
                .max()
                .unwrap_or(0),
            leads: punctuation_leads(branches),
        }
    }

    /// Count non-overlapping matches with an ASCII-folded fast path when the
    /// input lacks every Unicode variant of a prefix character.
    #[must_use]
    pub fn count(&self, bytes: &[u8], tail_mask: u128, tail: Option<fn(char) -> bool>) -> usize {
        if self.leads.is_some() {
            let mut count = 0;
            let mut from = 0;
            while let Some((_, end)) = self.find_lead(bytes, from, tail_mask, tail) {
                count += 1;
                from = end;
            }
            return count;
        }
        let ascii_complete =
            self.unicode_leads
                .iter()
                .all(|lead| crate::helpers::simd::memchr(*lead, bytes).is_none())
                || self.unicode_variants.as_ref().is_some_and(|variants| {
                    variants.iter().all(|finder| finder.find(bytes).is_none())
                });
        let mut count = 0;
        let mut from = 0;
        loop {
            let found = if ascii_complete {
                self.find_ascii(bytes, from, tail_mask, tail)
            } else {
                find_folded_prefix(bytes, from, self, tail_mask, tail)
            };
            let Some((_, end)) = found else {
                break;
            };
            count += 1;
            from = end;
        }
        count
    }

    /// Every match starts at a lead byte, which has no case variant, so one
    /// `memchr` pass finds all candidates and no Unicode-variant scan is needed.
    fn find_lead(
        &self,
        bytes: &[u8],
        mut from: usize,
        tail_mask: u128,
        tail: Option<fn(char) -> bool>,
    ) -> Option<(usize, usize)> {
        let leads = self.leads.as_deref()?;
        loop {
            let rest = bytes.get(from..)?;
            let start = from
                + match *leads {
                    [a] => crate::helpers::simd::memchr(a, rest),
                    [a, b] => crate::helpers::simd::memchr2(a, b, rest),
                    [a, b, c] => crate::helpers::simd::memchr3(a, b, c, rest),
                    _ => None,
                }?;
            let (branch, _) =
                &self.branches[leads.iter().position(|&lead| lead == bytes[start])?];
            if let Some(prefix_end) = prefix_end(bytes, start, branch.literal)
                && let Some(end) = folded_tail_end(bytes, prefix_end, tail_mask, tail)
            {
                return Some((start, end));
            }
            from = start + 1;
        }
    }

    fn find_ascii(
        &self,
        bytes: &[u8],
        from: usize,
        tail_mask: u128,
        tail: Option<fn(char) -> bool>,
    ) -> Option<(usize, usize)> {
        let mut search = from;
        loop {
            let (start, prefix_end) = if let Some(teddy) = &self.ascii_teddy {
                let (start, end, _) = teddy.find_pattern(bytes, search)?;
                (start, end)
            } else if let Some(single) = &self.ascii_single {
                let start = single.find(bytes, search)?;
                (start, start + self.branches[0].0.literal.len())
            } else {
                return find_folded_prefix(bytes, from, self, tail_mask, tail);
            };
            if let Some(end) = folded_tail_end(bytes, prefix_end, tail_mask, tail) {
                return Some((start, end));
            }
            search = start + 1;
        }
    }
}

fn punctuation_leads(branches: &[FoldedPrefixBranch]) -> Option<Vec<u8>> {
    if branches.is_empty() || branches.len() > 3 {
        return None;
    }
    let mut leads = Vec::with_capacity(branches.len());
    for branch in branches {
        let lead = *branch.literal.as_bytes().first()?;
        if !lead.is_ascii_punctuation() || leads.contains(&lead) {
            return None;
        }
        leads.push(lead);
    }
    Some(leads)
}

fn prefix_end(bytes: &[u8], start: usize, literal: &str) -> Option<usize> {
    if let Some(end) = start.checked_add(literal.len())
        && let Some(found) = bytes.get(start..end)
        && found.is_ascii()
    {
        return found
            .eq_ignore_ascii_case(literal.as_bytes())
            .then_some(end);
    }
    let mut at = start;
    for expected in literal.chars() {
        if at >= bytes.len() {
            return None;
        }
        let (actual, width) = crate::helpers::decode_char(bytes, at);
        if !crate::helpers::backref::eq_ignore_case(actual, expected) {
            return None;
        }
        at += width;
    }
    Some(at)
}

#[inline]
pub(super) fn folded_tail_end(
    bytes: &[u8],
    prefix_end: usize,
    tail_mask: u128,
    tail: Option<fn(char) -> bool>,
) -> Option<usize> {
    let Some(contains) = tail else {
        return Some(prefix_end);
    };
    let mut end = prefix_end;
    while end < bytes.len() {
        let (matches, width) = if bytes[end].is_ascii() {
            ((tail_mask >> bytes[end]) & 1 != 0, 1)
        } else {
            let (character, width) = crate::helpers::decode_char(bytes, end);
            (contains(character), width)
        };
        if !matches {
            break;
        }
        end += width;
    }
    (end > prefix_end).then_some(end)
}

/// Search folded prefixes through stable SIMD anchors, then validate any
/// Unicode variants and the optional greedy nonempty class run.
#[doc(hidden)]
#[must_use]
pub fn find_folded_prefix(
    bytes: &[u8],
    from: usize,
    prefixes: &FoldedPrefixSearcher,
    tail_mask: u128,
    tail: Option<fn(char) -> bool>,
) -> Option<(usize, usize)> {
    fn confirm(
        bytes: &[u8],
        from: usize,
        anchor_at: usize,
        branch: FoldedPrefixBranch,
        tail_mask: u128,
        tail: Option<fn(char) -> bool>,
    ) -> Option<(usize, usize)> {
        let mut start = anchor_at;
        for _ in 0..branch.leading_chars {
            if start == 0 {
                return None;
            }
            start = crate::helpers::prev_char_boundary(bytes, start);
        }
        if start < from {
            return None;
        }
        let prefix_end = prefix_end(bytes, start, branch.literal)?;
        let end = folded_tail_end(bytes, prefix_end, tail_mask, tail)?;
        Some((start, end))
    }

    bytes.get(from..)?;
    if prefixes.leads.is_some() {
        return prefixes.find_lead(bytes, from, tail_mask, tail);
    }
    if let Some(teddy) = &prefixes.teddy {
        let mut search = from;
        let mut best = None;
        while let Some((anchor_at, _, branch)) = teddy.find_pattern(bytes, search) {
            if best.is_some_and(|(start, _): (usize, usize)| {
                anchor_at > start.saturating_add(prefixes.max_anchor_offset_bytes)
            }) {
                break;
            }
            if let Some(found) = confirm(
                bytes,
                from,
                anchor_at,
                prefixes.branches[branch].0,
                tail_mask,
                tail,
            ) && best.is_none_or(|(start, _): (usize, usize)| found.0 < start)
            {
                best = Some(found);
            }
            search = anchor_at + 1;
        }
        return best;
    }
    let mut best = None;
    for (branch, scanner) in &prefixes.branches {
        let mut search = from;
        // An earlier start puts its anchor at most four bytes per leading
        // scalar later. Only candidate scanning is bounded, not confirmation.
        let limit = best.map_or(bytes.len(), |(start, _): (usize, usize)| {
            start
                .saturating_add(branch.leading_chars.saturating_mul(4))
                .saturating_add(branch.anchor.len())
                .min(bytes.len())
        });
        while let Some(anchor_at) = scanner.find(&bytes[..limit], search) {
            if let Some((start, end)) = confirm(bytes, from, anchor_at, *branch, tail_mask, tail) {
                if best.is_none_or(|(earlier, _)| start < earlier) {
                    best = Some((start, end));
                }
                break;
            }
            search = anchor_at + 1;
        }
    }
    best
}
