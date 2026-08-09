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
//! Back-reference support (a .NET feature the `regex` crate lacks, so there is
//! no differential oracle — expectations are pinned explicitly).

use regexity::{Regex, regex};

regex!(Doubled, r"(\w)\1", dialect = Pcre);
regex!(DoubledWord, r"\b(\w+)\s+\1\b", dialect = Pcre);
regex!(Tag, r"<(\w+)>.*?</\1>", dialect = Pcre);
regex!(NamedDup, r"(?<c>\w)\k<c>", dialect = Pcre);
regex!(PyNamedDup, r"(?P<c>\w)(?P=c)", dialect = Pcre);
regex!(NumberedAlt, r"(a|b)(c|d)\2\1", dialect = Pcre);
regex!(UnboundedBackref, r"\A((?:a.)|(?:.a))+\1\z", dialect = Pcre);

#[test]
fn single_char_backref() {
    assert!(Doubled.is_match("hello")); // "ll"
    assert_eq!(Doubled.find("book").map(|m| m.as_str()), Some("oo"));
    assert_eq!(
        Doubled.find("aXbb").map(|m| (m.start(), m.end())),
        Some((2, 4))
    );
    assert!(!Doubled.is_match("abcdef"));
}

#[test]
fn repeated_word_backref() {
    assert_eq!(
        DoubledWord.find("the the end").map(|m| m.as_str()),
        Some("the the")
    );
    assert!(!DoubledWord.is_match("the end"));
}

#[test]
fn balanced_tag_backref() {
    let c = Tag
        .captures("<b>hi</b>")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        c.get(0)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "<b>hi</b>"
    );
    assert_eq!(
        c.get(1)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "b"
    );
    assert!(!Tag.is_match("<b>hi</i>"));
}

#[test]
fn named_backreferences() {
    assert!(NamedDup.is_match("aa"));
    assert!(!NamedDup.is_match("ab"));
    assert!(PyNamedDup.is_match("zz"));
    assert!(!PyNamedDup.is_match("zx"));
}

#[test]
fn multiple_numbered_backrefs() {
    // (a|b)(c|d)\2\1  => e.g. "acca", "bddb"
    assert!(NumberedAlt.is_match("acca"));
    assert!(NumberedAlt.is_match("bddb"));
    assert!(!NumberedAlt.is_match("acac"));
}

#[test]
fn bounded_non_regular_backtracking_retries_past_the_initial_step_limit() {
    let mut miss = "aa".repeat(24);
    miss.push_str("ac");
    assert!(!UnboundedBackref.is_match(&miss));
}

regex!(CaseiAsciiGroup, r"(k)\1", dialect = Pcre, case_insensitive);

/// An all-ASCII backreference group still has to fold against non-ASCII text,
/// which is why a `&str` matcher cannot be given the byte-wise ASCII
/// comparator even when the compiler can prove the group captures only ASCII.
#[test]
fn ascii_group_folds_against_non_ascii_text() {
    // U+212A KELVIN SIGN case-folds to `k`, and is three bytes to `k`'s one.
    assert_eq!(
        CaseiAsciiGroup.find("k\u{212a}").map(|m| m.as_str()),
        Some("k\u{212a}")
    );
    assert_eq!(
        CaseiAsciiGroup.find("\u{212a}K").map(|m| m.as_str()),
        Some("\u{212a}K")
    );
    // And a genuine ASCII mismatch is still a mismatch.
    assert_eq!(CaseiAsciiGroup.find("kx"), None);
}
