#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::unwrap_used,
    clippy::panic,
    reason = "test code"
)]
//! .NET's shared numbering for duplicate capture names.
//!
//! `(?<a>x)(?<a>y)` is one capturing group in .NET, not two: both declarations
//! take the same number, and the group reports whichever declaration
//! participated *last*. Every other engine modelled here rejects the pattern —
//! PCRE without `(?J)`, Python and JavaScript all do — so this is the `DotNet`
//! dialect only.
//!
//! Every expectation below was read off `System.Text.RegularExpressions` on
//! .NET 8, including `Regex.GetGroupNumbers()`, rather than from the
//! documentation.

use regexity::{Captures, Regex, regex};

// Two declarations, both participating: the last one wins.
regex!(Both, r"(?<a>x)(?<a>y)", dialect = DotNet);
// Two declarations, one per branch: whichever matched supplies the text.
regex!(Alternatives, r"(?<a>x)|(?<a>y)", dialect = DotNet);
// A distinct name in between still takes the next number, so `a` is 1 and `b` 2.
regex!(Interleaved, r"(?<a>x)(?<b>y)(?<a>z)", dialect = DotNet);
// An unnamed group ahead of the pair: `a` shares one number after it.
regex!(AfterUnnamed, r"(w)(?<a>x)(?<a>y)", dialect = DotNet);
// A backreference to the shared group sees its latest value, so this matches
// `xyy` and not `xyx`.
regex!(Backreferenced, r"(?<a>x)(?<a>y)\k<a>", dialect = DotNet);
// A non-participating first declaration leaves the group to the second.
regex!(FirstOptional, r"(?<a>ab)?(?<a>c)", dialect = DotNet);

#[track_caller]
fn named<'h, R: Regex>(re: &R, haystack: &'h str, name: &str) -> Option<&'h str> {
    let caps: Captures<'h, str> = re.captures(haystack)?;
    caps.name(name).map(|m| m.as_str())
}

#[test]
fn a_duplicate_name_is_one_group_not_two() {
    // `Regex.GetGroupNumbers()` on .NET 8 returns `{0, 1}` for every pattern
    // here that declares `a` twice and nothing else.
    assert_eq!(Both.captures_len(), 2, "the whole match plus one group");
    assert_eq!(Alternatives.captures_len(), 2);
    assert_eq!(Backreferenced.captures_len(), 2);
    assert_eq!(FirstOptional.captures_len(), 2);
    // `{0, 1, 2}`: the distinct name takes the next number rather than sharing.
    assert_eq!(Interleaved.captures_len(), 3);
    assert_eq!(AfterUnnamed.captures_len(), 3);
}

#[test]
fn the_last_participating_declaration_supplies_the_text() {
    assert_eq!(named(&Both, "xy", "a"), Some("y"));
    assert_eq!(named(&Interleaved, "xyz", "a"), Some("z"));
    assert_eq!(named(&Interleaved, "xyz", "b"), Some("y"));
    assert_eq!(named(&AfterUnnamed, "wxy", "a"), Some("y"));
}

#[test]
fn whichever_branch_matched_supplies_the_text() {
    assert_eq!(named(&Alternatives, "x", "a"), Some("x"));
    assert_eq!(named(&Alternatives, "y", "a"), Some("y"));
}

#[test]
fn a_non_participating_declaration_does_not_clear_the_group() {
    assert_eq!(named(&FirstOptional, "c", "a"), Some("c"));
    assert_eq!(named(&FirstOptional, "abc", "a"), Some("c"));
}

#[test]
fn a_backreference_sees_the_shared_group() {
    // .NET matches `xyy` here and rejects `xyx`: `\k<a>` reads the group's
    // *latest* value, which the second declaration wrote.
    assert!(Backreferenced.is_match("xyy"));
    assert!(!Backreferenced.is_match("xyx"));
}

#[test]
fn the_shared_number_reaches_the_public_name_table() {
    let names: Vec<Option<&str>> = Interleaved.capture_names().collect();
    assert_eq!(names, vec![None, Some("a"), Some("b")]);
}
