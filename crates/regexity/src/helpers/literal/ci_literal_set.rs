//! ASCII case-insensitive literal alternation: [`CiLiteralSet`].

use alloc::boxed::Box;
use alloc::vec::Vec;

use super::prefilter::Prefilter;
use crate::helpers::search::{advance_index, forward_candidate};

/// ASCII case-insensitive plain-literal alternation. A case-variant [`Prefilter`]
/// finds candidates, then an inline compare verifies literals in priority order.
#[derive(Debug)]
pub struct CiLiteralSet {
    prefilter: Prefilter,
    literals: Vec<Box<[u8]>>,
}

impl CiLiteralSet {
    /// Build a case-insensitive matcher over the literals, in priority order.
    #[must_use]
    pub fn new(patterns: &[&str]) -> Self {
        Self {
            prefilter: Prefilter::new(patterns, true),
            literals: patterns
                .iter()
                .map(|p| p.as_bytes().to_vec().into_boxed_slice())
                .collect(),
        }
    }

    /// The bounds `(start, end)` of the next leftmost-first match at or after `from`.
    #[inline]
    #[must_use]
    pub fn find(&self, bytes: &[u8], from: usize) -> Option<(usize, usize)> {
        let mut at = from;
        loop {
            // A prefilter never reports a candidate before where it was told to
            // search; if a mutated prefilter regresses, terminate rather than loop
            // forever (yielding a wrong result the suite catches).
            let cand = forward_candidate(self.prefilter.find(bytes, at)?, at)?;
            for lit in &self.literals {
                let end = cand + lit.len();
                if end <= bytes.len() && bytes[cand..end].eq_ignore_ascii_case(lit) {
                    return Some((cand, end));
                }
            }
            at = advance_index(cand);
        }
    }

    /// Count all non-overlapping leftmost-first matches.
    #[inline]
    #[must_use]
    pub fn count(&self, bytes: &[u8]) -> usize {
        let mut at = 0usize;
        let mut count = 0usize;
        while let Some((_, end)) = self.find(bytes, at) {
            count += 1;
            at = end;
        }
        count
    }
}

#[cfg(test)]
mod tests {
    use super::CiLiteralSet;

    #[test]
    fn ci_literal_set_find_and_count() {
        let ci = CiLiteralSet::new(&["abc", "xy"]);
        assert_eq!(ci.find(b"zzABCyy", 0), Some((2, 5)));
        assert_eq!(ci.find(b"AbC", 0), Some((0, 3)));
        assert_eq!(ci.find(b"zzzz", 0), None);
        assert_eq!(ci.count(b"abc ABC aXy"), 3);
    }

    #[test]
    fn ci_literal_set_skips_false_candidate() {
        // The literal is longer than the 4-byte prefilter prefix, so the
        // prefilter reports a candidate at offset 0 where the full literal is
        // absent; `find` must advance (`at = cand + 1`) and match later.
        let ci = CiLiteralSet::new(&["abcdef"]);
        assert_eq!(ci.find(b"abcdeXabcdef", 0), Some((6, 12)));
    }
}
