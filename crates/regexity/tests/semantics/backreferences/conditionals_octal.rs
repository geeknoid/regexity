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
//! Conditionals `(?(id)yes|no)` and `(?(lookaround)yes|no)`, and octal escapes
//! (`\101`), both .NET features the `regex` crate lacks.

use regexity::{Regex, regex};

regex!(CondGroup, r"^(a)?(?(1)b|c)$", dialect = Pcre);
regex!(CondNoElse, r"^(\d)?(?(1)\w)$", dialect = Pcre);
regex!(CondLookahead, r"(?(?=\d)\d+|[a-z]+)", dialect = Pcre);

regex!(OctalAbc, r"\101\102\103", octal, dialect = Pcre); // A B C
regex!(OctalLow, r"\0", octal, dialect = Pcre); // NUL
regex!(OctalBackrefMix, r"(a)\1\141", octal, dialect = Pcre); // group1 then 'a'

#[test]
fn conditional_on_group_presence() {
    // If group 1 matched 'a', require 'b'; otherwise require 'c'.
    assert!(CondGroup.is_match("ab"));
    assert!(CondGroup.is_match("c"));
    assert!(!CondGroup.is_match("ac"));
    assert!(!CondGroup.is_match("b"));
    assert!(!CondGroup.is_match("a"));
}

#[test]
fn conditional_optional_branch() {
    assert!(CondNoElse.is_match("1x"));
    assert!(CondNoElse.is_match("")); // group absent => empty "no" branch
    assert!(!CondNoElse.is_match("1 "));
    assert!(!CondNoElse.is_match("1")); // group present => requires a \w after
}

#[test]
fn conditional_on_lookahead() {
    assert_eq!(CondLookahead.find("123").map(|m| m.as_str()), Some("123"));
    assert_eq!(CondLookahead.find("abc").map(|m| m.as_str()), Some("abc"));
}

#[test]
fn octal_escapes() {
    assert_eq!(OctalAbc.find("xABCy").map(|m| m.as_str()), Some("ABC"));
    assert!(OctalLow.is_match("\u{0}"));
}

#[test]
fn octal_vs_backreference_disambiguation() {
    // \1 is a back-reference (group 1), \141 is octal 'a'.
    assert_eq!(OctalBackrefMix.find("aaa").map(|m| m.as_str()), Some("aaa"));
    assert!(!OctalBackrefMix.is_match("aba"));
}
