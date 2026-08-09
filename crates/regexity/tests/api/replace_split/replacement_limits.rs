//! Public replace split contracts.

#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::unwrap_used,
    clippy::panic,
    clippy::unreadable_literal,
    clippy::field_reassign_with_default,
    clippy::too_long_first_doc_paragraph,
    clippy::missing_panics_doc,
    reason = "test/bench/example code"
)]

use regexity::{Regex, regex};

regex!(Word, r"\w+");

#[test]
fn replacen_limits_replacements() {
    assert_eq!(Word.replacen("a b c d", 2, "X"), "X X c d");
}
