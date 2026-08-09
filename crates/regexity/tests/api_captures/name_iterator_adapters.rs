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

regex!(NamedKv, r"(?<k>\w+)=(?<v>\w+)");

#[test]
fn capture_names_nth_and_last() {
    // `nth` and `last` are overridden to delegate to the underlying slice
    // iterator rather than stepping one element at a time.
    let mut names = NamedKv.capture_names();
    let total = NamedKv.capture_names().count();
    assert!(total >= 3);
    assert_eq!(names.nth(1), Some(Some("k")));
    // `nth` consumed through index 1, so the next item is index 2.
    assert_eq!(names.next(), Some(Some("v")));

    let last = NamedKv.capture_names().last();
    assert_eq!(last, Some(Some("v")));
    // `last` on an already-exhausted iterator yields `None`.
    let mut drained = NamedKv.capture_names();
    for _ in 0..total {
        let _ = drained.next();
    }
    assert_eq!(drained.last(), None);
}
