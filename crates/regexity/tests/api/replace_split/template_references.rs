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

regex!(NamedKv, r"(?<k>\w+)=(?<v>\w+)");

#[test]
fn expand_template_edge_cases() {
    let c = NamedKv
        .captures("key=val")
        .expect("test fixture must compile or produce the expected match");
    let mut s = String::new();
    c.expand("${k}=${v}", &mut s);
    assert_eq!(s, "key=val");
    // `$$` is a literal dollar; unknown names expand to empty.
    let mut s2 = String::new();
    c.expand("$$ ${missing} $0", &mut s2);
    assert!(s2.starts_with('$'));
}

regex!(
    TenGroups,
    r"(?<first>\d)(\d)(\d)(\d)(\d)(\d)(\d)(\d)(\d)(\d)"
);

#[test]
fn expand_template_numeric_named_and_literals() {
    let c = TenGroups
        .captures("0123456789")
        .expect("test fixture must compile or produce the expected match");
    // Single- and multi-digit `$N`.
    let mut s = String::new();
    c.expand("$1", &mut s);
    assert_eq!(s, "0");
    s.clear();
    c.expand("$10", &mut s);
    assert_eq!(s, "9");
    // `${name}` and `$0`/`${0}` whole match.
    s.clear();
    c.expand("${first}-$0", &mut s);
    assert_eq!(s, "0-0123456789");
    // A `$` before a word character starts a *name*, so `$z` is the unknown
    // group `z` and expands to nothing (this is what the `regex` crate does).
    s.clear();
    c.expand("a$z", &mut s);
    assert_eq!(s, "a");
    // A `$` before a non-word character has no name after it, so it stays literal.
    s.clear();
    c.expand("a$-b", &mut s);
    assert_eq!(s, "a$-b");
    // A trailing `$` (no following char) is emitted literally.
    s.clear();
    c.expand("x$", &mut s);
    assert_eq!(s, "x$");
    // An unbraced name is the longest run of word characters, so `$1x` is the
    // unknown name `1x` rather than group 1 followed by `x`.
    s.clear();
    c.expand("$1x", &mut s);
    assert_eq!(s, "");
    s.clear();
    c.expand("${1}x", &mut s);
    assert_eq!(s, "0x");
    // A bare `$name` resolves just like `${name}`.
    s.clear();
    c.expand("$first", &mut s);
    assert_eq!(s, "0");
    // `$$` is a single literal `$`.
    s.clear();
    c.expand("$$1", &mut s);
    assert_eq!(s, "$1");
    // Unknown `${name}` expands to empty.
    s.clear();
    c.expand("[${nope}]", &mut s);
    assert_eq!(s, "[]");
}
