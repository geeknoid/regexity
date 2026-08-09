#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::panic,
    clippy::unwrap_used,
    reason = "test code"
)]

//! Regression: a one-pass state's acceptance is gated by the byte on its
//! right, and must stay gated.
//!
//! After consuming `foo`, `(?-u:\bfoo\b)` reaches a match only when the next
//! byte is a non-word one. A one-pass state holds a single accept outcome, so
//! building it by keeping whichever byte class happened to accept -- and
//! discarding the classes that did not -- turns the trailing `\b` into no
//! assertion at all and reports a match for `foo` inside `foobar`. See
//! `regexity_macros_impl`'s `dfa::onepass::Builder::process`, which routes the
//! refusing classes to a dead state instead.
//!
//! The forcing is the point: the one-pass backend has no unforced selection
//! route today, so without `force_backend = OnePass` this file would compile
//! to the ordinary matcher and test nothing about one-pass acceptance. The
//! `RegexBuilder` assertion below is what proves the force took effect --
//! forcing an ineligible backend falls back to the ordinary decision rather
//! than failing the build.

use regexity::{Regex, regex};
use regexity_macros_impl::{PlanBackend, RegexBuilder};

regex!(Word, r"(?-u:\bfoo\b)", force_backend = OnePass);
regex!(
    WordOrLonger,
    r"(?-u:\bfoo(?:d\b|\b))",
    force_backend = OnePass
);

#[test]
fn the_pattern_really_compiled_through_the_one_pass_backend() {
    for pattern in [r"(?-u:\bfoo\b)", r"(?-u:\bfoo(?:d\b|\b))"] {
        let facts = RegexBuilder::new("OnePassBoundary", pattern)
            .force_backend(PlanBackend::OnePass)
            .codegen_facts()
            .expect("pattern compiles");
        assert_eq!(
            facts.backends.chosen,
            PlanBackend::OnePass,
            "{pattern} did not compile through the one-pass backend"
        );
    }
}

#[test]
fn a_trailing_word_boundary_refuses_a_word_byte_on_the_right() {
    assert!(!Word.is_match("foobar"));
    assert!(!Word.is_match("xfoobar"));
    assert!(Word.is_match("foo"));
    assert!(Word.is_match("foo bar"));
    assert_eq!(
        Word.find("a foo b").map(|m| (m.start(), m.end())),
        Some((2, 5))
    );
}

#[test]
fn a_gated_acceptance_does_not_suppress_a_longer_alternative() {
    assert_eq!(
        WordOrLonger.find("food ").map(|m| (m.start(), m.end())),
        Some((0, 4))
    );
    assert_eq!(
        WordOrLonger.find("foo ").map(|m| (m.start(), m.end())),
        Some((0, 3))
    );
    assert!(!WordOrLonger.is_match("foobar"));
}
