//! Multi-literal candidate prefilter: [`Prefilter`].

use alloc::string::String;
use alloc::vec::Vec;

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
/// Optionally ASCII case-insensitive, and backed by Aho-Corasick (with SIMD
/// acceleration for small sets). Generated code builds one per pattern, once.
#[derive(Debug)]
pub struct Prefilter {
    ac: aho_corasick::AhoCorasick,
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
            let ac = built(
                aho_corasick::AhoCorasick::builder()
                    .match_kind(aho_corasick::MatchKind::LeftmostFirst)
                    .build(patterns),
                patterns.len(),
                "prefilter literals",
            );
            return Self { ac };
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
                return Self { ac };
            }
        }

        // Fallback: case-insensitive automaton (no Teddy).
        let ac = built(
            aho_corasick::AhoCorasick::builder()
                .ascii_case_insensitive(true)
                .match_kind(aho_corasick::MatchKind::LeftmostLongest)
                .build(patterns),
            patterns.len(),
            "case-insensitive prefilter literals",
        );
        Self { ac }
    }

    /// The byte offset of the next occurrence of any literal at or after `from`.
    #[inline]
    #[must_use]
    pub fn find(&self, bytes: &[u8], from: usize) -> Option<usize> {
        if from > bytes.len() {
            return None;
        }
        self.ac.find(&bytes[from..]).map(|m| m.start() + from)
    }
}

/// The Unicode simple-fold orbit of one character.
fn case_variants(c: char) -> Vec<char> {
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
    use super::{Prefilter, built, case_variants, expand_case_variants};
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
    fn prefilter_unicode_ci_find() {
        let single = Prefilter::new(&["Шерлок Холмс"], true);
        for needle in ["ШЕРлок", "шерЛОК", "Шерлок"] {
            let haystack = alloc::format!("--{needle} Холмс");
            assert_eq!(single.find(haystack.as_bytes(), 0), Some(2), "{needle}");
        }

        let alternate = Prefilter::new(&["Шерлок", "Джон", "Ирен", "инспектор"], true);
        for needle in ["ШЕРлок", "джон", "ИРЕН", "Инспектор"] {
            let haystack = alloc::format!("--{needle}");
            assert_eq!(alternate.find(haystack.as_bytes(), 0), Some(2), "{needle}");
        }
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
        // variant path is abandoned for the case-insensitive automaton.
        let empty = Prefilter::new(&[], true);
        assert_eq!(empty.find(b"anything", 0), None);

        // Enough leading-letter literals to blow the variant cap at every prefix
        // length also forces the fallback, which must still match either case.
        let many: Vec<String> = (0u8..64)
            .map(|i| {
                let mut s = String::new();
                s.push(char::from(b'a' + i % 26));
                s.push(char::from(b'a' + (i / 26) % 26));
                s.push(char::from(b'a' + (i / 3) % 26));
                s
            })
            .collect();
        let refs: Vec<&str> = many.iter().map(String::as_str).collect();
        let p = Prefilter::new(&refs, true);
        assert_eq!(p.find(b"zzzAAA", 0), Some(3));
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
