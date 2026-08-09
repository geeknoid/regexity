//! Public captures contracts.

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

regex!(FewGroups, r"(\w)(\w)");

regex!(ManyGroups, r"(\d)(\d)(\d)(\d)(\d)(\d)(\d)(\d)(\d)(\d)");

#[test]
fn capture_storage_inline_and_heap() {
    // Few groups -> inline storage.
    let c = FewGroups
        .captures("ab")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(c.len(), 3);
    assert_eq!(
        c.get(1)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "a"
    );
    assert!(c.get(9).is_none());
    // Many groups -> heap storage.
    let c = ManyGroups
        .captures("0123456789")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(c.len(), 11);
    assert_eq!(
        c.get(10)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "9"
    );
}

regex!(
    TenGroups,
    r"(?<first>\d)(\d)(\d)(\d)(\d)(\d)(\d)(\d)(\d)(\d)"
);

regex!(OptThenB, r"(a)?(b)");

#[test]
fn capture_storage_exact_spans_inline_and_heap() {
    // Inline storage (few groups): exact spans, a non-participating group, and an
    // out-of-range index.
    let c = OptThenB
        .captures("b")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(c.get(0).map(|m| m.range()), Some(0..1));
    assert!(c.get(1).is_none()); // (a)? did not participate
    assert_eq!(c.get(2).map(|m| m.range()), Some(0..1));
    assert!(c.get(5).is_none());
    // Heap storage (>9 groups): exact span of a late group.
    let c = TenGroups
        .captures("0123456789")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(c.get(1).map(|m| m.range()), Some(0..1));
    assert_eq!(c.get(10).map(|m| m.range()), Some(9..10));
    assert!(c.get(11).is_none());
}

regex!(SevenGroups, r"(a)(b)(c)(d)(e)(f)(g)");

#[test]
fn captures_get_at_inline_boundary() {
    // 7 explicit groups + group 0 = 8 slots (the inline capacity); `get` at the
    // slot count must be `None`.
    let c = SevenGroups
        .captures("abcdefg")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(c.len(), 8);
    assert_eq!(c.get(7).map(|m| m.as_str()), Some("g"));
    assert!(c.get(8).is_none());
}
