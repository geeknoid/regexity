//! Public captures contracts.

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

regex!(Kv, r"(\w+)=(\w+)");

#[test]
fn captures_iter_collects_all() {
    let pairs: Vec<(String, String)> = Kv
        .captures_iter("a=1 b=2 c=3")
        .map(|c| (c[1].to_string(), c[2].to_string()))
        .collect();
    assert_eq!(
        pairs,
        vec![
            ("a".into(), "1".into()),
            ("b".into(), "2".into()),
            ("c".into(), "3".into()),
        ]
    );
}
