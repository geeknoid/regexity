//! Plain-literal alternation matcher: [`LiteralSet`].

use alloc::{boxed::Box, vec::Vec};

use aho_corasick::{AhoCorasickKind, automaton::Automaton};

use crate::helpers::{RangeScanner, count_byte_set, find_byte_set};

/// Matcher for an alternation of plain literals (`foo|bar|baz`, optionally ASCII
/// case-insensitive). Aho-Corasick reports leftmost-first bounds directly.
#[derive(Debug)]
pub struct LiteralSet {
    matcher: Matcher,
}

/// A small exact literal set counted through monotonic per-literal probe streams.
#[doc(hidden)]
#[derive(Debug)]
pub struct MergedLiteralSet {
    finders: Vec<memchr::memmem::Finder<'static>>,
    min_len: usize,
}

#[derive(Debug)]
enum Matcher {
    Single(memchr::memmem::Finder<'static>),
    Aho {
        matcher: aho_corasick::AhoCorasick,
        ascii_count: Option<Box<super::ci_literal_set::CiLiteralSet>>,
    },
    TwoLiterals(TwoLiterals),
    FewLiterals(FewLiterals),
    CommonPrefixSet(CommonPrefixSet),
    ByteLiteralSet(ByteLiteralSet),
    FixedByteSet(FixedByteSet),
    WordSet(WordSet),
    DecimalRange(DecimalRange),
    ByteRunSuffix(ByteRunSuffix),
}

#[derive(Debug)]
struct FixedByteSet {
    scanner: RangeScanner,
    probe_bytes: Box<[u8]>,
    probe_offset: usize,
    packed: Option<aho_corasick::packed::Searcher>,
    patterns: Vec<Box<[u8]>>,
}

#[derive(Debug)]
enum ByteLiteralSet {
    One { needles: [u8; 1], ids: [usize; 1] },
    Two { needles: [u8; 2], ids: [usize; 2] },
    Three { needles: [u8; 3], ids: [usize; 3] },
}

#[derive(Debug)]
struct CommonPrefixSet {
    prefix: memchr::memmem::Finder<'static>,
    single_prefix: Option<u8>,
    probe: Option<(u8, usize)>,
    byte_suffixes: Option<Box<[u8]>>,
    patterns: Vec<Box<[u8]>>,
}

#[derive(Debug)]
struct FewLiterals {
    packed: Option<aho_corasick::packed::Searcher>,
    finders: Vec<memchr::memmem::Finder<'static>>,
    common_prefix_count: Option<Box<CommonPrefixSet>>,
}

pub(super) struct LiteralCursor {
    next: Option<usize>,
    probe: Option<(u8, usize)>,
    candidates: usize,
    previous: Option<usize>,
}

#[derive(Debug)]
struct TwoLiterals {
    patterns: [Box<[u8]>; 2],
    common: Option<CommonProbe>,
    probe_bytes: [u8; 2],
    probe_offset: usize,
}

#[derive(Debug)]
struct CommonProbe {
    byte: u8,
    offsets: [usize; 2],
}

#[derive(Debug)]
struct WordSet {
    matcher: aho_corasick::dfa::DFA,
    scanner: RangeScanner,
    min_len: usize,
    suffix: Option<memchr::memmem::Finder<'static>>,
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

fn literal_probe_frequency(byte: u8) -> u16 {
    match byte.to_ascii_lowercase() {
        b' ' => 1_800,
        b'e' => 1_270,
        b't' => 910,
        b'a' => 820,
        b'o' => 750,
        b'i' => 700,
        b'n' => 670,
        b's' => 630,
        b'h' => 610,
        b'r' => 600,
        b'd' => 430,
        b'l' => 400,
        b'c' | b'u' => 280,
        b'm' | b'w' => 240,
        b'f' => 220,
        b'g' | b'y' => 200,
        b'p' => 190,
        b'b' => 150,
        b'v' => 98,
        b'k' => 77,
        b'j' | b'x' => 15,
        b'q' => 10,
        b'z' => 7,
        b'_' | b'-' => 1_000,
        b'0'..=b'9' => 100,
        _ => 20,
    }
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
        if !case_insensitive && let [pattern] = patterns {
            return Self {
                matcher: Matcher::Single(
                    memchr::memmem::Finder::new(pattern.as_bytes()).into_owned(),
                ),
            };
        }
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
        if !case_insensitive && let Some(set) = ByteLiteralSet::new(patterns) {
            return Self {
                matcher: Matcher::ByteLiteralSet(set),
            };
        }
        if !case_insensitive
            && let [first, second] = patterns
            && first.len().min(second.len()) <= 2
            && first.len().max(second.len()) >= 4
            && first.as_bytes().first() != second.as_bytes().first()
        {
            return Self::build(
                patterns,
                false,
                Some(AhoCorasickKind::ContiguousNFA),
                aho_corasick::MatchKind::LeftmostFirst,
            );
        }
        if !case_insensitive
            && patterns.len() > 4
            && let Some(set) = FewLiterals::new(patterns)
        {
            return Self {
                matcher: Matcher::FewLiterals(set),
            };
        }
        if !case_insensitive && let Some(set) = CommonPrefixSet::new(patterns) {
            return Self {
                matcher: Matcher::CommonPrefixSet(set),
            };
        }
        if !case_insensitive && let Some(set) = TwoLiterals::new(patterns) {
            return Self {
                matcher: Matcher::TwoLiterals(set),
            };
        }
        if !case_insensitive && let Some(set) = FixedByteSet::new(patterns) {
            return Self {
                matcher: Matcher::FixedByteSet(set),
            };
        }
        if !case_insensitive
            && patterns.len() <= 4
            && let Some(set) = FewLiterals::new(patterns)
        {
            return Self {
                matcher: Matcher::FewLiterals(set),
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

    /// Build a DFA matcher for generated large deterministic literal sets.
    #[doc(hidden)]
    #[must_use]
    pub fn new_dfa(patterns: &[&str], case_insensitive: bool) -> Self {
        Self::build(
            patterns,
            case_insensitive,
            Some(AhoCorasickKind::DFA),
            aho_corasick::MatchKind::LeftmostFirst,
        )
    }

    /// Build a DFA over runs containing only bytes in the literal alphabet.
    #[doc(hidden)]
    #[must_use]
    pub fn new_filtered(patterns: &[&str]) -> Self {
        WordSet::new_alphabet(patterns).map_or_else(
            || Self::new_dfa(patterns, false),
            |set| Self {
                matcher: Matcher::WordSet(set),
            },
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
        let ascii_count = if case_insensitive && !patterns.iter().any(|pattern| pattern.is_empty())
        {
            let ascii_patterns = patterns
                .iter()
                .copied()
                .filter(|pattern| pattern.is_ascii())
                .collect::<Vec<_>>();
            (1..=8)
                .contains(&ascii_patterns.len())
                .then(|| Box::new(super::ci_literal_set::CiLiteralSet::new(&ascii_patterns)))
        } else {
            None
        };
        Self {
            matcher: Matcher::Aho {
                matcher: ac,
                ascii_count,
            },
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
            Matcher::Single(finder) => finder.find(&bytes[from..]).map(|start| {
                let start = start + from;
                (start, start + finder.needle().len(), 0)
            }),
            Matcher::Aho { matcher: ac, .. } => ac
                .find(&bytes[from..])
                .map(|m| (m.start() + from, m.end() + from, m.pattern().as_usize())),
            Matcher::TwoLiterals(set) => set.find(bytes, from),
            Matcher::FewLiterals(set) => set.find(bytes, from),
            Matcher::CommonPrefixSet(set) => set.find(bytes, from),
            Matcher::ByteLiteralSet(set) => set.find(bytes, from),
            Matcher::FixedByteSet(set) => set.find(bytes, from),
            Matcher::WordSet(words) => words.find(bytes, from),
            Matcher::DecimalRange(range) => range.find(bytes, from),
            Matcher::ByteRunSuffix(run) => run.find(bytes, from),
        }
    }

    /// Count all non-overlapping leftmost-first matches.
    ///
    /// This byte-oriented helper permits empty matches at every byte boundary,
    /// including inside UTF-8 characters. An empty match immediately following
    /// a nonempty match is skipped, as in the shared match iteration driver.
    ///
    /// Driving `find` directly saves about ten retired instructions per match
    /// over Aho-Corasick's iterator on the rebar literal-alternation cases.
    #[inline(never)]
    #[must_use]
    pub fn count(&self, bytes: &[u8]) -> usize {
        match &self.matcher {
            Matcher::Single(finder) => {
                if finder.needle().is_empty() {
                    return super::super::search::count_spans(bytes, false, 0, |bytes, from| {
                        self.find(bytes, from)
                    });
                }
                let mut state = super::super::count_kernel::ForwardCount::new();
                while let Some(relative) = finder.find(&bytes[state.from()..]) {
                    let start = state.from() + relative;
                    state.accept_nonempty(start, start + finder.needle().len());
                }
                state.finish()
            }
            Matcher::Aho {
                matcher: ac,
                ascii_count,
            } => {
                if let Some(fast) = ascii_count
                    && bytes.is_ascii()
                {
                    return fast.count(bytes);
                }
                if ac.min_pattern_len() == 0 {
                    return super::super::search::count_spans(bytes, false, 0, |bytes, from| {
                        self.find(bytes, from)
                    });
                }
                let mut state = super::super::count_kernel::ForwardCount::new();
                while let Some(matched) = ac.find(&bytes[state.from()..]) {
                    let start = state.from() + matched.start();
                    let end = state.from() + matched.end();
                    state.accept_nonempty(start, end);
                }
                state.finish()
            }
            Matcher::TwoLiterals(set) => set.count(bytes),
            Matcher::FewLiterals(set) => set.count(bytes),
            Matcher::CommonPrefixSet(set) => set.count(bytes),
            Matcher::ByteLiteralSet(set) => set.count(bytes),
            Matcher::FixedByteSet(set) => set.count(bytes),
            Matcher::WordSet(words) => words.count(bytes),
            Matcher::DecimalRange(range) => range.count(bytes),
            Matcher::ByteRunSuffix(run) => run.count(bytes),
        }
    }
}

impl ByteLiteralSet {
    fn new(patterns: &[&str]) -> Option<Self> {
        let mut needles = Vec::new();
        let mut ids = Vec::new();
        for (id, pattern) in patterns.iter().enumerate() {
            let [byte] = pattern.as_bytes() else {
                return None;
            };
            if !needles.contains(byte) {
                needles.push(*byte);
                ids.push(id);
            }
        }
        match needles.as_slice() {
            [a] => Some(Self::One {
                needles: [*a],
                ids: [ids[0]],
            }),
            [a, b] => Some(Self::Two {
                needles: [*a, *b],
                ids: [ids[0], ids[1]],
            }),
            [a, b, c] => Some(Self::Three {
                needles: [*a, *b, *c],
                ids: [ids[0], ids[1], ids[2]],
            }),
            _ => None,
        }
    }

    #[inline]
    fn find(&self, bytes: &[u8], from: usize) -> Option<(usize, usize, usize)> {
        let (start, id) = match self {
            Self::One { needles, ids } => {
                let start = find_byte_set(bytes, from, needles)?;
                (start, ids[0])
            }
            Self::Two { needles, ids } => {
                let start = find_byte_set(bytes, from, needles)?;
                let id = ids[usize::from(bytes[start] == needles[1])];
                (start, id)
            }
            Self::Three { needles, ids } => {
                let start = find_byte_set(bytes, from, needles)?;
                let index = needles
                    .iter()
                    .position(|&needle| needle == bytes[start])
                    .expect("finder returns a member");
                (start, ids[index])
            }
        };
        Some((start, start + 1, id))
    }

    #[inline]
    fn count(&self, bytes: &[u8]) -> usize {
        match self {
            Self::One { needles, .. } => count_byte_set(bytes, needles),
            Self::Two { needles, .. } => count_byte_set(bytes, needles),
            Self::Three { needles, .. } => count_byte_set(bytes, needles),
        }
    }
}

impl MergedLiteralSet {
    /// Build a preference-ordered exact literal set.
    #[must_use]
    pub fn new(patterns: &[&str]) -> Self {
        assert!(
            patterns.iter().all(|pattern| !pattern.is_empty()),
            "merged literal sets require non-empty patterns"
        );
        Self {
            finders: patterns
                .iter()
                .map(|pattern| memchr::memmem::Finder::new(pattern.as_bytes()).into_owned())
                .collect(),
            min_len: patterns
                .iter()
                .map(|pattern| pattern.len())
                .min()
                .unwrap_or(usize::MAX),
        }
    }

    /// Count leftmost-first, non-overlapping matches.
    #[inline(never)]
    #[must_use]
    pub fn count(&self, bytes: &[u8]) -> usize {
        if bytes.len() < self.min_len {
            return 0;
        }
        let sample = &bytes[..bytes.len().min(512)];
        let mut frequencies = [0u16; 256];
        for &byte in sample {
            frequencies[byte as usize] += 1;
        }
        let mut cursors = self
            .finders
            .iter()
            .map(|finder| {
                let probe = sampled_literal_probe(finder.needle(), &frequencies)
                    .filter(|(_, _, candidates)| *candidates < 5)
                    .map(|(byte, offset, _)| (byte, offset));
                let mut cursor = LiteralCursor {
                    next: None,
                    probe,
                    candidates: 0,
                    previous: None,
                };
                cursor.next = cursor.find(finder, bytes, 0);
                cursor
            })
            .collect::<Vec<_>>();
        count_literal_streams(&self.finders, bytes, &mut cursors)
    }
}

#[inline]
fn count_literal_streams(
    finders: &[memchr::memmem::Finder<'static>],
    bytes: &[u8],
    cursors: &mut [LiteralCursor],
) -> usize {
    let mut count = 0usize;
    loop {
        let Some((pattern, start)) = cursors
            .iter()
            .enumerate()
            .filter_map(|(pattern, cursor)| cursor.next.map(|start| (pattern, start)))
            .min_by_key(|&(pattern, start)| (start, pattern))
        else {
            return count;
        };
        let end = start + finders[pattern].needle().len();
        count += 1;
        for (finder, cursor) in finders.iter().zip(cursors.iter_mut()) {
            // Later candidates remain valid, and an exhausted stream stays exhausted.
            if cursor.next.is_some_and(|candidate| candidate < end) {
                cursor.next = cursor.find(finder, bytes, end);
            }
        }
    }
}

impl LiteralCursor {
    pub(super) fn new(probe: Option<(u8, usize)>) -> Self {
        Self {
            next: None,
            probe,
            candidates: 0,
            previous: None,
        }
    }

    pub(super) fn find(
        &mut self,
        finder: &memchr::memmem::Finder<'static>,
        bytes: &[u8],
        from: usize,
    ) -> Option<usize> {
        let Some((probe, offset)) = self.probe else {
            return finder
                .find(bytes.get(from..)?)
                .map(|relative| from + relative);
        };
        let mut probe_from = from.checked_add(offset)?;
        loop {
            let found = probe_from + memchr::memchr(probe, bytes.get(probe_from..)?)?;
            self.candidates += 1;
            if self.candidates == 16 && self.previous.is_some_and(|previous| found - previous <= 8)
            {
                self.probe = None;
                let from = found - offset;
                return finder
                    .find(bytes.get(from..)?)
                    .map(|relative| from + relative);
            }
            self.previous = Some(found);
            let start = found - offset;
            if bytes[start..].starts_with(finder.needle()) {
                return Some(start);
            }
            probe_from = found + 1;
        }
    }
}

fn sampled_literal_probe(needle: &[u8], frequencies: &[u16; 256]) -> Option<(u8, usize, usize)> {
    let mut seen = [false; 256];
    let mut best = None;
    for (offset, &byte) in needle.iter().enumerate() {
        if core::mem::replace(&mut seen[byte as usize], true) {
            continue;
        }
        let candidates = usize::from(frequencies[byte as usize].min(5));
        let key = (candidates, literal_probe_frequency(byte), offset);
        if best.is_none_or(|(_, best_offset, best_candidates)| {
            key < (
                best_candidates,
                literal_probe_frequency(needle[best_offset]),
                best_offset,
            )
        }) {
            best = Some((byte, offset, candidates));
        }
    }
    best
}

impl TwoLiterals {
    fn new(patterns: &[&str]) -> Option<Self> {
        let [first, second] = patterns else {
            return None;
        };
        let first = first.as_bytes();
        let second = second.as_bytes();
        let common = first
            .iter()
            .copied()
            .filter(|byte| {
                !matches!(
                    byte.to_ascii_lowercase(),
                    b'a' | b'b' | b'x' | b'0' | b'1' | b'_' | b'-' | b' '
                )
            })
            .filter(|byte| first.iter().filter(|candidate| *candidate == byte).count() == 1)
            .filter_map(|byte| {
                let first_offset = first.iter().position(|candidate| *candidate == byte)?;
                let mut second_offsets = second
                    .iter()
                    .enumerate()
                    .filter(|(_, candidate)| **candidate == byte)
                    .map(|(offset, _)| offset);
                let second_offset = second_offsets.next()?;
                if second_offsets.next().is_some() {
                    return None;
                }
                Some((
                    literal_probe_frequency(byte),
                    CommonProbe {
                        byte,
                        offsets: [first_offset, second_offset],
                    },
                ))
            })
            .min_by_key(|(weight, _)| *weight)
            .map(|(_, common)| common);
        let probe_offset = (0..first.len().min(second.len())).min_by_key(|&offset| {
            let first_weight = literal_probe_frequency(first[offset]);
            if first[offset] == second[offset] {
                first_weight
            } else {
                first_weight + literal_probe_frequency(second[offset])
            }
        })?;
        Some(Self {
            patterns: [Box::from(first), Box::from(second)],
            common,
            probe_bytes: [first[probe_offset], second[probe_offset]],
            probe_offset,
        })
    }

    #[inline]
    fn find(&self, bytes: &[u8], mut from: usize) -> Option<(usize, usize, usize)> {
        if let Some(common) = &self.common {
            let mut search_from = from + common.offsets[0].min(common.offsets[1]);
            let max_offset = common.offsets[0].max(common.offsets[1]);
            let mut best: Option<(usize, usize, usize)> = None;
            loop {
                // Probe order need not be start order when the offsets differ.
                let search_end = best.map_or(bytes.len(), |(start, ..)| {
                    bytes.len().min(start.saturating_add(max_offset) + 1)
                });
                let Some(rest) = bytes.get(search_from..search_end) else {
                    return best;
                };
                let Some(relative) = memchr::memchr(common.byte, rest) else {
                    return best;
                };
                let occurrence = search_from + relative;
                for (pattern, (&offset, literal)) in
                    common.offsets.iter().zip(self.patterns.iter()).enumerate()
                {
                    let Some(start) = occurrence.checked_sub(offset) else {
                        continue;
                    };
                    if start >= from && bytes[start..].starts_with(literal) {
                        let candidate = (start, start + literal.len(), pattern);
                        if best.is_none_or(|current| {
                            (candidate.0, candidate.2) < (current.0, current.2)
                        }) {
                            best = Some(candidate);
                        }
                    }
                }
                if best.is_some_and(|(start, ..)| occurrence - start >= max_offset) {
                    return best;
                }
                search_from = occurrence + 1;
            }
        }
        loop {
            let probe_from = from.checked_add(self.probe_offset)?;
            let relative = if self.probe_bytes[0] == self.probe_bytes[1] {
                memchr::memchr(self.probe_bytes[0], bytes.get(probe_from..)?)
            } else {
                memchr::memchr2(
                    self.probe_bytes[0],
                    self.probe_bytes[1],
                    bytes.get(probe_from..)?,
                )
            }?;
            let start = probe_from + relative - self.probe_offset;
            for (pattern, literal) in self.patterns.iter().enumerate() {
                if bytes[start..].starts_with(literal) {
                    return Some((start, start + literal.len(), pattern));
                }
            }
            from = start + 1;
        }
    }

    #[inline(never)]
    fn count(&self, bytes: &[u8]) -> usize {
        let mut state = super::super::count_kernel::ForwardCount::new();
        while let Some((start, end, _)) = self.find(bytes, state.from()) {
            state.accept_nonempty(start, end);
        }
        state.finish()
    }
}

impl FewLiterals {
    fn new(patterns: &[&str]) -> Option<Self> {
        if !(2..=128).contains(&patterns.len()) || patterns.iter().any(|pattern| pattern.is_empty())
        {
            return None;
        }
        let packed = aho_corasick::packed::Searcher::new(patterns.iter().copied());
        if patterns.len() > 4 && packed.is_none() {
            return None;
        }
        Some(Self {
            packed,
            finders: patterns
                .iter()
                .map(|pattern| memchr::memmem::Finder::new(pattern.as_bytes()).into_owned())
                .collect(),
            common_prefix_count: CommonPrefixSet::new(patterns).map(Box::new),
        })
    }

    // An earlier-starting literal may extend past the current best start.
    // Include its overlap tail, but exclude matches tied with the best.
    #[inline]
    fn find(&self, bytes: &[u8], from: usize) -> Option<(usize, usize, usize)> {
        let rest = bytes.get(from..)?;
        if let Some(packed) = &self.packed {
            return packed
                .find_in(bytes, aho_corasick::Span::from(from..bytes.len()))
                .map(|matched| (matched.start(), matched.end(), matched.pattern().as_usize()));
        }
        let mut best: Option<(usize, usize, usize)> = None;
        for (pattern, finder) in self.finders.iter().enumerate() {
            let window = match best {
                Some((start, ..)) if start == from => break,
                Some((start, ..)) => {
                    let end = (start - from)
                        .saturating_add(finder.needle().len().saturating_sub(1))
                        .min(rest.len());
                    &rest[..end]
                }
                None => rest,
            };
            if let Some(relative) = finder.find(window) {
                let start = from + relative;
                best = Some((start, start + finder.needle().len(), pattern));
            }
        }
        best
    }

    #[inline]
    fn count(&self, bytes: &[u8]) -> usize {
        if let Some(prefix) = &self.common_prefix_count {
            return prefix.count(bytes);
        }
        if let Some(packed) = &self.packed {
            let mut count = 0;
            let mut from = 0;
            while let Some(matched) =
                packed.find_in(bytes, aho_corasick::Span::from(from..bytes.len()))
            {
                count += 1;
                from = matched.end();
            }
            return count;
        }
        let Some((_, end, _)) = self.find(bytes, 0) else {
            return 0;
        };
        if end == bytes.len() {
            return 1;
        }
        let rest = &bytes[end..];
        let mut cursors: [_; 4] = core::array::from_fn(|pattern| LiteralCursor {
            next: self
                .finders
                .get(pattern)
                .and_then(|finder| finder.find(rest))
                .map(|start| end + start),
            probe: None,
            candidates: 0,
            previous: None,
        });
        1 + count_literal_streams(&self.finders, bytes, &mut cursors[..self.finders.len()])
    }
}

impl CommonPrefixSet {
    fn new(patterns: &[&str]) -> Option<Self> {
        if !(2..=32).contains(&patterns.len()) {
            return None;
        }
        let first = patterns[0].as_bytes();
        let prefix_len = (0..first.len())
            .take_while(|&index| {
                patterns
                    .iter()
                    .all(|pattern| pattern.as_bytes().get(index) == Some(&first[index]))
            })
            .count();
        if prefix_len == 0 {
            return None;
        }
        let prefix = &first[..prefix_len];
        let probe = (prefix.len() >= 2)
            .then(|| {
                prefix
                    .iter()
                    .copied()
                    .enumerate()
                    .filter(|(_, byte)| {
                        !matches!(
                            byte.to_ascii_lowercase(),
                            b'a' | b'b' | b'x' | b'0' | b'1' | b'_' | b'-' | b' '
                        )
                    })
                    .min_by_key(|(_, byte)| literal_probe_frequency(*byte))
                    .map(|(offset, byte)| (byte, offset))
            })
            .flatten();
        Some(Self {
            prefix: memchr::memmem::Finder::new(prefix).into_owned(),
            single_prefix: match prefix {
                [byte] => Some(*byte),
                _ => None,
            },
            probe,
            byte_suffixes: patterns
                .iter()
                .all(|pattern| pattern.len() == prefix_len + 1)
                .then(|| {
                    patterns
                        .iter()
                        .map(|pattern| pattern.as_bytes()[prefix_len])
                        .collect()
                }),
            patterns: patterns
                .iter()
                .map(|pattern| Box::<[u8]>::from(pattern.as_bytes()))
                .collect(),
        })
    }

    #[inline]
    fn match_after_prefix(&self, bytes: &[u8], start: usize) -> Option<(usize, usize)> {
        let prefix_len = self.prefix.needle().len();
        let suffix = bytes.get(start + prefix_len..)?;
        if let Some(suffixes) = &self.byte_suffixes {
            let byte = *suffix.first()?;
            let pattern = suffixes.iter().position(|&candidate| candidate == byte)?;
            return Some((start + prefix_len + 1, pattern));
        }
        self.patterns
            .iter()
            .position(|literal| suffix.starts_with(&literal[prefix_len..]))
            .map(|pattern| (start + self.patterns[pattern].len(), pattern))
    }

    #[inline]
    fn find(&self, bytes: &[u8], mut from: usize) -> Option<(usize, usize, usize)> {
        loop {
            let start = if let Some(byte) = self.single_prefix {
                from + memchr::memchr(byte, bytes.get(from..)?)?
            } else {
                from + self.prefix.find(bytes.get(from..)?)?
            };
            if let Some((end, pattern)) = self.match_after_prefix(bytes, start) {
                return Some((start, end, pattern));
            }
            from = start + 1;
        }
    }

    #[inline(never)]
    fn count(&self, bytes: &[u8]) -> usize {
        if let Some(byte) = self.single_prefix {
            let mut count = 0;
            let mut next_start = 0;
            while let Some(relative) = memchr::memchr(byte, &bytes[next_start..]) {
                let start = next_start + relative;
                if start < next_start {
                    break;
                }
                if let Some((end, _)) = self.match_after_prefix(bytes, start) {
                    count += 1;
                    next_start = end;
                } else {
                    next_start = start + 1;
                }
            }
            return count;
        }
        let mut count = 0;
        let mut from = 0;
        let mut cursor = LiteralCursor {
            next: None,
            probe: self.probe,
            candidates: 0,
            previous: None,
        };
        while let Some(start) = cursor.find(&self.prefix, bytes, from) {
            if let Some((end, _)) = self.match_after_prefix(bytes, start) {
                count += 1;
                from = end;
            } else {
                from = start + 1;
            }
        }
        count
    }
}

const fn byte_frequency_weight(byte: u8) -> u8 {
    match byte {
        b' ' | b'\n' | b'\r' | b'\t' => 100,
        b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' => 50,
        0x80..=0xff => 1,
        _ => 10,
    }
}

impl FixedByteSet {
    fn new(patterns: &[&str]) -> Option<Self> {
        let width = patterns.first()?.len();
        if !(2..=32).contains(&patterns.len())
            || width < 2
            || patterns.iter().any(|pattern| pattern.len() != width)
        {
            return None;
        }
        let probe_offset = (0..width)
            .min_by_key(|&offset| {
                let mut bytes = patterns
                    .iter()
                    .map(|pattern| pattern.as_bytes()[offset])
                    .collect::<Vec<_>>();
                bytes.sort_unstable();
                bytes.dedup();
                bytes
                    .into_iter()
                    .map(byte_frequency_weight)
                    .map(usize::from)
                    .sum::<usize>()
            })
            .expect("non-empty patterns");
        let mut probe_bytes = patterns
            .iter()
            .map(|pattern| pattern.as_bytes()[probe_offset])
            .collect::<Vec<_>>();
        probe_bytes.sort_unstable();
        probe_bytes.dedup();
        let ranges = probe_bytes
            .iter()
            .map(|&byte| (byte, byte))
            .collect::<Vec<_>>();
        Some(Self {
            scanner: RangeScanner::new(&ranges, false),
            probe_bytes: probe_bytes.into(),
            probe_offset,
            packed: aho_corasick::packed::Searcher::new(patterns.iter().copied()),
            patterns: patterns
                .iter()
                .map(|pattern| Box::<[u8]>::from(pattern.as_bytes()))
                .collect(),
        })
    }

    #[inline]
    fn find(&self, bytes: &[u8], mut from: usize) -> Option<(usize, usize, usize)> {
        let width = self.patterns[0].len();
        let mut probe_from = from.checked_add(self.probe_offset)?;
        while probe_from < bytes.len() {
            let rest = &bytes[probe_from..];
            let relative = match self.probe_bytes.as_ref() {
                [a] => memchr::memchr(*a, rest),
                [a, b] => memchr::memchr2(*a, *b, rest),
                [a, b, c] => memchr::memchr3(*a, *b, *c, rest),
                _ => self
                    .scanner
                    .find(bytes, probe_from)
                    .map(|probe| probe - probe_from),
            }?;
            let probe = probe_from + relative;
            let start = probe - self.probe_offset;
            let end = start.checked_add(width)?;
            if end > bytes.len() {
                return None;
            }
            if let Some(pattern) = self
                .patterns
                .iter()
                .position(|candidate| bytes[start..end] == **candidate)
            {
                return Some((start, end, pattern));
            }
            from = start + 1;
            probe_from = from + self.probe_offset;
        }
        None
    }

    #[inline]
    fn count(&self, bytes: &[u8]) -> usize {
        if let Some(packed) = &self.packed {
            let Some((_, mut from, _)) = self.find(bytes, 0) else {
                return 0;
            };
            let mut count = 1;
            while let Some(matched) =
                packed.find_in(bytes, aho_corasick::Span::from(from..bytes.len()))
            {
                count += 1;
                from = matched.end();
            }
            return count;
        }
        let mut state = super::super::count_kernel::ForwardCount::new();
        while let Some((start, end, _)) = self.find(bytes, state.from()) {
            state.accept_nonempty(start, end);
        }
        state.finish()
    }
}

impl WordSet {
    fn new_alphabet(patterns: &[&str]) -> Option<Self> {
        let min_len = patterns.iter().map(|pattern| pattern.len()).min()?;
        if min_len == 0 {
            return None;
        }
        let mut alphabet = [false; 256];
        for byte in patterns.iter().flat_map(|pattern| pattern.bytes()) {
            alphabet[usize::from(byte)] = true;
        }
        let mut ranges = Vec::new();
        let mut start = None;
        for byte in u8::MIN..=u8::MAX {
            if alphabet[usize::from(byte)] {
                start.get_or_insert(byte);
            } else if let Some(first) = start.take() {
                ranges.push((first, byte - 1));
            }
        }
        if let Some(first) = start {
            ranges.push((first, u8::MAX));
        }
        Some(Self::build(
            patterns,
            min_len,
            None,
            RangeScanner::new(&ranges, false),
        ))
    }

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
        let equal_width = patterns.iter().all(|pattern| pattern.len() == min_len);
        let suffix = if equal_width {
            let first = patterns[0].as_bytes();
            let suffix_len = patterns.iter().skip(1).fold(min_len, |common, pattern| {
                first
                    .iter()
                    .rev()
                    .zip(pattern.as_bytes().iter().rev())
                    .take(common)
                    .take_while(|(left, right)| left == right)
                    .count()
            });
            (suffix_len > min_len / 2)
                .then(|| memchr::memmem::Finder::new(&first[min_len - suffix_len..]).into_owned())
        } else {
            None
        };
        Some(Self::build(
            patterns,
            min_len,
            suffix,
            RangeScanner::new(&[(b'\'', b'\''), (b'A', b'Z'), (b'a', b'z')], false),
        ))
    }

    fn build(
        patterns: &[&str],
        min_len: usize,
        suffix: Option<memchr::memmem::Finder<'static>>,
        scanner: RangeScanner,
    ) -> Self {
        let match_kind = if patterns.iter().all(|pattern| pattern.len() == min_len) {
            aho_corasick::MatchKind::Standard
        } else {
            aho_corasick::MatchKind::LeftmostFirst
        };
        let matcher = aho_corasick::dfa::DFA::builder()
            .match_kind(match_kind)
            .start_kind(if suffix.is_some() {
                aho_corasick::StartKind::Both
            } else {
                aho_corasick::StartKind::Unanchored
            })
            .build(patterns.iter().map(|pattern| {
                if let Some(suffix) = &suffix {
                    &pattern[..min_len - suffix.needle().len()]
                } else {
                    pattern
                }
            }))
            .unwrap_or_else(|error| {
                panic!(
                    "{} word-literal patterns failed to build: {error}",
                    patterns.len()
                )
            });
        Self {
            matcher,
            scanner,
            min_len,
            suffix,
        }
    }

    fn find(&self, bytes: &[u8], from: usize) -> Option<(usize, usize, usize)> {
        if let Some(suffix) = &self.suffix {
            return self.find_suffix(bytes, from, suffix);
        }
        let mut at = from;
        loop {
            let run_start = self.scanner.find_run(bytes, at, self.min_len)?;
            let run_end = self
                .scanner
                .find_complement(bytes, run_start + self.min_len)
                .unwrap_or(bytes.len());
            if let Some(matched) = self
                .matcher
                .try_find(&aho_corasick::Input::new(&bytes[run_start..run_end]))
                .expect("unanchored word-literal search")
            {
                return Some((
                    run_start + matched.start(),
                    run_start + matched.end(),
                    matched.pattern().as_usize(),
                ));
            }
            at = run_end.saturating_add(1);
        }
    }

    fn find_suffix(
        &self,
        bytes: &[u8],
        from: usize,
        suffix: &memchr::memmem::Finder<'_>,
    ) -> Option<(usize, usize, usize)> {
        let mut at = from.checked_add(self.min_len - suffix.needle().len())?;
        loop {
            let suffix_start = at + suffix.find(bytes.get(at..)?)?;
            let end = suffix_start + suffix.needle().len();
            let start = end - self.min_len;
            // Equal widths make suffix order identical to leftmost-start order.
            let mut state = self
                .matcher
                .start_state(aho_corasick::Anchored::Yes)
                .expect("anchored word-literal verification");
            for &byte in &bytes[start..suffix_start] {
                state = self
                    .matcher
                    .next_state(aho_corasick::Anchored::Yes, state, byte);
            }
            if self.matcher.is_match(state) {
                return Some((start, end, self.matcher.match_pattern(state, 0).as_usize()));
            }
            at = suffix_start + 1;
        }
    }

    fn count(&self, bytes: &[u8]) -> usize {
        if bytes.len() < self.min_len {
            return 0;
        }
        if let Some(suffix) = &self.suffix {
            let mut count = 0;
            let mut from = 0;
            while let Some((_, end, _)) = self.find_suffix(bytes, from, suffix) {
                count += 1;
                if bytes.len() - end < self.min_len {
                    break;
                }
                from = end;
            }
            return count;
        }
        if bytes.len() - self.min_len < self.min_len {
            return usize::from(
                self.matcher
                    .try_find(&aho_corasick::Input::new(bytes).earliest(true))
                    .expect("unanchored word-literal search")
                    .is_some(),
            );
        }
        let mut count = 0;
        let mut at = 0;
        while let Some(run_start) = self.scanner.find_run(bytes, at, self.min_len) {
            let run_end = self
                .scanner
                .find_complement(bytes, run_start + self.min_len)
                .unwrap_or(bytes.len());
            // Word literals cannot cross a separator, so exhaust this run once.
            let run = &bytes[run_start..run_end];
            count += if run.len() - self.min_len < self.min_len {
                usize::from(
                    self.matcher
                        .try_find(&aho_corasick::Input::new(run).earliest(true))
                        .expect("unanchored word-literal search")
                        .is_some(),
                )
            } else {
                self.matcher
                    .try_find_iter(aho_corasick::Input::new(run))
                    .expect("unanchored word-literal iteration")
                    .count()
            };
            at = run_end.saturating_add(1);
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
        let mut state = super::super::count_kernel::ForwardCount::new();
        while let Some((start, end, _)) = self.find(bytes, state.from()) {
            state.accept_nonempty(start, end);
        }
        state.finish()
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
            if end > bytes.len() {
                // Later prefix candidates cannot fit the fixed literal width either.
                return None;
            }
            let middle = &bytes[start + self.prefix_len..start + self.prefix_len + self.digits];
            if let Some(value) = parse_decimal(middle)
                && (self.min..=self.max).contains(&value)
                && bytes[start + self.prefix_len + self.digits..end] == self.suffix
            {
                let pattern = self.pattern_ids[(value - self.min) as usize];
                return Some((start, end, pattern));
            }
            at = start + 1;
        }
    }

    fn count(&self, bytes: &[u8]) -> usize {
        let mut state = super::super::count_kernel::ForwardCount::new();
        while let Some((start, end, _)) = self.find(bytes, state.from()) {
            state.accept_nonempty(start, end);
        }
        state.finish()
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
    use super::{LiteralSet, Matcher, MergedLiteralSet};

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
    fn few_literals_returns_the_leftmost_match_regardless_of_pattern_order() {
        // Four mixed-length, non-uniform-first-byte literals land on the
        // `FewLiterals` matcher (2..=4 patterns, not all the same length).
        let ls = LiteralSet::new(&["alpha", "bravo", "charlie", "delta"], false);
        assert!(matches!(ls.matcher, Matcher::FewLiterals(_)));

        // Leftmost-wins even when a later-indexed pattern starts earlier.
        assert_eq!(ls.find_pattern(b"xxdeltaxxalphaxx", 0), Some((2, 7, 3)));
        // A match for the first-indexed pattern short-circuits later probes.
        assert_eq!(ls.find_pattern(b"alphaxxdeltaxx", 0), Some((0, 5, 0)));
        // No match anywhere.
        assert_eq!(ls.find_pattern(b"xxxxxxxx", 0), None);
        // Starting mid-buffer only considers matches at or after `from`.
        assert_eq!(ls.find_pattern(b"deltaxxalpha", 6), Some((7, 12, 0)));

        // Tie at the same start: the lower pattern index wins (`alpha`
        // before `alphabet`-like overlaps aren't possible here since all
        // four literals are mutually non-prefixing, so exercise the tie
        // via two independent `find`s at the same position instead).
        assert_eq!(ls.count(b"alphabravocharliedelta"), 4);
        assert_eq!(ls.count(b"delta bravo alpha charlie delta alpha"), 6);
    }

    #[test]
    fn few_literals_include_longer_matches_crossing_the_current_best_start() {
        let set = LiteralSet::new(&["\n", "\r\n", "\r"], false);
        assert!(matches!(set.matcher, Matcher::FewLiterals(_)));
        assert_eq!(set.find_pattern(b"\r\n", 0), Some((0, 2, 1)));
        assert_eq!(set.find_pattern(b"x\r\n", 1), Some((1, 3, 1)));
        assert_eq!(set.find_pattern(b"x\r\n", 2), Some((2, 3, 0)));
        assert_eq!(set.count(b"\n|(\r\n)|\r"), 3);

        let set = LiteralSet::new(&["a", "baa", "b", "c"], false);
        assert!(matches!(set.matcher, Matcher::FewLiterals(_)));
        assert_eq!(set.find_pattern(b"baa", 0), Some((0, 3, 1)));
        assert_eq!(set.find_pattern(b"ba", 0), Some((0, 1, 2)));
        assert_eq!(set.find_pattern(b"xbaa", 1), Some((1, 4, 1)));
        assert_eq!(set.find_pattern(b"aabaa", 0), Some((0, 1, 0)));
        assert_eq!(set.count(b"baa"), 1);
    }

    #[test]
    fn literal_set_count() {
        let ls = LiteralSet::new(&["ab"], false);
        assert_eq!(ls.count(b"ab ab xab"), 3);
        assert_eq!(ls.count(b"zzz"), 0);
    }

    #[test]
    fn merged_literal_counts_preserve_priority_overlaps_and_invalid_bytes() {
        let set = MergedLiteralSet::new(&["аб", "абв", "бв", "猫", "猫咪"]);
        let mut bytes = vec![0xFF, 0x80];
        bytes.extend_from_slice("абв猫咪аб".as_bytes());
        assert_eq!(set.count(&bytes), 3);

        let prefixed = MergedLiteralSet::new(&["猫", "猫咪", "咪", "犬", "鸟"]);
        assert_eq!(prefixed.count("猫咪".as_bytes()), 2);

        let duplicate = MergedLiteralSet::new(&["猫", "猫", "猫咪", "咪", "犬猫"]);
        assert_eq!(duplicate.count("猫咪".as_bytes()), 2);
    }

    #[test]
    fn two_byte_sets_scan_only_possible_first_bytes() {
        let patterns = ["{{", "{%", "{#", "%}", "#}", "}}"];
        // Exercise the fixed-byte kernel independently of automatic dispatch.
        let fixed = LiteralSet {
            matcher: Matcher::FixedByteSet(super::FixedByteSet::new(&patterns).unwrap()),
        };
        assert!(matches!(fixed.matcher, Matcher::FixedByteSet(_)));
        for ls in [fixed, LiteralSet::new(&patterns, false)] {
            assert_eq!(ls.find_pattern(b"xx{#yy", 0), Some((2, 4, 2)));
            assert_eq!(ls.count(b"{{x{%x{#x%}x#}x}}"), 6);
            assert_eq!(ls.count(b"{x{x{x"), 0);
        }
    }

    #[test]
    fn fixed_byte_sets_choose_a_discriminating_utf8_byte() {
        let ls = LiteralSet::new(&["\u{200b}", "\u{200c}", "\u{200d}", "\u{feff}"], false);
        let Matcher::FixedByteSet(set) = &ls.matcher else {
            panic!("expected fixed-byte matcher");
        };
        assert_eq!(set.probe_offset, 0);
        assert_eq!(ls.count("x\u{200b}y\u{feff}z".as_bytes()), 2);
    }

    #[test]
    fn one_byte_literal_sets_use_direct_byte_scans() {
        let set = LiteralSet::new(&["\n", "\r", "\t"], false);
        assert!(matches!(set.matcher, Matcher::ByteLiteralSet(_)));
        assert_eq!(set.find_pattern(b"a\r\n\t", 0), Some((1, 2, 1)));
        assert_eq!(set.find_pattern(b"a\r\n\t", 2), Some((2, 3, 0)));
        assert_eq!(set.count(b"a\r\n\tb"), 3);

        let duplicate = LiteralSet::new(&["_", "_", "-"], false);
        assert_eq!(duplicate.find_pattern(b"x-y", 0), Some((1, 2, 2)));
        assert_eq!(duplicate.find_pattern(b"x_y", 0), Some((1, 2, 0)));
    }

    #[test]
    fn common_prefix_sets_scan_the_prefix_once() {
        let ls = LiteralSet::new(&[" --help", " --version", " --verbose"], false);
        assert!(matches!(ls.matcher, Matcher::CommonPrefixSet(_)));
        assert_eq!(ls.find_pattern(b"x --version y", 0), Some((1, 11, 1)));
        assert_eq!(ls.count(b" --help x --verbose"), 2);
        assert_eq!(ls.count(b" --unknown --invalid --missing"), 0);
    }

    #[test]
    fn small_expanded_literal_sets_use_compact_candidate_scans() {
        let mixed = LiteralSet::new(&["\u{2e3b}", "%E2%B8%BB"], false);
        assert!(matches!(mixed.matcher, Matcher::TwoLiterals(_)));
        assert_eq!(
            mixed.find_pattern("%x%\u{2e3b}%E2%B8%BB".as_bytes(), 0),
            Some((3, 6, 0))
        );
        assert_eq!(mixed.count("%x%\u{2e3b}%E2%B8%BB".as_bytes()), 2);

        for patterns in [["*.js", "*.css"], ["japan", "japon"]] {
            let set = LiteralSet::new(&patterns, false);
            assert!(matches!(set.matcher, Matcher::CommonPrefixSet(_)));
            assert_eq!(
                set.count(format!("{}x{}", patterns[0], patterns[1]).as_bytes()),
                2
            );
        }
    }

    #[test]
    fn two_literals_with_distinct_first_bytes_share_one_candidate_stream() {
        let ls = LiteralSet::new(&["disabled", "pending-disabled"], false);
        assert!(matches!(ls.matcher, Matcher::TwoLiterals(_)));
        assert_eq!(ls.find_pattern(b"pending-disabled", 0), Some((0, 16, 1)));
        assert_eq!(ls.count(b"disabled pending-disabled"), 2);
    }

    #[test]
    fn captured_path_literals_use_the_unique_common_lead() {
        let set = LiteralSet::new(&["Landroid/support/", "Lcom/actionbarsherlock/"], false);
        let Matcher::CommonPrefixSet(common) = &set.matcher else {
            panic!("expected common-prefix matcher");
        };
        assert_eq!(common.probe, None);
        let prose = b"The quick brown fox jumps over 13 lazy dogs. status=200 path=/api/v1/users\n"
            .repeat(256);
        assert_eq!(set.count(&prose), 0);
    }

    #[test]
    fn two_literal_stream_matches_leftmost_first_exhaustively() {
        let pairs = [
            ["active", "pending"],
            ["disabled", "pending-disabled"],
            ["ab", "b"],
            ["aba", "ba"],
            ["end", "weekend"],
            ["a", "ab"],
        ];
        let mut haystacks = vec![String::new()];
        for _ in 0..7 {
            let previous = haystacks.clone();
            for prefix in previous {
                for suffix in ['a', 'b', 'c', '-'] {
                    haystacks.push(format!("{prefix}{suffix}"));
                }
            }
        }
        haystacks.extend([
            "activependingactive".to_owned(),
            "disabledpending-disableddisabled".to_owned(),
            "abababa".to_owned(),
            "weekendendweekend".to_owned(),
        ]);

        for patterns in pairs {
            let set = LiteralSet::new(&patterns, false);
            let reference = aho_corasick::AhoCorasick::builder()
                .match_kind(aho_corasick::MatchKind::LeftmostFirst)
                .build(patterns)
                .unwrap();
            for haystack in &haystacks {
                let bytes = haystack.as_bytes();
                let expected_count = reference.find_iter(bytes).count();
                assert_eq!(
                    set.count(bytes),
                    expected_count,
                    "{patterns:?} {haystack:?}"
                );
                for from in 0..=bytes.len() + 1 {
                    let expected = bytes.get(from..).and_then(|rest| {
                        reference.find(rest).map(|matched| {
                            (
                                from + matched.start(),
                                from + matched.end(),
                                matched.pattern().as_usize(),
                            )
                        })
                    });
                    assert_eq!(
                        set.find_pattern(bytes, from),
                        expected,
                        "{patterns:?} {haystack:?} from={from}"
                    );
                }
            }
        }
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
        let Matcher::Aho { matcher: ac, .. } = &ls.matcher else {
            panic!("expected Aho-Corasick matcher");
        };
        assert_eq!(ac.kind(), aho_corasick::AhoCorasickKind::DFA);
        assert_eq!(ls.find(b"--dictionary-word-0100--", 0), Some((2, 22)));
        assert_eq!(
            ls.find_pattern(b"--dictionary-word-0100--", 1),
            Some((2, 22, 50))
        );
        assert_eq!(ls.count(b"dictionary-word-0000 dictionary-word-0100"), 2);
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
        let Matcher::Aho { matcher: ac, .. } = &ls.matcher else {
            panic!("expected Aho-Corasick matcher");
        };
        assert_eq!(ac.kind(), aho_corasick::AhoCorasickKind::ContiguousNFA);
        assert_eq!(
            ls.find_pattern(refs[1].as_bytes(), 0),
            Some((0, refs[1].len(), 1))
        );
        assert_eq!(ls.count(format!("{} {}", refs[0], refs[1]).as_bytes()), 2);
    }
}
