#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::unwrap_used,
    clippy::panic,
    reason = "test/bench/example code"
)]
//! `(?n)` was accepted as a valid flag letter and then discarded in silence.
//!
//! `read_inline_options` listed `n` among the accepted letters and mapped it to
//! `(RegexOptions::NONE, false)` with the comment "'n' (explicit capture) not yet
//! modeled; ignore." The pre-scan accepted it identically, so the two walkers
//! agreed and the reconciliation assertion never fired.
//!
//! Under `(?n)`, .NET and PCRE make a bare `(…)` non-capturing, so only named
//! groups take a number. `(?n)(a)(?<x>b)` therefore has one capture group, `x`,
//! at index 1 — where this crate produced two, with `x` at index 2. Every
//! `caps.get(1)` and every `\1` then referred to different text.
//!
//! Verified live: `echo ab | grep -Po '(?n)(a)\1'` reports "reference to
//! non-existent subpattern" while `(?n)(?<x>a)(b)` matches; `python3` raises
//! "unknown extension ?n" and Node "Invalid group", so in the four dialects
//! without the flag it must be an error rather than a no-op.

use regexity::{Regex, regex};

regex!(Explicit, r"(?n)(a)(?<x>b)", dialect = DotNet);
regex!(ExplicitPcre, r"(?n)(a)(?<x>b)", dialect = Pcre);
// Scoped: the flag applies to the body of `(?n:…)` and stops at its `)`.
regex!(Scoped, r"(?n:(a))(b)", dialect = Pcre);
// Bare inside a group: it stops at that group's `)`, like every other inline
// flag — the rule established when the flag-leak defect was closed.
regex!(GroupScoped, r"((?n)(a))(b)", dialect = Pcre);
// `(?-n)` turns it back off.
regex!(Negated, r"(?n)(a)(?-n)(b)", dialect = Pcre);
// The control: without the flag, both groups capture.
regex!(Control, r"(a)(?<x>b)", dialect = DotNet);

/// Under `(?n)` only the named group takes a number.
#[test]
fn a_bare_group_does_not_capture_under_explicit_capture() {
    fn check(r: &impl Regex<str>, name: &str) {
        let caps = r
            .captures("ab")
            .expect("test fixture must compile or produce the expected match");
        assert_eq!(r.captures_len(), 2, "{name}: whole match plus `x` only");
        assert_eq!(caps.name("x").map(|m| m.as_str()), Some("b"), "{name}");
        assert_eq!(
            caps.get(1).map(|m| m.as_str()),
            Some("b"),
            "{name}: `x` is group 1"
        );
        assert!(caps.get(2).is_none(), "{name}");
    }
    check(&Explicit, "DotNet");
    check(&ExplicitPcre, "Pcre");
}

/// The control: the same pattern without the flag numbers both groups.
#[test]
fn without_the_flag_both_groups_capture() {
    let caps = Control
        .captures("ab")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(Control.captures_len(), 3);
    assert_eq!(caps.get(1).map(|m| m.as_str()), Some("a"));
    assert_eq!(caps.get(2).map(|m| m.as_str()), Some("b"));
    assert_eq!(caps.name("x").map(|m| m.as_str()), Some("b"));
}

/// `(?n:…)` scopes to its own body, so the following `(b)` still captures.
#[test]
fn the_scoped_form_stops_at_its_own_close() {
    let caps = Scoped
        .captures("ab")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(Scoped.captures_len(), 2);
    assert_eq!(caps.get(1).map(|m| m.as_str()), Some("b"));
}

/// A bare `(?n)` inside a group stops at that group's close.
#[test]
fn a_bare_flag_stops_at_the_enclosing_group() {
    // The outer `(` is read before the flag is set, so it captures; the inner
    // `(a)` does not; and `(b)` is outside the scope, so it captures again.
    let caps = GroupScoped
        .captures("ab")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(GroupScoped.captures_len(), 3);
    assert_eq!(caps.get(1).map(|m| m.as_str()), Some("a"));
    assert_eq!(caps.get(2).map(|m| m.as_str()), Some("b"));
}

/// `(?-n)` restores automatic capture for the rest of the scope.
#[test]
fn the_flag_can_be_switched_back_off() {
    let caps = Negated
        .captures("ab")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(Negated.captures_len(), 2);
    assert_eq!(caps.get(1).map(|m| m.as_str()), Some("b"));
}
