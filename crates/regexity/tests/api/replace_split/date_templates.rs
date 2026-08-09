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

regex!(Date, r"(?<y>\d{4})-(?<m>\d{2})-(?<d>\d{2})");

regex!(Word, r"\w+");

#[test]
fn expand_template() {
    let c = Date
        .captures("2024-01-31")
        .expect("test fixture must compile or produce the expected match");
    let mut out = String::new();
    c.expand("${d}/${m}/${y}", &mut out);
    assert_eq!(out, "31/01/2024");
}

#[test]
fn replace_with_template_and_closure() {
    // `${name}` templates (named groups must be braced).
    assert_eq!(
        Date.replace("on 2024-01-31!", "${d}-${m}-${y}"),
        "on 31-01-2024!"
    );
    // Closure replacer.
    let shout = Word.replace_all("hi there", |c: &regexity::Captures| c[0].to_uppercase());
    assert_eq!(shout, "HI THERE");
}
