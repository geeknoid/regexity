//! Multi-literal candidate prefilter: [`Prefilter`].

use core::fmt::Display;

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;

use crate::helpers::case_fold::exceptional_fold_orbit;
use crate::helpers::simd::{CiSubstring, CiTeddy};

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
pub(super) fn built<T, E: Display>(result: Result<T, E>, count: usize, what: &str) -> T {
    match result {
        Ok(value) => value,
        Err(e) => panic!("{count} {what} failed to build: {e}"),
    }
}

/// A multi-literal prefilter built from a set of candidate leading literals.
///
/// Exact sets drop each literal that another one starts, because the shorter
/// literal already reports every start the longer one could. Up to three
/// one-byte literals use `memchr`, and small exact pairs reuse literal probes.
/// Sets with a few common start bytes, or with many start bytes, use Teddy.
/// A single case-insensitive literal whose ASCII-folding prefix is too short
/// for Teddy probes that prefix with a two-byte vector scan. Other sets use Aho-Corasick with SIMD
/// acceleration and optional case folding. Generated code builds one
/// per pattern, once.
#[derive(Debug)]
pub struct Prefilter {
    matcher: PrefilterMatcher,
}

#[derive(Debug)]
enum PrefilterMatcher {
    Byte(u8),
    Byte2(u8, u8),
    Byte3(u8, u8, u8),
    Aho(aho_corasick::AhoCorasick),
    Packed(Box<PackedPrefilter>),
    ExactPair(Box<super::literal_set::LiteralSet>),
    CiTeddy(Box<CiTeddy>),
    GuardedCiTeddy(Box<GuardedCiTeddy>),
    CiSubstring(Box<CiSubstring>),
}

#[derive(Debug)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "precomputed Unicode fold exception flags avoid per-call scanning"
)]
struct GuardedCiTeddy {
    teddy: CiTeddy,
    needs_long_s: bool,
    needs_kelvin: bool,
    leading_ascii: u128,
    leading_long_s: bool,
    leading_kelvin: bool,
    max_lit_len: usize,
}

impl GuardedCiTeddy {
    #[inline]
    fn first_exceptional(&self, window: &[u8]) -> Option<usize> {
        let mut at = 0usize;
        if self.needs_long_s && self.needs_kelvin {
            while at < window.len() {
                let rel = crate::helpers::simd::memchr2(0xBF, 0xAA, &window[at..])?;
                let pos = at + rel;
                let byte = window[pos];
                if byte == 0xBF {
                    if pos >= 1 && window[pos - 1] == 0xC5 {
                        return Some(pos - 1);
                    }
                } else if pos >= 2 && window[pos - 2] == 0xE2 && window[pos - 1] == 0x84 {
                    return Some(pos - 2);
                }
                at = pos + 1;
            }
        } else if self.needs_long_s {
            while at < window.len() {
                let rel = crate::helpers::simd::memchr(0xBF, &window[at..])?;
                let pos = at + rel;
                if pos >= 1 && window[pos - 1] == 0xC5 {
                    return Some(pos - 1);
                }
                at = pos + 1;
            }
        } else if self.needs_kelvin {
            while at < window.len() {
                let rel = crate::helpers::simd::memchr(0xAA, &window[at..])?;
                let pos = at + rel;
                if pos >= 2 && window[pos - 2] == 0xE2 && window[pos - 1] == 0x84 {
                    return Some(pos - 2);
                }
                at = pos + 1;
            }
        }
        None
    }

    #[inline(never)]
    fn find_leading_before(&self, bytes: &[u8], from: usize, limit: usize) -> Option<usize> {
        let mut pos = from;
        while pos < limit {
            let b = bytes[pos];
            if b < 0x80 {
                if ((self.leading_ascii >> b) & 1) != 0 {
                    return Some(pos);
                }
            } else if (self.leading_long_s && b == 0xC5 && bytes.get(pos + 1) == Some(&0xBF))
                || (self.leading_kelvin
                    && b == 0xE2
                    && bytes.get(pos + 1) == Some(&0x84)
                    && bytes.get(pos + 2) == Some(&0xAA))
            {
                return Some(pos);
            }
            pos += 1;
        }
        None
    }

    #[inline]
    fn find(&self, bytes: &[u8], from: usize) -> Option<usize> {
        let teddy_pos = self.teddy.find(bytes, from).map(|(start, _)| start);
        let limit = teddy_pos.unwrap_or(bytes.len());
        let window_end = limit
            .saturating_add(self.max_lit_len.saturating_add(2))
            .min(bytes.len());
        let Some(rel) = self.first_exceptional(&bytes[from..window_end]) else {
            return teddy_pos;
        };
        let exc_abs = from + rel;
        let scan_from = from.max(exc_abs.saturating_sub(self.max_lit_len.saturating_sub(1)));
        self.find_leading_before(bytes, scan_from, limit)
            .or(teddy_pos)
    }
}

impl Prefilter {
    /// Build a prefilter from the given literal patterns.
    ///
    /// Case-sensitive sets use `LeftmostFirst`. Case-insensitive sets search
    /// bounded case variants first, then fall back if that would be too large.
    #[must_use]
    pub fn new(patterns: &[&str], case_insensitive: bool) -> Self {
        Self::new_with_builder(patterns, case_insensitive, |needles| {
            aho_corasick::AhoCorasick::builder()
                .match_kind(aho_corasick::MatchKind::LeftmostFirst)
                .build(needles)
        })
    }

    #[expect(
        clippy::too_many_lines,
        reason = "one lowering or scanner keeps its mutually dependent grammar branches together"
    )]
    /// Internal constructor parameterized over the Aho-Corasick builder so
    /// tests can inject build failures through the exact constructor paths.
    pub(super) fn new_with_builder<E, F>(
        patterns: &[&str],
        case_insensitive: bool,
        build_ac: F,
    ) -> Self
    where
        E: Display,
        F: FnOnce(&[&str]) -> Result<aho_corasick::AhoCorasick, E>,
    {
        const MAX_PREFIX: usize = 4;
        const MAX_VARIANTS: usize = 30;
        const MAX_SINGLE_VARIANTS: usize = 8;
        let max_variants = if patterns.len() == 1 {
            MAX_SINGLE_VARIANTS
        } else {
            MAX_VARIANTS
        };

        if !case_insensitive {
            let mut reduced: Vec<&str> = Vec::with_capacity(patterns.len());
            for (index, pattern) in patterns.iter().enumerate() {
                let implied = patterns.iter().enumerate().any(|(other_index, other)| {
                    pattern.starts_with(*other)
                        && (other.len() < pattern.len() || other_index < index)
                });
                if !implied {
                    reduced.push(pattern);
                }
            }
            let patterns = &*reduced;
            let matcher = match patterns {
                [a] if a.len() == 1 => Some(PrefilterMatcher::Byte(a.as_bytes()[0])),
                [a, b] if a.len() == 1 && b.len() == 1 => {
                    Some(PrefilterMatcher::Byte2(a.as_bytes()[0], b.as_bytes()[0]))
                }
                [a, b, c] if a.len() == 1 && b.len() == 1 && c.len() == 1 => Some(
                    PrefilterMatcher::Byte3(a.as_bytes()[0], b.as_bytes()[0], c.as_bytes()[0]),
                ),
                _ => None,
            };
            if let Some(matcher) = matcher {
                return Self { matcher };
            }
            if patterns.len() == 2 && patterns.iter().all(|pattern| pattern.len() >= 3) {
                return Self {
                    matcher: PrefilterMatcher::ExactPair(Box::new(
                        super::literal_set::LiteralSet::new(patterns, false),
                    )),
                };
            }
            if patterns.len() >= 2
                && (common_start_bytes(patterns)
                    || many_start_bytes(patterns)
                    || (patterns.len() >= 4
                        && patterns.len() <= 16
                        && patterns.iter().all(|pattern| pattern.len() >= 3)))
                && let Some(searcher) = aho_corasick::packed::Searcher::new(patterns.iter())
            {
                return Self {
                    matcher: PrefilterMatcher::Packed(Box::new(PackedPrefilter::new(
                        searcher, patterns,
                    ))),
                };
            }
            let ac = built(build_ac(patterns), patterns.len(), "prefilter literals");
            return Self {
                matcher: PrefilterMatcher::Aho(ac),
            };
        }

        // A single folded literal probes its two rarest distinct bytes across
        // the full ASCII-foldable prefix, avoiding CiTeddy's 3-byte prefix
        // collisions and 6-shuffle loop.
        if let [pattern] = patterns {
            let prefix = ascii_folded_prefix(pattern);
            if prefix.len() >= 2 {
                return Self {
                    matcher: PrefilterMatcher::CiSubstring(Box::new(CiSubstring::new(prefix))),
                };
            }
        }
        if let Some(teddy) = ascii_folded_teddy(patterns) {
            return Self {
                matcher: PrefilterMatcher::CiTeddy(Box::new(teddy)),
            };
        }
        if let Some(guarded) = guarded_ascii_folded_teddy(patterns) {
            if !guarded.needs_long_s && !guarded.needs_kelvin {
                return Self {
                    matcher: PrefilterMatcher::CiTeddy(Box::new(guarded.teddy)),
                };
            }
            return Self {
                matcher: PrefilterMatcher::GuardedCiTeddy(Box::new(guarded)),
            };
        }

        // Upper bound on the simple-fold variants a prefix of length `len`
        // produces across all literals, before shared prefixes are merged.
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
        // The distinct variants of every `len`-scalar prefix, if they fit the cap.
        // Literals often share prefixes, so the bound alone would undercount
        // how long a prefix the cap admits.
        let distinct_variants = |len: usize| -> Option<Vec<String>> {
            const MAX_EXPANDED: usize = 4_096;
            if variant_count(len) > MAX_EXPANDED {
                return None;
            }
            let mut variants: Vec<String> = Vec::new();
            for p in patterns {
                let prefix: String = p.chars().take(len).collect();
                expand_case_variants(&prefix, &mut variants);
            }
            variants.sort();
            variants.dedup();
            (!variants.is_empty() && variants.len() <= max_variants).then_some(variants)
        };
        // Use the longest prefix whose variant count still fits the cap, so
        // larger literal sets fall back to shorter (but SIMD-searchable) prefixes
        // instead of dropping to the slow case-insensitive automaton.
        if let Some(variants) = (1..=MAX_PREFIX).rev().find_map(distinct_variants) {
            let refs: Vec<&str> = variants.iter().map(String::as_str).collect();
            let ac = built(build_ac(&refs), refs.len(), "prefilter case variants");
            return Self {
                matcher: PrefilterMatcher::Aho(ac),
            };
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
        let refs: Vec<&str> = variants.iter().map(String::as_str).collect();
        let ac = built(
            build_ac(&refs),
            refs.len(),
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
        let tail = &bytes[from..];
        match &self.matcher {
            PrefilterMatcher::Byte(a) => {
                crate::helpers::simd::memchr(*a, tail).map(|offset| offset + from)
            }
            PrefilterMatcher::Byte2(a, b) => {
                crate::helpers::simd::memchr2(*a, *b, tail).map(|offset| offset + from)
            }
            PrefilterMatcher::Byte3(a, b, c) => {
                crate::helpers::simd::memchr3(*a, *b, *c, tail).map(|offset| offset + from)
            }
            PrefilterMatcher::Aho(ac) => ac.find(tail).map(|m| m.start() + from),
            PrefilterMatcher::Packed(packed) => packed.find(bytes, from),
            PrefilterMatcher::ExactPair(set) => set.find(bytes, from).map(|(start, _)| start),
            PrefilterMatcher::CiTeddy(teddy) => teddy.find(bytes, from).map(|(start, _)| start),
            PrefilterMatcher::GuardedCiTeddy(guarded) => guarded.find(bytes, from),
            PrefilterMatcher::CiSubstring(searcher) => searcher.find(bytes, from),
        }
    }
}

/// A packed searcher together with the literals it searches.
#[derive(Debug)]
struct PackedPrefilter {
    searcher: aho_corasick::packed::Searcher,
    /// Bit `b` is set when some literal starts with byte `b`.
    starts: [u64; 4],
    literals: Box<[Box<[u8]>]>,
}

impl PackedPrefilter {
    fn new(searcher: aho_corasick::packed::Searcher, patterns: &[&str]) -> Self {
        let mut starts = [0u64; 4];
        for pattern in patterns {
            if let Some(&byte) = pattern.as_bytes().first() {
                starts[usize::from(byte >> 6)] |= 1 << (byte & 63);
            }
        }
        Self {
            searcher,
            starts,
            literals: patterns
                .iter()
                .map(|pattern| Box::from(pattern.as_bytes()))
                .collect(),
        }
    }

    /// Requires `from <= bytes.len()`.
    #[inline]
    fn find(&self, bytes: &[u8], from: usize) -> Option<usize> {
        if bytes.len() - from >= self.searcher.minimum_len() {
            return self
                .searcher
                .find_in(bytes, aho_corasick::Span::from(from..bytes.len()))
                .map(|m| m.start());
        }
        // Below its minimum length the searcher hashes every window; a test
        // of the start byte rejects most positions for less.
        (from..bytes.len()).find(|&at| {
            let byte = bytes[at];
            (self.starts[usize::from(byte >> 6)] >> (byte & 63)) & 1 != 0
                && self.literals.iter().any(|literal| {
                    // Literals are short, so a byte loop beats a `bcmp` call.
                    bytes.len() - at >= literal.len()
                        && literal.iter().zip(&bytes[at..]).all(|(a, b)| a == b)
                })
        })
    }
}

/// Whether every literal has at least two bytes and the set starts with at most
/// three distinct bytes, one of them common in text.
///
/// Aho-Corasick searches such a set with `memchr` on the start bytes and then
/// steps its automaton at every hit, so a common start byte costs a call per
/// occurrence. Teddy tests the first bytes together in one vector pass, which
/// skips the start bytes that no literal continues.
fn common_start_bytes(patterns: &[&str]) -> bool {
    const COMMON: u16 = 500;
    let mut starts = [0u8; 3];
    let mut count = 0;
    for pattern in patterns {
        let &[first, _, ..] = pattern.as_bytes() else {
            return false;
        };
        if !starts[..count].contains(&first) {
            if count == starts.len() {
                return false;
            }
            starts[count] = first;
            count += 1;
        }
    }
    starts[..count]
        .iter()
        .any(|&byte| super::substring::substring_probe_frequency(byte) >= COMMON)
}

/// Whether the set has at most 16 literals of two or more bytes that start
/// with more than three distinct bytes.
///
/// Aho-Corasick has no start-byte prefilter for such a set, and it then picks
/// its packed searcher in almost every case. It verifies each packed hit again
/// with its automaton, so the packed searcher alone finds the same starts for
/// less work.
fn many_start_bytes(patterns: &[&str]) -> bool {
    const MAX_PATTERNS: usize = 16;
    if patterns.len() > MAX_PATTERNS || patterns.iter().any(|pattern| pattern.len() < 2) {
        return false;
    }
    let mut seen = [false; 256];
    let mut count = 0;
    for pattern in patterns {
        let first = usize::from(pattern.as_bytes()[0]);
        if !seen[first] {
            seen[first] = true;
            count += 1;
        }
    }
    count > 3
}

/// The longest prefix of `pattern` whose characters fold only to ASCII.
///
/// A prefix stops at the first character whose simple-fold orbit leaves ASCII,
/// such as `k` (Kelvin sign) or `s` (long s). Within it, a case-insensitive match
/// is exactly `eq_ignore_ascii_case`.
fn ascii_folded_prefix(pattern: &str) -> &str {
    let end = pattern
        .char_indices()
        .find(|&(_, c)| !case_variants(c).iter().all(char::is_ascii))
        .map_or(pattern.len(), |(at, _)| at);
    &pattern[..end]
}

/// A [`CiTeddy`] over the ASCII-foldable prefix of every literal, if each is long
/// enough to fingerprint.
///
/// The searcher reports every match start, because each prefix matches as
/// `eq_ignore_ascii_case`. One folded literal replaces the up to `2^4` case
/// variants that the Aho-Corasick path enumerates, which keeps the Teddy
/// buckets selective.
fn ascii_folded_teddy(patterns: &[&str]) -> Option<CiTeddy> {
    let mut prefixes: Vec<&str> = Vec::with_capacity(patterns.len());
    for pattern in patterns {
        let prefix = ascii_folded_prefix(pattern);
        if prefix.len() < CiTeddy::FP {
            return None;
        }
        prefixes.push(prefix);
    }
    // A literal that extends another adds no start the shorter one misses.
    prefixes.sort_unstable_by_key(|prefix| prefix.len());
    let mut kept: Vec<&str> = Vec::with_capacity(prefixes.len());
    for prefix in prefixes {
        let covered = kept.iter().any(|shorter| {
            prefix.as_bytes()[..shorter.len()].eq_ignore_ascii_case(shorter.as_bytes())
        });
        if !covered {
            kept.push(prefix);
        }
    }
    CiTeddy::new(&kept)
}

/// A [`CiTeddy`] over all ASCII literals (including 2-byte literals and literals
/// containing `'s'`/`'S'` or `'k'`/`'K'`), paired with flags reporting which
/// exceptional non-ASCII Unicode fold characters must be guarded against.
fn guarded_ascii_folded_teddy(patterns: &[&str]) -> Option<GuardedCiTeddy> {
    if patterns.len() < 2 || !patterns.iter().all(|p| p.is_ascii() && p.len() >= 2) {
        return None;
    }
    let mut needs_long_s = false;
    let mut needs_kelvin = false;
    let mut leading_ascii = 0u128;
    let mut leading_long_s = false;
    let mut leading_kelvin = false;
    let mut max_lit_len = 0usize;
    let mut sorted: Vec<&str> = patterns.to_vec();
    sorted.sort_unstable_by_key(|p| p.len());
    let mut kept: Vec<&str> = Vec::with_capacity(sorted.len());
    for pattern in sorted {
        let covered = kept.iter().any(|shorter| {
            pattern.as_bytes()[..shorter.len()].eq_ignore_ascii_case(shorter.as_bytes())
        });
        if covered {
            continue;
        }
        for (idx, c) in pattern.chars().enumerate() {
            for v in case_variants(c) {
                if v.is_ascii() {
                    if idx == 0 {
                        leading_ascii |= 1u128 << (v as u8);
                    }
                    continue;
                }
                match v {
                    '\u{017F}' => {
                        needs_long_s = true;
                        if idx == 0 {
                            leading_long_s = true;
                        }
                    }
                    '\u{212A}' => {
                        needs_kelvin = true;
                        if idx == 0 {
                            leading_kelvin = true;
                        }
                    }
                    _ => return None,
                }
            }
        }
        max_lit_len = max_lit_len.max(pattern.len());
        kept.push(pattern);
    }
    let teddy = CiTeddy::new_ci_prefilter(&kept)?;
    Some(GuardedCiTeddy {
        teddy,
        needs_long_s,
        needs_kelvin,
        leading_ascii,
        leading_long_s,
        leading_kelvin,
        max_lit_len,
    })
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

pub use super::aho_literal_set::AhoLiteralSet;
pub use super::folded_prefilter::FoldedPrefilter;
pub use super::partitioned_candidate_set::PartitionedCandidateSet;

#[cfg(test)]
mod tests {
    use super::{Prefilter, PrefilterMatcher, built, case_variants, expand_case_variants};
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

    /// A common start byte selects Teddy, which must still report every start
    /// from every offset, including in haystacks longer than one vector.
    #[test]
    fn common_start_byte_sets_report_every_start() {
        let patterns: &[&str] = &["0x", "0X", "0b", "0B", "0o", "0O"];
        let prefilter = Prefilter::new(patterns, false);
        assert!(matches!(prefilter.matcher, PrefilterMatcher::Packed(_)));
        let mut long = "00 01 0".repeat(30);
        long.insert_str(97, "0b");
        long.push_str("0O");
        for haystack in ["", "0", "0x", "000X", "a0o0b", long.as_str()] {
            let bytes = haystack.as_bytes();
            for from in 0..=bytes.len() + 1 {
                let expected = (from..bytes.len()).find(|&start| {
                    patterns
                        .iter()
                        .any(|pattern| bytes[start..].starts_with(pattern.as_bytes()))
                });
                assert_eq!(
                    prefilter.find(bytes, from),
                    expected,
                    "{haystack:?} from {from}"
                );
            }
        }
        let rare = Prefilter::new(&["@a", "@b", "@c"], false);
        assert!(matches!(rare.matcher, PrefilterMatcher::Aho(_)));
    }

    /// A set with many start bytes selects Teddy directly, which must report
    /// the leftmost start, including in haystacks shorter than one vector.
    #[test]
    fn many_start_byte_sets_report_every_start() {
        let patterns: &[&str] = &["sk-", "api-key-", "AIza", "ghp_", "hf_", "eyJ", "Bearer"];
        let prefilter = Prefilter::new(patterns, false);
        assert!(matches!(prefilter.matcher, PrefilterMatcher::Packed(_)));
        let mut long = "sk_ api_ AIz hf ey ".repeat(20);
        long.insert_str(150, "ghp_");
        long.push_str("Bearer");
        for haystack in ["", "s", "sk-", "xxhf_", "eyJsk-", long.as_str()] {
            let bytes = haystack.as_bytes();
            for from in 0..=bytes.len() + 1 {
                let expected = (from..bytes.len()).find(|&start| {
                    patterns
                        .iter()
                        .any(|pattern| bytes[start..].starts_with(pattern.as_bytes()))
                });
                assert_eq!(
                    prefilter.find(bytes, from),
                    expected,
                    "{haystack:?} from {from}"
                );
            }
        }
        let short = Prefilter::new(&["a", "bc", "de", "fg"], false);
        assert!(matches!(short.matcher, PrefilterMatcher::Aho(_)));
    }

    /// A literal that another one starts adds no candidate, so dropping it
    /// must not lose a start, including where only the longer one occurs.
    #[test]
    fn prefilter_reports_starts_of_implied_and_one_byte_literals() {
        let sets: [&[&str]; 5] = [
            &["Partita", "P", "C"],
            &["ab", "abc", "a"],
            &["x"],
            &["CIF", "NIF"],
            &["xyz", "xy", "q", "r"],
        ];
        for patterns in sets {
            let prefilter = Prefilter::new(patterns, false);
            for haystack in ["", "zzPartita", "uuCabc", "abc", "NIF CIF", "..xyzq", "rrr"] {
                let bytes = haystack.as_bytes();
                for from in 0..=bytes.len() + 1 {
                    let expected = (from..bytes.len()).find(|&start| {
                        patterns
                            .iter()
                            .any(|pattern| bytes[start..].starts_with(pattern.as_bytes()))
                    });
                    assert_eq!(
                        prefilter.find(bytes, from),
                        expected,
                        "{patterns:?} in {haystack:?} from {from}"
                    );
                }
            }
        }
    }

    #[test]
    fn prefilter_ci_find() {
        let p = Prefilter::new(&["foo", "bar"], true);
        assert_eq!(p.find(b"--FOO", 0), Some(2));
        assert_eq!(p.find(b"--BaR", 0), Some(2));
        assert_eq!(p.find(b"nope", 0), None);
    }

    /// The folded ASCII searcher must stop each literal before a letter whose fold
    /// orbit leaves ASCII, or it misses the long s and the Kelvin sign.
    #[test]
    fn ci_prefilter_finds_non_ascii_fold_partners() {
        let p = Prefilter::new(&["rate", "too many requests", "429", "brisk"], true);
        assert_eq!(p.find(b"--RaTe", 0), Some(2));
        assert_eq!(p.find("--TOO MANY REQUE\u{17F}TS".as_bytes(), 0), Some(2));
        assert_eq!(p.find("--BRIS\u{212A}".as_bytes(), 0), Some(2));
        assert_eq!(p.find(b"rat 42 too", 0), None);

        let p = Prefilter::new(&["kelvin", "rate"], true);
        assert_eq!(p.find("--\u{212A}ELVIN".as_bytes(), 0), Some(2));
    }

    #[test]
    fn guarded_ci_teddy_handles_two_byte_shared_buckets_and_non_ascii_folds() {
        let two_byte: &[&str] = &["in", "on", "to", "at", "by", "of", "as", "is", "sk", "ke"];
        let p2 = Prefilter::new(two_byte, true);
        assert!(matches!(p2.matcher, PrefilterMatcher::GuardedCiTeddy(_)));
        let long_miss = "qqqqzzzzwwwwrrrr".repeat(32);
        assert_eq!(p2.find(long_miss.as_bytes(), 0), None);
        let mut with_hit = long_miss.clone();
        with_hit.push_str("Ke");
        assert_eq!(p2.find(with_hit.as_bytes(), 0), Some(long_miss.len()));
        let mut with_long_s = long_miss.clone();
        with_long_s.push_str("a\u{17F}");
        assert_eq!(p2.find(with_long_s.as_bytes(), 0), Some(long_miss.len()));
        let mut with_kelvin = long_miss.clone();
        with_kelvin.push_str("\u{212A}e");
        assert_eq!(p2.find(with_kelvin.as_bytes(), 0), Some(long_miss.len()));

        let wide: &[&str] = &[
            "select", "insert", "update", "delete", "create", "drop", "alter", "table", "where",
            "from", "join", "union", "order", "group", "having", "limit",
        ];
        let p3 = Prefilter::new(wide, true);
        assert!(matches!(p3.matcher, PrefilterMatcher::GuardedCiTeddy(_)));
        assert_eq!(p3.find(long_miss.as_bytes(), 0), None);
        for &pat in wide {
            let mut hay = long_miss.clone();
            hay.push_str(&pat.to_ascii_uppercase());
            assert_eq!(p3.find(hay.as_bytes(), 0), Some(long_miss.len()), "{pat}");
        }
        let mut with_long_s_lead = "qqqqzzzz".repeat(64);
        with_long_s_lead.push_str("\u{17F}ELECT");
        assert_eq!(p3.find(with_long_s_lead.as_bytes(), 0), Some(512));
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
            assert_eq!(t.len(), 5, "{t:?} was re-encoded");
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
    fn ci_prefilter_merges_shared_prefixes_before_capping_variants() {
        // Counted per literal, two-scalar prefixes exceed the cap; merged, they
        // fit, so a lone shared first letter is not a candidate.
        let p = Prefilter::new(
            &[
                "password", "passwd", "pwd", "secret", "token", "apikey", "api_key", "dbcred",
            ],
            true,
        );
        assert_eq!(p.find(b"aaaa pppp dddd", 0), None);
        assert_eq!(p.find(b"aa xAPIKEY", 0), Some(4));
        assert_eq!(p.find("x\u{17F}ecret".as_bytes(), 0), Some(1));
    }

    #[test]
    fn a_short_ascii_folding_prefix_finds_every_case_variant() {
        // `s` also folds to U+017F, so only `ye` folds to ASCII alone.
        let prefilter = Prefilter::new(&["yeSterday"], true);
        assert!(matches!(
            prefilter.matcher,
            PrefilterMatcher::CiSubstring(_)
        ));
        let text = "lazy dogs, YEsterday and ye\u{17F}terday";
        let starts: Vec<usize> =
            core::iter::successors(prefilter.find(text.as_bytes(), 0), |&at| {
                prefilter.find(text.as_bytes(), at + 1)
            })
            .collect();
        assert_eq!(starts, alloc::vec![11, 25]);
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

    #[test]
    #[should_panic(expected = "3 prefilter literals failed to build: injected exact failure")]
    fn constructor_propagates_exact_builder_failure() {
        let _ = Prefilter::new_with_builder(&["@a", "@b", "@c"], false, |_| {
            Err("injected exact failure")
        });
    }

    #[test]
    #[should_panic(expected = "prefilter case variants failed to build: injected ci failure")]
    fn constructor_propagates_ci_variant_builder_failure() {
        let _ =
            Prefilter::new_with_builder(&["αβ", "γδ"], true, |_| Err("injected ci failure"));
    }

    #[test]
    #[should_panic(
        expected = "0 prefilter leading case variants failed to build: injected empty failure"
    )]
    fn constructor_propagates_leading_variant_builder_failure() {
        let _ = Prefilter::new_with_builder(&[], true, |_| Err("injected empty failure"));
    }
}
