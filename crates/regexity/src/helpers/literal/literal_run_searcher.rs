use super::folded_prefix_searcher::folded_tail_end;
use super::substring::{Substring, pair_set_scanner};
use crate::helpers::simd::PairSetScanner;
use alloc::vec::Vec;
/// An exact ASCII literal prefix set, optionally followed by a greedy class
/// and a fixed suffix.
#[doc(hidden)]
#[derive(Debug)]
pub struct LiteralRunSearcher {
    prefixes: Vec<&'static [u8]>,
    first_bytes: Vec<u8>,
    suffix: &'static [u8],
    candidates: Candidates,
}

/// How candidate starts are found. A first-byte scan restarts at every byte
/// that opens a prefix, which a run of that byte turns into one call per byte.
/// A whole-prefix search avoids that, but costs more per call when most
/// candidates verify.
#[expect(
    clippy::large_enum_variant,
    reason = "stored once inside a static OnceLock per matcher, so inline storage avoids extra pointer chasing"
)]
#[derive(Debug)]
enum Candidates {
    Prefix(Substring),
    /// First bytes until candidates keep failing, then the packed searcher.
    Adaptive(aho_corasick::packed::Searcher),
    /// First bytes until candidates keep failing, then the probe pairs.
    AdaptivePairs(PairSetScanner),
    FirstBytes,
}

/// Failed first-byte candidates in one search before switching to a
/// whole-prefix search.
const DENSE_MISSES: usize = 2;

impl LiteralRunSearcher {
    /// Build a first-byte candidate scanner for the generated literals.
    #[must_use]
    pub fn new(prefixes: &[&'static str], suffix: &'static str) -> Self {
        let candidates = if let [prefix] = prefixes {
            Candidates::Prefix(Substring::new(prefix.as_bytes()))
        } else {
            let literals: Vec<&[u8]> = prefixes.iter().map(|prefix| prefix.as_bytes()).collect();
            match pair_set_scanner(&literals) {
                Some(pairs) => Candidates::AdaptivePairs(pairs),
                None => aho_corasick::packed::Searcher::new(prefixes.iter().copied())
                    .map_or(Candidates::FirstBytes, Candidates::Adaptive),
            }
        };
        Self {
            prefixes: prefixes.iter().map(|prefix| prefix.as_bytes()).collect(),
            first_bytes: prefixes.iter().map(|prefix| prefix.as_bytes()[0]).collect(),
            suffix: suffix.as_bytes(),
            candidates,
        }
    }

    /// Find the next leftmost match without restarting a regex engine at each byte.
    #[must_use]
    pub fn find(
        &self,
        bytes: &[u8],
        from: usize,
        class_mask: u128,
        class: Option<fn(char) -> bool>,
    ) -> Option<(usize, usize)> {
        let mut misses = 0usize;
        self.find_with_misses(bytes, from, class_mask, class, &mut misses)
    }

    #[inline]
    fn find_with_misses(
        &self,
        bytes: &[u8],
        from: usize,
        class_mask: u128,
        class: Option<fn(char) -> bool>,
        misses: &mut usize,
    ) -> Option<(usize, usize)> {
        let mut search = from;
        if let Candidates::Prefix(finder) = &self.candidates {
            let prefix_len = self.prefixes[0].len();
            while let Some(start) = finder.find(bytes, search) {
                if let Some(end) = folded_tail_end(bytes, start + prefix_len, class_mask, class)
                    && super::substring::starts_with_short(&bytes[end..], self.suffix)
                {
                    return Some((start, end + self.suffix.len()));
                }
                search = start + 1;
            }
            return None;
        }
        loop {
            let remaining = bytes.get(search..)?;
            let start = match &self.candidates {
                Candidates::Prefix(_) => unreachable!(),
                Candidates::Adaptive(packed)
                    if *misses >= DENSE_MISSES && remaining.len() >= 64 =>
                {
                    packed
                        .find_in(bytes, aho_corasick::Span::from(search..bytes.len()))?
                        .start()
                }
                Candidates::AdaptivePairs(pairs)
                    if *misses >= DENSE_MISSES && remaining.len() >= 64 =>
                {
                    pairs.find(bytes, search)?
                }
                Candidates::Adaptive(_) | Candidates::AdaptivePairs(_) | Candidates::FirstBytes => {
                    search
                        + match self.first_bytes.as_slice() {
                            [a] => crate::helpers::simd::memchr(*a, remaining),
                            [a, b] => crate::helpers::simd::memchr2(*a, *b, remaining),
                            [a, b, c] => crate::helpers::simd::memchr3(*a, *b, *c, remaining),
                            _ => None,
                        }?
                }
            };
            let candidate = &bytes[start..];
            for &prefix in &self.prefixes {
                if super::substring::starts_with_short(candidate, prefix)
                    && let Some(end) =
                        folded_tail_end(bytes, start + prefix.len(), class_mask, class)
                    && super::substring::starts_with_short(&bytes[end..], self.suffix)
                {
                    return Some((start, end + self.suffix.len()));
                }
            }
            *misses += 1;
            search = start + 1;
        }
    }

    /// Count non-overlapping matches using the same candidate scanner.
    #[must_use]
    pub fn count(&self, bytes: &[u8], class_mask: u128, class: Option<fn(char) -> bool>) -> usize {
        let mut count = 0;
        let mut from = 0;
        let mut misses = 0usize;
        while let Some((_, end)) =
            self.find_with_misses(bytes, from, class_mask, class, &mut misses)
        {
            count += 1;
            from = end;
        }
        count
    }
}

#[cfg(test)]
mod tests {
    use super::LiteralRunSearcher;
    use alloc::format;
    use alloc::string::String;

    fn word_mask() -> u128 {
        (b'a'..=b'z').fold(0, |mask, byte| mask | (1 << byte))
    }

    #[test]
    fn literal_runs_match_the_reference_over_dense_first_bytes() {
        let cases: [(&[&'static str], &'static str, bool, &str); 3] = [
            (&["active", "pending"], "", false, "active|pending"),
            (&["key", "tok"], "", true, "key[a-z]+|tok[a-z]+"),
            (&["abc"], "!", true, "abc[a-z]+!"),
        ];
        let class: fn(char) -> bool = |character| character.is_ascii_lowercase();
        for (prefixes, suffix, has_class, pattern) in cases {
            let searcher = LiteralRunSearcher::new(prefixes, suffix);
            let reference = regex::Regex::new(pattern)
                .expect("test fixture must compile or produce the expected match");
            let (mask, class) = if has_class {
                (word_mask(), Some(class))
            } else {
                (0, None)
            };
            for haystack in [
                String::new(),
                "a".repeat(4_096),
                "p".repeat(4_096),
                "k".repeat(4_096),
                format!("{}active{}pendingx", "a".repeat(100), "p".repeat(100)),
                "actactiveppendingkeyzztokabcd!abcabcx!".into(),
                "kekeykeyz tok tokz abcab!".into(),
            ] {
                let bytes = haystack.as_bytes();
                assert_eq!(
                    searcher.count(bytes, mask, class),
                    reference.find_iter(&haystack).count(),
                    "{pattern}: {haystack:.40}",
                );
                let expected = reference
                    .find(&haystack)
                    .map(|found| (found.start(), found.end()));
                assert_eq!(searcher.find(bytes, 0, mask, class), expected, "{pattern}");
            }
        }
    }
}
