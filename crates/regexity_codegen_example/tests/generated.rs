//! Behaviour of the `build.rs`-generated matchers.
//!
//! Deliberately thin. The differential corpora already establish that `regexity`
//! matches correctly; what is unproven elsewhere, and proven here, is that a
//! matcher reached through the *generated source* path behaves the same as one
//! reached through `regex!` -- that nothing is lost writing tokens to a file and
//! `include!`ing them from a crate that never sees the macro.

use regexity::{Regex, RegexSet};
use regexity_codegen_example::{AfterSpace, Greeting, Ident, Number, Tokens};

#[test]
fn the_generated_matchers_find_matches() {
    let m = Ident
        .find("  value1 = 2")
        .expect("an identifier is present");
    assert_eq!(m.as_str(), "value1");
    assert_eq!(m.range(), 2..8);

    assert!(
        !Ident.is_match("1"),
        "an identifier may not start with a digit"
    );
}

#[test]
fn a_builder_option_survives_the_round_trip() {
    // `case_insensitive(true)` was set in build.rs and nowhere else; if the
    // option were dropped between the builder and the emitted source this is
    // where it would show.
    assert!(Greeting.is_match("Hey there"));
    assert!(Greeting.is_match("HELLO"));
    assert!(!Greeting.is_match("howdy"));
}

#[test]
fn a_generated_matcher_with_a_group_captures() {
    let caps = Number
        .captures("pi is 3.14159 or so")
        .expect("a number is present");
    assert_eq!(&caps[0], "3.14159");
    assert_eq!(Number.count("1 -2 3.5"), 3);
}

/// The dialect chosen in `build.rs` is not the default, and the construct it
/// enables is rejected outright by the default one -- so this failing would mean
/// the emitted code was compiled under the wrong profile.
#[test]
fn the_selected_dialect_reaches_the_generated_code() {
    let m = AfterSpace.find("one two").expect("a word follows a space");
    assert_eq!(m.as_str(), "two");
    assert!(
        !AfterSpace.is_match("word"),
        "with nothing before it, the lookbehind must fail"
    );
}

#[test]
fn the_generated_set_reports_every_matching_pattern() {
    let hits: Vec<usize> = Tokens.matches("abc").into_iter().collect();
    assert_eq!(hits, vec![1], "only the lowercase-run pattern matches");

    let hits: Vec<usize> = Tokens.matches("12 ab").into_iter().collect();
    assert_eq!(hits, vec![0, 1, 2]);

    assert!(!Tokens.is_match("!!"));
}
