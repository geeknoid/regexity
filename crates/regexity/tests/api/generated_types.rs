#![deny(missing_debug_implementations)]
#![allow(missing_docs, clippy::unwrap_used, reason = "test/bench/example code")]
//! The generated matcher and set types must satisfy `C-DEBUG`.
//!
//! This file denies `missing_debug_implementations` at crate level on purpose:
//! that is exactly the configuration a downstream crate had when the generated
//! `pub struct` — which is emitted into *their* crate, outside the reach of the
//! `#[allow(warnings, …)]` the macro puts on its sibling module — tripped the
//! lint. Deleting the default derive makes this file fail to compile, so the
//! deny is the assertion; the `{:?}` checks below merely pin what it prints.

use regexity::{Regex, RegexSet, regex, regex_set};

regex!(pub Email, r"[a-z]+@[a-z]+");
regex_set!(pub Keywords, [r"if", r"else"]);

// Attribute forwarding is the documented way to put extra derives on the
// generated type. The default `Debug` must not collide with a forwarded one
// (`E0119`), and must not displace the derives the caller did ask for.
regex!(
    #[derive(Clone, Copy)]
    pub Digits,
    r"\d+"
);
regex!(
    #[derive(Debug, Clone)]
    pub Words,
    r"\w+"
);
regex_set!(
    #[derive(Debug)]
    pub Punctuation,
    [r"\.", r","]
);

#[test]
fn a_generated_matcher_implements_debug() {
    assert_eq!(format!("{Email:?}"), "Email");
    assert_eq!(format!("{Digits:?}"), "Digits");
    assert_eq!(format!("{Words:?}"), "Words");
}

#[test]
fn a_generated_set_implements_debug() {
    assert_eq!(format!("{Keywords:?}"), "Keywords");
    assert_eq!(format!("{Punctuation:?}"), "Punctuation");
}

/// Witnesses the bounds without cloning, which on a `Copy` type clippy rejects.
fn needs_clone_and_copy<T: Clone + Copy>(_: &T) {}

#[test]
fn forwarded_derives_still_arrive() {
    needs_clone_and_copy(&Digits);
    let copied = Digits;
    assert!(copied.is_match("42"), "the forwarded derives survived");
    assert!(Words.is_match("word"));
}

#[test]
fn the_derives_did_not_disturb_matching() {
    assert!(Email.is_match("user@example"));
    assert!(Keywords.is_match("else"));
    assert!(Punctuation.is_match("."));
}
