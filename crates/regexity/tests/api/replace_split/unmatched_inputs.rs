//! Public replace split contracts.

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

use regexity::{Regex, regex};

regex!(Word, r"\w+");

regex!(NoMatch, r"zzz");

#[test]
fn replace_with_no_match_borrows() {
    // No match => the original is returned borrowed (no allocation path).
    assert_eq!(Word.replace("...", "X"), "...");
    assert_eq!(Word.replace_all("...", "X"), "...");
    assert_eq!(Word.replacen("...", 3, "X"), "...");
    assert_eq!(NoMatch.replace("hello world", "X"), "hello world");
}
