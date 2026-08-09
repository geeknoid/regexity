//! Plain-literal alternation matcher: [`LiteralSet`].

use aho_corasick::AhoCorasickKind;

use crate::helpers::RangeScanner;

/// Matcher for an alternation of plain literals (`foo|bar|baz`, optionally ASCII
/// case-insensitive). Aho-Corasick reports leftmost-first bounds directly.
#[derive(Debug)]
pub struct LiteralSet {
    matcher: Matcher,
}

#[derive(Debug)]
enum Matcher {
    Aho(aho_corasick::AhoCorasick),
    WordSet(WordSet),
    DecimalRange(DecimalRange),
    ByteRunSuffix(ByteRunSuffix),
}

#[derive(Debug)]
struct WordSet {
    matcher: aho_corasick::AhoCorasick,
    scanner: RangeScanner,
    min_len: usize,
}

#[derive(Debug)]
struct DecimalRange {
    prefix: memchr::memmem::Finder<'static>,
    prefix_len: usize,
    digits: usize,
    suffix: Vec<u8>,
    min: u64,
    max: u64,
    pattern_ids: Vec<usize>,
}

#[derive(Debug)]
struct ByteRunSuffix {
    repeated: u8,
    suffix: Vec<u8>,
    lengths: Vec<(usize, usize)>,
}

impl LiteralSet {
    /// Build a matcher over the given literals, in alternation (priority) order.
    #[must_use]
    pub fn new(patterns: &[&str], case_insensitive: bool) -> Self {
        const DFA_MIN_PATTERNS: usize = 1_024;
        const DFA_MAX_PATTERN_BYTES: usize = 64 * 1_024;

        let pattern_bytes = patterns.iter().map(|pattern| pattern.len()).sum::<usize>();
        let kind = (patterns.len() >= DFA_MIN_PATTERNS && pattern_bytes <= DFA_MAX_PATTERN_BYTES)
            .then_some(AhoCorasickKind::DFA);
        let match_kind = if patterns
            .first()
            .is_some_and(|first| patterns.iter().all(|pattern| pattern.len() == first.len()))
        {
            aho_corasick::MatchKind::Standard
        } else {
            aho_corasick::MatchKind::LeftmostFirst
        };
        if !case_insensitive && let Some(range) = DecimalRange::new(patterns) {
            return Self {
                matcher: Matcher::DecimalRange(range),
            };
        }
        if !case_insensitive && let Some(run) = ByteRunSuffix::new(patterns) {
            return Self {
                matcher: Matcher::ByteRunSuffix(run),
            };
        }
        if !case_insensitive && let Some(words) = WordSet::new(patterns) {
            return Self {
                matcher: Matcher::WordSet(words),
            };
        }
        Self::build(patterns, case_insensitive, kind, match_kind)
    }

    /// Build a contiguous-NFA matcher for generated small-set prefilters.
    #[doc(hidden)]
    #[must_use]
    pub fn new_nfa(patterns: &[&str], case_insensitive: bool) -> Self {
        Self::build(
            patterns,
            case_insensitive,
            Some(AhoCorasickKind::ContiguousNFA),
            aho_corasick::MatchKind::LeftmostFirst,
        )
    }

    fn build(
        patterns: &[&str],
        case_insensitive: bool,
        kind: Option<AhoCorasickKind>,
        match_kind: aho_corasick::MatchKind,
    ) -> Self {
        let pattern_bytes = patterns.iter().map(|pattern| pattern.len()).sum::<usize>();
        let mut builder = aho_corasick::AhoCorasick::builder();
        builder
            .match_kind(match_kind)
            .ascii_case_insensitive(case_insensitive)
            .kind(kind);
        let ac = builder.build(patterns).unwrap_or_else(|e| {
            panic!(
                "{} literal-set patterns ({pattern_bytes} bytes, {kind:?}) failed to build: {e}",
                patterns.len()
            )
        });
        Self {
            matcher: Matcher::Aho(ac),
        }
    }

    /// The bounds `(start, end)` of the next leftmost-first match at or after `from`.
    #[inline]
    #[must_use]
    pub fn find(&self, bytes: &[u8], from: usize) -> Option<(usize, usize)> {
        self.find_pattern(bytes, from)
            .map(|(start, end, _)| (start, end))
    }

    /// The next match bounds and its pattern index.
    #[inline]
    #[must_use]
    pub fn find_pattern(&self, bytes: &[u8], from: usize) -> Option<(usize, usize, usize)> {
        if from > bytes.len() {
            return None;
        }
        match &self.matcher {
            Matcher::Aho(ac) => ac
                .find(&bytes[from..])
                .map(|m| (m.start() + from, m.end() + from, m.pattern().as_usize())),
            Matcher::WordSet(words) => words.find(bytes, from),
            Matcher::DecimalRange(range) => range.find(bytes, from),
            Matcher::ByteRunSuffix(run) => run.find(bytes, from),
        }
    }

    /// Count all non-overlapping leftmost-first matches.
    ///
    /// Driving `find` directly saves about ten retired instructions per match
    /// over Aho-Corasick's iterator on the rebar literal-alternation cases.
    #[inline]
    #[must_use]
    pub fn count(&self, bytes: &[u8]) -> usize {
        match &self.matcher {
            Matcher::Aho(ac) => {
                let mut count = 0;
                let mut from = 0;
                while let Some(matched) = ac.find(&bytes[from..]) {
                    count += 1;
                    from += matched.end();
                }
                count
            }
            Matcher::WordSet(words) => words.count(bytes),
            Matcher::DecimalRange(range) => range.count(bytes),
            Matcher::ByteRunSuffix(run) => run.count(bytes),
        }
    }
}

impl WordSet {
    fn new(patterns: &[&str]) -> Option<Self> {
        const MIN_PATTERNS: usize = 1_024;
        const MIN_WORD_LEN: usize = 8;

        if patterns.len() < MIN_PATTERNS
            || patterns.iter().any(|pattern| {
                !pattern
                    .bytes()
                    .all(|byte| byte.is_ascii_alphabetic() || byte == b'\'')
            })
        {
            return None;
        }
        let min_len = patterns.iter().map(|pattern| pattern.len()).min()?;
        if min_len < MIN_WORD_LEN {
            return None;
        }
        let matcher = aho_corasick::AhoCorasick::builder()
            .match_kind(aho_corasick::MatchKind::LeftmostFirst)
            .kind(Some(AhoCorasickKind::DFA))
            .build(patterns)
            .unwrap_or_else(|error| {
                panic!(
                    "{} word-literal patterns failed to build: {error}",
                    patterns.len()
                )
            });
        Some(Self {
            matcher,
            scanner: RangeScanner::new(&[(b'\'', b'\''), (b'A', b'Z'), (b'a', b'z')], false),
            min_len,
        })
    }

    fn find(&self, bytes: &[u8], from: usize) -> Option<(usize, usize, usize)> {
        let mut at = from;
        loop {
            let run_start = self.scanner.find_run(bytes, at, self.min_len)?;
            let run_end = self
                .scanner
                .find_complement(bytes, run_start + self.min_len)
                .unwrap_or(bytes.len());
            if let Some(matched) = self.matcher.find(&bytes[run_start..run_end]) {
                return Some((
                    run_start + matched.start(),
                    run_start + matched.end(),
                    matched.pattern().as_usize(),
                ));
            }
            at = run_end.saturating_add(1);
        }
    }

    fn count(&self, bytes: &[u8]) -> usize {
        let mut count = 0;
        let mut from = 0;
        while let Some((_, end, _)) = self.find(bytes, from) {
            count += 1;
            from = end;
        }
        count
    }
}

impl ByteRunSuffix {
    fn new(patterns: &[&str]) -> Option<Self> {
        if patterns.len() < 4 {
            return None;
        }
        let first = patterns.first()?.as_bytes();
        let repeated = *first.first()?;
        let first_run = first.iter().take_while(|&&byte| byte == repeated).count();
        if first_run == 0 || first_run == first.len() {
            return None;
        }
        let suffix = &first[first_run..];
        if suffix.first() == Some(&repeated) {
            return None;
        }
        let mut lengths = Vec::with_capacity(patterns.len());
        for (index, pattern) in patterns.iter().enumerate() {
            let bytes = pattern.as_bytes();
            let run = bytes.iter().take_while(|&&byte| byte == repeated).count();
            if run == 0 || bytes.get(run..) != Some(suffix) {
                return None;
            }
            lengths.push((run, index));
        }
        lengths.sort_unstable_by_key(|&(length, _)| length);
        if lengths.windows(2).any(|pair| pair[0].0 == pair[1].0) {
            return None;
        }
        Some(Self {
            repeated,
            suffix: suffix.to_vec(),
            lengths,
        })
    }

    fn find(&self, bytes: &[u8], from: usize) -> Option<(usize, usize, usize)> {
        let mut at = from;
        loop {
            let run_start = memchr::memchr(self.repeated, bytes.get(at..)?)? + at;
            let mut run_end = run_start + 1;
            while bytes.get(run_end) == Some(&self.repeated) {
                run_end += 1;
            }
            if bytes.get(run_end..run_end + self.suffix.len()) == Some(self.suffix.as_slice()) {
                let available = run_end - run_start;
                if let Some(&(length, pattern)) = self
                    .lengths
                    .iter()
                    .rev()
                    .find(|&&(length, _)| length <= available)
                {
                    return Some((run_end - length, run_end + self.suffix.len(), pattern));
                }
            }
            at = run_end;
        }
    }

    fn count(&self, bytes: &[u8]) -> usize {
        let mut count = 0;
        let mut from = 0;
        while let Some((_, end, _)) = self.find(bytes, from) {
            count += 1;
            from = end;
        }
        count
    }
}

impl DecimalRange {
    fn new(patterns: &[&str]) -> Option<Self> {
        let first = patterns.first()?.as_bytes();
        if patterns.len() < 32 || first.is_empty() {
            return None;
        }
        let mut prefix_len = first.len();
        let mut suffix_len = first.len();
        for pattern in patterns.iter().skip(1).map(|pattern| pattern.as_bytes()) {
            if pattern.len() != first.len() {
                return None;
            }
            prefix_len = prefix_len.min(
                first
                    .iter()
                    .zip(pattern)
                    .position(|(a, b)| a != b)
                    .unwrap_or(first.len()),
            );
            suffix_len = suffix_len.min(
                first
                    .iter()
                    .rev()
                    .zip(pattern.iter().rev())
                    .position(|(a, b)| a != b)
                    .unwrap_or(first.len()),
            );
        }
        if prefix_len < 2 || prefix_len + suffix_len >= first.len() {
            return None;
        }
        let digits = first.len() - prefix_len - suffix_len;
        let mut values = Vec::with_capacity(patterns.len());
        for (index, pattern) in patterns.iter().enumerate() {
            let middle = &pattern.as_bytes()[prefix_len..prefix_len + digits];
            if !middle.iter().all(u8::is_ascii_digit) {
                return None;
            }
            values.push((parse_decimal(middle)?, index));
        }
        values.sort_unstable_by_key(|&(value, _)| value);
        if values.windows(2).any(|pair| pair[1].0 != pair[0].0 + 1) {
            return None;
        }
        let min = values[0].0;
        let max = values.last()?.0;
        let pattern_ids = values.into_iter().map(|(_, index)| index).collect();
        Some(Self {
            prefix: memchr::memmem::Finder::new(&first[..prefix_len]).into_owned(),
            prefix_len,
            digits,
            suffix: first[first.len() - suffix_len..].to_vec(),
            min,
            max,
            pattern_ids,
        })
    }

    fn find(&self, bytes: &[u8], from: usize) -> Option<(usize, usize, usize)> {
        let width = self.prefix_len + self.digits + self.suffix.len();
        let mut at = from;
        loop {
            let start = self.prefix.find(bytes.get(at..)?)? + at;
            let end = start.checked_add(width)?;
            if end <= bytes.len() {
                let middle = &bytes[start + self.prefix_len..start + self.prefix_len + self.digits];
                if let Some(value) = parse_decimal(middle)
                    && (self.min..=self.max).contains(&value)
                    && bytes[start + self.prefix_len + self.digits..end] == self.suffix
                {
                    let pattern = self.pattern_ids[(value - self.min) as usize];
                    return Some((start, end, pattern));
                }
            }
            at = start + 1;
        }
    }

    fn count(&self, bytes: &[u8]) -> usize {
        let mut count = 0;
        let mut from = 0;
        while let Some((_, end, _)) = self.find(bytes, from) {
            count += 1;
            from = end;
        }
        count
    }
}

fn parse_decimal(bytes: &[u8]) -> Option<u64> {
    bytes.iter().try_fold(0u64, |value, byte| {
        byte.is_ascii_digit()
            .then(|| value.checked_mul(10)?.checked_add(u64::from(byte - b'0')))
            .flatten()
    })
}

#[cfg(test)]
mod tests {
    use super::{LiteralSet, Matcher};

    #[test]
    fn literal_set_find_bounds() {
        let ls = LiteralSet::new(&["abc", "xy"], false);
        assert_eq!(ls.find(b"--abc--", 0), Some((2, 5)));
        assert_eq!(ls.find(b"--xy", 0), Some((2, 4)));
        // Non-zero start with an interior match: absolute span on both ends.
        assert_eq!(ls.find(b"zzqabc", 1), Some((3, 6)));
        assert_eq!(ls.find(b"zzzz", 0), None);
        // `from` past the end returns `None`.
        assert_eq!(ls.find(b"abc", 5), None);
    }

    #[test]
    fn literal_set_count() {
        let ls = LiteralSet::new(&["ab"], false);
        assert_eq!(ls.count(b"ab ab xab"), 3);
        assert_eq!(ls.count(b"zzz"), 0);
    }

    #[test]
    fn contiguous_decimal_literals_use_range_matching() {
        let patterns: Vec<String> = (0..32).rev().map(|i| format!("item{i:03}x")).collect();
        let refs: Vec<&str> = patterns.iter().map(String::as_str).collect();
        let ls = LiteralSet::new(&refs, false);
        assert!(matches!(ls.matcher, Matcher::DecimalRange(_)));
        assert_eq!(ls.find_pattern(b"item001x item099x", 0), Some((0, 8, 30)));
        assert_eq!(ls.count(b"item002x item000x item999x"), 2);
    }

    #[test]
    fn repeated_byte_languages_scan_runs_once() {
        let ls = LiteralSet::new(&["aaaa!", "aa!", "aaa!", "a!"], false);
        assert!(matches!(ls.matcher, Matcher::ByteRunSuffix(_)));
        assert_eq!(ls.find_pattern(b"xxxxxaaaaa!", 0), Some((6, 11, 0)));
        assert_eq!(ls.find_pattern(b"aaa!", 0), Some((0, 4, 2)));
        assert_eq!(ls.count(b"aaaa! aa! aaaaa?"), 2);
    }

    #[test]
    fn large_literal_sets_use_a_dfa() {
        let patterns: Vec<String> = (0..1_024)
            .map(|i| format!("dictionary-word-{:04}", i * 2))
            .collect();
        let refs: Vec<&str> = patterns.iter().map(String::as_str).collect();
        let ls = LiteralSet::new(&refs, false);
        let Matcher::Aho(ac) = &ls.matcher else {
            panic!("expected Aho-Corasick matcher");
        };
        assert_eq!(ac.kind(), aho_corasick::AhoCorasickKind::DFA);
        assert_eq!(ls.find(b"--dictionary-word-0100--", 0), Some((2, 22)));
    }

    #[test]
    fn large_word_sets_skip_short_runs() {
        let patterns: Vec<String> = (0..1_024)
            .map(|mut i| {
                let mut suffix = [b'a'; 4];
                for byte in &mut suffix {
                    *byte += (i % 26) as u8;
                    i /= 26;
                }
                format!("dictionaryword{}", core::str::from_utf8(&suffix).unwrap())
            })
            .collect();
        let refs: Vec<&str> = patterns.iter().map(String::as_str).collect();
        let ls = LiteralSet::new(&refs, false);
        assert!(matches!(ls.matcher, Matcher::WordSet(_)));
        assert_eq!(
            ls.find(b"many short words dictionarywordwaaa end", 0),
            Some((17, 35))
        );
        assert_eq!(ls.find_pattern(b"dictionarywordwaaa", 0), Some((0, 18, 22)));
        assert_eq!(ls.find(b"xdictionarywordwaaay", 1), Some((1, 19)));
        assert_eq!(ls.find(b"dictionarywordwaaa", 1), None);
        assert_eq!(ls.count(b"dictionarywordbaaa dictionarywordmmba"), 2);
    }

    #[test]
    fn oversized_literal_sets_keep_the_bounded_default_automaton() {
        let long = "x".repeat(65);
        let patterns: Vec<String> = (0..1_024).map(|i| format!("{long}{:04}", i * 2)).collect();
        let refs: Vec<&str> = patterns.iter().map(String::as_str).collect();
        let ls = LiteralSet::new(&refs, false);
        let Matcher::Aho(ac) = &ls.matcher else {
            panic!("expected Aho-Corasick matcher");
        };
        assert_eq!(ac.kind(), aho_corasick::AhoCorasickKind::ContiguousNFA);
    }
}
