use super::prefilter::built;
/// A case-sensitive literal alternation matched directly by Aho-Corasick.
#[derive(Debug)]
pub struct AhoLiteralSet {
    ac: aho_corasick::AhoCorasick,
    has_empty: bool,
}

impl AhoLiteralSet {
    /// Build a direct matcher for `patterns`.
    #[must_use]
    pub fn new(patterns: &[&str]) -> Self {
        let ac = built(
            aho_corasick::AhoCorasick::builder()
                .kind(Some(aho_corasick::AhoCorasickKind::DFA))
                .match_kind(aho_corasick::MatchKind::LeftmostFirst)
                .build(patterns),
            patterns.len(),
            "literal-set DFA",
        );
        Self {
            ac,
            has_empty: patterns.iter().any(|pattern| pattern.is_empty()),
        }
    }

    /// Build a direct matcher for raw byte patterns.
    #[doc(hidden)]
    #[must_use]
    pub fn new_bytes(patterns: &[&[u8]], case_insensitive: bool) -> Self {
        let ac = built(
            aho_corasick::AhoCorasick::builder()
                .kind(Some(aho_corasick::AhoCorasickKind::DFA))
                .match_kind(aho_corasick::MatchKind::LeftmostFirst)
                .ascii_case_insensitive(case_insensitive)
                .build(patterns),
            patterns.len(),
            "byte literal-set DFA",
        );
        Self {
            ac,
            has_empty: patterns.iter().any(|pattern| pattern.is_empty()),
        }
    }

    /// Return the next non-overlapping literal span at or after `from`.
    #[inline]
    #[must_use]
    pub fn find(&self, bytes: &[u8], from: usize) -> Option<(usize, usize)> {
        self.find_pattern(bytes, from)
            .map(|(start, end, _)| (start, end))
    }

    /// Return the next match and its source-pattern index.
    #[doc(hidden)]
    #[must_use]
    pub fn find_pattern(&self, bytes: &[u8], from: usize) -> Option<(usize, usize, usize)> {
        if from > bytes.len() {
            return None;
        }
        self.ac.find(&bytes[from..]).map(|matched| {
            (
                matched.start() + from,
                matched.end() + from,
                matched.pattern().as_usize(),
            )
        })
    }

    /// Count leftmost-first, non-overlapping literal matches.
    #[inline]
    #[must_use]
    pub fn count(&self, bytes: &[u8]) -> usize {
        if self.has_empty {
            return self.ac.find_iter(bytes).count();
        }
        let mut count = 0;
        let mut from = 0;
        while let Some(matched) = self.ac.find(&bytes[from..]) {
            count += 1;
            from += matched.end();
        }
        count
    }
}
