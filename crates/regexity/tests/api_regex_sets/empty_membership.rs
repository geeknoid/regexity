//! Public regex sets contracts.

#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::unwrap_used,
    clippy::panic,
    clippy::unreadable_literal,
    clippy::field_reassign_with_default,
    clippy::needless_collect,
    clippy::too_long_first_doc_paragraph,
    clippy::missing_panics_doc,
    reason = "test/bench/example code"
)]

use regexity::{RegexSet, regex_set};

#[test]
fn set_matches_is_empty_and_iter() {
    regex_set!(S, [r"\d+", r"[a-z]+"]);
    let m = S.matches("abc123");
    assert!(!m.is_empty());
    assert!(m.matched_any());
    assert_eq!(m.len(), 2);
    let none = S.matches("...");
    assert!(!none.matched_any());
    assert_eq!(none.iter().count(), 0);
}

regex_set!(EmptySet, []);

regex_set!(TwoPat, [r"\d+", r"[a-z]+"]);

#[test]
fn regex_set_is_empty_and_set_matches_is_empty() {
    assert!(EmptySet.is_empty());
    assert!(!TwoPat.is_empty());
    // SetMatches::is_empty reflects the pattern count, not whether any matched.
    assert!(EmptySet.matches("anything").is_empty());
    assert!(!TwoPat.matches("...").is_empty());
    assert!(!TwoPat.matches("a1").is_empty());
}
