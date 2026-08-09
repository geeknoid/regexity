use core::str;

use super::CiLiteralSet;
use super::literal_set::LiteralSet;
use super::prefilter::{Prefilter, case_variants};
use crate::helpers::search::{advance_index, forward_candidate};
use crate::helpers::unicode::decode_char;
use crate::helpers::{CiTeddy, RangeScanner};
use alloc::boxed::Box;
use alloc::string::{String, ToString};
use alloc::{vec, vec::Vec};
use core::iter;

/// Count folded literals sharing an invariant ASCII punctuation probe.
#[doc(hidden)]
/// Compare `literal` with `bytes` at `start` up to ASCII case: `Ok(end)` on a
/// match, `Err(false)` when no Unicode simple fold matches either, and
/// `Err(true)` when only a scalar-by-scalar fold compare can decide.
///
/// Before the first byte that differs, both sides hold the same scalars up to
/// ASCII case, at the same offsets. If that byte is ASCII on both sides, it
/// starts a scalar on both, and two ASCII scalars fold together only up to
/// ASCII case. If the haystack ends first, it ends inside the literal.
#[inline]
fn ascii_folded_end(bytes: &[u8], start: usize, literal: &[u8]) -> Result<usize, bool> {
    let rest = bytes.get(start..).unwrap_or_default();
    match rest
        .iter()
        .zip(literal)
        .position(|(byte, expected)| !byte.eq_ignore_ascii_case(expected))
    {
        Some(index) => Err(!rest[index].is_ascii() || !literal[index].is_ascii()),
        None => (rest.len() >= literal.len())
            .then_some(start + literal.len())
            .ok_or(false),
    }
}

#[inline(never)]
#[must_use]
pub fn count_folded_punctuated_literals(
    bytes: &[u8],
    probe: u8,
    probe_offset: usize,
    literals: &[&str],
) -> usize {
    fn folded_end(bytes: &[u8], start: usize, literal: &str) -> Option<usize> {
        match ascii_folded_end(bytes, start, literal.as_bytes()) {
            Ok(end) => return Some(end),
            Err(false) => return None,
            Err(true) => {}
        }
        let mut at = start;
        for expected in literal.chars() {
            if at >= bytes.len() {
                return None;
            }
            let (actual, width) = decode_char(bytes, at);
            if !crate::helpers::backref::eq_ignore_case(actual, expected) {
                return None;
            }
            at += width;
        }
        Some(at)
    }

    let mut count = 0usize;
    let mut from = 0usize;
    while let Some(relative) = crate::helpers::simd::memchr(probe, &bytes[from..]) {
        let candidate = from + relative;
        let mut start = candidate;
        for _ in 0..probe_offset {
            if start == 0 {
                break;
            }
            start = crate::helpers::unicode::prev_char_boundary(bytes, start);
        }
        let matched = (start >= from)
            .then(|| {
                literals
                    .iter()
                    .find_map(|literal| folded_end(bytes, start, literal))
            })
            .flatten();
        if let Some(end) = matched {
            count += 1;
            from = end;
        } else {
            from = candidate + 1;
        }
    }
    count
}

#[derive(Debug)]
enum FoldedFastSet {
    Teddy(CiTeddy),
    PrefixCount {
        teddy: CiTeddy,
        literals: CiLiteralSet,
    },
    Adaptive {
        teddy: CiTeddy,
        literals: CiLiteralSet,
    },
    AdaptiveTeddies {
        teddies: Vec<CiTeddy>,
        literals: CiLiteralSet,
    },
    Teddies(Vec<CiTeddy>),
    Hybrid {
        teddy: CiTeddy,
        probes: FoldedProbeSet,
    },
    Literals(CiLiteralSet),
}

#[derive(Clone, Copy, Debug)]
enum CommonByteProbe {
    Single(u8),
    AsciiLetterPair(u8, u8),
}

/// Unicode-simple-fold literal matching with an ASCII-specialized fast path.
#[expect(
    clippy::struct_excessive_bools,
    reason = "precomputed folded-literal fast-path flags avoid recomputing pattern properties per search"
)]
#[derive(Debug)]
pub struct CiFoldedLiteralSet {
    fast: FoldedFastSet,
    prefilter: Prefilter,
    literals: Vec<Box<[u8]>>,
    requires_unicode: bool,
    has_unicode_variant: bool,
    unicode: Option<LiteralSet>,
    rare: Option<FoldedRare>,
    rare_complete: bool,
    candidate_scanner: Option<FoldedCandidateScanner>,
    fallback_scanner: Option<FoldedCandidateScanner>,
    candidate_offset: usize,
    candidate_second_mask: u128,
    expanded: Option<aho_corasick::AhoCorasick>,
    unicode_start: Option<LiteralSet>,
    patterns_ascii: bool,
    closed: Option<ClosedTeddy>,
    common_probe: Option<CommonByteProbe>,
    /// The fewest characters in a pattern. Each character is at least one
    /// byte in any spelling, so a shorter haystack holds no match.
    min_len: usize,
}

/// A ci-Teddy over every pattern and each spelling of it that swaps ASCII
/// letters for their non-ASCII fold partners, such as `K` for the Kelvin sign.
///
/// Its case-insensitive match is the Unicode simple-fold match of the ASCII
/// patterns, so one scan replaces the fast scan and the rare-scalar scan.
#[derive(Debug)]
struct ClosedTeddy {
    teddy: CiTeddy,
    /// The pattern of each Teddy literal. Spellings of one pattern are adjacent
    /// and in pattern order, so the lowest literal is the leftmost-first pattern.
    patterns: Box<[usize]>,
}

impl ClosedTeddy {
    fn new(patterns: &[&str], fast: &CiTeddy) -> Option<Self> {
        const MAX_SPELLINGS: usize = 32;
        let mut spellings = Vec::<String>::new();
        let mut owners = Vec::<usize>::new();
        for (index, pattern) in patterns.iter().enumerate() {
            let mut values = vec![String::new()];
            for character in pattern.chars() {
                let mut choices = vec![character];
                choices.extend(
                    case_variants(character)
                        .into_iter()
                        .filter(|variant| !variant.is_ascii()),
                );
                if spellings.len() + values.len() * choices.len() > MAX_SPELLINGS {
                    return None;
                }
                values = values
                    .iter()
                    .flat_map(|prefix| {
                        choices.iter().map(move |choice| {
                            let mut value = prefix.clone();
                            value.push(*choice);
                            value
                        })
                    })
                    .collect();
            }
            owners.extend(iter::repeat_n(index, values.len()));
            spellings.extend(values);
        }
        let references = spellings.iter().map(String::as_str).collect::<Vec<_>>();
        let teddy = CiTeddy::new(&references)?;
        // A rare-byte probe hops over ASCII text faster than any Teddy scan.
        if fast.probes_rare_bytes() && !teddy.probes_rare_bytes() {
            return None;
        }
        Some(Self {
            teddy,
            patterns: owners.into_boxed_slice(),
        })
    }

    #[inline]
    fn find_pattern(&self, bytes: &[u8], from: usize) -> Option<(usize, usize, usize)> {
        self.teddy
            .find_pattern(bytes, from)
            .map(|(start, end, literal)| (start, end, self.patterns[literal]))
    }
}

#[derive(Debug)]
struct FoldedRare {
    finder: LiteralSet,
    offsets: Vec<Box<[usize]>>,
    max_prefix_bytes: usize,
}

#[derive(Debug)]
#[doc(hidden)]
pub(super) struct FoldedProbeSet {
    scanner: RangeScanner,
    max_offset: usize,
}

#[derive(Debug)]
enum FoldedCandidateScanner {
    One(u8),
    Two([u8; 2]),
    Three([u8; 3]),
    Range(RangeScanner),
}

impl FoldedProbeSet {
    fn byte_weight(byte: u8) -> u16 {
        match byte.to_ascii_lowercase() {
            b'a' | b'b' | b'0' | b'1' | b'_' | b'-' | b' ' => 2_000,
            b'e' | b't' | b'o' | b'i' | b'n' | b's' | b'h' | b'r' => 1_000,
            b'c' | b'u' | b'm' | b'w' | b'd' | b'l' => 500,
            b'f' | b'g' | b'y' | b'p' => 200,
            b'v' | b'k' => 100,
            b'j' | b'x' | b'q' | b'z' => 10,
            b'2'..=b'9' => 100,
            _ => 20,
        }
    }

    fn new(patterns: &[&str]) -> Option<Self> {
        let normalized = patterns
            .iter()
            .map(|pattern| {
                pattern.is_ascii().then(|| {
                    pattern
                        .bytes()
                        .map(|byte| byte.to_ascii_lowercase())
                        .collect()
                })
            })
            .collect::<Option<Vec<Vec<u8>>>>()?;
        let mut uncovered = vec![true; patterns.len()];
        let mut selected = Vec::new();
        while uncovered.iter().any(|value| *value) {
            let byte = (0u8..=127)
                .filter(|byte| Self::byte_weight(*byte) < 1_000)
                .filter(|byte| {
                    case_variants(*byte as char)
                        .into_iter()
                        .all(|variant| variant.is_ascii())
                })
                .filter_map(|byte| {
                    let coverage = normalized
                        .iter()
                        .zip(&uncovered)
                        .filter(|(pattern, uncovered)| **uncovered && pattern.contains(&byte))
                        .count();
                    (coverage != 0).then_some((
                        coverage
                            .saturating_mul(100)
                            .saturating_sub(usize::from(Self::byte_weight(byte)) / 5),
                        coverage,
                        byte,
                    ))
                })
                .max()
                .map(|(_, _, byte)| byte)?;
            selected.push(byte);
            for (pattern, uncovered) in normalized.iter().zip(&mut uncovered) {
                if pattern.contains(&byte) {
                    *uncovered = false;
                }
            }
        }
        let mut values = Vec::with_capacity(selected.len() * 2);
        for byte in selected {
            values.push(byte);
            if byte.is_ascii_lowercase() {
                values.push(byte.to_ascii_uppercase());
            }
        }
        values.sort_unstable();
        values.dedup();
        let ranges = values
            .into_iter()
            .map(|byte| (byte, byte))
            .collect::<Vec<_>>();
        let max_offset = patterns
            .iter()
            .map(|pattern| pattern.len().saturating_sub(1))
            .max()
            .unwrap_or(0);
        Some(Self {
            scanner: RangeScanner::new(&ranges, false),
            max_offset,
        })
    }

    fn find_pattern(
        &self,
        bytes: &[u8],
        from: usize,
    ) -> Result<Option<(usize, usize, usize)>, usize> {
        if let Some(at) = self.scanner.find(bytes, from) {
            Err(at.saturating_sub(self.max_offset).max(from))
        } else {
            Ok(None)
        }
    }
}

impl FoldedCandidateScanner {
    #[inline]
    fn find(&self, bytes: &[u8], from: usize) -> Option<usize> {
        let haystack = bytes.get(from..)?;
        let relative = match self {
            Self::One(byte) => crate::helpers::simd::memchr(*byte, haystack),
            Self::Two([first, second]) => crate::helpers::simd::memchr2(*first, *second, haystack),
            Self::Three([first, second, third]) => {
                crate::helpers::simd::memchr3(*first, *second, *third, haystack)
            }
            Self::Range(scanner) => return scanner.find(bytes, from),
        };
        relative.map(|at| from + at)
    }

    fn is_dense(&self, bytes: &[u8]) -> bool {
        let sample_end = bytes.len().min(512);
        let mut from = 0usize;
        for _ in 0..8 {
            let Some(candidate) = self.find(&bytes[..sample_end], from) else {
                return false;
            };
            from = candidate + 1;
        }
        true
    }
}

/// Count folded bare variants that share a fixed punctuation suffix.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_folded_bare_suffix_literals(
    bytes: &[u8],
    suffix: &[u8],
    bare_literals: &[&str],
) -> usize {
    fn folded_prefix_matches(bytes: &[u8], end: usize, prefix: &str) -> bool {
        if end >= prefix.len() {
            let window = &bytes[end - prefix.len()..end];
            if window.eq_ignore_ascii_case(prefix.as_bytes()) {
                return true;
            }
            if prefix.is_ascii() && window.is_ascii() {
                return false;
            }
        }
        let mut at = end;
        for expected in prefix.chars().rev() {
            if at == 0 {
                return false;
            }
            let previous = crate::helpers::prev_char_boundary(bytes, at);
            let (actual, _) = crate::helpers::decode_char(bytes, previous);
            if !crate::helpers::backref::eq_ignore_case(actual, expected) {
                return false;
            }
            at = previous;
        }
        true
    }

    let Some((&lead, suffix_tail)) = suffix.split_first() else {
        return 0;
    };
    let mut count = 0;
    let mut from = 0;
    while let Some(relative) = crate::helpers::simd::memchr(lead, &bytes[from..]) {
        let suffix_start = from + relative;
        let suffix_end = suffix_start + suffix.len();
        let tail = bytes.get(suffix_start + 1..suffix_end);
        if tail.is_none_or(|tail| tail.iter().zip(suffix_tail).any(|(a, b)| a != b)) {
            from = suffix_start + 1;
            continue;
        }
        let before = suffix_start.checked_sub(1).map(|at| bytes[at]);
        let matched = bare_literals.iter().any(|literal| {
            let Some(prefix) = literal.get(..literal.len() - suffix.len()) else {
                return false;
            };
            // Two ASCII characters fold together only as ASCII case variants,
            // so a differing ASCII final pair rules the literal out cheaply.
            if let (Some(before), Some(&last)) = (before, prefix.as_bytes().last())
                && before.is_ascii()
                && last.is_ascii()
                && !before.eq_ignore_ascii_case(&last)
            {
                return false;
            }
            folded_prefix_matches(bytes, suffix_start, prefix)
        });
        if matched {
            count += 1;
            from = suffix_end;
        } else {
            from = suffix_start + 1;
        }
    }
    count
}

impl CiFoldedLiteralSet {
    pub(crate) fn prefers_word_run_windows(&self) -> bool {
        matches!(&self.fast, FoldedFastSet::Literals(_))
    }

    /// Build a folded set, using ci-Teddy for small ASCII sets or when preferred.
    #[must_use]
    pub fn new(patterns: &[&str], prefer_teddy: bool) -> Self {
        Self::new_with_fallback(patterns, patterns, prefer_teddy)
    }

    /// Build a folded set with one fixed three-byte ci-Teddy stream.
    #[doc(hidden)]
    #[must_use]
    pub fn new_stable_teddy(patterns: &[&str]) -> Self {
        Self::new_inner(patterns, patterns, true, true)
    }

    /// Build a folded set with a separately expanded stable fallback.
    #[doc(hidden)]
    #[must_use]
    pub fn new_with_fallback(
        patterns: &[&str],
        fallback_patterns: &[&str],
        prefer_teddy: bool,
    ) -> Self {
        Self::new_inner(patterns, fallback_patterns, prefer_teddy, false)
    }

    #[expect(
        clippy::too_many_lines,
        reason = "one lowering or scanner keeps its mutually dependent grammar branches together"
    )]
    fn new_inner(
        patterns: &[&str],
        fallback_patterns: &[&str],
        prefer_teddy: bool,
        stable_teddy: bool,
    ) -> Self {
        const MAX_UNICODE_VARIANTS: usize = 32;

        let small_ascii = patterns.len() <= CiTeddy::MAX_LITS
            && patterns.iter().all(|pattern| pattern.is_ascii());
        let fast = if CiLiteralSet::common_prefix(patterns).is_some() && !stable_teddy {
            let literals = CiLiteralSet::new(patterns);
            if let Some(teddy) = CiTeddy::new(patterns) {
                FoldedFastSet::PrefixCount { teddy, literals }
            } else {
                FoldedFastSet::Literals(literals)
            }
        } else if stable_teddy {
            FoldedFastSet::Teddy(
                CiTeddy::new(patterns).expect("stable three-byte ci-teddy buildable"),
            )
        } else if (prefer_teddy || small_ascii)
            && let Some(teddy) = CiTeddy::new(patterns)
        {
            if patterns.len() > CiTeddy::MAX_LITS {
                FoldedFastSet::Adaptive {
                    teddy,
                    literals: CiLiteralSet::new(fallback_patterns),
                }
            } else if let Some(probes) = FoldedProbeSet::new(patterns) {
                FoldedFastSet::Hybrid { teddy, probes }
            } else {
                FoldedFastSet::Teddy(teddy)
            }
        } else if prefer_teddy {
            let teddies = patterns
                .chunks(CiTeddy::MAX_LITS)
                .map(|chunk| CiTeddy::new(chunk).expect("ci-teddy chunk buildable"))
                .collect();
            if patterns.len() > CiTeddy::MAX_LITS {
                FoldedFastSet::AdaptiveTeddies {
                    teddies,
                    literals: CiLiteralSet::new(fallback_patterns),
                }
            } else {
                FoldedFastSet::Teddies(teddies)
            }
        } else {
            FoldedFastSet::Literals(CiLiteralSet::new(patterns))
        };
        let mut variants = Vec::new();
        let mut complete = true;
        for pattern in patterns {
            let mut expanded = vec![String::new()];
            for character in pattern.chars() {
                let orbit = case_variants(character);
                if expanded.len().saturating_mul(orbit.len()) > MAX_UNICODE_VARIANTS {
                    complete = false;
                    break;
                }
                let mut next = Vec::with_capacity(expanded.len() * orbit.len());
                for prefix in &expanded {
                    for variant in &orbit {
                        let mut value = prefix.clone();
                        value.push(*variant);
                        next.push(value);
                    }
                }
                expanded = next;
            }
            if !complete || variants.len().saturating_add(expanded.len()) > MAX_UNICODE_VARIANTS {
                complete = false;
                break;
            }
            for variant in expanded {
                if !variants.contains(&variant) {
                    variants.push(variant);
                }
            }
        }
        let unicode = complete.then(|| {
            let references = variants.iter().map(String::as_str).collect::<Vec<_>>();
            LiteralSet::new(&references, false)
        });
        let total_characters: usize = patterns.iter().map(|pattern| pattern.chars().count()).sum();
        let has_unicode_variant = patterns.iter().any(|pattern| {
            pattern.chars().any(|character| {
                case_variants(character)
                    .iter()
                    .any(|variant| !variant.is_ascii())
            })
        });
        let mut rare_values = Vec::<String>::new();
        let mut rare_offsets = Vec::<Vec<usize>>::new();
        let mut rare_overflow = false;
        if patterns.len() <= 32 && total_characters <= 512 {
            for pattern in patterns {
                for (offset, character) in pattern.chars().enumerate() {
                    for variant in case_variants(character) {
                        if variant.is_ascii() {
                            continue;
                        }
                        let value = variant.to_string();
                        if let Some(index) =
                            rare_values.iter().position(|existing| *existing == value)
                        {
                            if !rare_offsets[index].contains(&offset) {
                                rare_offsets[index].push(offset);
                            }
                        } else if rare_values.len() < MAX_UNICODE_VARIANTS {
                            rare_values.push(value);
                            rare_offsets.push(vec![offset]);
                        } else {
                            rare_values.clear();
                            rare_offsets.clear();
                            rare_overflow = true;
                            break;
                        }
                    }
                    if rare_overflow {
                        break;
                    }
                }
                if rare_overflow {
                    break;
                }
            }
        }
        let rare_complete = !has_unicode_variant || !rare_overflow && !rare_values.is_empty();
        let rare = (!rare_values.is_empty()).then(|| {
            let references = rare_values.iter().map(String::as_str).collect::<Vec<_>>();
            FoldedRare {
                finder: LiteralSet::new(&references, false),
                offsets: rare_offsets
                    .into_iter()
                    .map(Vec::into_boxed_slice)
                    .collect(),
                max_prefix_bytes: patterns
                    .iter()
                    .map(|pattern| pattern.len())
                    .max()
                    .unwrap_or(0),
            }
        });
        let mut first_orbits = Vec::<Vec<char>>::new();
        for pattern in patterns {
            let Some(first) = pattern.chars().next() else {
                continue;
            };
            let mut orbit = case_variants(first);
            orbit.sort_unstable();
            if !first_orbits.contains(&orbit) {
                first_orbits.push(orbit);
            }
        }
        let leading_scanner = (rare_complete
            && first_orbits.len() <= 2
            && first_orbits.iter().flatten().all(char::is_ascii))
        .then(|| {
            let mut bytes = first_orbits
                .iter()
                .flatten()
                .map(|character| *character as u8)
                .collect::<Vec<_>>();
            bytes.sort_unstable();
            bytes.dedup();
            let mut ranges: Vec<(u8, u8)> = Vec::new();
            for byte in bytes {
                if let Some((_, end)) = ranges.last_mut()
                    && end.saturating_add(1) == byte
                {
                    *end = byte;
                } else {
                    ranges.push((byte, byte));
                }
            }
            match ranges.as_slice() {
                [(byte, same)] if byte == same => FoldedCandidateScanner::One(*byte),
                [(first, first_same), (second, second_same)]
                    if first == first_same && second == second_same =>
                {
                    FoldedCandidateScanner::Two([*first, *second])
                }
                [
                    (first, first_same),
                    (second, second_same),
                    (third, third_same),
                ] if first == first_same && second == second_same && third == third_same => {
                    FoldedCandidateScanner::Three([*first, *second, *third])
                }
                _ => FoldedCandidateScanner::Range(RangeScanner::new(&ranges, false)),
            }
        });
        let fixed_probe = patterns.first().and_then(|first| {
            first.chars().enumerate().find_map(|(offset, character)| {
                (character.is_ascii_punctuation()
                    && patterns
                        .iter()
                        .all(|pattern| pattern.chars().nth(offset) == Some(character)))
                .then_some((character as u8, offset))
            })
        });
        let (candidate_scanner, fallback_scanner, candidate_offset) =
            if let Some((byte, offset)) = fixed_probe {
                (
                    Some(FoldedCandidateScanner::One(byte)),
                    leading_scanner,
                    offset,
                )
            } else {
                (leading_scanner, None, 0)
            };
        let candidate_second_mask = if candidate_offset == 0 && fixed_probe.is_some() {
            patterns.iter().try_fold(0u128, |mask, pattern| {
                let character = pattern.chars().nth(1)?;
                let variants = case_variants(character);
                variants.into_iter().try_fold(mask, |mask, variant| {
                    variant.is_ascii().then(|| mask | (1u128 << variant as u32))
                })
            })
        } else {
            None
        }
        .unwrap_or(0);
        let expanded = (rare_complete
            && first_orbits.len() == 2
            && patterns.iter().all(|pattern| pattern.is_ascii()))
        .then(|| {
            let mut expanded = Vec::<String>::new();
            for pattern in patterns {
                let mut values = vec![String::new()];
                for character in pattern.chars() {
                    let mut choices = vec![character];
                    choices.extend(
                        case_variants(character)
                            .into_iter()
                            .filter(|variant| !variant.is_ascii()),
                    );
                    let mut next = Vec::new();
                    for prefix in &values {
                        for choice in &choices {
                            let mut value = prefix.clone();
                            value.push(*choice);
                            next.push(value);
                        }
                    }
                    if next.len() > 32 {
                        return None;
                    }
                    values = next;
                }
                if expanded.len().saturating_add(values.len()) > 32 {
                    return None;
                }
                expanded.extend(values);
            }
            aho_corasick::AhoCorasick::builder()
                .ascii_case_insensitive(true)
                .match_kind(aho_corasick::MatchKind::LeftmostFirst)
                .build(expanded)
                .ok()
        })
        .flatten();
        let unicode_start = patterns
            .first()
            .filter(|_| patterns.len() == 1)
            .and_then(|pattern| pattern.chars().next())
            .filter(|character| !character.is_ascii())
            .and_then(|character| {
                let variants = case_variants(character)
                    .into_iter()
                    .map(|variant| variant.to_string())
                    .collect::<Vec<_>>();
                (variants.len() <= 8).then(|| {
                    let references = variants.iter().map(String::as_str).collect::<Vec<_>>();
                    LiteralSet::new(&references, false)
                })
            });
        let patterns_ascii = patterns.iter().all(|pattern| pattern.is_ascii());
        let closed = match &fast {
            FoldedFastSet::Teddy(teddy)
                if patterns_ascii && has_unicode_variant && rare_complete =>
            {
                ClosedTeddy::new(patterns, teddy)
            }
            _ => None,
        };
        let common_probe = if patterns_ascii
            && !patterns.is_empty()
            && fallback_patterns.iter().all(|p| p.is_ascii())
        {
            let mut single: Option<u8> = None;
            let mut pair: Option<(u8, u8)> = None;
            let first = patterns[0].as_bytes();
            let rank = |b: u8| -> u8 {
                match b {
                    b' ' | b'e' | b't' | b'a' | b'o' | b'i' | b'n' | b's' | b'r' => 64,
                    b'a'..=b'z' => 32,
                    b'0'..=b'9' => 16,
                    b'.' | b',' | b'-' | b'/' => 8,
                    _ => 2,
                }
            };
            for &b in first {
                if b.is_ascii_alphabetic() {
                    let lo = b.to_ascii_lowercase();
                    let hi = b.to_ascii_uppercase();
                    let ascii_only_fold = case_variants(lo as char)
                        .into_iter()
                        .all(|variant| variant.is_ascii());
                    if ascii_only_fold
                        && patterns
                            .iter()
                            .chain(fallback_patterns)
                            .all(|p| p.as_bytes().iter().any(|&c| c == lo || c == hi))
                        && pair.is_none_or(|(cur, _)| rank(lo) < rank(cur))
                    {
                        pair = Some((lo, hi));
                    }
                } else if patterns
                    .iter()
                    .chain(fallback_patterns)
                    .all(|p| p.as_bytes().contains(&b))
                    && single.is_none_or(|cur| rank(b) < rank(cur))
                {
                    single = Some(b);
                }
            }
            single
                .map(CommonByteProbe::Single)
                .or_else(|| pair.map(|(lo, hi)| CommonByteProbe::AsciiLetterPair(lo, hi)))
        } else {
            None
        };
        Self {
            fast,
            prefilter: Prefilter::new(patterns, true),
            literals: patterns
                .iter()
                .map(|pattern| pattern.as_bytes().to_vec().into_boxed_slice())
                .collect(),
            requires_unicode: patterns.iter().any(|pattern| !pattern.is_ascii()),
            has_unicode_variant,
            unicode,
            rare,
            rare_complete,
            candidate_scanner,
            fallback_scanner,
            candidate_offset,
            candidate_second_mask,
            expanded,
            unicode_start,
            patterns_ascii,
            closed,
            common_probe,
            min_len: patterns
                .iter()
                .chain(fallback_patterns)
                .map(|pattern| pattern.chars().count())
                .min()
                .unwrap_or(0),
        }
    }

    #[inline]
    fn fast_find(&self, bytes: &[u8], from: usize) -> Option<(usize, usize)> {
        self.fast_find_pattern(bytes, from)
            .map(|(start, end, _)| (start, end))
    }

    /// Whether the next eight bytes are ASCII text rather than a run.
    ///
    /// Text repeats few bytes in eight, while runs and short periods repeat
    /// most of them, so at most [`Self::TEXT_EQUAL_PAIRS`] equal lane pairs
    /// select Teddy. Every pair of the eight lanes sits one to four lanes
    /// apart around the word, so XOR with a rotation zeroes a lane for each
    /// equal pair at that distance, and distance four sees each pair twice.
    /// ASCII lanes stay below 0x80, so adding 0x7F to each lane sets its top
    /// bit exactly when the lane is nonzero, without carries.
    fn adaptive_teddy(bytes: &[u8]) -> bool {
        const HIGH: u64 = 0x8080_8080_8080_8080;
        const LOW: u64 = 0x7F7F_7F7F_7F7F_7F7F;
        let Some(chunk) = bytes.first_chunk::<8>() else {
            return false;
        };
        let word = u64::from_le_bytes(*chunk);
        let equal_lanes = |lanes: u32| {
            let x = word ^ word.rotate_right(8 * lanes);
            (!(x + LOW) & HIGH).count_ones()
        };
        word & HIGH == 0
            && equal_lanes(1) + equal_lanes(2) + equal_lanes(3) + equal_lanes(4) / 2
                <= Self::TEXT_EQUAL_PAIRS
    }

    /// The most equal byte pairs that an eight-byte window of text holds.
    const TEXT_EQUAL_PAIRS: u32 = 4;

    /// The leftmost-first match across `teddies` that starts exactly at
    /// `from`. Earlier chunks hold earlier literals, so the first hit wins.
    fn teddies_match_at(
        teddies: &[CiTeddy],
        bytes: &[u8],
        from: usize,
    ) -> Option<(usize, usize, usize)> {
        teddies.iter().enumerate().find_map(|(chunk, set)| {
            set.match_at(bytes, from)
                .map(|(end, pattern)| (from, end, chunk * CiTeddy::MAX_LITS + pattern))
        })
    }

    fn fast_find_pattern(&self, bytes: &[u8], from: usize) -> Option<(usize, usize, usize)> {
        match &self.fast {
            FoldedFastSet::Teddy(set) | FoldedFastSet::PrefixCount { teddy: set, .. } => {
                set.find_pattern(bytes, from)
            }
            FoldedFastSet::Adaptive { teddy, literals } => {
                if let Some((end, pattern)) = teddy.match_at(bytes, from) {
                    Some((from, end, pattern))
                } else if Self::adaptive_teddy(&bytes[from.min(bytes.len())..]) {
                    teddy.find_pattern(bytes, from)
                } else {
                    literals.find_pattern(bytes, from)
                }
            }
            FoldedFastSet::AdaptiveTeddies { teddies, literals } => {
                if let Some(found) = Self::teddies_match_at(teddies, bytes, from) {
                    Some(found)
                } else if Self::adaptive_teddy(&bytes[from.min(bytes.len())..]) {
                    teddies
                        .iter()
                        .enumerate()
                        .filter_map(|(chunk, set)| {
                            set.find_pattern(bytes, from).map(|(start, end, pattern)| {
                                (start, end, chunk * CiTeddy::MAX_LITS + pattern)
                            })
                        })
                        .min_by_key(|(start, _, pattern)| (*start, *pattern))
                } else {
                    literals.find_pattern(bytes, from)
                }
            }
            FoldedFastSet::Teddies(sets) => sets
                .iter()
                .enumerate()
                .filter_map(|(chunk, set)| {
                    set.find_pattern(bytes, from).map(|(start, end, pattern)| {
                        (start, end, chunk * CiTeddy::MAX_LITS + pattern)
                    })
                })
                .min_by_key(|(start, _, pattern)| (*start, *pattern)),
            FoldedFastSet::Hybrid { teddy, probes } => match probes.find_pattern(bytes, from) {
                Ok(found) => found,
                Err(resume) => teddy.find_pattern(bytes, resume),
            },
            FoldedFastSet::Literals(set) => set.find_pattern(bytes, from),
        }
    }

    fn fast_find_pattern_with_unicode_hint(
        &self,
        bytes: &[u8],
        from: usize,
    ) -> (Option<(usize, usize, usize)>, bool) {
        if let FoldedFastSet::Teddy(set) = &self.fast {
            return set.find_pattern_with_unicode_hint(bytes, from);
        }
        // A match that starts at `from` makes every other search unneeded,
        // and its fingerprint bytes are ASCII.
        if let FoldedFastSet::Adaptive { teddy, .. } = &self.fast
            && let Some((end, pattern)) = teddy.match_at(bytes, from)
        {
            return (Some((from, end, pattern)), false);
        }
        if let FoldedFastSet::AdaptiveTeddies { teddies, .. } = &self.fast
            && let Some(found) = Self::teddies_match_at(teddies, bytes, from)
        {
            return (Some(found), false);
        }
        if let FoldedFastSet::Adaptive { teddy, literals } = &self.fast {
            if Self::adaptive_teddy(&bytes[from.min(bytes.len())..]) {
                return teddy.find_pattern_with_unicode_hint(bytes, from);
            }
            let found = literals.find_pattern(bytes, from);
            let scanned_end = found.map_or(bytes.len(), |(start, _, _)| {
                (start + CiTeddy::FP).min(bytes.len())
            });
            return (
                found,
                Self::contains_non_ascii(&bytes[from.min(bytes.len())..scanned_end]),
            );
        }
        if let FoldedFastSet::AdaptiveTeddies { literals, .. } = &self.fast
            && !Self::adaptive_teddy(&bytes[from.min(bytes.len())..])
        {
            let found = literals.find_pattern(bytes, from);
            let scanned_end = found.map_or(bytes.len(), |(start, _, _)| {
                (start + CiTeddy::FP).min(bytes.len())
            });
            return (
                found,
                Self::contains_non_ascii(&bytes[from.min(bytes.len())..scanned_end]),
            );
        }
        if let FoldedFastSet::Hybrid { teddy, probes } = &self.fast {
            match probes.find_pattern(bytes, from) {
                Ok(found) => return (found, false),
                Err(resume) => {
                    let start = if self.has_unicode_variant {
                        from
                    } else {
                        resume
                    };
                    return teddy.find_pattern_with_unicode_hint(bytes, start);
                }
            }
        }
        let found = self.fast_find_pattern(bytes, from);
        let scanned_end = found.map_or(bytes.len(), |(start, _, _)| {
            (start + CiTeddy::FP).min(bytes.len())
        });
        (
            found,
            Self::contains_non_ascii(&bytes[from.min(bytes.len())..scanned_end]),
        )
    }

    #[inline]
    fn fast_count(&self, bytes: &[u8]) -> usize {
        match &self.fast {
            FoldedFastSet::Teddy(set) => set.count(bytes),
            FoldedFastSet::Adaptive { teddy, literals } => {
                if Self::adaptive_teddy(bytes) {
                    teddy.count(bytes)
                } else {
                    literals.count(bytes)
                }
            }
            FoldedFastSet::AdaptiveTeddies { literals, .. } if !Self::adaptive_teddy(bytes) => {
                literals.count(bytes)
            }
            FoldedFastSet::Hybrid { teddy, probes } => match probes.find_pattern(bytes, 0) {
                Ok(None) => 0,
                Ok(Some((start, end, _))) => {
                    let mut state = super::super::count_kernel::ForwardCount::new();
                    state.accept_nonempty(start, end);
                    while let Some((start, end, _)) = teddy.find_pattern(bytes, state.from()) {
                        state.accept_nonempty(start, end);
                    }
                    state.finish()
                }
                Err(resume) => {
                    let mut state = super::super::count_kernel::ForwardCount::new();
                    while let Some((start, end, _)) =
                        teddy.find_pattern(bytes, state.from().max(resume))
                    {
                        state.accept_nonempty(start, end);
                    }
                    state.finish()
                }
            },
            FoldedFastSet::AdaptiveTeddies { .. } | FoldedFastSet::Teddies(_) => {
                let mut state = super::super::count_kernel::ForwardCount::new();
                while let Some((start, end, _)) = self.fast_find_pattern(bytes, state.from()) {
                    state.accept_nonempty(start, end);
                }
                state.finish()
            }
            FoldedFastSet::Literals(set) | FoldedFastSet::PrefixCount { literals: set, .. } => {
                set.count(bytes)
            }
        }
    }

    fn folded_end(bytes: &[u8], start: usize, literal: &[u8]) -> Option<usize> {
        match ascii_folded_end(bytes, start, literal) {
            Ok(end) => return Some(end),
            Err(false) => return None,
            Err(true) => {}
        }
        let literal = str::from_utf8(literal).ok()?;
        let mut at = start;
        for expected in literal.chars() {
            if at >= bytes.len() {
                return None;
            }
            let (actual, width) = decode_char(bytes, at);
            if !crate::helpers::backref::eq_ignore_case(actual, expected) {
                return None;
            }
            at += width;
        }
        Some(at)
    }

    fn folded_at(&self, bytes: &[u8], start: usize) -> Option<(usize, usize)> {
        self.literals
            .iter()
            .enumerate()
            .find_map(|(index, literal)| {
                Self::folded_end(bytes, start, literal).map(|end| (end, index))
            })
    }

    pub(super) fn folded_at_or_after(
        &self,
        bytes: &[u8],
        start: usize,
        pattern: usize,
    ) -> Option<(usize, usize)> {
        self.literals
            .iter()
            .enumerate()
            .skip(pattern)
            .find_map(|(index, literal)| {
                Self::folded_end(bytes, start, literal).map(|end| (end, index))
            })
    }

    fn candidate_guard(&self, bytes: &[u8], start: usize) -> bool {
        self.candidate_second_mask == 0
            || bytes.get(start + 1).is_some_and(|byte| {
                !byte.is_ascii() || (self.candidate_second_mask >> byte) & 1 != 0
            })
    }

    fn contains_non_ascii(bytes: &[u8]) -> bool {
        !crate::helpers::simd::is_ascii(bytes)
    }

    fn find_stable(
        &self,
        bytes: &[u8],
        from: usize,
        search_unicode: bool,
    ) -> Option<(usize, usize)> {
        if let Some(scanner) = &self.candidate_scanner {
            let (scanner, offset) =
                if self.candidate_offset != 0 && scanner.is_dense(&bytes[from..]) {
                    self.fallback_scanner
                        .as_ref()
                        .map_or((scanner, self.candidate_offset), |fallback| (fallback, 0))
                } else {
                    (scanner, self.candidate_offset)
                };
            return self.find_candidates(bytes, from, scanner, offset);
        }
        let mut best = self.fast_find(bytes, from);
        if !search_unicode {
            return best;
        }
        let Some(rare) = &self.rare else {
            return best;
        };
        let mut at = from;
        while let Some((candidate, _, pattern)) = rare.finder.find_pattern(bytes, at) {
            if best
                .is_some_and(|(start, _)| candidate > start.saturating_add(rare.max_prefix_bytes))
            {
                break;
            }
            for &offset in &rare.offsets[pattern] {
                let mut start = candidate;
                for _ in 0..offset {
                    if start == 0 {
                        break;
                    }
                    start = crate::helpers::unicode::prev_char_boundary(bytes, start);
                }
                if start < from {
                    continue;
                }
                if let Some((end, _)) = self.folded_at(bytes, start)
                    && best.is_none_or(|(best_start, _)| start <= best_start)
                {
                    best = Some((start, end));
                }
            }
            at = advance_index(candidate);
        }
        best
    }

    fn find_fast_and_rare(&self, bytes: &[u8], from: usize) -> Option<(usize, usize)> {
        self.find_fast_and_rare_pattern(bytes, from)
            .map(|(start, end, _)| (start, end))
    }

    fn find_fast_and_rare_pattern(
        &self,
        bytes: &[u8],
        from: usize,
    ) -> Option<(usize, usize, usize)> {
        if let Some(closed) = &self.closed {
            return closed.find_pattern(bytes, from);
        }
        let Some(rare) = &self.rare else {
            return self.fast_find_pattern(bytes, from);
        };
        let (mut best, saw_non_ascii) = self.fast_find_pattern_with_unicode_hint(bytes, from);
        // A shorter ASCII branch can hide a higher-priority folded branch whose
        // first non-ASCII scalar lies beyond the fast finder's fingerprint.
        let saw_non_ascii = saw_non_ascii
            || best.is_some_and(|(start, _, _)| {
                let end = start.saturating_add(rare.max_prefix_bytes).min(bytes.len());
                Self::contains_non_ascii(&bytes[start..end])
            });
        if !saw_non_ascii {
            return best;
        }
        let mut at = from;
        while let Some((candidate, _, pattern)) = rare.finder.find_pattern(bytes, at) {
            if best.is_some_and(|(start, _, _)| {
                candidate > start.saturating_add(rare.max_prefix_bytes)
            }) {
                break;
            }
            for &offset in &rare.offsets[pattern] {
                let mut start = candidate;
                for _ in 0..offset {
                    if start == 0 {
                        break;
                    }
                    start = crate::helpers::unicode::prev_char_boundary(bytes, start);
                }
                if start < from {
                    continue;
                }
                if let Some((end, pattern)) = self.folded_at(bytes, start)
                    && best.is_none_or(|(best_start, _, best_pattern)| {
                        (start, pattern) < (best_start, best_pattern)
                    })
                {
                    best = Some((start, end, pattern));
                }
            }
            at = advance_index(candidate);
        }
        best
    }

    /// Find through stable ASCII and rare-Unicode streams when available.
    #[doc(hidden)]
    #[inline]
    #[must_use]
    pub fn find_for_count(&self, bytes: &[u8], from: usize) -> Option<(usize, usize)> {
        self.find_pattern_for_count(bytes, from)
            .map(|(start, end, _)| (start, end))
    }

    /// Find through stable count streams and retain fast-stream pattern identity.
    #[doc(hidden)]
    #[inline]
    #[must_use]
    pub fn find_pattern_for_count(
        &self,
        bytes: &[u8],
        from: usize,
    ) -> Option<(usize, usize, usize)> {
        if self.patterns_ascii && self.rare_complete {
            self.find_fast_and_rare_pattern(bytes, from)
        } else {
            self.find(bytes, from)
                .map(|(start, end)| (start, end, usize::MAX))
        }
    }

    fn find_candidates(
        &self,
        bytes: &[u8],
        from: usize,
        scanner: &FoldedCandidateScanner,
        candidate_offset: usize,
    ) -> Option<(usize, usize)> {
        let mut at = from;
        while let Some(candidate) = scanner.find(bytes, at) {
            let mut start = candidate;
            for _ in 0..candidate_offset {
                if start == 0 {
                    break;
                }
                start = crate::helpers::unicode::prev_char_boundary(bytes, start);
            }
            if start >= from
                && self.candidate_guard(bytes, start)
                && let Some((end, _)) = self.folded_at(bytes, start)
            {
                return Some((start, end));
            }
            at = advance_index(candidate);
        }
        None
    }

    fn count_candidates(
        &self,
        bytes: &[u8],
        scanner: &FoldedCandidateScanner,
        candidate_offset: usize,
    ) -> usize {
        let mut count = 0usize;
        let mut from = 0usize;
        if let FoldedCandidateScanner::One(byte) = scanner {
            while let Some(relative) = crate::helpers::simd::memchr(*byte, &bytes[from..]) {
                let candidate = from + relative;
                let mut start = candidate;
                for _ in 0..candidate_offset {
                    if start == 0 {
                        break;
                    }
                    start = crate::helpers::unicode::prev_char_boundary(bytes, start);
                }
                if self.candidate_guard(bytes, start)
                    && let Some((end, _)) = self.folded_at(bytes, start)
                {
                    count += 1;
                    from = end;
                } else {
                    from = candidate + 1;
                }
            }
            return count;
        }
        if let FoldedCandidateScanner::Two([first, second]) = scanner {
            for candidate in memchr::memchr2_iter(*first, *second, bytes) {
                if candidate < from {
                    continue;
                }
                if self.candidate_guard(bytes, candidate)
                    && let Some((end, _)) = self.folded_at(bytes, candidate)
                {
                    count += 1;
                    from = end;
                }
            }
            return count;
        }
        if let FoldedCandidateScanner::Three([first, second, third]) = scanner {
            for candidate in memchr::memchr3_iter(*first, *second, *third, bytes) {
                if candidate < from {
                    continue;
                }
                if self.candidate_guard(bytes, candidate)
                    && let Some((end, _)) = self.folded_at(bytes, candidate)
                {
                    count += 1;
                    from = end;
                }
            }
            return count;
        }
        while let Some((_, end)) = self.find_candidates(bytes, from, scanner, candidate_offset) {
            count += 1;
            from = end;
        }
        count
    }

    fn candidate_sample(
        &self,
        bytes: &[u8],
        scanner: &FoldedCandidateScanner,
        candidate_offset: usize,
    ) -> (usize, usize) {
        let sample = &bytes[..bytes.len().min(512)];
        let mut from = 0usize;
        let mut candidates = 0usize;
        let mut matches = 0usize;
        while candidates < 16
            && let Some(candidate) = scanner.find(sample, from)
        {
            candidates += 1;
            let mut start = candidate;
            for _ in 0..candidate_offset {
                if start == 0 {
                    break;
                }
                start = crate::helpers::unicode::prev_char_boundary(sample, start);
            }
            matches += usize::from(self.folded_at(sample, start).is_some());
            from = candidate + 1;
        }
        (candidates, matches)
    }

    fn find_unicode_fallback(&self, bytes: &[u8], from: usize) -> Option<(usize, usize)> {
        if let Some(set) = &self.unicode {
            return set.find(bytes, from);
        }

        let mut at = from;
        loop {
            let candidate = forward_candidate(self.prefilter.find(bytes, at)?, at)?;
            for literal in &self.literals {
                if let Some(end) = Self::folded_end(bytes, candidate, literal) {
                    return Some((candidate, end));
                }
            }
            at = advance_index(candidate);
        }
    }

    fn find_unicode_start(&self, bytes: &[u8], from: usize) -> Option<(usize, usize)> {
        let finder = self.unicode_start.as_ref()?;
        let mut at = from;
        while let Some((candidate, _)) = finder.find(bytes, at) {
            if let Some((end, _)) = self.folded_at(bytes, candidate) {
                return Some((candidate, end));
            }
            at = advance_index(candidate);
        }
        None
    }

    /// The next leftmost-first folded literal match.
    #[inline]
    #[must_use]
    pub fn find(&self, bytes: &[u8], from: usize) -> Option<(usize, usize)> {
        if from > bytes.len() || bytes.len() - from < self.min_len {
            return None;
        }
        if self.candidate_scanner.is_some() {
            self.find_stable(bytes, from, false)
        } else if self.unicode_start.is_some() {
            self.find_unicode_start(bytes, from)
        } else if let Some(closed) = &self.closed {
            closed
                .find_pattern(bytes, from)
                .map(|(start, end, _)| (start, end))
        } else if !self.requires_unicode && bytes[from..].is_ascii() {
            self.fast_find(bytes, from)
        } else if self.patterns_ascii && self.rare_complete {
            self.find_stable(bytes, from, Self::contains_non_ascii(&bytes[from..]))
        } else {
            self.find_unicode_fallback(bytes, from)
        }
    }

    /// Cheap absence check using minimum length and a byte (or ASCII fold pair)
    /// required by every literal in the set.
    #[inline]
    pub(super) fn may_match(&self, bytes: &[u8]) -> bool {
        if bytes.len() < self.min_len {
            return false;
        }
        match self.common_probe {
            Some(CommonByteProbe::Single(b)) => crate::helpers::simd::memchr(b, bytes).is_some(),
            Some(CommonByteProbe::AsciiLetterPair(lo, hi)) => {
                crate::helpers::simd::memchr2(lo, hi, bytes).is_some()
            }
            None => true,
        }
    }

    /// Count non-overlapping leftmost-first folded literal matches.
    #[inline(never)]
    #[must_use]
    pub fn count(&self, bytes: &[u8]) -> usize {
        if !self.may_match(bytes) {
            return 0;
        }
        if self.patterns_ascii {
            if !self.has_unicode_variant || bytes.is_ascii() {
                return self.fast_count(bytes);
            }
            if self.rare_complete {
                let mut state = super::super::count_kernel::ForwardCount::new();
                while let Some((start, end)) = self.find_fast_and_rare(bytes, state.from()) {
                    state.accept_nonempty(start, end);
                }
                return state.finish();
            }
        }
        if let Some(scanner) = &self.candidate_scanner {
            let (scanner, offset) = if self.candidate_offset != 0 && scanner.is_dense(bytes) {
                self.fallback_scanner
                    .as_ref()
                    .map_or((scanner, self.candidate_offset), |fallback| (fallback, 0))
            } else {
                (scanner, self.candidate_offset)
            };
            if matches!(scanner, FoldedCandidateScanner::Range(_)) {
                let (candidates, matches) = self.candidate_sample(bytes, scanner, offset);
                if candidates >= 8 && self.patterns_ascii {
                    let contains_non_ascii = Self::contains_non_ascii(bytes);
                    if let Some(expanded) = &self.expanded {
                        return expanded.find_iter(bytes).count();
                    }
                    if matches <= 1 && !contains_non_ascii {
                        return self.fast_count(bytes);
                    }
                    if !contains_non_ascii {
                        return self.fast_count(bytes);
                    }
                    return self.count_candidates(bytes, scanner, offset);
                }
                if self.unicode_start.is_some() {
                    let mut state = super::super::count_kernel::ForwardCount::new();
                    while let Some((start, end)) = self.find_unicode_start(bytes, state.from()) {
                        state.accept_nonempty(start, end);
                    }
                    return state.finish();
                }
            }
            return self.count_candidates(bytes, scanner, offset);
        }
        if self.candidate_scanner.is_none() && !self.requires_unicode && bytes.is_ascii() {
            return self.fast_count(bytes);
        }
        let mut state = super::super::count_kernel::ForwardCount::new();
        let search_unicode = self.candidate_scanner.is_none() && Self::contains_non_ascii(bytes);
        // Rare streams only repair non-ASCII haystack scalars. Unicode originals
        // can also fold to different ASCII bytes, which the fast set cannot match.
        while let Some((start, end)) = if self.patterns_ascii && self.rare_complete {
            self.find_stable(bytes, state.from(), search_unicode)
        } else {
            self.find_unicode_fallback(bytes, state.from())
        } {
            state.accept_nonempty(start, end);
        }
        state.finish()
    }
}
#[cfg(test)]
mod tests {
    use super::{CiFoldedLiteralSet, FoldedCandidateScanner};
    #[test]
    fn folded_set_uses_unicode_simple_folds_and_priority() {
        let set = CiFoldedLiteralSet::new(&["secret", "secrets", "token", "key"], true);
        assert_eq!(set.find("xxſecret".as_bytes(), 0), Some((2, 9)));
        assert_eq!(set.find("to\u{212a}en".as_bytes(), 0), Some((0, 7)));
        assert_eq!(set.find("\u{212a}EY".as_bytes(), 0), Some((0, 5)));
        assert_eq!(set.find(b"secrets", 0), Some((0, 6)));
        assert_eq!(
            set.count("SECRET \u{17f}ecret To\u{212a}en \u{212a}ey".as_bytes()),
            4
        );
        let label = CiFoldedLiteralSet::new(&["y-tunnuS"], false);
        assert_eq!(
            label.find("x Y-tunnuſ\u{2002}".as_bytes(), 0),
            Some((2, 11))
        );
        let combined = "y-TUNNUS: 1234567-8 Y-tunnuſ\u{2002}１２３４５６７-８";
        assert_eq!(label.find(combined.as_bytes(), 0), Some((0, 8)));
        assert_eq!(label.find(combined.as_bytes(), 19), Some((20, 29)));

        let domains =
            CiFoldedLiteralSet::new(&["@msn.com", "@passport.com", "@passport.net"], true);
        assert!(
            matches!(
                domains.candidate_scanner,
                Some(FoldedCandidateScanner::One(b'@'))
            ),
            "{:?}",
            domains.candidate_scanner
        );
        assert_eq!(domains.count("@mſn.com @PASSPORT.NET".as_bytes()), 2);
    }

    #[test]
    fn closed_teddy_matches_fold_partners_in_pattern_priority() {
        let media = CiFoldedLiteralSet::new_stable_teddy(&["mkv", "avi", "mp4"]);
        assert!(media.closed.is_some());
        let text = "x M\u{212a}V \u{2014} avi mKv\u{212a}".as_bytes();
        assert_eq!(media.find_pattern_for_count(text, 0), Some((2, 7, 0)));
        assert_eq!(media.find_pattern_for_count(text, 3), Some((12, 15, 1)));
        assert_eq!(media.find(text, 3), Some((12, 15)));
        assert_eq!(media.find_pattern_for_count(text, 13), Some((16, 19, 0)));
        assert_eq!(media.find_pattern_for_count(text, 17), None);
        assert_eq!(media.count(text), 3);

        // `kel` matches first in the text, but `kelvins` has priority there.
        let nested = CiFoldedLiteralSet::new_stable_teddy(&["kelvins", "kel"]);
        assert!(nested.closed.is_some());
        let text = "\u{212a}elvin\u{17f} kel".as_bytes();
        assert_eq!(nested.find_pattern_for_count(text, 0), Some((0, 10, 0)));
        assert_eq!(nested.find_pattern_for_count(text, 1), Some((11, 14, 1)));
    }
}
