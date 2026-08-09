#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::unwrap_used,
    clippy::panic,
    clippy::regex_creation_in_loops,
    dead_code,
    reason = "test/bench/example code"
)]
//! A case-insensitive literal-set prefilter builds its needles by enumerating the
//! ASCII case variants of each literal's first few characters. It took that prefix as
//! **chars** and then iterated it as **bytes**, pushing each byte through
//! `String::push` — which takes a `char`, so each byte became the Latin-1 scalar of
//! that value and was re-encoded as UTF-8. The em dash `—` (`E2 80 94`) came back as
//! `C3 A2 C2 80 C2 94`.
//!
//! The needle therefore differed from the text it was built to find, the Aho-Corasick
//! automaton never reported a candidate, and the consumer read "no candidate" as "no
//! match": `CiLiteralSet::find` propagates the prefilter's `None` with `?`, so its
//! otherwise-correct `eq_ignore_ascii_case` verification is never reached.
//!
//! The path is reachable because under `(?i)` the parser turns a *cased* character
//! into a `Node::Set` and a *caseless* one into `Node::One`, and `set_as_case_pair`
//! accepts only ASCII-alphabetic pairs. So a cased non-ASCII character aborts the
//! literal path, while a caseless one — CJK, emoji, dashes, most punctuation,
//! non-ASCII digits — passes straight through with `ci = true`.
//!
//! **Every pattern here is an alternation of literals**, because `CiLiteralSet` is the
//! only consumer that reaches this prefilter. A single case-insensitive literal is
//! served by `CiSubstring` and was never affected: the audit item claimed
//! `regex!("(?i)a—b")` alone returned no match, and that is too strong — it matches
//! with the defect present, which is why the shape here is deliberate rather than
//! incidental.
//!
//! Checked against the `regex` crate, because this is a silent wrong answer.

use regexity::{Regex, regex};

include!("support/strategy.rs");

// The reported character, in the shape that actually reaches the prefilter.
regex!(EmDash, "(?i)a—b|c—d|zzq");

// Three- and four-byte characters, and a cased non-Latin script. This comment
// used to call Cyrillic caseless; `Ж` pairs with `ж`, and being cased is exactly
// what sends it down a different path -- see `every_case_reaches_the_ci_needles`.
regex!(Cjk, "(?i)a世b|c世d|zzq");
regex!(Emoji, "(?i)a😀b|c😀d|zzq");
regex!(Cyrillic, "(?i)aЖb|cЖd|zzq");

// The non-ASCII character first, so it lands at prefix position 0.
regex!(LeadingNonAscii, "(?i)—ab|—cd|zzq");

// Entirely non-ASCII, where every prefix character is caseless and the variant
// enumeration produces exactly one needle per literal.
regex!(AllNonAscii, "(?i)世界|天空|zzq");

#[track_caller]
fn agree<R: Regex>(ours: &R, pat: &str, haystack: &str) {
    let theirs = regex::Regex::new(pat)
        .unwrap()
        .find(haystack)
        .map(|m| (m.start(), m.end()));
    let got = ours.find(haystack).map(|m| (m.start(), m.end()));
    assert_eq!(got, theirs, "`{pat}` on {haystack:?}");
}

#[test]
fn a_caseless_non_ascii_character_in_the_prefix_is_still_found() {
    const P: &str = "(?i)a—b|c—d|zzq";
    for h in [
        "a—b",
        "A—B",
        "A—b",
        "a—B",
        "xxA—Bxx",
        "C—D",
        "c—d",
        "zzq",
        "ZZQ",
        "ab",
        "a-b",
        "",
        "aXb",
    ] {
        agree(&EmDash, P, h);
    }
    // The prefilter finds the candidate and `eq_ignore_ascii_case` confirms it.
    assert!(EmDash.is_match("a—b"));
    assert!(EmDash.is_match("A—B"));
    assert_eq!(
        EmDash.find("xxA—Bxx").map(|m| (m.start(), m.end())),
        Some((2, 7))
    );
}

#[test]
fn three_and_four_byte_characters_are_preserved_too() {
    for h in ["a世b", "A世B", "xxA世Bxx", "c世d", "ab"] {
        agree(&Cjk, "(?i)a世b|c世d|zzq", h);
    }
    for h in ["a😀b", "A😀B", "xxA😀Bxx", "c😀d", "ab"] {
        agree(&Emoji, "(?i)a😀b|c😀d|zzq", h);
    }
    for h in ["aЖb", "AЖB", "xxAЖBxx", "cЖd", "ab"] {
        agree(&Cyrillic, "(?i)aЖb|cЖd|zzq", h);
    }
}

#[test]
fn the_position_of_the_non_ascii_character_in_the_prefix_does_not_matter() {
    for h in ["—ab", "—AB", "xx—ABxx", "—cd", "ab"] {
        agree(&LeadingNonAscii, "(?i)—ab|—cd|zzq", h);
    }
    for h in ["世界", "xx世界xx", "天空", "世", ""] {
        agree(&AllNonAscii, "(?i)世界|天空|zzq", h);
    }
}

// The ASCII path was correct all along and must stay so. On its own that only
// pins the answers, which were never in doubt; `every_case_reaches_the_ci_needles`
// is what pins the fast path.
regex!(AsciiControl, "(?i)abc|def|ghq");

/// Reaching the needle builder at all is the premise of this file, and no match
/// result here can see it: a fix that made every non-ASCII literal decline the
/// prefilter would answer all of the above correctly and silently give up the
/// fast path -- which is precisely what the ASCII control was written to catch,
/// and could not.
///
/// The split is the one the file header describes. `set_as_case_pair` accepts
/// only ASCII-alphabetic pairs, so a *caseless* non-ASCII character passes into
/// the pure-literal-set path and becomes the whole matcher, while a *cased* one
/// aborts it and leaves a case-insensitive literal prefilter in front of the
/// engine. Both build their needles the same way, which is why `Cyrillic` still
/// belongs here; it just is not the shape the neighbouring three are.
#[test]
fn every_case_reaches_the_ci_needles() {
    for pat in [
        "(?i)a—b|c—d|zzq",
        "(?i)a世b|c世d|zzq",
        "(?i)a😀b|c😀d|zzq",
        "(?i)—ab|—cd|zzq",
        "(?i)世界|天空|zzq",
    ] {
        assert_compiles_to(pat, Dialect::Pcre, SearchStrategy::Literals);
    }
    assert_compiles_to("(?i)abc|def|ghq", Dialect::Pcre, SearchStrategy::LiteralSet);
    assert_compiles_to("(?i)aЖb|cЖd|zzq", Dialect::Pcre, SearchStrategy::Literals);
}

#[test]
fn the_ascii_case_still_works() {
    for h in ["ABC", "abc", "DeF", "xxGHQxx", "abd", ""] {
        agree(&AsciiControl, "(?i)abc|def|ghq", h);
    }
}
