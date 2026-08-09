//! ASCII case-insensitive literal alternation: [`CiLiteralSet`].

use alloc::boxed::Box;
use alloc::vec::Vec;

use super::prefilter::Prefilter;
use super::substring::{folded_equal, folded_key};
use crate::helpers::CiSubstring;
use crate::helpers::search::{advance_index, forward_candidate};

/// ASCII case-insensitive plain-literal alternation. A case-variant [`Prefilter`]
/// finds candidates, then an inline compare verifies literals in priority order.
#[derive(Debug)]
pub struct CiLiteralSet {
    prefilter: Prefilter,
    /// Each literal's [`folded_key`], in priority order.
    keys: Vec<Box<[u8]>>,
    single: Option<CiSubstring>,
    prefix: Option<Box<CiPrefixCount>>,
}

#[derive(Debug)]
struct CiPrefixCount {
    finder: CiSubstring,
    length: usize,
    suffixes: [u64; 4],
}

impl CiLiteralSet {
    pub(super) fn common_prefix<'a>(patterns: &[&'a str]) -> Option<&'a str> {
        let first = *patterns.first()?;
        if patterns.len() < 2 || first.len() < 2 || !first.is_ascii() {
            return None;
        }
        let prefix = &first[..first.len() - 1];
        patterns
            .iter()
            .all(|pattern| {
                pattern.len() == first.len()
                    && pattern.as_bytes()[..prefix.len()].eq_ignore_ascii_case(prefix.as_bytes())
            })
            .then_some(prefix)
    }

    /// Build a case-insensitive matcher over the literals, in priority order.
    #[must_use]
    pub fn new(patterns: &[&str]) -> Self {
        Self {
            prefilter: Prefilter::new(patterns, true),
            keys: patterns
                .iter()
                .map(|pattern| folded_key(pattern.as_bytes()))
                .collect(),
            single: patterns
                .first()
                .filter(|_| patterns.len() == 1)
                .map(|pattern| CiSubstring::new(pattern)),
            prefix: Self::common_prefix(patterns).map(|prefix| {
                let mut suffixes = [0; 4];
                for pattern in patterns {
                    let suffix = pattern.as_bytes()[prefix.len()];
                    for byte in [suffix.to_ascii_lowercase(), suffix.to_ascii_uppercase()] {
                        suffixes[usize::from(byte >> 6)] |= 1 << (byte & 63);
                    }
                }
                Box::new(CiPrefixCount {
                    finder: CiSubstring::new(prefix),
                    length: prefix.len(),
                    suffixes,
                })
            }),
        }
    }

    /// The bounds `(start, end)` of the next leftmost-first match at or after `from`.
    #[inline]
    #[must_use]
    pub fn find(&self, bytes: &[u8], from: usize) -> Option<(usize, usize)> {
        self.find_pattern(bytes, from)
            .map(|(start, end, _)| (start, end))
    }

    /// The bounds and pattern index of the next match.
    #[doc(hidden)]
    #[inline]
    #[must_use]
    pub fn find_pattern(&self, bytes: &[u8], from: usize) -> Option<(usize, usize, usize)> {
        if let Some(single) = &self.single {
            return single
                .find(bytes, from)
                .map(|start| (start, start + self.keys[0].len() / 2, 0));
        }
        let mut at = from;
        loop {
            // A prefilter never reports a candidate before where it was told to
            // search; if a mutated prefilter regresses, terminate rather than loop
            // forever (yielding a wrong result the suite catches).
            let cand = forward_candidate(self.prefilter.find(bytes, at)?, at)?;
            for (index, key) in self.keys.iter().enumerate() {
                let end = cand + key.len() / 2;
                if end <= bytes.len() && folded_equal(&bytes[cand..end], key) {
                    return Some((cand, end, index));
                }
            }

            at = advance_index(cand);
        }
    }

    /// Count all non-overlapping leftmost-first matches.
    #[inline(never)]
    #[must_use]
    pub fn count(&self, bytes: &[u8]) -> usize {
        if let Some(prefix) = &self.prefix {
            let mut count = 0;
            let mut from = 0;
            while let Some(start) = prefix.finder.find(bytes, from) {
                let suffix_at = start + prefix.length;
                let Some(&suffix) = bytes.get(suffix_at) else {
                    break;
                };
                if prefix.suffixes[usize::from(suffix >> 6)] >> (suffix & 63) & 1 != 0 {
                    count += 1;
                    from = suffix_at + 1;
                } else {
                    from = start + 1;
                }
            }
            return count;
        }
        let mut state = super::super::count_kernel::ForwardCount::new();
        while let Some((start, end)) = self.find(bytes, state.from()) {
            state.accept_nonempty(start, end);
        }
        state.finish()
    }
}

pub use super::ci_folded_literal_set::{
    CiFoldedLiteralSet, count_folded_bare_suffix_literals, count_folded_punctuated_literals,
};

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
