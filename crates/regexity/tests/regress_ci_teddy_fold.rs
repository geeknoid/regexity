#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::unwrap_used,
    clippy::panic,
    clippy::regex_creation_in_loops,
    dead_code,
    reason = "test/bench/example code"
)]
//! A case-insensitive literal alternation of 5–8 literals, each at least three
//! bytes, compiles to `CiTeddy` — and `CiTeddy` is selected as the **whole
//! matcher** for a `LiteralSet`, not as a prefilter, so anything its fingerprint
//! drops is a dropped match rather than a missed optimisation.
//!
//! Its two halves used to fold case by different rules. Construction folded each
//! fingerprint byte with `to_ascii_lowercase()`, which sets bit 5 only for `A`–`Z`;
//! the scan folds each haystack byte with `| 0x20`, which sets it unconditionally,
//! because that is what the AVX2 and NEON lanes can do in-register. For a byte with
//! bit 5 clear that is not an uppercase letter — `0x00`–`0x1F`, `@`, `[`–`_`,
//! `0x80`–`0x9F`, `0xC0`–`0xDF` — the two land in different high-nibble buckets, the
//! literal's bit is cleared, and the position is never even a candidate.
//!
//! The unit tests in `helpers::simd::ci_teddy` sweep the offending byte set across
//! every backend. This file pins the end-to-end consequence: that the same patterns
//! reached through `regex!` agree with the `regex` crate.

use regexity::{Regex, regex};

include!("support/strategy.rs");

// The reported case: `_` is 0x5F. Five literals of three bytes each is exactly the
// shape that selects `CiTeddy`.
regex!(Underscores, r"(?i)a_b|c_d|e_f|g_h|i_j");

// `@` is 0x40, the other side of the offending set.
regex!(Ats, r"(?i)a@b|c@d|e@f|g@h|i@j");

// A control whose bytes are all letters, where the two folds agreed all along.
// If a fix broke the ordinary case this would catch it. Not, as this comment used
// to claim, "in the same shape": see `the_reported_cases_are_still_whole_matchers`.
regex!(Letters, r"(?i)abc|def|ghi|jkl|mno");

/// `CiTeddy` being the whole matcher rather than a prefilter is the premise of
/// this file -- it is what makes a dropped fingerprint a dropped *match*. A match
/// result cannot see it: a matcher that used Teddy only to propose candidates and
/// then verified them would answer every haystack here correctly.
///
/// It also corrects the control. Under `(?i)` the parser turns each *cased*
/// character into a set of its two cases and leaves *caseless* ones alone, and
/// the pure-literal-set path takes only literals it can enumerate. `a_b` has an
/// uncased `_` and reaches it; `abc` is cased throughout and does not, so the
/// control runs a case-insensitive literal *prefilter* in front of the engine.
/// It is a control for the fold rule, which both paths share -- not for the
/// selection, which they do not.
#[test]
fn the_reported_cases_are_still_whole_matchers() {
    for pat in [r"(?i)a_b|c_d|e_f|g_h|i_j", r"(?i)a@b|c@d|e@f|g@h|i@j"] {
        assert_compiles_to(pat, Dialect::Pcre, SearchStrategy::LiteralSet);
    }
    assert_compiles_to(
        r"(?i)abc|def|ghi|jkl|mno",
        Dialect::Pcre,
        SearchStrategy::Literals,
    );
}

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
fn a_case_insensitive_literal_set_finds_non_letter_bytes() {
    const P: &str = r"(?i)a_b|c_d|e_f|g_h|i_j";
    for h in [
        "A_B", "a_b", "xxA_Bxx", "xxi_jxx", "I_J", "C_D", "e_F", "a_", "_b", "AxB", "", "a_ba_b",
        "zzzz", "A?B",
    ] {
        agree(&Underscores, P, h);
    }
    // The one that started it.
    assert_eq!(
        Underscores.find("A_B").map(|m| (m.start(), m.end())),
        Some((0, 3))
    );
    assert_eq!(
        Underscores.find("xxA_Bxx").map(|m| (m.start(), m.end())),
        Some((2, 5))
    );
}

#[test]
fn the_defect_is_not_specific_to_underscore() {
    const P: &str = r"(?i)a@b|c@d|e@f|g@h|i@j";
    for h in ["A@B", "a@b", "xxE@Fxx", "I@J", "a`b", "A B", ""] {
        agree(&Ats, P, h);
    }
    assert_eq!(Ats.find("A@B").map(|m| (m.start(), m.end())), Some((0, 3)));
}

#[test]
fn the_all_letter_case_still_works() {
    const P: &str = r"(?i)abc|def|ghi|jkl|mno";
    for h in ["ABC", "abc", "xxDeFxx", "MNO", "abd", "", "jklmno"] {
        agree(&Letters, P, h);
    }
}

/// Differential over literals drawn from the full byte range.
///
/// Built from `char`s that are single-byte in UTF-8 so the pattern's bytes and the
/// haystack's bytes are the same thing, and escaped so no byte is read as regex
/// syntax. Every literal is three bytes, and there are five of them, which is the
/// selection shape; the middle byte walks the whole range.
#[test]
fn every_middle_byte_agrees_with_the_regex_crate() {
    for b in 0u8..0x80 {
        let c = char::from(b);
        if c.is_control() {
            continue;
        }
        let e = regex::escape(&c.to_string());
        let pat = format!("(?i)a{e}b|c{e}d|e{e}f|g{e}h|i{e}j");
        let theirs = regex::Regex::new(&pat).unwrap();
        for lead in ["", "xx"] {
            for (x, y) in [('A', 'B'), ('a', 'b'), ('I', 'J'), ('i', 'j')] {
                let h = format!("{lead}{x}{c}{y}zz");
                let want = theirs.find(&h).map(|m| (m.start(), m.end()));
                // The macro cannot take a runtime pattern, so drive the same
                // fingerprint through `CiTeddy` directly with the same literals.
                let lits = [
                    format!("a{c}b"),
                    format!("c{c}d"),
                    format!("e{c}f"),
                    format!("g{c}h"),
                    format!("i{c}j"),
                ];
                let refs: Vec<&str> = lits.iter().map(String::as_str).collect();
                let t = regexity::helpers::CiTeddy::new(&refs).unwrap();
                assert_eq!(
                    t.find(h.as_bytes(), 0),
                    want,
                    "middle byte {b:#04x} on {h:?}"
                );
            }
        }
    }
}
