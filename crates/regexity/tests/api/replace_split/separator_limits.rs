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

regex!(Comma, r"\s*,\s*");

#[test]
fn split_and_splitn() {
    let parts: Vec<&str> = Comma.split("a, b ,c,d").collect();
    assert_eq!(parts, vec!["a", "b", "c", "d"]);

    let limited: Vec<&str> = Comma.splitn("a,b,c,d", 2).collect();
    assert_eq!(limited, vec!["a", "b,c,d"]);
}
