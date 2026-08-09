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

#[test]
fn empty_fields_and_split_limits_preserve_separators() {
    regex!(Sep, r"\s*,\s*");
    // Leading and trailing separators yield empty fields.
    let parts: Vec<&str> = Sep.split(",a,,b,").collect();
    assert_eq!(parts, vec!["", "a", "", "b", ""]);
    // splitn limit.
    let two: Vec<&str> = Sep.splitn("a,b,c", 2).collect();
    assert_eq!(two, vec!["a", "b,c"]);
    // splitn with limit 1 returns the whole string.
    let one: Vec<&str> = Sep.splitn("a,b,c", 1).collect();
    assert_eq!(one, vec!["a,b,c"]);
    // No separator => single field.
    assert_eq!(Sep.split("abc").collect::<Vec<_>>(), vec!["abc"]);
}
