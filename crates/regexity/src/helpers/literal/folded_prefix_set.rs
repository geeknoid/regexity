//! Count Unicode literal alternatives using a bounded prefix search.

use alloc::boxed::Box;

/// A packed search for exact UTF-8 prefixes, followed by branch-ordered
/// verification of complete Unicode simple-fold character classes.
#[doc(hidden)]
#[derive(Debug)]
pub struct FoldedPrefixSet {
    packed: Option<aho_corasick::packed::Searcher>,
    fallback: aho_corasick::AhoCorasick,
    prefixes: &'static [&'static [u8]],
    masks: Box<[u64]>,
    verify: fn(&[u8], usize, usize) -> Option<usize>,
}

impl FoldedPrefixSet {
    #[doc(hidden)]
    #[must_use]
    pub fn new(
        prefixes: &'static [&'static [u8]],
        masks: &[u64],
        verify: fn(&[u8], usize, usize) -> Option<usize>,
    ) -> Self {
        assert_eq!(prefixes.len(), masks.len(), "one mask per folded prefix");
        assert!(!prefixes.is_empty() && masks.iter().all(|mask| *mask != 0));
        let packed = aho_corasick::packed::Searcher::new(prefixes.iter().copied());
        let fallback = aho_corasick::AhoCorasick::builder()
            .match_kind(aho_corasick::MatchKind::LeftmostFirst)
            .build(prefixes)
            .expect("bounded folded prefixes build an Aho-Corasick searcher");
        Self {
            packed,
            fallback,
            prefixes,
            masks: masks.into(),
            verify,
        }
    }

    #[inline]
    #[must_use]
    pub fn count(&self, bytes: &[u8]) -> usize {
        let mut count = 0;
        let mut from = 0;
        while from < bytes.len() {
            let (start, mask) = if let Some(packed) = &self.packed {
                let Some(hit) = packed.find_in(bytes, aho_corasick::Span::from(from..bytes.len()))
                else {
                    break;
                };
                (hit.start(), self.masks[hit.pattern().as_usize()])
            } else {
                let Some(hit) = self.fallback.find(&bytes[from..]) else {
                    break;
                };
                let start = from + hit.start();
                let mut mask = 0;
                for (index, prefix) in self.prefixes.iter().enumerate() {
                    if bytes[start..].starts_with(prefix) {
                        mask |= self.masks[index];
                    }
                }
                (start, mask)
            };
            let mut candidates = mask;
            let mut end = None;
            while candidates != 0 {
                let branch = candidates.trailing_zeros() as usize;
                candidates &= candidates - 1;
                if let Some(at) = (self.verify)(bytes, start, branch) {
                    end = Some(at);
                    break;
                }
            }
            if let Some(end) = end {
                count += 1;
                from = end;
            } else {
                from = start + 1;
            }
        }
        count
    }
}
