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

regex!(Date, r"(?<y>\d{4})-(?<m>\d{2})-(?<d>\d{2})");

#[test]
fn named_and_indexed_group_access() {
    let c = Date
        .captures("2024-01-31")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        c.get(0)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "2024-01-31"
    );
    assert_eq!(
        c.name("y")
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "2024"
    );
    assert_eq!(c.name_text("m"), Some("01"));
    assert_eq!(&c[3], "31"); // Index<usize>
    assert_eq!(&c["d"], "31"); // Index<&str>
    assert_eq!(c.len(), 4); // whole match + 3 groups
    assert!(c.name("missing").is_none());
}

#[test]
fn extract_destructures_groups() {
    let (whole, [y, m, d]) = Date
        .captures("2024-01-31")
        .expect("test fixture must compile or produce the expected match")
        .extract();
    assert_eq!(whole, "2024-01-31");
    assert_eq!([y, m, d], ["2024", "01", "31"]);
}
