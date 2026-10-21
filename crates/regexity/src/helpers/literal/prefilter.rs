//! Multi-literal candidate prefilter: [`Prefilter`].

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;

use crate::helpers::RangeScanner;
use crate::helpers::case_fold::exceptional_fold_orbit;

/// Unwrap an Aho-Corasick build, or panic naming the set size and the cause.
///
/// One helper for what were four near-identical `unwrap_or_else(|e| panic!(..))`
/// arms across this module and `set_prefilter.rs`.
///
/// The trigger is unreachable by construction, and deliberately so. A build
/// fails only when a single literal exceeds `SmallIndex::MAX` bytes (about two
/// gibibytes), when the literal count exceeds `PatternID::MAX` (about four
/// billion), or when the automaton's state count overflows a `u32` -- limits a
/// prefilter built from one pattern's leading literals reaches long after the
/// machine has run out of memory. That is exactly why this is a panic and not a
/// `Result`: there is no caller who could do anything useful with the error.
///
/// It is generic over the error type rather than taking
/// `aho_corasick::BuildError` so the *message* is still testable. `BuildError`
/// cannot be constructed from outside its crate, so a test that could not
/// synthesize one could only check this contract by reaching the limit, which is
/// to say never -- and an untested panic message decays into a
/// `unwrap_or_default()` without anything noticing.
pub(super) fn built<T, E: core::fmt::Display>(result: Result<T, E>, count: usize, what: &str) -> T {
    match result {
        Ok(value) => value,
        Err(e) => panic!("{count} {what} failed to build: {e}"),
    }
}

/// A multi-literal prefilter built from a set of candidate leading literals.
///
/// Small exact pairs reuse literal probes; other sets use Aho-Corasick with
/// SIMD acceleration and optional case folding. Generated code builds one per
/// pattern, once.
#[derive(Debug)]
pub struct Prefilter {
    matcher: PrefilterMatcher,
}

#[derive(Debug)]
enum PrefilterMatcher {
    Aho(aho_corasick::AhoCorasick),
    ExactPair(Box<super::literal_set::LiteralSet>),
}

/// Candidate prefilter for one non-ASCII Unicode simple-fold literal.
#[doc(hidden)]
#[derive(Debug)]
pub struct FoldedPrefilter {
    matcher: FoldedPrefilterMatcher,
}

#[derive(Debug)]
enum FoldedPrefilterMatcher {
    Pair(FoldedBytePair),
    Aho(Prefilter),
}

/// A case-sensitive literal alternation matched directly by Aho-Corasick.
#[derive(Debug)]
pub struct AhoLiteralSet {
    ac: aho_corasick::AhoCorasick,
    has_empty: bool,
}

#[derive(Debug)]
struct FixedOffsetLiteral {
    needle: Box<[u8]>,
    offset: usize,
    probe: usize,
}

#[derive(Debug)]
struct FoldedBytePair {
    first: [u8; 3],
    first_len: usize,
    first_offset: usize,
    second: [u8; 3],
    second_len: usize,
    second_offset: usize,
}

impl FoldedBytePair {
    fn byte_weight(byte: u8) -> u32 {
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
            0xC0..=0xF7 => 2_000,
            _ => 20,
        }
    }

    fn new(pattern: &str) -> Option<Self> {
        let mut probes = Vec::<(usize, [u8; 3], usize, u32)>::new();
        let mut offset = 0usize;
        for character in pattern.chars() {
            let mut encodings = Vec::<Vec<u8>>::new();
            for variant in case_variants(character) {
                let mut encoded = [0u8; 4];
                encodings.push(variant.encode_utf8(&mut encoded).as_bytes().to_vec());
            }
            let width = encodings.first()?.len();
            if encodings.iter().any(|encoding| encoding.len() != width) {
                break;
            }
            for byte_offset in 0..width {
                let mut values = encodings
                    .iter()
                    .map(|encoding| encoding[byte_offset])
                    .collect::<Vec<_>>();
                values.sort_unstable();
                values.dedup();
                if values.len() > 3 {
                    continue;
                }
                let mut bytes = [0u8; 3];
                bytes[..values.len()].copy_from_slice(&values);
                let weight = values.iter().map(|&byte| Self::byte_weight(byte)).sum();
                probes.push((offset + byte_offset, bytes, values.len(), weight));
            }
            offset += width;
        }
        let first_index = probes
            .iter()
            .enumerate()
            .min_by_key(|(_, (offset, _, len, weight))| (*weight, *len, *offset))
            .map(|(index, _)| index)?;
        let first = &probes[first_index];
        let second = probes
            .iter()
            .enumerate()
            .filter(|(index, probe)| *index != first_index && probe.1 != first.1)
            .min_by_key(|(_, (offset, _, len, weight))| (*weight, *len, *offset))
            .map(|(_, probe)| probe)?;
        Some(Self {
            first: first.1,
            first_len: first.2,
            first_offset: first.0,
            second: second.1,
            second_len: second.2,
            second_offset: second.0,
        })
    }

    fn contains(values: &[u8; 3], len: usize, byte: u8) -> bool {
        values[..len].contains(&byte)
    }

    fn find(&self, bytes: &[u8], from: usize) -> Option<usize> {
        let mut probe_from = from.checked_add(self.first_offset)?;
        loop {
            let haystack = bytes.get(probe_from..)?;
            let relative = match self.first_len {
                1 => memchr::memchr(self.first[0], haystack),
                2 => memchr::memchr2(self.first[0], self.first[1], haystack),
                _ => memchr::memchr3(self.first[0], self.first[1], self.first[2], haystack),
            }?;
            let probe = probe_from + relative;
            let start = probe - self.first_offset;
            if start
                .checked_add(self.second_offset)
                .and_then(|offset| bytes.get(offset))
                .is_some_and(|&byte| Self::contains(&self.second, self.second_len, byte))
                && starts_with_utf8_scalar(&bytes[start..])
            {
                return Some(start);
            }

            probe_from = probe + 1;
        }
    }
}

#[inline]
fn starts_with_utf8_scalar(bytes: &[u8]) -> bool {
    let Some((&first, rest)) = bytes.split_first() else {
        return false;
    };
    let continuation = |byte: u8| byte & 0xC0 == 0x80;

    match first {
        0x00..=0x7F => true,
        0xC2..=0xDF => rest.first().is_some_and(|&byte| continuation(byte)),
        0xE0 => {
            matches!(rest.first(), Some(0xA0..=0xBF))
                && rest.get(1).is_some_and(|&byte| continuation(byte))
        }
        0xE1..=0xEC | 0xEE..=0xEF => rest
            .get(..2)
            .is_some_and(|tail| tail.iter().all(|&byte| continuation(byte))),
        0xED => {
            matches!(rest.first(), Some(0x80..=0x9F))
                && rest.get(1).is_some_and(|&byte| continuation(byte))
        }
        0xF0 => {
            matches!(rest.first(), Some(0x90..=0xBF))
                && rest
                    .get(1..3)
                    .is_some_and(|tail| tail.iter().all(|&byte| continuation(byte)))
        }
        0xF1..=0xF3 => rest
            .get(..3)
            .is_some_and(|tail| tail.iter().all(|&byte| continuation(byte))),
        0xF4 => {
            matches!(rest.first(), Some(0x80..=0x8F))
                && rest
                    .get(1..3)
                    .is_some_and(|tail| tail.iter().all(|&byte| continuation(byte)))
        }
        _ => false,
    }
}

impl FoldedPrefilter {
    /// Build a fold-complete candidate stream for one literal.
    #[doc(hidden)]
    #[must_use]
    pub fn new(pattern: &str) -> Self {
        let matcher = FoldedBytePair::new(pattern).map_or_else(
            || FoldedPrefilterMatcher::Aho(Prefilter::new(&[pattern], true)),
            FoldedPrefilterMatcher::Pair,
        );
        Self { matcher }
    }

    /// Return the next possible folded-literal start.
    #[inline]
    #[must_use]
    pub fn find(&self, bytes: &[u8], from: usize) -> Option<usize> {
        match &self.matcher {
            FoldedPrefilterMatcher::Pair(pair) => pair.find(bytes, from),
            FoldedPrefilterMatcher::Aho(prefilter) => prefilter.find(bytes, from),
        }
    }
}

/// One candidate stream for one-byte leading literals and fixed-offset folded
/// inner literals.
#[doc(hidden)]
#[derive(Debug)]
pub struct PartitionedCandidateSet {
    scanner: RangeScanner,
    short_exact: Box<[u8]>,
    short_folded: Box<[u8]>,
    inner: Vec<FixedOffsetLiteral>,
    max_recovery: usize,
}

impl PartitionedCandidateSet {
    /// Build a recovered-start candidate stream.
    #[doc(hidden)]
    #[must_use]
    pub fn new(short_exact: &[u8], short_folded: &[u8], inner: &[(&str, usize, usize)]) -> Self {
        let inner = inner
            .iter()
            .map(|(needle, offset, probe)| {
                assert!(!needle.is_empty(), "partitioned candidate literal is empty");
                assert!(
                    *probe < needle.len(),
                    "partitioned candidate probe is outside its literal"
                );
                let _ = offset
                    .checked_add(*probe)
                    .expect("partitioned candidate recovery distance overflowed");
                FixedOffsetLiteral {
                    needle: needle.as_bytes().to_vec().into_boxed_slice(),
                    offset: *offset,
                    probe: *probe,
                }
            })
            .collect::<Vec<_>>();
        let mut probes = short_exact.to_vec();
        for &byte in short_folded {
            probes.push(byte.to_ascii_lowercase());
            probes.push(byte.to_ascii_uppercase());
        }
        for literal in &inner {
            let byte = literal.needle[literal.probe];
            probes.push(byte.to_ascii_lowercase());
            probes.push(byte.to_ascii_uppercase());
        }
        probes.sort_unstable();
        probes.dedup();
        let ranges = probes
            .into_iter()
            .map(|byte| (byte, byte))
            .collect::<Vec<_>>();
        let max_recovery = inner
            .iter()
            .map(|literal| {
                literal
                    .offset
                    .checked_add(literal.probe)
                    .expect("validated partitioned candidate recovery distance")
            })
            .max()
            .unwrap_or(0);
        Self {
            scanner: RangeScanner::new(&ranges, false),
            short_exact: short_exact.to_vec().into_boxed_slice(),
            short_folded: short_folded.to_vec().into_boxed_slice(),
            inner,
            max_recovery,
        }
    }

    /// Return the earliest possible match start at or after `from`.
    #[inline]
    #[must_use]
    pub fn find(&self, bytes: &[u8], from: usize) -> Option<usize> {
        let mut at = from;
        let mut best: Option<usize> = None;
        while let Some(probe_at) = self.scanner.find(bytes, at) {
            if best.is_some_and(|start| probe_at > start.saturating_add(self.max_recovery)) {
                break;
            }
            let byte = bytes[probe_at];
            let short_matches = match self.short_exact.as_ref() {
                [] => false,
                [candidate] => *candidate == byte,
                candidates => candidates.contains(&byte),
            } || match self.short_folded.as_ref() {
                [] => false,
                [candidate] => candidate.eq_ignore_ascii_case(&byte),
                candidates => candidates
                    .iter()
                    .any(|candidate| candidate.eq_ignore_ascii_case(&byte)),
            };
            if short_matches {
                best = Some(best.map_or(probe_at, |current| current.min(probe_at)));
            }
            let recover = |literal: &FixedOffsetLiteral| {
                if !literal.needle[literal.probe].eq_ignore_ascii_case(&byte) {
                    return None;
                }
                let Some(literal_at) = probe_at.checked_sub(literal.probe) else {
                    return None;
                };
                let Some(end) = literal_at.checked_add(literal.needle.len()) else {
                    return None;
                };
                if end <= bytes.len()
                    && bytes[literal_at..end].eq_ignore_ascii_case(&literal.needle)
                    && let Some(start) = literal_at.checked_sub(literal.offset)
                    && start >= from
                {
                    Some(start)
                } else {
                    None
                }
            };
            match self.inner.as_slice() {
                [] => {}
                [literal] => {
                    if let Some(start) = recover(literal) {
                        best = Some(best.map_or(start, |current: usize| current.min(start)));
                    }
                }
                literals => {
                    for literal in literals {
                        if let Some(start) = recover(literal) {
                            best = Some(best.map_or(start, |current: usize| current.min(start)));
                        }
                    }
                }
            }
            if best == Some(from) {
                break;
            }
            at = probe_at + 1;
        }
        best
    }
}

impl Prefilter {
    /// Build a prefilter from the given literal patterns.
    ///
    /// Case-sensitive sets use `LeftmostFirst`. Case-insensitive sets search
    /// bounded case variants first, then fall back if that would be too large.
    pub fn new(patterns: &[&str], case_insensitive: bool) -> Self {
        const MAX_PREFIX: usize = 4;
        const MAX_VARIANTS: usize = 30;
        const MAX_SINGLE_VARIANTS: usize = 8;
        let max_variants = if patterns.len() == 1 {
            MAX_SINGLE_VARIANTS
        } else {
            MAX_VARIANTS
        };

        if !case_insensitive {
            if patterns.len() == 2 && patterns.iter().all(|pattern| pattern.len() >= 4) {
                return Self {
                    matcher: PrefilterMatcher::ExactPair(Box::new(
                        super::literal_set::LiteralSet::new(patterns, false),
                    )),
                };
            }
            let ac = built(
                aho_corasick::AhoCorasick::builder()
                    .match_kind(aho_corasick::MatchKind::LeftmostFirst)
                    .build(patterns),
                patterns.len(),
                "prefilter literals",
            );
            return Self {
                matcher: PrefilterMatcher::Aho(ac),
            };
        }

        // Number of simple-fold variants a prefix of length `len` produces
        // across all literals.
        let variant_count = |len: usize| -> usize {
            patterns
                .iter()
                .map(|p| {
                    p.chars()
                        .take(len)
                        .map(|c| case_variants(c).len())
                        .fold(1usize, usize::saturating_mul)
                })
                .fold(0usize, usize::saturating_add)
        };
        // Use the longest prefix whose total variant count still fits the cap, so
        // larger literal sets fall back to shorter (but SIMD-searchable) prefixes
        // instead of dropping to the slow case-insensitive automaton.
        let prefix_len = (1..=MAX_PREFIX)
            .rev()
            .find(|&len| variant_count(len) <= max_variants);

        if let Some(prefix_len) = prefix_len {
            let mut variants: Vec<String> = Vec::new();
            for p in patterns {
                let prefix: String = p.chars().take(prefix_len).collect();
                expand_case_variants(&prefix, &mut variants);
            }
            if !variants.is_empty() {
                variants.sort();
                variants.dedup();
                let refs: Vec<&str> = variants.iter().map(String::as_str).collect();
                let ac = built(
                    aho_corasick::AhoCorasick::builder()
                        .match_kind(aho_corasick::MatchKind::LeftmostFirst)
                        .build(&refs),
                    refs.len(),
                    "prefilter case variants",
                );
                return Self {
                    matcher: PrefilterMatcher::Aho(ac),
                };
            }
        }

        // A single-scalar prefix stays linear in the set size and includes every
        // Unicode fold. An ASCII-only full-literal fallback would miss candidates.
        let mut variants = Vec::new();
        for pattern in patterns {
            let prefix: String = pattern.chars().take(1).collect();
            expand_case_variants(&prefix, &mut variants);
        }
        variants.sort();
        variants.dedup();
        let ac = built(
            aho_corasick::AhoCorasick::builder()
                .match_kind(aho_corasick::MatchKind::LeftmostFirst)
                .build(&variants),
            variants.len(),
            "prefilter leading case variants",
        );
        Self {
            matcher: PrefilterMatcher::Aho(ac),
        }
    }

    /// The byte offset of the next candidate at or after `from`.
    ///
    /// Case-insensitive sets may search only folded prefixes. The caller must
    /// verify the full literals at each candidate in the required priority order.
    #[inline]
    #[must_use]
    pub fn find(&self, bytes: &[u8], from: usize) -> Option<usize> {
        if from > bytes.len() {
            return None;
        }
        match &self.matcher {
            PrefilterMatcher::Aho(ac) => ac.find(&bytes[from..]).map(|m| m.start() + from),
            PrefilterMatcher::ExactPair(set) => set.find(bytes, from).map(|(start, _)| start),
        }
    }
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

/// The Unicode simple-fold orbit of one character.
pub(super) fn case_variants(c: char) -> Vec<char> {
    if let Some(orbit) = exceptional_fold_orbit(c) {
        return orbit.to_vec();
    }
    let mut variants = alloc::vec![c];
    let upper: Vec<char> = c.to_uppercase().collect();
    if upper.len() == 1 && upper[0] != c {
        variants.push(upper[0]);
    }
    let lower: Vec<char> = c.to_lowercase().collect();
    if lower.len() == 1 && lower[0] != c {
        variants.push(lower[0]);
    }
    variants
}

/// Generate every Unicode simple-fold variant of `s`, appending them to `out`.
///
/// Iterates `char`s and accumulates bytes. The previous version did the opposite --
/// it iterated bytes and accumulated through `String::push`, which takes a `char`, so
/// pushing a byte meant `b as char`, the Latin-1 scalar, which UTF-8 then re-encoded:
/// the em dash `—` (`E2 80 94`) came back as `C3 A2 C2 80 C2 94`, a needle that cannot
/// occur in the text it was built to find.
///
/// Iterating `char`s also keeps the length cap from cutting a multi-byte character in
/// half, which a byte loop would do and which no amount of care at the push site
/// can fix.
pub(super) fn expand_case_variants(s: &str, out: &mut Vec<String>) {
    let mut acc: Vec<String> = alloc::vec![String::new()];
    for c in s.chars() {
        let variants = case_variants(c);
        let mut next = Vec::with_capacity(acc.len() * variants.len());
        for prefix in &acc {
            for &variant in &variants {
                let mut t = prefix.clone();
                t.push(variant);
                next.push(t);
            }
        }
        acc = next;
        if acc.len() > 1024 {
            break;
        }
    }
    out.extend(acc);
}

#[cfg(test)]
mod tests {
    use super::{
        FoldedPrefilter, FoldedPrefilterMatcher, PartitionedCandidateSet, Prefilter, built,
        case_variants, expand_case_variants,
    };
    use alloc::string::String;
    use alloc::vec::Vec;

    #[test]
    fn prefilter_cs_find() {
        let p = Prefilter::new(&["bc", "de"], false);
        assert_eq!(p.find(b"xxbc", 0), Some(2));
        assert_eq!(p.find(b"zzde", 0), Some(2));
        // Non-zero `from` yields an absolute offset.
        assert_eq!(p.find(b"xbcxbc", 3), Some(4));
        assert_eq!(p.find(b"zzzz", 0), None);
        // `from` past the end is `None` rather than a panic.
        assert_eq!(p.find(b"ab", 5), None);
    }

    #[test]
    fn prefilter_ci_find() {
        let p = Prefilter::new(&["foo", "bar"], true);
        assert_eq!(p.find(b"--FOO", 0), Some(2));
        assert_eq!(p.find(b"--BaR", 0), Some(2));
        assert_eq!(p.find(b"nope", 0), None);
    }

    #[test]
    fn partitioned_candidates_order_by_recovered_start() {
        let candidates = PartitionedCandidateSet::new(b"A", b"", &[("nral", 36, 3)]);
        let mut bytes = vec![b'x'; 48];
        bytes[20] = b'A';
        bytes[36..40].copy_from_slice(b"NRAL");

        assert_eq!(candidates.find(&bytes, 0), Some(0));
        assert_eq!(candidates.find(&bytes, 1), Some(20));
    }

    #[test]
    fn partitioned_candidates_preserve_folding_and_arbitrary_bytes() {
        let candidates = PartitionedCandidateSet::new(b"A", b"q", &[("nral", 4, 1)]);
        assert_eq!(candidates.find(b"\xffq", 0), Some(1));
        assert_eq!(candidates.find(b"\xffa", 0), None);
        assert_eq!(candidates.find(b"xxxxNRAL", 0), Some(0));
    }

    #[test]
    fn partitioned_candidates_keep_from_as_a_recovered_start_floor() {
        let candidates = PartitionedCandidateSet::new(b"A", b"", &[("token", 4, 4)]);
        assert_eq!(candidates.find(b"xxxxTOKEN", 0), Some(0));
        assert_eq!(candidates.find(b"xxxxTOKEN", 1), None);
    }

    #[test]
    fn prefilter_unicode_ci_find() {
        let single = FoldedPrefilter::new("Шерлок Холмс");
        let FoldedPrefilterMatcher::Pair(pair) = &single.matcher else {
            panic!("expected folded byte pair");
        };
        assert_eq!(pair.first_offset, 1);
        assert_eq!(&pair.first[..pair.first_len], &[0x88, 0xA8]);
        for needle in ["ШЕРлок", "шерЛОК", "Шерлок"] {
            let haystack = alloc::format!("--{needle} Холмс");
            assert_eq!(single.find(haystack.as_bytes(), 0), Some(2), "{needle}");
        }
        let mut false_candidate =
            vec![0x80; pair.first_offset.max(pair.second_offset).saturating_add(1)];
        false_candidate[pair.first_offset] = pair.first[0];
        false_candidate[pair.second_offset] = pair.second[0];
        false_candidate.extend_from_slice("--ШЕРЛОК ХОЛМС".as_bytes());
        assert_eq!(
            single.find(&false_candidate, 0),
            Some(false_candidate.len() - "ШЕРЛОК ХОЛМС".len())
        );
        let alternate = Prefilter::new(&["Шерлок", "Джон", "Ирен", "инспектор"], true);
        for needle in ["ШЕРлок", "джон", "ИРЕН", "Инспектор"] {
            let haystack = alloc::format!("--{needle}");
            assert_eq!(alternate.find(haystack.as_bytes(), 0), Some(2), "{needle}");
        }
    }

    #[test]
    fn unicode_ci_pair_declines_variable_width_suffix_probes() {
        let prefilter = FoldedPrefilter::new("αβсdef");
        let haystack = b"\xFF--\xCE\x91\xCE\x92\xE1\xB2\x83DEF";
        assert_eq!(prefilter.find(haystack, 0), Some(3));
        assert_eq!(prefilter.find(haystack, 4), None);
        let FoldedPrefilterMatcher::Pair(pair) = &prefilter.matcher else {
            panic!("expected fixed prefix pair");
        };
        assert!(pair.first_offset < 4);
        assert!(pair.second_offset < 4);
    }

    #[test]
    fn expand_case_variants_enumerates_all() {
        let mut v: Vec<String> = Vec::new();
        expand_case_variants("aB", &mut v);
        v.sort();
        assert_eq!(v, ["AB", "Ab", "aB", "ab"]);
    }

    /// A non-ASCII character must come back as itself.
    ///
    /// The variants were accumulated by pushing each *byte* of the input through
    /// `String::push`, which takes a `char`, so every byte became the Latin-1 scalar
    /// of that value and was re-encoded as UTF-8. `—` (`E2 80 94`) came back as
    /// `C3 A2 C2 80 C2 94`. The needle then could not occur in the text it was built
    /// to find, the automaton reported no candidate, and both consumers read that as
    /// "no match".
    #[test]
    fn expand_case_variants_preserves_non_ascii_characters() {
        let mut v: Vec<String> = Vec::new();
        expand_case_variants("a\u{2014}b", &mut v);
        v.sort();
        assert_eq!(v, ["A\u{2014}B", "A\u{2014}b", "a\u{2014}B", "a\u{2014}b"]);
        // Every variant must still contain the original character, byte for byte.
        for t in &v {
            assert!(t.contains('\u{2014}'), "{t:?} lost the em dash");
            assert_eq!(t.as_bytes().len(), 5, "{t:?} was re-encoded");
        }

        // Across the width range: two-, three- and four-byte characters.
        for c in ['\u{00E9}', '\u{4E16}', '\u{1F600}', '\u{0416}'] {
            let mut v: Vec<String> = Vec::new();
            expand_case_variants(&alloc::format!("a{c}b"), &mut v);
            let middle_variants = case_variants(c).len();
            assert_eq!(v.len(), 4 * middle_variants, "{c:?}");
            for t in &v {
                assert_eq!(t.chars().count(), 3, "{t:?}");
            }
        }

        // A caseless non-ASCII literal still has exactly one variant.
        let mut v: Vec<String> = Vec::new();
        expand_case_variants("\u{4E16}\u{754C}", &mut v);
        assert_eq!(v, ["\u{4E16}\u{754C}"]);
    }

    #[test]
    fn expand_case_variants_uses_complete_simple_fold_orbits() {
        let mut variants = Vec::new();
        expand_case_variants("с", &mut variants);
        variants.sort();
        assert_eq!(variants, ["С", "с", "ᲃ"]);
    }

    /// The cap counts variants, and cutting the accumulation short must not cut a
    /// character in half -- which is what an accumulator over bytes would do.
    #[test]
    fn expand_case_variants_truncates_on_a_character_boundary() {
        let mut v: Vec<String> = Vec::new();
        expand_case_variants("abcdefghijk\u{2014}", &mut v);
        assert_eq!(v.len(), 3072);
        for t in &v {
            assert!(t.is_char_boundary(t.len()));
            assert_eq!(t.chars().count(), 11, "{t:?}");
        }
    }

    #[test]
    fn expand_case_variants_truncates_above_cap() {
        // The prefix first exceeds the cap at `k`; its simple-fold orbit also
        // contains the Kelvin sign, so that step produces 3 * 2^10 variants.
        let mut v: Vec<String> = Vec::new();
        expand_case_variants("abcdefghijk", &mut v);
        assert_eq!(v.len(), 3072);
    }

    #[test]
    fn ci_prefilter_falls_back_when_variants_are_unusable() {
        // With no patterns there are no case variants to search for, so the
        // fallback automaton has no candidates either.
        let empty = Prefilter::new(&[], true);
        assert_eq!(empty.find(b"anything", 0), None);

        // Enough leading-letter literals to blow the variant cap at every prefix
        // length forces single-scalar candidates, not full-literal matches.
        let many: Vec<String> = (0u8..64)
            .map(|i| {
                let mut s = String::new();
                s.push(char::from(b'a' + i % 26));
                s.push(char::from(b'a' + (i / 26) % 26));
                s.push(char::from(b'a' + (i / 3) % 26));
                s
            })
            .collect();
        let mut refs: Vec<&str> = many.iter().map(String::as_str).collect();
        let p = Prefilter::new(&refs, true);
        // Every ASCII leading letter occurs, including z, but no literal is zzz.
        assert_eq!(p.find(b"zzzAAA", 0), Some(0));
        assert_eq!(p.find(b"zzzAAA", 3), Some(3));
        assert_eq!(p.find(b"123", 0), None);
        assert_eq!(p.find("\u{212A}".as_bytes(), 0), Some(0));
        assert_eq!(p.find("\u{017F}".as_bytes(), 0), Some(0));

        let literals = super::super::CiLiteralSet::new(&refs);
        assert_eq!(literals.find(b"zzz", 0), None);
        assert_eq!(literals.find_pattern(b"zzzAAA", 0), Some((3, 6, 0)));
        assert_eq!(literals.find_pattern(b"zzzaaa", 0), Some((3, 6, 0)));
        assert_eq!(literals.find(b"zzzAAA", 4), None);

        // Verification, not prefix ordering or longest-match selection, decides
        // which overlapping full literal wins at the same candidate.
        refs.insert(0, "aa");
        let shorter_first = super::super::CiLiteralSet::new(&refs);
        assert_eq!(shorter_first.find_pattern(b"zzzAAA", 0), Some((3, 5, 0)));
    }

    #[test]
    fn case_variants_leave_non_letters_alone() {
        // Only ASCII letters branch; digits and punctuation contribute one option
        // each, so the variant count stays at two rather than four.
        let mut v = Vec::new();
        expand_case_variants("a1", &mut v);
        v.sort();
        assert_eq!(v, alloc::vec![String::from("A1"), String::from("a1")]);
    }

    /// The construction panic's message contract.
    ///
    /// The trigger is unreachable -- see [`built`] -- so this is the only way
    /// the promise can be held: a build failure must name *how many* literals
    /// were being built, *which* of the four sets they were, and the cause. The
    /// count is what tells a reader whether a limit was plausibly hit, and
    /// without the set name the four call sites are indistinguishable in a
    /// backtrace-free `no_std` build.
    #[test]
    #[should_panic(expected = "9001 prefilter literals failed to build: state id overflow")]
    fn a_failed_build_names_the_count_the_set_and_the_cause() {
        built::<(), &str>(Err("state id overflow"), 9001, "prefilter literals");
    }

    #[test]
    fn a_successful_build_passes_its_value_through_untouched() {
        assert_eq!(built::<_, &str>(Ok(7), 1, "prefilter literals"), 7);
    }
}
