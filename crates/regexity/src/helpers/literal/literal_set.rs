//! Plain-literal alternation matcher: [`LiteralSet`].

use core::{array, ops::ControlFlow};

use alloc::{boxed::Box, vec::Vec};

use aho_corasick::{AhoCorasickKind, automaton::Automaton};

use super::RareProbe;
use super::packed_buckets::packed_bucket_order;
use super::substring::{
    ShortCompare, pair_scanner, pair_set_scanner, pair_set_scanner_up_to_five,
    pair_set_scanner_whole, starts_with_short, substring_probe_frequency,
};
use crate::helpers::simd::{ByteClass, PairSetScanner, ProbeScanner};
use crate::helpers::{RangeScanner, count_byte_set, find_byte_set};

/// Find the first offset at or after `from` where `bytes[offset] != byte`.
#[inline]
fn find_not_byte(bytes: &[u8], mut from: usize, byte: u8) -> usize {
    let splat = u64::from_ne_bytes([byte; 8]);
    let mut rem = &bytes[from..];
    while let Some((chunk, rest)) = rem.split_first_chunk::<32>() {
        let a = u64::from_ne_bytes([
            chunk[0], chunk[1], chunk[2], chunk[3], chunk[4], chunk[5], chunk[6], chunk[7],
        ]);
        let b = u64::from_ne_bytes([
            chunk[8], chunk[9], chunk[10], chunk[11], chunk[12], chunk[13], chunk[14], chunk[15],
        ]);
        let c = u64::from_ne_bytes([
            chunk[16], chunk[17], chunk[18], chunk[19], chunk[20], chunk[21], chunk[22], chunk[23],
        ]);
        let d = u64::from_ne_bytes([
            chunk[24], chunk[25], chunk[26], chunk[27], chunk[28], chunk[29], chunk[30], chunk[31],
        ]);
        if (a ^ splat) | (b ^ splat) | (c ^ splat) | (d ^ splat) != 0 {
            break;
        }
        from += 32;
        rem = rest;
    }
    while from < bytes.len() && bytes[from] == byte {
        from += 1;
    }
    from
}

/// Single-literal needle together with its optional rare-byte probe `(offset, byte)`.
pub(crate) type SingleNeedle<'a> = (&'a [u8], Option<(usize, u8)>);

/// Matcher for an alternation of plain literals (`foo|bar|baz`, optionally ASCII
/// case-insensitive). Aho-Corasick reports leftmost-first bounds directly.
#[derive(Debug)]
pub struct LiteralSet {
    matcher: Matcher,
    /// The shortest literal's length: a shorter haystack holds no match.
    min_len: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AsciiCountGuard {
    /// Every literal is ASCII, so `ascii_count` is exact on any haystack.
    AllAscii,
    /// Non-ASCII literals only arise from folding `'s'`/`'S'` to `'ſ'` (`\u{017F}`).
    NoLongS,
    /// Non-ASCII literals only arise from folding `'k'`/`'K'` to `'K'` (`\u{212A}`).
    NoKelvin,
    /// Non-ASCII literals all contain `'ſ'` or `'K'`.
    NoLongSOrKelvin,
    /// Some non-ASCII literal contains another non-ASCII scalar.
    AsciiOnly,
}

impl AsciiCountGuard {
    fn from_patterns(patterns: &[&str]) -> Self {
        let mut saw_non_ascii = false;
        let mut needs_long_s = false;
        let mut needs_kelvin = false;
        for &pattern in patterns {
            if pattern.is_ascii() {
                continue;
            }
            saw_non_ascii = true;
            let has_long_s = pattern.contains('\u{017F}');
            let has_kelvin = pattern.contains('\u{212A}');
            if !has_long_s && !has_kelvin {
                return Self::AsciiOnly;
            }
            needs_long_s |= has_long_s;
            needs_kelvin |= has_kelvin;
        }
        match (saw_non_ascii, needs_long_s, needs_kelvin) {
            (false, _, _) => Self::AllAscii,
            (true, true, false) => Self::NoLongS,
            (true, false, true) => Self::NoKelvin,
            (true, true, true) => Self::NoLongSOrKelvin,
            (true, false, false) => Self::AsciiOnly,
        }
    }

    #[inline]
    fn contains_long_s(bytes: &[u8]) -> bool {
        let mut at = 1usize;
        while at < bytes.len() {
            let Some(rel) = crate::helpers::simd::memchr(0xBF, &bytes[at..]) else {
                return false;
            };
            let pos = at + rel;
            if bytes[pos - 1] == 0xC5 {
                return true;
            }
            at = pos + 1;
        }
        false
    }

    #[inline]
    fn contains_kelvin(bytes: &[u8]) -> bool {
        let mut at = 2usize;
        while at < bytes.len() {
            let Some(rel) = crate::helpers::simd::memchr(0xAA, &bytes[at..]) else {
                return false;
            };
            let pos = at + rel;
            if bytes[pos - 2] == 0xE2 && bytes[pos - 1] == 0x84 {
                return true;
            }
            at = pos + 1;
        }
        false
    }

    #[inline]
    fn allows(self, bytes: &[u8]) -> bool {
        match self {
            Self::AllAscii => true,
            Self::AsciiOnly => bytes.is_ascii(),
            Self::NoLongS => !Self::contains_long_s(bytes),
            Self::NoKelvin => !Self::contains_kelvin(bytes),
            Self::NoLongSOrKelvin => {
                bytes.is_ascii() || (!Self::contains_long_s(bytes) && !Self::contains_kelvin(bytes))
            }
        }
    }
}

#[expect(
    clippy::large_enum_variant,
    reason = "inline scanner storage avoids a heap allocation in the prepared matcher"
)]
#[derive(Debug)]
enum Matcher {
    /// One literal, with the offset and byte of its rarest byte when it has
    /// two or more.
    Single(memchr::memmem::Finder<'static>, Option<(usize, u8)>),
    Aho {
        matcher: aho_corasick::AhoCorasick,
        /// The ASCII literals of a case-insensitive set, which match exactly as
        /// the automaton does whenever `ascii_guard.allows(bytes)` holds.
        ascii_count: Option<Box<super::ci_literal_set::CiLiteralSet>>,
        /// Guard under which `ascii_count` is exact on a haystack.
        ascii_guard: AsciiCountGuard,
    },
    TwoLiterals(TwoLiterals),
    AdaptiveTwoLiterals(TwoLiterals, PackedFallback),
    FewLiterals(FewLiterals),
    CommonPrefixSet(CommonPrefixSet),
    AdaptiveCommonPrefixSet(CommonPrefixSet, PackedFallback),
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
    /// Each pattern packed by [`pack_window`], when the width is at most 8.
    keys: Option<Box<[u64]>>,
    /// Two probe bytes for each of two or three patterns, kept when the probe
    /// bytes are common in text. One vector filter then rejects the starts
    /// that the single probe byte passes but the window fails.
    pairs: Option<PairSetScanner>,
}

/// Packs a window of at most 8 bytes into one integer for a single compare.
///
/// Out of line, the fold's setup stays out of the scans that call it only
/// for a window near the haystack's end.
#[cold]
#[inline(never)]
fn pack_window(window: &[u8]) -> u64 {
    window
        .iter()
        .fold(0, |packed, &byte| (packed << 8) | u64::from(byte))
}

#[derive(Debug)]
enum ByteLiteralSet {
    One { needles: [u8; 1], ids: [usize; 1] },
    Two { needles: [u8; 2], ids: [usize; 2] },
    Three { needles: [u8; 3], ids: [usize; 3] },
}

#[expect(
    clippy::large_enum_variant,
    reason = "inline scanner storage avoids a heap allocation in the prepared matcher"
)]
#[derive(Debug)]
enum DenseSuffixScanner {
    Bytes(Box<[u8]>),
    Class(ByteClass),
}

impl DenseSuffixScanner {
    fn new(patterns: &[&str], prefix_len: usize) -> Option<Self> {
        if prefix_len < 2 || !patterns.iter().all(|pattern| pattern.len() > prefix_len) {
            return None;
        }
        let mut bytes = patterns
            .iter()
            .map(|pattern| pattern.as_bytes()[prefix_len])
            .collect::<Vec<_>>();
        bytes.sort_unstable();
        bytes.dedup();
        if bytes.len() <= 3 {
            Some(Self::Bytes(bytes.into_boxed_slice()))
        } else {
            let mut low = 0u128;
            let mut high = 0u128;
            for byte in bytes {
                if byte < 128 {
                    low |= 1u128 << byte;
                } else {
                    high |= 1u128 << (byte - 128);
                }
            }
            Some(Self::Class(ByteClass::new(low, high)))
        }
    }

    #[expect(
        clippy::inline_always,
        reason = "hot matcher leaf operations must inline into their specialized caller"
    )]
    #[inline(always)]
    fn find(&self, bytes: &[u8], from: usize) -> Option<usize> {
        let rest = bytes.get(from..)?;
        match self {
            Self::Bytes(targets) => match targets.as_ref() {
                [a] => crate::helpers::simd::memchr(*a, rest).map(|rel| from + rel),
                [a, b] => crate::helpers::simd::memchr2(*a, *b, rest).map(|rel| from + rel),
                [a, b, c] => crate::helpers::simd::memchr3(*a, *b, *c, rest).map(|rel| from + rel),
                _ => unreachable!("at most three dense suffix bytes"),
            },
            Self::Class(class) => class.find(bytes, from),
        }
    }
}

#[derive(Debug)]
struct CommonPrefixSet {
    prefix: memchr::memmem::Finder<'static>,
    single_prefix: Option<u8>,
    /// With a one-byte prefix, the one to three distinct bytes that follow it,
    /// when they are rarer together than the prefix itself.
    second_bytes: Option<Box<[u8]>>,
    probe: Option<(u8, usize)>,
    /// A vector pair filter over the prefix, for counts whose byte probe is
    /// too common to beat it.
    pair: Option<ProbeScanner>,
    /// With a one-byte prefix, a vector filter on each literal's two rarest
    /// bytes, for counts whose prefix byte turns out common.
    pair_set: Option<PairSetScanner>,
    /// With a one-byte prefix and more literals than `pair_set` covers, a
    /// packed fallback used once false prefix hits come dense.
    dense_packed: Option<PackedFallback>,
    /// With a multi-byte prefix where every literal extends past it, a scanner
    /// over the bytes immediately following the prefix, used when the prefix
    /// produces dense false candidates.
    dense_suffix: Option<DenseSuffixScanner>,
    byte_suffixes: Option<Box<[u8]>>,
    /// With three or more literals all longer than the prefix, the bytes
    /// that can follow the prefix, as a 256-bit set. A prefix hit followed by
    /// any other byte fails without comparing each literal.
    next_bytes: Option<[u64; 4]>,
    patterns: Vec<Box<[u8]>>,
}

/// A fallback for byte probes that stop too often. Long inputs use probe pairs
/// when available, otherwise a packed scan searches each literal's leading
/// [`PackedFallback::PREFIX_LEN`] bytes.
///
/// Equal-length distinct prefixes match at most one per start, so verifying
/// that prefix's literals in priority order keeps leftmost-first semantics.
#[derive(Debug)]
struct PackedFallback {
    searcher: aho_corasick::packed::Searcher,
    pairs: Option<PairSetScanner>,
    /// For each searched prefix, the literals that start with it, in priority order.
    groups: Box<[Box<[usize]>]>,
}

impl PackedFallback {
    /// Three bytes keep the fingerprint selective, with one mask fewer than four.
    const PREFIX_LEN: usize = 3;

    /// The probe misses in one search after which the packed scan takes over.
    const MAX_MISSES: usize = 2;

    /// A fallback for literals none of whose offsets has a rare probe.
    fn new(patterns: &[&str]) -> Option<Self> {
        if RareProbe::new(patterns, true).is_some() {
            return None;
        }
        Self::build(patterns)
    }

    /// A fallback for one-byte common-prefix sets whose prefix byte turns out
    /// dense, even when that prefix byte rates as rare in typical prose.
    fn new_for_dense_prefix(patterns: &[&str]) -> Option<Self> {
        Self::build(patterns)
    }

    fn build(patterns: &[&str]) -> Option<Self> {
        if min_pattern_len(patterns) < Self::PREFIX_LEN {
            return None;
        }
        let mut prefixes = Vec::<&[u8]>::with_capacity(patterns.len());
        let mut groups = Vec::<Vec<usize>>::with_capacity(patterns.len());
        for (index, pattern) in patterns.iter().enumerate() {
            let prefix = &pattern.as_bytes()[..Self::PREFIX_LEN];
            if let Some(group) = prefixes.iter().position(|&known| known == prefix) {
                groups[group].push(index);
            } else {
                prefixes.push(prefix);
                groups.push(alloc::vec![index]);
            }
        }
        let literal_bytes = patterns
            .iter()
            .map(|pattern| pattern.as_bytes())
            .collect::<Vec<_>>();
        let pairs = pair_set_scanner(&literal_bytes).or_else(|| pair_set_scanner(&prefixes));
        Some(Self {
            searcher: aho_corasick::packed::Searcher::new(prefixes.iter().copied())?,
            pairs,
            groups: groups.into_iter().map(Vec::into_boxed_slice).collect(),
        })
    }

    #[inline(never)]
    fn find(
        &self,
        patterns: &[Box<[u8]>],
        bytes: &[u8],
        mut from: usize,
    ) -> Option<(usize, usize, usize)> {
        if let Some(pairs) = &self.pairs
            && bytes.len().saturating_sub(from) >= FewLiterals::PAIRED_MIN_LEN
        {
            return find_paired_literals(pairs, bytes, from, &patterns.iter().map(AsRef::as_ref));
        }
        loop {
            let (start, _, group) = find_packed(&self.searcher, bytes, from)?;
            let rest = &bytes[start..];
            if let Some(&pattern) = self.groups[group]
                .iter()
                .find(|&&pattern| rest.starts_with_short(&patterns[pattern]))
            {
                return Some((start, start + patterns[pattern].len(), pattern));
            }
            from = start + 1;
        }
    }
}

#[derive(Debug)]
struct FewLiterals {
    packed: Option<aho_corasick::packed::Searcher>,
    /// When set, `packed` searches equal-length distinct prefixes, and each
    /// group lists, in priority order, the literals that start with one.
    groups: Option<Box<[Box<[usize]>]>>,
    /// When `groups` is `None` and the full patterns were reordered to eliminate
    /// synthetic repeated-byte bucket collisions, maps packed pattern IDs back
    /// to caller priority indices.
    packed_order: Option<Box<[usize]>>,
    /// Probe pairs spread over the whole literals, which take over from
    /// grouped prefixes once their false candidates come dense.
    whole_pairs: Option<PairSetScanner>,
    /// A packed search for the whole literals, which verifies its candidates
    /// without returning. It takes over from grouped prefixes once their
    /// false candidates come dense, when there are no `whole_pairs`.
    whole: Option<aho_corasick::packed::Searcher>,
    /// A rare-byte probe tried before the packed scan.
    probe: Option<RareProbe>,
    /// Probe pairs that replace the packed scan for a few literals on a
    /// haystack of at least [`Self::PAIRED_MIN_LEN`] bytes.
    pairs: Option<PairSetScanner>,
    /// Unrolled 3->4-byte exact Teddy for 4..=8 distinct-prefix literals.
    teddy: Option<crate::helpers::CiTeddy>,
    finders: Vec<memchr::memmem::Finder<'static>>,
    /// Lazy Aho-Corasick DFA fallback used only if grouped-prefix search hits
    /// dense non-repeated false candidates without `whole_pairs`/`whole`.
    dense_dfa: crate::OnceLock<Option<aho_corasick::AhoCorasick>>,
    common_prefix_count: Option<Box<CommonPrefixSet>>,
}

pub(super) struct LiteralCursor {
    pub(super) next: Option<usize>,
    pub(super) probe: Option<(u8, usize)>,
    /// The probe hits that did not start the literal.
    pub(super) misses: usize,
    /// Where the first of `misses` was found.
    pub(super) first_miss: Option<usize>,
}

#[derive(Debug)]
struct TwoLiterals {
    patterns: [Box<[u8]>; 2],
    common: Option<CommonProbe>,
    probe_bytes: [u8; 2],
    probe_offset: usize,
    pair_set: Option<PairSetScanner>,
}

#[derive(Debug)]
struct CommonProbe {
    byte: u8,
    next: Option<u8>,
    offsets: [usize; 2],
}

#[derive(Debug)]
struct WordSet {
    matcher: aho_corasick::dfa::DFA,
    scanner: RangeScanner,
    min_len: usize,
    suffix: Option<memchr::memmem::Finder<'static>>,
    /// A packed search that takes over from the first long enough alphabet
    /// run, at a small fraction of the DFA's cost per byte.
    packed: Option<Box<FewLiterals>>,
    initial_pair: Option<Box<[ByteClass; 2]>>,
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

pub(crate) fn literal_probe_frequency(byte: u8) -> u16 {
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
        // Every character of an alphabetic, punctuation, or CJK script shares a few
        // lead bytes, while its continuation bytes spread over 64 values.
        0xc2..=0xdf | 0xe2..=0xed => 200,
        _ => 20,
    }
}

#[cfg_attr(
    feature = "std",
    expect(
        clippy::suboptimal_flops,
        reason = "separate rounding preserves the calibrated fingerprint-selection boundary"
    )
)]
/// A fingerprint length shorter than the up to four bytes the packed searcher
/// takes from literals at least `min_len` long, when its distinct `windows`
/// are estimated to scan typical text faster.
///
/// Each fingerprint byte costs about a quarter instruction per haystack byte,
/// and each false candidate about 120 instructions. The candidate rate is the
/// summed probability of the windows, from the typical-text frequency of each
/// byte. Up to eight windows get searcher buckets of their own, so that each
/// candidate is an exact window hit.
pub(super) fn cheaper_fingerprint_len<'a>(
    min_len: usize,
    mut windows: impl FnMut(usize) -> Vec<&'a [u8]>,
) -> Option<usize> {
    const BYTE_COST: f64 = 0.23;
    const CANDIDATE_COST: f64 = 120.0;
    const BUCKETS: usize = 8;
    let full = min_len.min(4);
    let full_cost =
        BYTE_COST * f64::from(u8::try_from(full).expect("fingerprint width is at most four"));
    (1..full)
        .filter_map(|len| {
            let windows = windows(len);
            if windows.len() > BUCKETS {
                return None;
            }
            let rate = windows
                .iter()
                .map(|window| {
                    window
                        .iter()
                        .map(|&byte| f64::from(literal_probe_frequency(byte)) / 10_000.0)
                        .product::<f64>()
                })
                .sum::<f64>();
            Some((
                len,
                BYTE_COST
                    * f64::from(u8::try_from(len).expect("fingerprint width is at most four"))
                    + CANDIDATE_COST * rate,
            ))
        })
        .filter(|&(_, cost)| cost < full_cost)
        .min_by(|(_, left), (_, right)| left.total_cmp(right))
        .map(|(len, _)| len)
}

/// The distinct `len`-byte prefixes of `patterns`, in first-seen order.
fn distinct_prefixes<'a>(patterns: &[&'a str], len: usize) -> Vec<&'a [u8]> {
    let mut prefixes = Vec::<&[u8]>::with_capacity(patterns.len());
    for pattern in patterns {
        let prefix = &pattern.as_bytes()[..len];
        if !prefixes.contains(&prefix) {
            prefixes.push(prefix);
        }
    }
    prefixes
}

fn min_pattern_len(patterns: &[&str]) -> usize {
    patterns
        .iter()
        .map(|pattern| pattern.len())
        .min()
        .unwrap_or(0)
}

/// The length of the byte prefix that every pattern shares.
fn common_prefix_len(patterns: &[&str]) -> usize {
    let Some((first, rest)) = patterns.split_first() else {
        return 0;
    };
    rest.iter().fold(first.len(), |common, pattern| {
        first
            .bytes()
            .zip(pattern.bytes())
            .take(common)
            .take_while(|(left, right)| left == right)
            .count()
    })
}

impl LiteralSet {
    #[expect(
        clippy::too_many_lines,
        reason = "one lowering or scanner keeps its mutually dependent grammar branches together"
    )]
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
                min_len: min_pattern_len(patterns),
                matcher: Matcher::Single(
                    memchr::memmem::Finder::new(pattern.as_bytes()).into_owned(),
                    (pattern.len() >= 2)
                        .then(|| {
                            pattern
                                .bytes()
                                .enumerate()
                                .min_by_key(|(_, byte)| substring_probe_frequency(*byte))
                        })
                        .flatten(),
                ),
            };
        }
        if !case_insensitive && let Some(range) = DecimalRange::new(patterns) {
            return Self {
                min_len: min_pattern_len(patterns),
                matcher: Matcher::DecimalRange(range),
            };
        }
        if !case_insensitive && let Some(run) = ByteRunSuffix::new(patterns) {
            return Self {
                min_len: min_pattern_len(patterns),
                matcher: Matcher::ByteRunSuffix(run),
            };
        }
        if !case_insensitive && let Some(words) = WordSet::new(patterns) {
            return Self {
                min_len: min_pattern_len(patterns),
                matcher: Matcher::WordSet(words),
            };
        }
        if !case_insensitive && let Some(set) = ByteLiteralSet::new(patterns) {
            return Self {
                min_len: min_pattern_len(patterns),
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
                min_len: min_pattern_len(patterns),
                matcher: Matcher::FewLiterals(set),
            };
        }
        if !case_insensitive && let Some(set) = CommonPrefixSet::new(patterns) {
            let fallback = (set.prefix.needle().len() < PackedFallback::PREFIX_LEN)
                .then(|| PackedFallback::new(patterns))
                .flatten();
            return Self {
                min_len: min_pattern_len(patterns),
                matcher: match fallback {
                    Some(fallback) => Matcher::AdaptiveCommonPrefixSet(set, fallback),
                    None => Matcher::CommonPrefixSet(set),
                },
            };
        }
        if !case_insensitive && let Some(set) = TwoLiterals::new(patterns) {
            return Self {
                min_len: min_pattern_len(patterns),
                matcher: match PackedFallback::new(patterns) {
                    Some(fallback) => Matcher::AdaptiveTwoLiterals(set, fallback),
                    None => Matcher::TwoLiterals(set),
                },
            };
        }
        if !case_insensitive && let Some(set) = FixedByteSet::new(patterns) {
            return Self {
                min_len: min_pattern_len(patterns),
                matcher: Matcher::FixedByteSet(set),
            };
        }
        if !case_insensitive
            && patterns.len() <= 4
            && let Some(set) = FewLiterals::new(patterns)
        {
            return Self {
                min_len: min_pattern_len(patterns),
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
                min_len: min_pattern_len(patterns),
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
        let mut ascii_guard = AsciiCountGuard::AsciiOnly;
        let ascii_count = if case_insensitive && !patterns.iter().any(|pattern| pattern.is_empty())
        {
            let ascii_patterns = patterns
                .iter()
                .copied()
                .filter(|pattern| pattern.is_ascii())
                .collect::<Vec<_>>();
            ascii_guard = AsciiCountGuard::from_patterns(patterns);
            let eligible = (1..=8).contains(&ascii_patterns.len())
                || (ascii_patterns.len() >= 2
                    && (crate::helpers::simd::CiTeddy::new(&ascii_patterns).is_some()
                        || crate::helpers::simd::CiTeddy::new_ci_prefilter(&ascii_patterns)
                            .is_some()));
            eligible.then(|| Box::new(super::ci_literal_set::CiLiteralSet::new(&ascii_patterns)))
        } else {
            None
        };
        Self {
            min_len: min_pattern_len(patterns),
            matcher: Matcher::Aho {
                matcher: ac,
                ascii_guard: if ascii_count.is_some() {
                    ascii_guard
                } else {
                    AsciiCountGuard::AsciiOnly
                },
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

    /// Whether the search crosses candidate-free text at byte-probe speed.
    pub(crate) const fn probes_rare_bytes(&self) -> bool {
        match &self.matcher {
            Matcher::Single(..) | Matcher::FixedByteSet(_) => true,
            Matcher::FewLiterals(set) => set.probe.is_some(),
            _ => false,
        }
    }

    /// Return the single needle when this set matches exactly one literal.
    #[inline]
    #[must_use]
    pub(crate) fn single_needle(&self) -> Option<SingleNeedle<'_>> {
        match &self.matcher {
            Matcher::Single(finder, probe) => Some((finder.needle(), *probe)),
            _ => None,
        }
    }

    /// The next match bounds and its pattern index.
    #[inline]
    #[must_use]
    pub fn find_pattern(&self, bytes: &[u8], from: usize) -> Option<(usize, usize, usize)> {
        if from > bytes.len() || bytes.len() - from < self.min_len {
            return None;
        }

        match &self.matcher {
            Matcher::Single(finder, probe) => {
                let tail = &bytes[from..];
                let needle = finder.needle();
                if needle.is_empty() {
                    return Some((from, from, 0));
                }
                if tail.len() <= 128 {
                    let max_rel = tail.len().checked_sub(needle.len())?;
                    let (offset, probe_byte) = probe.unwrap_or((0, needle[0]));
                    if tail.len() < 16 {
                        for rel in 0..=max_rel {
                            if tail[rel + offset] == probe_byte
                                && tail[rel..].starts_with_short(needle)
                            {
                                let start = from + rel;
                                return Some((start, start + needle.len(), 0));
                            }
                        }
                        return None;
                    }
                    let mut chunk_start = 0usize;
                    while chunk_start <= max_rel {
                        let mut mask = crate::helpers::simd::byte_set_window(
                            [probe_byte],
                            tail,
                            chunk_start + offset,
                        );
                        let remaining = max_rel - chunk_start;
                        if remaining < 63 {
                            mask &= (1u64 << (remaining + 1)) - 1;
                        }
                        while mask != 0 {
                            let rel = chunk_start + mask.trailing_zeros() as usize;
                            mask &= mask - 1;
                            if tail[rel..].starts_with_short(needle) {
                                let start = from + rel;
                                return Some((start, start + needle.len(), 0));
                            }
                        }
                        chunk_start += 64;
                    }
                    return None;
                }
                finder.find(tail).map(|start| {
                    let start = start + from;
                    (start, start + needle.len(), 0)
                })
            }
            Matcher::Aho {
                matcher: ac,
                ascii_count,
                ascii_guard,
            } => {
                // The folded searcher scans with vectors where the automaton's
                // prefilter stops on every occurrence of a common letter.
                if *ascii_guard == AsciiCountGuard::AllAscii
                    && let Some(fast) = ascii_count
                {
                    return fast.find_pattern(bytes, from);
                }
                ac.find(&bytes[from..])
                    .map(|m| (m.start() + from, m.end() + from, m.pattern().as_usize()))
            }
            Matcher::TwoLiterals(set) => set.find(bytes, from, None),
            Matcher::AdaptiveTwoLiterals(set, fallback) => set.find(bytes, from, Some(fallback)),
            Matcher::FewLiterals(set) => set.find(bytes, from),
            Matcher::CommonPrefixSet(set) => set.find(bytes, from, None),
            Matcher::AdaptiveCommonPrefixSet(set, fallback) => {
                set.find(bytes, from, Some(fallback))
            }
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
        if bytes.len() < self.min_len {
            return 0;
        }
        match &self.matcher {
            Matcher::Single(finder, probe) => {
                if finder.needle().is_empty() {
                    return super::super::search::count_spans(bytes, false, 0, |bytes, from| {
                        self.find(bytes, from)
                    });
                }
                if let Some((offset, probe)) = *probe {
                    return count_single_probed(finder, bytes, offset, probe);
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
                ascii_guard,
            } => {
                if let Some(fast) = ascii_count
                    && ascii_guard.allows(bytes)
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
            Matcher::TwoLiterals(set) => set.count(bytes, None),
            Matcher::AdaptiveTwoLiterals(set, fallback) => set.count(bytes, Some(fallback)),
            Matcher::FewLiterals(set) => set.count(bytes),
            Matcher::CommonPrefixSet(set) => set.count(bytes),
            Matcher::AdaptiveCommonPrefixSet(set, fallback) => {
                let mut state = super::super::count_kernel::ForwardCount::new();
                while let Some((start, end, _)) = set.find(bytes, state.from(), Some(fallback)) {
                    state.accept_nonempty(start, end);
                }
                state.finish()
            }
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

#[inline]
/// Count a literal of two or more bytes by searching for its rarest byte and
/// comparing the literal at each hit.
///
/// A one-byte search scans about twice as fast as the substring finder's pair
/// filter, but each failed comparison costs a search call. Once failures come
/// more often than one per [`MISS_SPACING`] bytes, the finder counts the rest,
/// which keeps the count linear.
fn count_single_probed(
    finder: &memchr::memmem::Finder<'_>,
    bytes: &[u8],
    offset: usize,
    probe: u8,
) -> usize {
    const FREE_MISSES: usize = 8;
    const MISS_SPACING: usize = 128;
    let needle = finder.needle();
    let mut state = super::super::count_kernel::ForwardCount::new();
    let mut misses = 0usize;
    let mut probe_from = offset;
    while let Some(found) = bytes
        .get(probe_from..)
        .and_then(|rest| crate::helpers::simd::memchr(probe, rest))
        .map(|relative| probe_from + relative)
    {
        let start = found - offset;
        if starts_with_short(&bytes[start..], needle) {
            state.accept_nonempty(start, start + needle.len());
            probe_from = state.from() + offset;
            continue;
        }
        misses += 1;
        if misses >= FREE_MISSES && misses * MISS_SPACING >= found {
            state.reject_byte(start);
            while let Some(relative) = finder.find(&bytes[state.from()..]) {
                let start = state.from() + relative;
                state.accept_nonempty(start, start + needle.len());
            }
            return state.finish();
        }
        probe_from = found + 1;
    }
    state.finish()
}

pub(super) fn count_literal_streams(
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
    /// The probe hits that may fail before their spacing is judged.
    const FREE_MISSES: usize = 8;

    /// The fewest bytes per failed probe hit for which the probe beats the
    /// finder's own filter, as in [`count_single_probed`].
    const MISS_SPACING: usize = 128;

    pub(super) fn new(probe: Option<(u8, usize)>) -> Self {
        Self {
            next: None,
            probe,
            misses: 0,
            first_miss: None,
        }
    }

    /// The next start of the finder's needle at or after `from`.
    ///
    /// Each failed probe hit costs a search call, so once they come more often
    /// than one per [`Self::MISS_SPACING`] bytes the finder searches the rest.
    #[inline]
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
        let needle = finder.needle();
        if bytes.len().saturating_sub(from) < 32 {
            let max_start = bytes.len().checked_sub(needle.len())?;
            for start in from..=max_start {
                if bytes[start + offset] == probe && short_prefix_matches(&bytes[start..], needle) {
                    return Some(start);
                }
            }
            return None;
        }
        let mut probe_from = from.checked_add(offset)?;
        loop {
            let found = probe_from + crate::helpers::simd::memchr(probe, bytes.get(probe_from..)?)?;
            let start = found - offset;
            if short_prefix_matches(&bytes[start..], finder.needle()) {
                return Some(start);
            }
            self.misses += 1;
            let first_miss = *self.first_miss.get_or_insert(found);
            if self.misses > Self::FREE_MISSES
                && self.misses * Self::MISS_SPACING > found - first_miss
            {
                self.probe = None;
                let from = start + 1;
                return finder
                    .find(bytes.get(from..)?)
                    .map(|relative| from + relative);
            }
            probe_from = found + 1;
        }
    }
}

#[expect(
    clippy::inline_always,
    reason = "hot matcher leaf operations must inline into their specialized caller"
)]
#[inline(always)]
pub(super) fn short_prefix_matches(bytes: &[u8], needle: &[u8]) -> bool {
    let Some(bytes) = bytes.get(..needle.len()) else {
        return false;
    };
    // Fixed-size comparisons avoid libc's address-sensitive short memcmp guard.
    if (8..=16).contains(&needle.len()) {
        return overlapping_words_match::<8>(bytes, needle);
    }
    if (4..=7).contains(&needle.len()) {
        return overlapping_words_match::<4>(bytes, needle);
    }
    match needle.len() {
        0 => true,
        1 => bytes[0] == needle[0],
        2..=3 => overlapping_words_match::<2>(bytes, needle),
        // The outer words reject most near misses before the middle is compared.
        _ => {
            overlapping_words_match::<8>(bytes, needle)
                && bytes[8..needle.len() - 8] == needle[8..needle.len() - 8]
        }
    }
}

#[expect(
    clippy::inline_always,
    reason = "hot matcher leaf operations must inline into their specialized caller"
)]
#[inline(always)]
fn overlapping_words_match<const N: usize>(bytes: &[u8], needle: &[u8]) -> bool {
    let word = |slice: &[u8], at: usize| -> [u8; N] {
        slice[at..at + N].try_into().expect("word within slice")
    };
    let last = needle.len() - N;
    word(bytes, 0) == word(needle, 0) && word(bytes, last) == word(needle, last)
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
            .filter(|byte| {
                first
                    .iter()
                    .filter(|candidate| *candidate == byte)
                    .nth(1)
                    .is_none()
            })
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
                        next: first
                            .get(first_offset + 1)
                            .copied()
                            .filter(|next| second.get(second_offset + 1) == Some(next)),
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
        let pair_set = pair_set_scanner_up_to_five(&[first, second]);
        Some(Self {
            patterns: [Box::from(first), Box::from(second)],
            common,
            probe_bytes: [first[probe_offset], second[probe_offset]],
            probe_offset,
            pair_set,
        })
    }

    #[cold]
    #[inline(never)]
    fn find_pair_set(
        &self,
        pair_set: &PairSetScanner,
        bytes: &[u8],
        mut from: usize,
        fallback: Option<&PackedFallback>,
    ) -> Option<(usize, usize, usize)> {
        let mut misses = 0usize;
        while let Some(start) = pair_set.find(bytes, from) {
            for (pattern, literal) in self.patterns.iter().enumerate() {
                if bytes[start..].starts_with_short(literal) {
                    return Some((start, start + literal.len(), pattern));
                }
            }
            from = start + 1;
            if let Some(fallback) = fallback {
                misses += 1;
                if misses == PackedFallback::MAX_MISSES {
                    return fallback.find(&self.patterns, bytes, from);
                }
            }
        }
        None
    }

    #[expect(
        clippy::inline_always,
        reason = "hot matcher leaf operations must inline into their specialized caller"
    )]
    /// The byte-probe search. A `fallback` takes over after
    /// [`PackedFallback::MAX_MISSES`] false candidates.
    #[inline(always)]
    fn find(
        &self,
        bytes: &[u8],
        mut from: usize,
        fallback: Option<&PackedFallback>,
    ) -> Option<(usize, usize, usize)> {
        let long_enough = bytes.len().saturating_sub(from) > 256;
        let fallback = fallback.filter(|_| long_enough);
        let pair_set = self.pair_set.as_ref().filter(|_| long_enough);
        let mut misses = 0;
        if let Some(common) = &self.common {
            let mut search_from = from + common.offsets[0].min(common.offsets[1]);
            loop {
                let relative =
                    crate::helpers::simd::memchr(common.byte, bytes.get(search_from..)?)?;
                let occurrence = search_from + relative;
                let mut best: Option<(usize, usize, usize)> = None;
                if common
                    .next
                    .is_none_or(|next| bytes.get(occurrence + 1) == Some(&next))
                {
                    for (pattern, (&offset, literal)) in
                        common.offsets.iter().zip(self.patterns.iter()).enumerate()
                    {
                        let Some(start) = occurrence.checked_sub(offset) else {
                            continue;
                        };
                        if start >= from && bytes[start..].starts_with_short(literal) {
                            let candidate = (start, start + literal.len(), pattern);
                            if best.is_none_or(|current| {
                                (candidate.0, candidate.2) < (current.0, current.2)
                            }) {
                                best = Some(candidate);
                            }
                        }
                    }
                }
                if best.is_some() {
                    return best;
                }
                search_from = occurrence + 1;
                misses += 1;
                if misses == PackedFallback::MAX_MISSES {
                    if let Some(pair_set) = pair_set {
                        let checked =
                            search_from.saturating_sub(common.offsets[0].max(common.offsets[1]));
                        return self.find_pair_set(pair_set, bytes, from.max(checked), fallback);
                    }
                    if let Some(fallback) = fallback {
                        // Every start whose common byte precedes `search_from` is checked.
                        let checked =
                            search_from.saturating_sub(common.offsets[0].max(common.offsets[1]));
                        return fallback.find(&self.patterns, bytes, from.max(checked));
                    }
                }
                if fallback.is_none()
                    && pair_set.is_none()
                    && misses == 4
                    && self.probe_bytes[0] != common.byte
                    && self.probe_bytes[1] != common.byte
                {
                    let checked =
                        search_from.saturating_sub(common.offsets[0].max(common.offsets[1]));
                    from = from.max(checked);
                    break;
                }
            }
        }
        loop {
            let probe_from = from.checked_add(self.probe_offset)?;
            let relative = if self.probe_bytes[0] == self.probe_bytes[1] {
                crate::helpers::simd::memchr(self.probe_bytes[0], bytes.get(probe_from..)?)
            } else {
                crate::helpers::simd::memchr2(
                    self.probe_bytes[0],
                    self.probe_bytes[1],
                    bytes.get(probe_from..)?,
                )
            }?;
            let start = probe_from + relative - self.probe_offset;
            for (pattern, literal) in self.patterns.iter().enumerate() {
                if bytes[start..].starts_with_short(literal) {
                    return Some((start, start + literal.len(), pattern));
                }
            }
            from = start + 1;
            if pair_set.is_some() || fallback.is_some() {
                misses += 1;
                if misses == PackedFallback::MAX_MISSES {
                    if let Some(pair_set) = pair_set {
                        return self.find_pair_set(pair_set, bytes, from, fallback);
                    }
                    if let Some(fallback) = fallback {
                        return fallback.find(&self.patterns, bytes, from);
                    }
                }
            }
        }
    }

    #[inline(never)]
    fn count(&self, bytes: &[u8], fallback: Option<&PackedFallback>) -> usize {
        let mut state = super::super::count_kernel::ForwardCount::new();
        let p0 = &self.patterns[0];
        let p1 = &self.patterns[1];
        let b0 = p0[0];
        let b1 = p1[0];
        while let Some((start, end, _)) = self.find(bytes, state.from(), fallback) {
            state.accept_nonempty(start, end);
            // Adjacent matches avoid repeated memchr call overhead on dense runs.
            loop {
                let from = state.from();
                let Some(&first) = bytes.get(from) else {
                    break;
                };
                if first == b0 && bytes[from..].starts_with_short(p0) {
                    state.accept_nonempty(from, from + p0.len());
                } else if first == b1 && bytes[from..].starts_with_short(p1) {
                    state.accept_nonempty(from, from + p1.len());
                } else {
                    break;
                }
            }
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
        let min_len = min_pattern_len(patterns);
        let (packed, groups, packed_order, grouped_full_width) =
            if let Some((packed, groups, full_width)) = Self::prefix_groups(patterns) {
                (Some(packed), Some(groups), None, full_width)
            } else {
                let mask_len = min_len.min(4);
                if mask_len >= 2
                    && patterns.len() <= Self::NARROW_PACKED_PATTERNS
                    && super::packed_buckets::has_raw_synthetic_repeat(patterns)
                {
                    let prefixes = patterns
                        .iter()
                        .map(|pattern| &pattern.as_bytes()[..mask_len])
                        .collect::<Vec<_>>();
                    let order = packed_bucket_order(&prefixes);
                    let packed =
                        aho_corasick::packed::Searcher::new(order.iter().map(|&i| patterns[i]));
                    (packed, None, Some(order.into_boxed_slice()), false)
                } else {
                    (
                        aho_corasick::packed::Searcher::new(patterns.iter().copied()),
                        None,
                        None,
                        false,
                    )
                }
            };
        if patterns.len() > 4 && packed.is_none() {
            return None;
        }
        let literals = patterns
            .iter()
            .map(|pattern| pattern.as_bytes())
            .collect::<Vec<_>>();
        let whole_pairs = (groups.is_some() && !grouped_full_width)
            .then(|| pair_set_scanner_whole(&literals))
            .flatten();
        let whole = (groups.is_some()
            && !grouped_full_width
            && whole_pairs.is_none()
            && patterns.len() <= Self::NARROW_PACKED_PATTERNS
            && min_len >= 2)
            .then(|| aho_corasick::packed::Searcher::new(patterns.iter().copied()))
            .flatten();
        // `CommonPrefixSet::count_single_prefix` scans a shared leading byte
        // via `memchr` and adapts to `pair_set` / `dense_packed` on dense hits
        // (after `FREE_MISSES`), avoiding multi-pattern packed scanning when
        // the prefix byte is absent or sparse. Common prose punctuation (like
        // `.`, `,`, `:`, `/`, `(`, `)`, frequency 200) hits too often and stays
        // on the packed searcher, while delimiters such as `;`, `=`, `"` (100)
        // benefit from `memchr` rejection.
        let common_prefix_count = CommonPrefixSet::new(patterns)
            .filter(|prefix| {
                packed.is_none()
                    || prefix
                        .single_prefix
                        .is_none_or(|byte| substring_probe_frequency(byte) <= 100)
            })
            .map(Box::new);
        let probe = packed
            .as_ref()
            .and_then(|_| RareProbe::new(patterns, true))
            .filter(|_| patterns.len() <= Self::MAX_PROBED_PATTERNS);
        let all_share_prefix = patterns
            .first()
            .and_then(|first| first.as_bytes().get(..3))
            .is_some_and(|prefix| {
                patterns
                    .iter()
                    .all(|pattern| pattern.as_bytes().get(..3) == Some(prefix))
            });
        let teddy = (!all_share_prefix
            && (4..=crate::helpers::CiTeddy::MAX_LITS).contains(&patterns.len()))
        .then(|| crate::helpers::CiTeddy::new_exact(patterns))
        .flatten();
        let pairs = (teddy.is_none() && packed.is_some())
            .then(|| pair_set_scanner(&literals))
            .flatten();
        Some(Self {
            packed,
            groups,
            packed_order,
            whole_pairs,
            whole,
            probe,
            pairs,
            teddy,
            finders: patterns
                .iter()
                .map(|pattern| memchr::memmem::Finder::new(pattern.as_bytes()).into_owned())
                .collect(),
            dense_dfa: crate::OnceLock::new(),
            common_prefix_count,
        })
    }

    /// The most literals a probe hit is verified against one by one.
    const MAX_PROBED_PATTERNS: usize = 16;

    /// The most literals the narrow packed searcher takes; past it the
    /// searcher halves its stride.
    const NARROW_PACKED_PATTERNS: usize = 32;

    #[expect(
        clippy::type_complexity,
        reason = "this private tuple bundles the dependent components of one generated plan or scanner"
    )]
    /// Search the literals through a common-length truncation with its
    /// distinct prefixes grouped. Equal-length distinct prefixes match at most
    /// one per start, so verifying that prefix's literals in priority order
    /// keeps leftmost-first semantics.
    ///
    /// More literals than the narrow packed searcher takes use their longest
    /// truncation, of at least 3 bytes, with few enough distinct prefixes.
    /// Fewer use a truncation shorter than the searcher's own fingerprint when
    /// [`Self::cheaper_prefix_len`] estimates it cheaper.
    fn prefix_groups(
        patterns: &[&str],
    ) -> Option<(aho_corasick::packed::Searcher, Box<[Box<[usize]>]>, bool)> {
        let min_len = min_pattern_len(patterns);
        let full_width = min_len.min(4);
        let (len, prefixes) = if patterns.len() > Self::NARROW_PACKED_PATTERNS {
            Self::longest_prefixes(patterns, min_len, Self::NARROW_PACKED_PATTERNS)?
        } else if let Some(len) = Self::cheaper_prefix_len(patterns, min_len) {
            (len, distinct_prefixes(patterns, len))
        } else {
            return None;
        };
        let (packed, groups) = Self::grouped(patterns, len, &prefixes)?;
        Some((packed, groups, len == full_width))
    }

    /// A packed search for any number of literals, over their longest
    /// truncation, of at least 3 bytes, that the wide packed searcher takes.
    fn new_wide(patterns: &[&str]) -> Option<Self> {
        /// The most patterns the wide packed searcher takes.
        const WIDE_PACKED_PATTERNS: usize = 64;

        let min_len = min_pattern_len(patterns);
        // Past the narrow searcher, grouping frees the prefix order for bucket planning.
        let wide = (patterns.len() > Self::NARROW_PACKED_PATTERNS
            && Self::longest_prefixes(patterns, min_len, Self::NARROW_PACKED_PATTERNS).is_none())
        .then(|| Self::longest_prefixes(patterns, min_len, WIDE_PACKED_PATTERNS))
        .flatten();
        let Some((len, prefixes)) = wide else {
            return Self::new(patterns);
        };
        let Some((packed, groups)) = Self::grouped(patterns, len, &prefixes) else {
            return Self::new(patterns);
        };
        Some(Self {
            packed: Some(packed),
            groups: Some(groups),
            packed_order: None,
            whole_pairs: None,
            whole: None,
            probe: None,
            pairs: None,
            teddy: None,
            finders: patterns
                .iter()
                .map(|pattern| memchr::memmem::Finder::new(pattern.as_bytes()).into_owned())
                .collect(),
            dense_dfa: crate::OnceLock::new(),
            common_prefix_count: None,
        })
    }

    /// The longest truncation, of at least 3 bytes, with at most `limit`
    /// distinct prefixes.
    fn longest_prefixes<'a>(
        patterns: &[&'a str],
        min_len: usize,
        limit: usize,
    ) -> Option<(usize, Vec<&'a [u8]>)> {
        (3..=min_len).rev().find_map(|len| {
            let prefixes = distinct_prefixes(patterns, len);
            (prefixes.len() <= limit).then_some((len, prefixes))
        })
    }

    #[expect(
        clippy::type_complexity,
        reason = "this private tuple bundles the dependent components of one generated plan or scanner"
    )]
    /// A packed searcher over `len`-byte `prefixes`, with each prefix's
    /// literals in priority order.
    fn grouped(
        patterns: &[&str],
        len: usize,
        prefixes: &[&[u8]],
    ) -> Option<(aho_corasick::packed::Searcher, Box<[Box<[usize]>]>)> {
        let prefixes = packed_bucket_order(prefixes)
            .into_iter()
            .map(|index| prefixes[index])
            .collect::<Vec<_>>();
        let packed = aho_corasick::packed::Searcher::new(prefixes.iter().copied())?;
        let groups = prefixes
            .iter()
            .map(|prefix| {
                (0..patterns.len())
                    .filter(|&index| patterns[index].as_bytes()[..len] == **prefix)
                    .collect()
            })
            .collect();
        Some((packed, groups))
    }

    /// A truncation shorter than the packed searcher's fingerprint, when
    /// [`cheaper_fingerprint_len`] estimates it faster.
    fn cheaper_prefix_len(patterns: &[&str], min_len: usize) -> Option<usize> {
        cheaper_fingerprint_len(min_len, |len| distinct_prefixes(patterns, len))
    }

    /// The packed scan, verifying grouped prefixes against their literals.
    #[inline]
    fn find_packed(
        &self,
        packed: &aho_corasick::packed::Searcher,
        bytes: &[u8],
        mut from: usize,
    ) -> Option<(usize, usize, usize)> {
        if let Some(teddy) = &self.teddy {
            return teddy.find_pattern(bytes, from);
        }
        if let Some(pairs) = &self.pairs
            && bytes.len().saturating_sub(from) >= Self::PAIRED_MIN_LEN
        {
            return find_paired_literals(
                pairs,
                bytes,
                from,
                &self.finders.iter().map(memchr::memmem::Finder::needle),
            );
        }
        let Some(groups) = &self.groups else {
            return find_packed(packed, bytes, from).map(|(start, end, pat)| {
                let pat = self.packed_order.as_ref().map_or(pat, |order| order[pat]);
                (start, end, pat)
            });
        };
        if bytes.len().saturating_sub(from) <= 256
            && let Some(whole) = &self.whole
        {
            return find_packed(whole, bytes, from);
        }
        let mut window_start = from;
        let mut misses = 0usize;
        loop {
            let (start, _, group) = find_packed(packed, bytes, from)?;
            let rest = &bytes[start..];
            if let Some(&pattern) = groups[group]
                .iter()
                .find(|&&pattern| starts_with_short(rest, self.finders[pattern].needle()))
            {
                return Some((start, start + self.finders[pattern].needle().len(), pattern));
            }
            from = start + 1;
            misses += 1;
            // Switch to whole-literal search once false prefixes exceed one per
            // 512 bytes scanned.
            if misses >= 2 && misses * 512 > from - window_start {
                // Skip past long repeated-byte runs (e.g. runs of 'a', '0', or ' ')
                // that defeat prefix-grouped packed searchers when a group prefix
                // starts with the repeated byte.
                let rep = bytes[start];
                if bytes.len() - start >= 16 && bytes[start..start + 16].iter().all(|&b| b == rep) {
                    let run_end = find_not_byte(bytes, start + 16, rep);
                    let mut max_lead = 0usize;
                    let mut pure_rep = false;
                    for finder in &self.finders {
                        let needle = finder.needle();
                        let lead = needle.iter().take_while(|&&b| b == rep).count();
                        if lead == needle.len() {
                            pure_rep = true;
                            break;
                        }
                        if lead > max_lead {
                            max_lead = lead;
                        }
                    }
                    if !pure_rep {
                        let next = run_end.saturating_sub(max_lead);
                        if next > from {
                            from = next;
                            window_start = from;
                            misses = 0;
                            continue;
                        }
                    }
                }
                if let Some(pairs) = &self.whole_pairs {
                    return self.find_whole_paired(pairs, bytes, from);
                }
                if let Some(whole) = &self.whole {
                    return find_packed(whole, bytes, from);
                }
                if let Some(dfa) = self.dense_dfa.get_or_init(|| {
                    aho_corasick::AhoCorasick::builder()
                        .match_kind(aho_corasick::MatchKind::LeftmostFirst)
                        .kind(Some(aho_corasick::AhoCorasickKind::DFA))
                        .build(self.finders.iter().map(memchr::memmem::Finder::needle))
                        .ok()
                }) {
                    return dfa
                        .find(aho_corasick::Input::new(bytes).span(from..bytes.len()))
                        .map(|matched| {
                            (matched.start(), matched.end(), matched.pattern().as_usize())
                        });
                }
            }
        }
    }

    /// The scan through [`Self::whole_pairs`], verifying every literal in
    /// priority order at each candidate, which keeps leftmost-first semantics.
    fn find_whole_paired(
        &self,
        pairs: &PairSetScanner,
        bytes: &[u8],
        mut from: usize,
    ) -> Option<(usize, usize, usize)> {
        let verify = |start: usize| {
            let rest = &bytes[start..];
            self.finders
                .iter()
                .enumerate()
                .find(|(_, finder)| starts_with_short(rest, finder.needle()))
                .map(|(pattern, finder)| (start, start + finder.needle().len(), pattern))
        };
        while let Some(start) = pairs.find(bytes, from) {
            if let Some(found) = verify(start) {
                return Some(found);
            }
            from = start + 1;
        }
        // The pairs skip the starts within the longest literal of the end.
        let longest = self
            .finders
            .iter()
            .map(|finder| finder.needle().len())
            .max()?;
        (from.max(bytes.len().saturating_sub(longest))..bytes.len()).find_map(verify)
    }

    /// The shortest rest of a haystack the probe pairs search. Below it the
    /// pair filter's setup costs more than the packed scan's.
    const PAIRED_MIN_LEN: usize = 256;

    // An earlier-starting literal may extend past the current best start.
    // Include its overlap tail, but exclude matches tied with the best.
    #[inline]
    fn find(&self, bytes: &[u8], from: usize) -> Option<(usize, usize, usize)> {
        let rest = bytes.get(from..)?;
        if let Some(packed) = &self.packed {
            if let Some(probe) = &self.probe {
                return self.find_probed(probe, packed, bytes, from);
            }
            return self.find_packed(packed, bytes, from);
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

    /// Hop between rare-byte probe hits, and fall back to the packed scan once
    /// the probe has produced enough false candidates in this call.
    ///
    /// Every literal carries a probe byte at the probe offset, which is below
    /// the shortest literal's length, so probe hits visit every possible match
    /// start in order. The first literal in priority order that matches at the
    /// first such start is the leftmost-first match.
    fn find_probed(
        &self,
        probe: &RareProbe,
        packed: &aho_corasick::packed::Searcher,
        bytes: &[u8],
        from: usize,
    ) -> Option<(usize, usize, usize)> {
        let min_misses =
            if self.groups.is_some() && (self.whole_pairs.is_some() || self.whole.is_some()) {
                1usize
            } else {
                4usize
            };
        const DENSE_STRIDE: usize = 512;
        if bytes.len() - from <= 256 && self.finders.len() >= 8 {
            if !probe.filters_neighbors() {
                return self.find_packed(packed, bytes, from);
            }
            return self.find_short_probed(probe, packed, bytes, from);
        }
        let mut at = from;
        let mut misses = 0usize;
        let handoff_on_dense_hit = self.groups.is_some()
            && self.finders.len() >= 8
            && (self.whole_pairs.is_some() || self.whole.is_some());
        while let Some(start) = probe.next(bytes, at) {
            if handoff_on_dense_hit && misses == 0 && start - from < DENSE_STRIDE {
                if let Some(pairs) = &self.whole_pairs {
                    return self.find_whole_paired(pairs, bytes, start);
                }
                if let Some(whole) = &self.whole {
                    return find_packed(whole, bytes, start);
                }
            }
            if let Some(found) = self.pattern_at(bytes, start) {
                return Some(found);
            }
            misses += 1;
            at = start + 1;
            if misses >= min_misses && misses * DENSE_STRIDE > at - from {
                if self.groups.is_some() {
                    if let Some(pairs) = &self.whole_pairs {
                        return self.find_whole_paired(pairs, bytes, at);
                    }
                    if let Some(whole) = &self.whole {
                        return find_packed(whole, bytes, at);
                    }
                }
                return self.find_packed(packed, bytes, at);
            }
        }
        None
    }

    #[inline(never)]
    fn find_short_probed(
        &self,
        probe: &RareProbe,
        packed: &aho_corasick::packed::Searcher,
        bytes: &[u8],
        from: usize,
    ) -> Option<(usize, usize, usize)> {
        let start = match probe.next_bounded(bytes, from, 1) {
            ControlFlow::Continue(hit) => hit?,
            ControlFlow::Break(next) => return self.find_packed(packed, bytes, next),
        };
        self.pattern_at(bytes, start)
            .or_else(|| self.find_packed(packed, bytes, start + 1))
    }

    #[inline]
    fn pattern_at(&self, bytes: &[u8], start: usize) -> Option<(usize, usize, usize)> {
        let rest = &bytes[start..];
        self.finders
            .iter()
            .enumerate()
            .find(|(_, finder)| {
                let needle = finder.needle();
                rest.first() == needle.first() && starts_with_short(rest, needle)
            })
            .map(|(pattern, finder)| (start, start + finder.needle().len(), pattern))
    }

    #[expect(
        clippy::too_many_lines,
        reason = "specialized literal-set counting paths share precomputed state"
    )]
    #[inline]
    fn count(&self, bytes: &[u8]) -> usize {
        if let Some(prefix) = &self.common_prefix_count
            && (self.packed.is_none() || prefix.single_prefix.is_none() || bytes.len() >= 256)
        {
            return prefix.count(bytes);
        }
        if let Some(packed) = &self.packed {
            if self.probe.is_none() {
                if let Some(teddy) = &self.teddy {
                    return teddy.count(bytes);
                }
                if self.groups.is_none() {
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
                if (bytes.len() < Self::PAIRED_MIN_LEN || self.pairs.is_none())
                    && let Some(whole) = &self.whole
                {
                    let mut count = 0;
                    let mut from = 0;
                    while let Some(matched) =
                        whole.find_in(bytes, aho_corasick::Span::from(from..bytes.len()))
                    {
                        count += 1;
                        from = matched.end();
                    }
                    return count;
                }
                if self.pairs.is_none()
                    && let Some(groups) = &self.groups
                {
                    let mut count = 0;
                    let mut from = 0;
                    let mut window_start = 0;
                    let mut misses = 0usize;
                    while let Some(matched) =
                        packed.find_in(bytes, aho_corasick::Span::from(from..bytes.len()))
                    {
                        let start = matched.start();
                        let rest = &bytes[start..];
                        if let Some(&pattern) =
                            groups[matched.pattern().as_usize()]
                                .iter()
                                .find(|&&pattern| {
                                    starts_with_short(rest, self.finders[pattern].needle())
                                })
                        {
                            count += 1;
                            from = start + self.finders[pattern].needle().len();
                            window_start = from;
                            misses = 0;
                        } else {
                            from = start + 1;
                            misses += 1;
                            if misses >= 2 && misses * 512 > from - window_start {
                                // Skip past long repeated-byte runs (e.g. 64 KiB of spaces)
                                // that defeat prefix-grouped packed searchers when a group
                                // prefix starts with the repeated byte.
                                let rep = bytes[start];
                                if bytes.len() - start >= 16
                                    && bytes[start..start + 16].iter().all(|&b| b == rep)
                                {
                                    let run_end = find_not_byte(bytes, start + 16, rep);
                                    let mut max_lead = 0usize;
                                    let mut pure_rep = false;
                                    for finder in &self.finders {
                                        let needle = finder.needle();
                                        let lead = needle.iter().take_while(|&&b| b == rep).count();
                                        if lead == needle.len() {
                                            pure_rep = true;
                                            break;
                                        }
                                        if lead > max_lead {
                                            max_lead = lead;
                                        }
                                    }
                                    if !pure_rep {
                                        let next = run_end.saturating_sub(max_lead);
                                        if next > from {
                                            from = next;
                                            window_start = from;
                                            misses = 0;
                                            continue;
                                        }
                                    }
                                }
                                if let Some(pairs) = &self.whole_pairs {
                                    while let Some((_, end, _)) =
                                        self.find_whole_paired(pairs, bytes, from)
                                    {
                                        count += 1;
                                        from = end;
                                    }
                                    return count;
                                }
                                if let Some(whole) = &self.whole {
                                    while let Some(matched) = whole
                                        .find_in(bytes, aho_corasick::Span::from(from..bytes.len()))
                                    {
                                        count += 1;
                                        from = matched.end();
                                    }
                                    return count;
                                }
                                if let Some(dfa) = self.dense_dfa.get_or_init(|| {
                                    aho_corasick::AhoCorasick::builder()
                                        .match_kind(aho_corasick::MatchKind::LeftmostFirst)
                                        .kind(Some(aho_corasick::AhoCorasickKind::DFA))
                                        .build(
                                            self.finders.iter().map(memchr::memmem::Finder::needle),
                                        )
                                        .ok()
                                }) {
                                    count += dfa
                                        .find_iter(
                                            aho_corasick::Input::new(bytes).span(from..bytes.len()),
                                        )
                                        .count();
                                    return count;
                                }
                            }
                        }
                    }
                    return count;
                }
            }
            if let Some(probe) = &self.probe {
                if bytes.len() <= 256 {
                    if self.groups.is_none() {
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
                    if let Some(whole) = &self.whole {
                        let mut count = 0;
                        let mut from = 0;
                        while let Some(matched) =
                            whole.find_in(bytes, aho_corasick::Span::from(from..bytes.len()))
                        {
                            count += 1;
                            from = matched.end();
                        }
                        return count;
                    }
                }
                let min_misses = if self.groups.is_none()
                    || self.whole_pairs.is_some()
                    || self.whole.is_some()
                {
                    1usize
                } else {
                    4usize
                };
                const DENSE_STRIDE: usize = 512;
                let mut count = 0;
                let mut from = 0;
                let mut window_start = 0;
                let mut misses = 0usize;
                let handoff_on_dense_hit = self.groups.is_none()
                    || (self.groups.is_some()
                        && self.finders.len() >= 8
                        && (self.whole_pairs.is_some() || self.whole.is_some()));
                while let Some(start) = probe.next(bytes, from) {
                    if handoff_on_dense_hit && misses == 0 && start - window_start < DENSE_STRIDE {
                        from = start;
                        break;
                    }
                    if let Some((_, end, _)) = self.pattern_at(bytes, start) {
                        count += 1;
                        from = end;
                        window_start = end;
                        misses = 0;
                    } else {
                        misses += 1;
                        from = start + 1;
                        if misses >= min_misses && misses * DENSE_STRIDE > from - window_start {
                            break;
                        }
                    }
                }
                if from < bytes.len()
                    && (misses >= min_misses || (handoff_on_dense_hit && misses == 0))
                {
                    if let Some(teddy) = &self.teddy {
                        while let Some((_, end)) = teddy.find(bytes, from) {
                            count += 1;
                            from = end;
                        }
                        return count;
                    }
                    if self.groups.is_some() {
                        if let Some(pairs) = &self.whole_pairs {
                            while let Some((_, end, _)) = self.find_whole_paired(pairs, bytes, from)
                            {
                                count += 1;
                                from = end;
                            }
                            return count;
                        }
                        if let Some(whole) = &self.whole {
                            while let Some(matched) =
                                whole.find_in(bytes, aho_corasick::Span::from(from..bytes.len()))
                            {
                                count += 1;
                                from = matched.end();
                            }
                            return count;
                        }
                    }
                    if self.groups.is_none() {
                        while let Some(matched) =
                            packed.find_in(bytes, aho_corasick::Span::from(from..bytes.len()))
                        {
                            count += 1;
                            from = matched.end();
                        }
                        return count;
                    }
                    while let Some((_, end, _)) = self.find_packed(packed, bytes, from) {
                        count += 1;
                        from = end;
                    }
                }
                return count;
            }
            let mut count = 0;
            let mut from = 0;
            while let Some((_, end, _)) = self.find_packed(packed, bytes, from) {
                count += 1;
                from = end;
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
        let mut cursors: [_; 4] = array::from_fn(|pattern| LiteralCursor {
            next: self
                .finders
                .get(pattern)
                .and_then(|finder| finder.find(rest))
                .map(|start| end + start),
            ..LiteralCursor::new(None)
        });
        1 + count_literal_streams(&self.finders, bytes, &mut cursors[..self.finders.len()])
    }
}

fn find_paired_literals<'a>(
    pairs: &PairSetScanner,
    bytes: &[u8],
    mut from: usize,
    literals: &(impl Iterator<Item = &'a [u8]> + Clone),
) -> Option<(usize, usize, usize)> {
    loop {
        let start = pairs.find(bytes, from)?;
        let rest = &bytes[start..];
        if let Some((pattern, literal)) = (*literals)
            .clone()
            .enumerate()
            .find(|(_, literal)| starts_with_short(rest, literal))
        {
            return Some((start, start + literal.len(), pattern));
        }
        from = start + 1;
    }
}

#[inline]
fn find_packed(
    packed: &aho_corasick::packed::Searcher,
    bytes: &[u8],
    from: usize,
) -> Option<(usize, usize, usize)> {
    packed
        .find_in(bytes, aho_corasick::Span::from(from..bytes.len()))
        .map(|matched| (matched.start(), matched.end(), matched.pattern().as_usize()))
}

impl CommonPrefixSet {
    fn new(patterns: &[&str]) -> Option<Self> {
        if !(2..=512).contains(&patterns.len()) {
            return None;
        }
        let first = patterns[0].as_bytes();
        let prefix_len = common_prefix_len(patterns);
        if prefix_len == 0 || (patterns.len() > 128 && prefix_len < 3) {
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
        let second_bytes = match prefix {
            [byte] if min_pattern_len(patterns) >= 2 => {
                let mut seconds = patterns
                    .iter()
                    .map(|pattern| pattern.as_bytes()[1])
                    .collect::<Vec<_>>();
                seconds.sort_unstable();
                seconds.dedup();
                let weight = seconds
                    .iter()
                    .map(|&second| u32::from(literal_probe_frequency(second)))
                    .sum::<u32>();
                (seconds.len() <= 3 && weight < u32::from(literal_probe_frequency(*byte)))
                    .then(|| seconds.into_boxed_slice())
            }
            _ => None,
        };
        // Uppercase letters and unlisted punctuation rate 20: rare enough
        // that one byte probe skips more text per hit than the pair filter.
        let pair = probe
            .is_none_or(|(byte, _)| substring_probe_frequency(byte) > 20)
            .then(|| pair_scanner(prefix))
            .flatten();
        let pair_set = (prefix.len() == 1)
            .then(|| {
                pair_set_scanner_up_to_five(
                    &patterns
                        .iter()
                        .map(|pattern| pattern.as_bytes())
                        .collect::<Vec<_>>(),
                )
            })
            .flatten();
        let dense_packed = (prefix.len() == 1 && pair_set.is_none())
            .then(|| PackedFallback::new_for_dense_prefix(patterns))
            .flatten();
        Some(Self {
            prefix: memchr::memmem::Finder::new(prefix).into_owned(),
            single_prefix: match prefix {
                [byte] => Some(*byte),
                _ => None,
            },
            second_bytes,
            probe,
            pair,
            pair_set,
            dense_packed,
            dense_suffix: DenseSuffixScanner::new(patterns, prefix_len),
            byte_suffixes: patterns
                .iter()
                .all(|pattern| pattern.len() == prefix_len + 1)
                .then(|| {
                    patterns
                        .iter()
                        .map(|pattern| pattern.as_bytes()[prefix_len])
                        .collect()
                }),
            next_bytes: (patterns.len() >= 3
                && patterns.iter().all(|pattern| pattern.len() > prefix_len))
            .then(|| {
                let mut set = [0u64; 4];
                for pattern in patterns {
                    let byte = pattern.as_bytes()[prefix_len];
                    set[usize::from(byte >> 6)] |= 1 << (byte & 63);
                }
                set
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
        if let Some(next) = &self.next_bytes {
            let byte = *suffix.first()?;
            if next[usize::from(byte >> 6)] >> (byte & 63) & 1 == 0 {
                return None;
            }
        }
        self.patterns
            .iter()
            .position(|literal| short_prefix_matches(suffix, &literal[prefix_len..]))
            .map(|pattern| (start + self.patterns[pattern].len(), pattern))
    }

    #[expect(
        clippy::inline_always,
        reason = "hot matcher leaf operations must inline into their specialized caller"
    )]
    /// The next start at or after `from` of the one-byte prefix, found
    /// through the rarer byte after it when that is known.
    #[inline(always)]
    fn find_single_prefix(&self, prefix: u8, bytes: &[u8], from: usize) -> Option<usize> {
        let Some(seconds) = &self.second_bytes else {
            return Some(from + crate::helpers::simd::memchr(prefix, bytes.get(from..)?)?);
        };
        let mut next = from.checked_add(1)?;
        loop {
            let rest = bytes.get(next..)?;
            let second = next
                + match seconds.as_ref() {
                    [a] => crate::helpers::simd::memchr(*a, rest),
                    [a, b] => crate::helpers::simd::memchr2(*a, *b, rest),
                    [a, b, c] => crate::helpers::simd::memchr3(*a, *b, *c, rest),
                    _ => unreachable!("at most three second bytes"),
                }?;
            if bytes[second - 1] == prefix {
                return Some(second - 1);
            }
            next = second + 1;
        }
    }

    /// Direct inline probe scan for short haystacks, avoiding SIMD finder setup.
    #[expect(
        clippy::inline_always,
        reason = "short-haystack prefix scan avoids SIMD setup overhead when inlined"
    )]
    #[inline(always)]
    fn find_prefix_short(&self, bytes: &[u8], from: usize) -> Option<usize> {
        let tail = bytes.get(from..)?;
        let prefix = self.prefix.needle();
        let max_start = tail.len().checked_sub(prefix.len())?;
        let (probe, offset) = self.probe.unwrap_or((prefix[0], 0));
        if tail.len() < 16 {
            for start in 0..=max_start {
                if tail[start + offset] == probe && short_prefix_matches(&tail[start..], prefix) {
                    return Some(from + start);
                }
            }
            return None;
        }
        if max_start < 64 {
            let mut mask = crate::helpers::simd::byte_set_window([probe], tail, offset);
            if max_start < 63 {
                mask &= (1u64 << (max_start + 1)) - 1;
            }
            while mask != 0 {
                let start = mask.trailing_zeros() as usize;
                mask &= mask - 1;
                if short_prefix_matches(&tail[start..], prefix) {
                    return Some(from + start);
                }
            }
            return None;
        }
        let mut chunk_start = 0usize;
        while chunk_start <= max_start {
            let mut mask =
                crate::helpers::simd::byte_set_window([probe], tail, chunk_start + offset);
            let remaining = max_start - chunk_start;
            if remaining < 63 {
                mask &= (1u64 << (remaining + 1)) - 1;
            }
            while mask != 0 {
                let start = chunk_start + mask.trailing_zeros() as usize;
                mask &= mask - 1;
                if short_prefix_matches(&tail[start..], prefix) {
                    return Some(from + start);
                }
            }
            chunk_start += 64;
        }
        None
    }

    /// The prefix search. A `fallback` takes over after
    /// [`PackedFallback::MAX_MISSES`] false candidates. Without one, the pair
    /// set filter takes over once false candidates come denser than one per
    /// 256 bytes.
    #[inline(always)]
    fn find(
        &self,
        bytes: &[u8],
        mut from: usize,
        fallback: Option<&PackedFallback>,
    ) -> Option<(usize, usize, usize)> {
        const FREE_MISSES: usize = 8;
        let search_from = from;
        let mut misses = 0;
        let short = bytes.len().saturating_sub(from) <= 128;
        loop {
            let start = if let Some(byte) = self.single_prefix {
                self.find_single_prefix(byte, bytes, from)?
            } else if short {
                self.find_prefix_short(bytes, from)?
            } else {
                from + self.prefix.find(bytes.get(from..)?)?
            };
            if let Some((end, pattern)) = self.match_after_prefix(bytes, start) {
                return Some((start, end, pattern));
            }
            from = start + 1;
            misses += 1;
            if let Some(fallback) = fallback {
                if misses == PackedFallback::MAX_MISSES {
                    return fallback.find(&self.patterns, bytes, from);
                }
            } else if misses > FREE_MISSES && misses * 256 > from - search_from {
                if let Some(scanner) = &self.dense_suffix {
                    return self.find_by_dense_suffix(scanner, bytes, from);
                }
                if let Some(pairs) = &self.pair_set
                    && let Some(prefix) = self.single_prefix
                {
                    return self.find_pair_set(prefix, pairs, bytes, from);
                }
                if let Some(packed) = &self.dense_packed {
                    return packed.find(&self.patterns, bytes, from);
                }
            }
        }
    }

    /// Find the next match by scanning for the bytes immediately after the
    /// common prefix. Used once the prefix itself produces dense misses.
    #[inline(never)]
    fn find_by_dense_suffix(
        &self,
        scanner: &DenseSuffixScanner,
        bytes: &[u8],
        from: usize,
    ) -> Option<(usize, usize, usize)> {
        let prefix = self.prefix.needle();
        let prefix_len = prefix.len();
        let mut next = from.checked_add(prefix_len)?;
        while next < bytes.len() {
            let suffix_pos = scanner.find(bytes, next)?;
            let start = suffix_pos - prefix_len;
            if short_prefix_matches(&bytes[start..], prefix)
                && let Some((end, pattern)) = self.match_after_prefix(bytes, start)
            {
                return Some((start, end, pattern));
            }
            next = suffix_pos + 1;
        }
        None
    }

    /// Count the matches at or after `from` through the post-prefix byte
    /// scanner.
    #[inline(never)]
    fn count_by_dense_suffix(
        &self,
        scanner: &DenseSuffixScanner,
        bytes: &[u8],
        mut from: usize,
    ) -> usize {
        let mut count = 0;
        while let Some((_, end, _)) = self.find_by_dense_suffix(scanner, bytes, from) {
            count += 1;
            from = end;
        }
        count
    }

    /// The first match at or after `from` through the pair set filter, whose
    /// candidates include every match start.
    fn find_pair_set(
        &self,
        prefix: u8,
        pairs: &PairSetScanner,
        bytes: &[u8],
        mut from: usize,
    ) -> Option<(usize, usize, usize)> {
        loop {
            let start = pairs.find(bytes, from)?;
            if bytes[start] == prefix
                && let Some((end, pattern)) = self.match_after_prefix(bytes, start)
            {
                return Some((start, end, pattern));
            }
            from = start + 1;
        }
    }

    #[inline]
    fn count(&self, bytes: &[u8]) -> usize {
        if let Some(byte) = self.single_prefix {
            return self.count_single_prefix(byte, bytes);
        }
        if bytes.len() < 128 {
            let prefix = self.prefix.needle();
            let Some(max_start) = bytes.len().checked_sub(prefix.len()) else {
                return 0;
            };
            let (probe, offset) = self.probe.unwrap_or((prefix[0], 0));
            let mut count = 0;
            if bytes.len() < 16 {
                let mut pos = 0;
                while pos <= max_start {
                    if bytes[pos + offset] == probe
                        && short_prefix_matches(&bytes[pos..], prefix)
                        && let Some((end, _)) = self.match_after_prefix(bytes, pos)
                    {
                        count += 1;
                        pos = end;
                    } else {
                        pos += 1;
                    }
                }
                return count;
            }
            let mut from = 0usize;
            let mut chunk_start = 0usize;
            while chunk_start <= max_start {
                let mut mask =
                    crate::helpers::simd::byte_set_window([probe], bytes, chunk_start + offset);
                let remaining = max_start - chunk_start;
                if remaining < 63 {
                    mask &= (1u64 << (remaining + 1)) - 1;
                }
                if from > chunk_start {
                    let skip = from - chunk_start;
                    if skip >= 64 {
                        chunk_start += 64;
                        continue;
                    }
                    mask &= !((1u64 << skip) - 1);
                }
                while mask != 0 {
                    let start = chunk_start + mask.trailing_zeros() as usize;
                    mask &= mask - 1;
                    if short_prefix_matches(&bytes[start..], prefix)
                        && let Some((end, _)) = self.match_after_prefix(bytes, start)
                    {
                        count += 1;
                        from = end;
                        let skip = end.saturating_sub(chunk_start);
                        if skip >= 64 {
                            break;
                        }
                        mask &= !((1u64 << skip) - 1);
                    }
                }
                chunk_start += 64;
            }
            return count;
        }
        if let Some(pair) = &self.pair
            && bytes.len() >= Self::PAIRED_MIN_LEN
        {
            return self.count_paired(pair, bytes);
        }
        self.count_from(bytes, 0)
    }

    /// The shortest haystack the pair filter counts in; below it the filter's
    /// setup costs more than it saves.
    const PAIRED_MIN_LEN: usize = 256;

    /// Count through the vector pair filter. Once failed candidates come
    /// denser than one per 256 bytes, the probe cursor counts the rest.
    fn count_paired(&self, pair: &ProbeScanner, bytes: &[u8]) -> usize {
        const FREE_MISSES: usize = 8;
        let prefix = self.prefix.needle();
        let mut count = 0;
        let mut from = 0;
        let mut misses = 0usize;
        while let Some(start) = pair.find(bytes, from) {
            if short_prefix_matches(&bytes[start..], prefix)
                && let Some((end, _)) = self.match_after_prefix(bytes, start)
            {
                count += 1;
                from = end;
                continue;
            }
            misses += 1;
            from = start + 1;
            if misses > FREE_MISSES && misses * 256 > from {
                if let Some(scanner) = &self.dense_suffix {
                    return count + self.count_by_dense_suffix(scanner, bytes, from);
                }
                return count + self.count_from(bytes, from);
            }
        }
        count
    }

    /// Count through the search for the one-byte prefix. Once failed
    /// candidates come denser than one per 256 bytes, the pair set filter
    /// counts the rest.
    fn count_single_prefix(&self, prefix: u8, bytes: &[u8]) -> usize {
        const FREE_MISSES: usize = 8;
        let mut count = 0;
        let mut from = 0;
        let mut misses = 0usize;
        while let Some(start) = self.find_single_prefix(prefix, bytes, from) {
            if let Some((end, _)) = self.match_after_prefix(bytes, start) {
                count += 1;
                from = end;
                continue;
            }
            from = start + 1;
            misses += 1;
            if misses > FREE_MISSES && misses * 256 > from {
                if let Some(pairs) = &self.pair_set {
                    return count + self.count_pair_set(prefix, pairs, bytes, from);
                }
                if let Some(packed) = &self.dense_packed {
                    return count + self.count_dense_packed(packed, bytes, from);
                }
            }
        }
        count
    }

    fn count_dense_packed(&self, packed: &PackedFallback, bytes: &[u8], mut from: usize) -> usize {
        let mut count = 0;
        while let Some((_, end, _)) = packed.find(&self.patterns, bytes, from) {
            count += 1;
            from = end;
        }
        count
    }

    /// Count the matches at or after `from` through the pair set filter, whose
    /// candidates include every match start.
    fn count_pair_set(
        &self,
        prefix: u8,
        pairs: &PairSetScanner,
        bytes: &[u8],
        mut from: usize,
    ) -> usize {
        let mut count = 0;
        while let Some((_, end, _)) = self.find_pair_set(prefix, pairs, bytes, from) {
            count += 1;
            from = end;
        }
        count
    }

    /// Count the matches at or after `from` through the probe cursor.
    fn count_from(&self, bytes: &[u8], mut from: usize) -> usize {
        const FREE_MISSES: usize = 8;
        let search_from = from;
        let mut count = 0;
        let mut misses = 0usize;
        let mut cursor = LiteralCursor::new(self.probe);
        while let Some(start) = cursor.find(&self.prefix, bytes, from) {
            if let Some((end, _)) = self.match_after_prefix(bytes, start) {
                count += 1;
                from = end;
            } else {
                from = start + 1;
                misses += 1;
                if misses > FREE_MISSES
                    && misses * 256 > from - search_from
                    && let Some(scanner) = &self.dense_suffix
                {
                    return count + self.count_by_dense_suffix(scanner, bytes, from);
                }
            }
        }
        count
    }
}

const fn byte_frequency_weight(byte: u8) -> u8 {
    match byte {
        b' ' | b'\n' | b'\r' | b'\t' => 100,
        b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | 0xc2..=0xdf | 0xe3..=0xed => 50,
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
        let common_probe = probe_bytes
            .iter()
            .map(|&byte| usize::from(byte_frequency_weight(byte)))
            .sum::<usize>()
            >= Self::COMMON_PROBE_WEIGHT;
        let literals = patterns
            .iter()
            .map(|pattern| pattern.as_bytes())
            .collect::<Vec<_>>();
        Some(Self {
            scanner: RangeScanner::new(&ranges, false),
            pairs: common_probe.then(|| pair_set_scanner(&literals)).flatten(),
            probe_bytes: probe_bytes.into(),
            probe_offset,
            packed: aho_corasick::packed::Searcher::new(patterns.iter().copied()),
            patterns: patterns
                .iter()
                .map(|pattern| Box::<[u8]>::from(pattern.as_bytes()))
                .collect(),
            keys: (width <= 8).then(|| {
                patterns
                    .iter()
                    .map(|pattern| pack_window(pattern.as_bytes()))
                    .collect()
            }),
        })
    }

    /// The least summed [`byte_frequency_weight`] of the probe bytes at which
    /// the pair filter replaces them: one letter, digit, or space.
    const COMMON_PROBE_WEIGHT: usize = 50;

    /// The shortest rest of a haystack the pair filter searches. Below it the
    /// filter's setup costs more than the probe's false hits.
    const PAIRED_MIN_LEN: usize = 64;

    #[inline]
    fn find(&self, bytes: &[u8], from: usize) -> Option<(usize, usize, usize)> {
        if let Some(pairs) = &self.pairs
            && bytes.len().saturating_sub(from) >= Self::PAIRED_MIN_LEN
        {
            return self.find_paired(pairs, bytes, from);
        }
        // One loop per probe count, so each loop holds only its own probe.
        match *self.probe_bytes {
            [a] => self.find_probed(bytes, from, |rest| crate::helpers::simd::memchr(a, rest)),
            [a, b] => self.find_probed(bytes, from, |rest| {
                crate::helpers::simd::memchr2(a, b, rest)
            }),
            [a, b, c] => self.find_probed(bytes, from, |rest| {
                crate::helpers::simd::memchr3(a, b, c, rest)
            }),
            _ => self.find_probed(bytes, from, |rest| {
                let at = bytes.len() - rest.len();
                self.scanner.find(bytes, at).map(|probe| probe - at)
            }),
        }
    }

    #[expect(
        clippy::inline_always,
        reason = "hot matcher leaf operations must inline into their specialized caller"
    )]
    /// The pattern that the window at `start..end` equals, if any.
    #[inline(always)]
    fn pattern_at(&self, bytes: &[u8], start: usize, end: usize) -> Option<usize> {
        if let Some(keys) = &self.keys {
            // One big-endian load packs the same value as `pack_window` once
            // the bytes past the window shift out.
            let window = match bytes.get(start..).and_then(<[u8]>::first_chunk::<8>) {
                Some(&eight) => u64::from_be_bytes(eight) >> (64 - 8 * (end - start)),
                None => pack_window(&bytes[start..end]),
            };
            keys.iter().position(|&key| key == window)
        } else {
            self.patterns
                .iter()
                .position(|candidate| bytes[start..end] == **candidate)
        }
    }

    /// The pair filter scan, verifying each start it passes.
    #[inline]
    fn find_paired(
        &self,
        pairs: &PairSetScanner,
        bytes: &[u8],
        mut from: usize,
    ) -> Option<(usize, usize, usize)> {
        let width = self.patterns[0].len();
        loop {
            let start = pairs.find(bytes, from)?;
            let end = start.checked_add(width)?;
            if end > bytes.len() {
                // Later starts cannot fit the fixed width either.
                return None;
            }
            if let Some(pattern) = self.pattern_at(bytes, start, end) {
                return Some((start, end, pattern));
            }
            from = start + 1;
        }
    }

    /// The probe scan, where `probe` finds the next probe byte in a rest of
    /// the haystack.
    #[inline(always)]
    fn find_probed(
        &self,
        bytes: &[u8],
        mut from: usize,
        probe: impl Fn(&[u8]) -> Option<usize>,
    ) -> Option<(usize, usize, usize)> {
        // Probe hits that fail verification before the scan hands the rest of
        // the haystack to the packed searcher, which rejects such hits in bulk.
        const PACKED_AFTER_MISSES: usize = 4;

        let width = self.patterns[0].len();
        let mut misses = 0;
        let mut probe_from = from.checked_add(self.probe_offset)?;
        while probe_from < bytes.len() {
            let probe = probe_from + probe(&bytes[probe_from..])?;
            let start = probe - self.probe_offset;
            let end = start.checked_add(width)?;
            if end > bytes.len() {
                return None;
            }
            if let Some(pattern) = self.pattern_at(bytes, start, end) {
                return Some((start, end, pattern));
            }
            from = start + 1;
            misses += 1;
            if misses == PACKED_AFTER_MISSES
                && let Some(packed) = &self.packed
            {
                let matched = packed.find_in(bytes, aho_corasick::Span::from(from..bytes.len()))?;
                return Some((matched.start(), matched.end(), matched.pattern().as_usize()));
            }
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
        let mut set = Self::build(patterns, min_len, None, RangeScanner::new(&ranges, false));
        set.packed = FewLiterals::new_wide(patterns).map(Box::new);
        if patterns.len() > FewLiterals::NARROW_PACKED_PATTERNS
            && min_len >= 2
            && set.packed.is_some()
            && patterns
                .iter()
                .all(|pattern| pattern.as_bytes()[..2].is_ascii())
        {
            let [first, second] = patterns.iter().fold([0u128; 2], |mut masks, pattern| {
                let bytes = pattern.as_bytes();
                masks[0] |= 1u128 << bytes[0];
                masks[1] |= 1u128 << bytes[1];
                masks
            });
            if first.count_ones() * second.count_ones() <= 512 {
                set.initial_pair = Some(Box::new([
                    ByteClass::new(first, 0),
                    ByteClass::new(second, 0),
                ]));
            }
        }
        Some(set)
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
            packed: None,
            initial_pair: None,
        }
    }

    fn find(&self, bytes: &[u8], from: usize) -> Option<(usize, usize, usize)> {
        if let Some(suffix) = &self.suffix {
            return self.find_suffix(bytes, from, suffix);
        }
        if let Some(packed) = &self.packed {
            // Every match lies in an alphabet run, so none starts before the first one.
            let run_start = self.scanner.find_run(bytes, from, self.min_len)?;
            let run_start = if from == 0
                && bytes.len() >= 256
                && let Some(pair) = &self.initial_pair
            {
                pair[0].find_adjacent_where(&pair[1], bytes, run_start, |_| true)?
            } else {
                run_start
            };
            return packed.find(bytes, run_start);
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
        if self.packed.is_some() {
            let mut state = super::super::count_kernel::ForwardCount::new();
            while let Some((start, end, _)) = self.find(bytes, state.from()) {
                state.accept_nonempty(start, end);
            }
            return state.finish();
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
            let run_start = crate::helpers::simd::memchr(self.repeated, bytes.get(at..)?)? + at;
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

pub use super::merged_literal_set::MergedLiteralSet;

#[cfg(test)]
mod tests {
    use super::{LiteralSet, Matcher, PackedFallback, PairSetScanner, short_prefix_matches};

    #[test]
    fn short_prefix_verification_covers_overlapping_windows_and_offsets() {
        let mut storage = [0u8; 96];
        for offset in [0, 1, 7, 15, 31] {
            for len in [0, 1, 2, 3, 4, 7, 8, 9, 15, 16, 17, 24, 33, 40] {
                let needle: Vec<_> = (0..len)
                    .map(|index| {
                        u8::try_from(index + 1)
                            .expect("test fixture must compile or produce the expected match")
                    })
                    .collect();
                storage[offset..offset + len].copy_from_slice(&needle);
                let bytes = &storage[offset..];
                assert!(short_prefix_matches(bytes, &needle), "{offset}/{len}");
                for short_len in 0..len {
                    assert!(!short_prefix_matches(&bytes[..short_len], &needle));
                }
                for mismatch in 0..len {
                    let mut changed = needle.clone();
                    changed[mismatch] ^= 0x80;
                    assert_eq!(
                        short_prefix_matches(bytes, &changed),
                        bytes.starts_with(&changed),
                        "{offset}/{len}/{mismatch}"
                    );
                }
            }
        }
    }

    #[test]
    fn fixed_byte_set_matches_naive_search_after_many_false_probes() {
        let patterns = ["19", "20", "21"];
        let set = LiteralSet::new(&patterns, false);
        assert!(matches!(set.matcher, Matcher::FixedByteSet(_)));
        let haystack = format!("{}20{}21", "1x2y".repeat(40), "2_".repeat(30));
        let bytes = haystack.as_bytes();
        for from in 0..=bytes.len() {
            let naive = (from..bytes.len()).find_map(|start| {
                patterns
                    .iter()
                    .position(|pattern| bytes[start..].starts_with(pattern.as_bytes()))
                    .map(|pattern| (start, start + 2, pattern))
            });
            assert_eq!(set.find_pattern(bytes, from), naive, "{from}");
        }
    }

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
    fn bounded_neighbor_retries_preserve_overlaps_and_literal_priority() {
        let literals = [
            "!ab!Cde!", "!ab!Cde?", "!ab?Cde!", "!ab?Cde?", "?ab!Cde!", "?ab!Cde?", "?ab?Cde!",
            "?ab?Cde?",
        ];
        for lead in ["", "e"] {
            for short_first in [false, true] {
                let mut patterns: Vec<_> = literals
                    .iter()
                    .map(|literal| format!("{lead}{literal}"))
                    .collect();
                if short_first {
                    patterns[0].pop();
                }
                let refs: Vec<_> = patterns.iter().map(String::as_str).collect();
                let set = LiteralSet::new(&refs, false);
                let Matcher::FewLiterals(inner) = &set.matcher else {
                    panic!("expected the many-literal probe path");
                };
                let probe = inner.probe.as_ref().expect("a shared separator probe");
                assert_eq!(probe.parts().0, lead.len());
                for padding in [0, 1, 7, 31, 63, 255, 256] {
                    let haystack = format!(
                        "{}{lead}!xx{lead}?yy{lead}!{}:{}{}",
                        "x".repeat(padding),
                        patterns[0],
                        patterns[7],
                        &patterns[0][..patterns[0].len() - 1],
                    );
                    let bytes = haystack.as_bytes();
                    let naive = |from| {
                        (from..bytes.len()).find_map(|start| {
                            refs.iter()
                                .enumerate()
                                .find(|(_, pattern)| bytes[start..].starts_with(pattern.as_bytes()))
                                .map(|(index, pattern)| (start, start + pattern.len(), index))
                        })
                    };
                    for from in 0..=bytes.len() {
                        assert_eq!(
                            set.find_pattern(bytes, from),
                            naive(from),
                            "{lead:?}/{short_first}/{padding}/{from}"
                        );
                    }
                    let mut count = 0;
                    let mut from = 0;
                    while let Some((_, end, _)) = naive(from) {
                        count += 1;
                        from = end;
                    }
                    assert_eq!(set.count(bytes), count);
                }
            }
        }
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
    fn two_byte_sets_scan_only_possible_first_bytes() {
        let patterns = ["{{", "{%", "{#", "%}", "#}", "}}"];
        // Exercise the fixed-byte kernel independently of automatic dispatch.
        let fixed = LiteralSet {
            min_len: super::min_pattern_len(&patterns),
            matcher: Matcher::FixedByteSet(
                super::FixedByteSet::new(&patterns)
                    .expect("test fixture must compile or produce the expected match"),
            ),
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
    fn common_prefix_counts_agree_with_a_reference_over_long_text() {
        let ls = LiteralSet::new(&["-thumb.png", "-thumb.jpg"], false);
        assert!(matches!(ls.matcher, Matcher::CommonPrefixSet(_)));
        let reference = regex::Regex::new(r"-thumb\.(?:png|jpg)")
            .expect("test fixture must compile or produce the expected match");
        for haystack in [
            "x.y-thumb.png ".repeat(100),
            "-thumb.gif-thumb.".repeat(100),
            format!(
                "{}-thumb.jpg{}",
                "word. ".repeat(300),
                "-thumb.png".repeat(3)
            ),
            format!("{}-thumb.png", "-thumb.".repeat(500)),
            "a".repeat(5_000),
        ] {
            assert_eq!(
                ls.count(haystack.as_bytes()),
                reference.find_iter(&haystack).count(),
                "{haystack:.40}"
            );
        }
    }

    #[test]
    fn dense_failed_one_byte_prefixes_search_through_the_pair_set() {
        let ls = LiteralSet::new(&[".el", ".fc", ".rf"], false);
        let Matcher::CommonPrefixSet(set) = &ls.matcher else {
            panic!("expected common-prefix matcher");
        };
        assert_eq!(
            set.pair_set.is_some(),
            crate::helpers::simd::PairSetScanner::vectorized()
        );
        let reference = regex::Regex::new(r"\.(?:el|fc|rf)")
            .expect("test fixture must compile or produce the expected match");
        for haystack in [
            "dogs. x".repeat(400),
            format!("{}.el.fc..rf.e.elx", "a. b.".repeat(300)),
            format!("{}.rf", ". ".repeat(2_000)),
            ".el".repeat(500),
        ] {
            assert_eq!(
                ls.count(haystack.as_bytes()),
                reference.find_iter(&haystack).count(),
                "{haystack:.40}"
            );
            let mut found = Vec::new();
            let mut from = 0;
            while let Some((start, end, _)) = ls.find_pattern(haystack.as_bytes(), from) {
                found.push((start, end));
                from = end;
            }
            let expected: Vec<_> = reference
                .find_iter(&haystack)
                .map(|matched| (matched.start(), matched.end()))
                .collect();
            assert_eq!(found, expected, "{haystack:.40}");
        }
    }

    #[test]
    fn dense_one_byte_prefixes_scan_the_rarer_second_bytes() {
        let patterns = ["В", "Сер", "Э"];
        let ls = LiteralSet::new(&patterns, false);
        let Matcher::CommonPrefixSet(set) = &ls.matcher else {
            panic!("expected common-prefix matcher");
        };
        assert_eq!(set.second_bytes.as_deref(), Some(&[0x92, 0xa1, 0xad][..]));
        // Continuation bytes that follow another lead byte are not matches.
        let text = "ШерВлок \u{4a1}С Сер Э \u{4ad}".as_bytes();
        let expected = (0..text.len())
            .filter_map(|start| {
                patterns
                    .iter()
                    .position(|pattern| text[start..].starts_with(pattern.as_bytes()))
                    .map(|pattern| (start, start + patterns[pattern].len(), pattern))
            })
            .collect::<Vec<_>>();
        let mut found = Vec::new();
        let mut from = 0;
        while let Some(matched) = ls.find_pattern(text, from) {
            found.push(matched);
            from = matched.1;
        }
        assert_eq!(found, expected);
        assert_eq!(ls.count(text), expected.len());
        assert_eq!(ls.count("Шерлок Холмс".as_bytes()), 0);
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
        assert!(matches!(
            ls.matcher,
            Matcher::TwoLiterals(_) | Matcher::AdaptiveTwoLiterals(..)
        ));
        assert_eq!(ls.find_pattern(b"pending-disabled", 0), Some((0, 16, 1)));
        assert_eq!(ls.count(b"disabled pending-disabled"), 2);
    }

    #[test]
    fn shared_probe_neighbors_preserve_offsets_retries_and_priority() {
        for patterns in [["pm-", "qm-"], ["am_", "zzm_"], ["pack:", "bin:"]] {
            let set = LiteralSet::new(&patterns, false);
            let reference = aho_corasick::AhoCorasick::builder()
                .match_kind(aho_corasick::MatchKind::LeftmostFirst)
                .build(patterns)
                .expect("test fixture must compile or produce the expected match");
            for text in [
                String::new(),
                "m".to_owned(),
                "m+pm qm_m-m".to_owned(),
                format!("{}{}", ":".repeat(8), patterns[1]),
                format!("m{}{}m", patterns[0], patterns[1]),
                format!("{}{}{}", "m+".repeat(200), patterns[1], patterns[0]),
                format!("{}{}m", patterns[0], "m+".repeat(200)),
            ] {
                let bytes = text.as_bytes();
                for from in 0..=bytes.len() {
                    let expected = reference.find(&bytes[from..]).map(|matched| {
                        (
                            from + matched.start(),
                            from + matched.end(),
                            matched.pattern().as_usize(),
                        )
                    });
                    assert_eq!(
                        set.find_pattern(bytes, from),
                        expected,
                        "{patterns:?}, {text:?}, {from}"
                    );
                }
                assert_eq!(set.count(bytes), reference.find_iter(bytes).count());
            }
        }
    }

    #[test]
    fn wide_filtered_sets_preserve_prefix_pairs_and_later_offsets() {
        let patterns = (b'a'..=b'h')
            .flat_map(|first| {
                (b'q'..=b'x')
                    .map(move |second| format!("{}{}!", char::from(first), char::from(second)))
            })
            .collect::<Vec<_>>();
        let patterns = patterns.iter().map(String::as_str).collect::<Vec<_>>();
        let set = LiteralSet::new_filtered(&patterns);
        let reference = aho_corasick::AhoCorasick::builder()
            .match_kind(aho_corasick::MatchKind::LeftmostFirst)
            .build(&patterns)
            .expect("test fixture must compile or produce the expected match");
        for text in [
            String::new(),
            "a".to_owned(),
            "aq".to_owned(),
            "aq!hx!cq!aq".to_owned(),
            "aaaap".repeat(100),
            "aqa".repeat(100),
            format!("{}hx!aq!", "aaaap".repeat(100)),
            format!("{}aq!", "界".repeat(100)),
        ] {
            let bytes = text.as_bytes();
            for from in 0..=bytes.len() {
                let expected = reference.find(&bytes[from..]).map(|matched| {
                    (
                        from + matched.start(),
                        from + matched.end(),
                        matched.pattern().as_usize(),
                    )
                });
                assert_eq!(set.find_pattern(bytes, from), expected, "{text:?}, {from}");
            }
            assert_eq!(set.count(bytes), reference.find_iter(bytes).count());
        }
    }

    #[test]
    fn short_many_literal_probes_preserve_the_leftmost_first_stream() {
        let pieces = ["=a", "=b", "=c", ";"];
        let patterns = pieces
            .iter()
            .flat_map(|left| pieces.iter().map(move |right| format!("{left}{right}")))
            .collect::<Vec<_>>();
        let patterns = patterns.iter().map(String::as_str).collect::<Vec<_>>();
        let set = LiteralSet::new(&patterns, false);
        let reference = aho_corasick::AhoCorasick::builder()
            .match_kind(aho_corasick::MatchKind::LeftmostFirst)
            .build(&patterns)
            .expect("test fixture must compile or produce the expected match");
        for text in [
            String::new(),
            "=a=".to_owned(),
            "=a=a;b".to_owned(),
            "prefix ;=b =c; end".to_owned(),
            "(?:=a|=b|=c|;){2}".to_owned(),
            format!("{}=b=c", "=x".repeat(200)),
        ] {
            let bytes = text.as_bytes();
            for from in 0..=bytes.len() {
                let expected = reference.find(&bytes[from..]).map(|matched| {
                    (
                        from + matched.start(),
                        from + matched.end(),
                        matched.pattern().as_usize(),
                    )
                });
                assert_eq!(set.find_pattern(bytes, from), expected, "{text:?}, {from}");
            }
            assert_eq!(set.count(bytes), reference.find_iter(bytes).count());
        }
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
                .expect("test fixture must compile or produce the expected match");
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
    fn frequent_probe_sets_fall_back_to_a_packed_scan_leftmost_first() {
        let sets: [&[&str]; 4] = [
            &["season ", "specials"],
            &["length", "capacity"],
            &["tea set", "eaten"],
            &["se ason", "sea", "sent"],
        ];
        let pieces = [
            "s", "se", "sea", "season ", "specials", "spec", "t", "te", "tea set", "eaten",
            "length", "lengt", "capacity", "capa", " ", "se ason", "sent", "e",
        ];
        let mut seed = 0x2545_f491_u32;
        let mut haystacks = Vec::new();
        for _ in 0..200 {
            let mut haystack = String::new();
            for _ in 0..24 {
                seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                haystack.push_str(pieces[(seed >> 16) as usize % pieces.len()]);
            }
            haystacks.push(haystack);
        }
        for patterns in sets {
            let set = LiteralSet::new(patterns, false);
            assert!(
                matches!(
                    &set.matcher,
                    Matcher::AdaptiveCommonPrefixSet(..) | Matcher::AdaptiveTwoLiterals(..)
                ),
                "{patterns:?}"
            );
            let reference = aho_corasick::AhoCorasick::builder()
                .match_kind(aho_corasick::MatchKind::LeftmostFirst)
                .build(patterns)
                .expect("test fixture must compile or produce the expected match");
            for haystack in &haystacks {
                let bytes = haystack.as_bytes();
                assert_eq!(
                    set.count(bytes),
                    reference.find_iter(bytes).count(),
                    "{patterns:?} {haystack:?}"
                );
                for from in 0..=bytes.len() {
                    let expected = reference.find(&bytes[from..]).map(|matched| {
                        (
                            from + matched.start(),
                            from + matched.end(),
                            matched.pattern().as_usize(),
                        )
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
    fn paired_fallback_preserves_priority_and_shorter_tail_matches() {
        let short = " # Blue       ";
        let long = "\n                                      # Red       ";
        let extended = format!("{short}tail");
        let sets: [&[&str]; 3] = [
            &[long, short],
            &[short, long],
            &[extended.as_str(), short, long],
        ];
        for patterns in sets {
            let fallback = PackedFallback::new(patterns)
                .expect("test fixture must compile or produce the expected match");
            assert_eq!(fallback.pairs.is_some(), PairSetScanner::vectorized());
            let literals: Vec<Box<[u8]>> = patterns
                .iter()
                .map(|pattern| Box::from(pattern.as_bytes()))
                .collect();
            let set = LiteralSet::new(patterns, false);
            let reference = aho_corasick::AhoCorasick::builder()
                .match_kind(aho_corasick::MatchKind::LeftmostFirst)
                .build(patterns)
                .expect("test fixture must compile or produce the expected match");
            let prefix = b"\n #              ".repeat(20);
            let mut haystacks = vec![Vec::new(), prefix.clone()];
            for pattern in patterns {
                let mut bytes = prefix.clone();
                bytes.extend_from_slice(pattern.as_bytes());
                haystacks.push(bytes);
            }
            let mut combined = prefix;
            for pattern in patterns.iter().rev() {
                combined.extend_from_slice(pattern.as_bytes());
                combined.push(b'!');
            }
            haystacks.push(combined);
            for bytes in haystacks {
                assert_eq!(set.count(&bytes), reference.find_iter(&bytes).count());
                for from in 0..=bytes.len() {
                    let expected = reference.find(&bytes[from..]).map(|matched| {
                        (
                            from + matched.start(),
                            from + matched.end(),
                            matched.pattern().as_usize(),
                        )
                    });
                    assert_eq!(
                        fallback.find(&literals, &bytes, from),
                        expected,
                        "{patterns:?} from={from}"
                    );
                    assert_eq!(
                        set.find_pattern(&bytes, from),
                        expected,
                        "{patterns:?} from={from}"
                    );
                }
            }
        }
    }

    #[test]
    fn wide_literal_sets_search_grouped_prefixes_leftmost_first() {
        let mut patterns = Vec::new();
        for stem in ["-thumb", "-poster", "-poster-x", "-th", "-banner"] {
            for ext in ["png", "jpg", "jpeg", "gif", "p", "webpx", "pngx"] {
                patterns.push(format!("{stem}.{ext}"));
            }
        }
        let refs: Vec<&str> = patterns.iter().map(String::as_str).collect();
        let set = LiteralSet::new(&refs, false);
        let Matcher::FewLiterals(few) = &set.matcher else {
            panic!("expected the few-literal matcher");
        };
        assert!(few.groups.is_some());
        let reference = aho_corasick::AhoCorasick::builder()
            .match_kind(aho_corasick::MatchKind::LeftmostFirst)
            .build(&refs)
            .expect("test fixture must compile or produce the expected match");
        let mut haystack = String::new();
        for (index, pattern) in refs.iter().enumerate().rev() {
            haystack.push_str(&pattern[..pattern.len() - index % 3]);
            haystack.push_str(["x", "-", " .", "--th.p"][index % 4]);
        }
        let haystack = haystack.repeat(3);
        let bytes = haystack.as_bytes();
        assert_eq!(set.count(bytes), reference.find_iter(bytes).count());
        for from in 0..=bytes.len() {
            let expected = reference.find(&bytes[from..]).map(|matched| {
                (
                    from + matched.start(),
                    from + matched.end(),
                    matched.pattern().as_usize(),
                )
            });
            assert_eq!(set.find_pattern(bytes, from), expected, "from={from}");
        }
    }

    #[test]
    fn dense_false_prefixes_search_the_whole_literals() {
        let five: &[&str] = &[
            "image",
            "audio",
            "video",
            "application/octet-stream",
            "multipart/form-data",
        ];
        let seven: &[&str] = &[five, &["font/woff", "text/plain"]].concat();
        for patterns in [five, seven] {
            let set = LiteralSet::new(patterns, false);
            let Matcher::FewLiterals(few) = &set.matcher else {
                panic!("expected the few-literal matcher");
            };
            assert!(few.groups.is_some());
            if PairSetScanner::vectorized() && patterns.len() <= 5 {
                assert!(few.whole_pairs.is_some() && few.whole.is_none());
            } else {
                assert!(few.whole_pairs.is_none() && few.whole.is_some());
            }
            dense_false_prefixes_match_the_reference(&set, patterns);
        }
    }

    fn dense_false_prefixes_match_the_reference(set: &LiteralSet, patterns: &[&str]) {
        let reference = aho_corasick::AhoCorasick::builder()
            .match_kind(aho_corasick::MatchKind::LeftmostFirst)
            .build(patterns)
            .expect("test fixture must compile or produce the expected match");
        for haystack in [
            "application".repeat(300),
            format!("{}application/octet-stream", "application ".repeat(200)),
            format!(
                "{}audio{}",
                "aaim ".repeat(200),
                "multipart/form-data".repeat(3)
            ),
            "multipart/formimage/application".repeat(50),
            // Matches within the longest literal of the end.
            format!("{}image", "application".repeat(300)),
            format!("{}video/audio", "applicationx".repeat(100)),
            format!("{}text/plain", "application".repeat(300)),
        ] {
            let bytes = haystack.as_bytes();
            assert_eq!(set.count(bytes), reference.find_iter(bytes).count());
            for from in (0..=bytes.len()).step_by(7) {
                let expected = reference.find(&bytes[from..]).map(|matched| {
                    (
                        from + matched.start(),
                        from + matched.end(),
                        matched.pattern().as_usize(),
                    )
                });
                assert_eq!(set.find_pattern(bytes, from), expected, "from={from}");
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
                    *byte += u8::try_from(i % 26).expect("remainder fits u8");
                    i /= 26;
                }
                format!(
                    "dictionaryword{}",
                    core::str::from_utf8(&suffix)
                        .expect("test fixture must compile or produce the expected match")
                )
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

    #[test]
    fn single_literal_counts_survive_dense_probe_misses() {
        let naive = |bytes: &[u8], needle: &[u8]| {
            let (mut count, mut at) = (0, 0);
            while at + needle.len() <= bytes.len() {
                if bytes[at..].starts_with(needle) {
                    count += 1;
                    at += needle.len();
                } else {
                    at += 1;
                }
            }
            count
        };
        for needle in [", ", "aXa", "q,q,", "Xyz"] {
            let ls = LiteralSet::new(&[needle], false);
            assert!(matches!(ls.matcher, Matcher::Single(_, Some(_))));
            let mut haystacks: Vec<Vec<u8>> = Vec::new();
            for decoys in [0, 3, 40, 2_000] {
                let mut bytes = Vec::new();
                for round in 0..decoys {
                    bytes.extend_from_slice(b",X,qy");
                    if round % 7 == 0 {
                        bytes.extend_from_slice(needle.as_bytes());
                    }
                }
                bytes.extend_from_slice(needle.as_bytes());
                bytes.extend_from_slice(&[b'a'; 300]);
                bytes.extend_from_slice(needle.as_bytes());
                haystacks.push(bytes);
            }
            haystacks.push(b"aXaXaXa, , ,q,q,q,".to_vec());
            for bytes in &haystacks {
                assert_eq!(ls.count(bytes), naive(bytes, needle.as_bytes()), "{needle}");
            }
        }
    }

    #[test]
    fn common_prefix_dense_suffix_count_matches_reference() {
        let patterns = ["/api/v1/users", "/api/v1/posts", "/api/v1/items"];
        let set = LiteralSet::new(&patterns, false);
        let reference = aho_corasick::AhoCorasick::builder()
            .match_kind(aho_corasick::MatchKind::LeftmostFirst)
            .build(patterns)
            .expect("test fixture must compile or produce the expected match");
        let dense_misses = "/api/v1/other ".repeat(300);
        let mixed = format!(
            "{}/api/v1/users {}/api/v1/posts/api/v1/items{}",
            "/api/v1/miss ".repeat(120),
            "/api/v1/x ".repeat(120),
            "/api/v1/y".repeat(60),
        );
        for haystack in [
            String::new(),
            dense_misses,
            mixed,
            "/api/v1/users/api/v1/posts/api/v1/items".repeat(25),
        ] {
            let bytes = haystack.as_bytes();
            assert_eq!(set.count(bytes), reference.find_iter(bytes).count());
            for from in (0..=bytes.len()).step_by(19) {
                let expected = reference.find(&bytes[from..]).map(|matched| {
                    (
                        from + matched.start(),
                        from + matched.end(),
                        matched.pattern().as_usize(),
                    )
                });
                assert_eq!(set.find_pattern(bytes, from), expected, "from={from}");
            }
        }
    }

    #[test]
    fn ci_teddy_common_byte_skip_matches_case_insensitive_reference() {
        let patterns = [
            "alpha_one",
            "beta_two",
            "gamma_three",
            "delta_four",
            "epsilon_five",
        ];
        let set = LiteralSet::new(&patterns, true);
        let reference = aho_corasick::AhoCorasick::builder()
            .ascii_case_insensitive(true)
            .match_kind(aho_corasick::MatchKind::LeftmostFirst)
            .build(patterns)
            .expect("test fixture must compile or produce the expected match");
        let no_underscore = "alpha one beta two gamma three delta four ".repeat(150);
        let mixed_case = format!(
            "{}AlPhA_oNe {}GAMMA_THREE{}DeLtA_fOuR",
            "plain text without delimiter ".repeat(100),
            "BETA_TWO ".repeat(3),
            "epsilon_FIVE".repeat(2),
        );
        for haystack in [String::new(), no_underscore, mixed_case] {
            let bytes = haystack.as_bytes();
            assert_eq!(set.count(bytes), reference.find_iter(bytes).count());
            for from in (0..=bytes.len()).step_by(23) {
                let expected = reference.find(&bytes[from..]).map(|matched| {
                    (
                        from + matched.start(),
                        from + matched.end(),
                        matched.pattern().as_usize(),
                    )
                });
                assert_eq!(set.find_pattern(bytes, from), expected, "from={from}");
            }
        }
    }
}
