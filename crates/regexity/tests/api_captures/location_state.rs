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
fn capture_locations_and_numeric_templates_preserve_group_state() {
    let mut locs = NamedKv.capture_locations();
    assert!(NamedKv.captures_read(&mut locs, "a=1").is_some());
    assert_eq!(locs.len(), 3);
    assert!(!locs.is_empty());
    assert_eq!(locs.get(0), Some((0, 3)));
    assert!(locs.get(99).is_none());

    {
        let c = NamedKv
            .captures("a=1")
            .expect("test fixture must compile or produce the expected match");
        assert!(!c.is_empty());
        let mut s = String::new();
        c.expand("[${0}]", &mut s);
        assert_eq!(s, "[a=1]");
        let mut s2 = String::new();
        c.expand("${1}", &mut s2);
        assert_eq!(s2, "a");
    }
}

#[test]
fn capture_locations_fresh_is_empty() {
    // A freshly allocated buffer (before any read) has no slots.
    let locs = NamedKv.capture_locations();
    assert!(locs.is_empty());
    assert_eq!(locs.len(), 0);
    // After a successful read it is non-empty (group 0 is always present).
    let mut locs = NamedKv.capture_locations();
    assert!(NamedKv.captures_read(&mut locs, "k=v").is_some());
    assert!(!locs.is_empty());
}
