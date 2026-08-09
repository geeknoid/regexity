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

regex!(ManyGroups, r"(\d)(\d)(\d)(\d)(\d)(\d)(\d)(\d)(\d)(\d)");

regex!(OptThenB, r"(a)?(b)");

#[test]
fn sub_capture_matches_iter_and_size_hint() {
    // `Captures::iter` yields every group slot (None for non-participating),
    // with an exact size_hint.
    let c = OptThenB
        .captures("b")
        .expect("test fixture must compile or produce the expected match"); // (a)? did not participate
    let mut it = c.iter();
    assert_eq!(it.size_hint(), (3, Some(3)));
    let first = it
        .next()
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(first.map(|m| m.as_str()), Some("b")); // group 0
    assert_eq!(it.size_hint(), (2, Some(2)));
    assert_eq!(
        it.next()
            .expect("test fixture must compile or produce the expected match"),
        None
    ); // group 1, absent
    assert_eq!(
        it.next()
            .expect("test fixture must compile or produce the expected match")
            .map(|m| m.as_str()),
        Some("b")
    ); // group 2
    assert!(it.next().is_none());
    assert_eq!(it.size_hint(), (0, Some(0)));
    // Full collect length matches group count.
    assert_eq!(c.iter().count(), 3);
}

#[test]
fn captures_and_sub_capture_matches_are_cloneable() {
    let caps = ManyGroups
        .captures("0123456789")
        .expect("test fixture must compile or produce the expected match");
    let cloned = caps.clone();
    assert_eq!(cloned.len(), caps.len());
    assert_eq!(cloned.overall().as_str(), caps.overall().as_str());
    // The heap-backed group storage clones independently of the original.
    assert_eq!(cloned.get(5).map(|m| m.as_str()), Some("4"));

    let it = caps.iter();
    let cloned_it = it.clone();
    assert_eq!(cloned_it.count(), caps.iter().count());
}
