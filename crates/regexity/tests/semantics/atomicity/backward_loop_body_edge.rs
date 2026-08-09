#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::unwrap_used,
    clippy::panic,
    clippy::regex_creation_in_loops,
    dead_code,
    reason = "test/bench/example code"
)]
//! `try_make_atomic` proves a loop safe to fix atomically by showing that giving one
//! iteration back is useless: the character exposed at the give-back boundary cannot
//! satisfy what the loop's neighbour requires.
//!
//! Both sides of that comparison have a direction. The neighbour side always knew it
//! -- `adjacent_required_set(node, backward)` is "its first character going forward,
//! its last going backward". The body side did not: `node_first_class` took no
//! direction and always returned the *leftmost* class.
//!
//! So a backward walk compared the body's **first** class against the predecessor's
//! **last** class, two quantities with nothing to do with each other, and could report
//! "disjoint" -- licensing atomicity -- when the true edge classes overlap.
//!
//! The `one_width` disjunct is what exposes it. The alternative `node_chars_within`
//! check forces every character of the body into one class, so first and last coincide
//! and the proof survives either direction. `one_width` skips that check, and is
//! exactly the case where a body can have two different edges: `(?:ab)+` is two wide,
//! starts with `a`, ends with `b`.
//!
//! Every case is checked against the `regex` crate, because what this pins is a
//! *silent* wrong answer -- no error, just a `false` where a match exists.

use regexity::{Regex, regex};

include!("../../support/strategy.rs");

#[track_caller]
fn agree(ours: bool, pat: &str, haystack: &str) {
    let theirs = regex::Regex::new(pat)
        .expect("test fixture must compile or produce the expected match")
        .is_match(haystack);
    assert_eq!(ours, theirs, "`{pat}` on {haystack:?}");
}

// Every pattern in this file is wrapped in a capture group, which is
// load-bearing: without it the DFA tier claims these patterns, and a table has
// no notion of atomicity at all, so neither the strategy assertions nor the
// answers would say anything about the loop's give-back edge. A capture makes a
// pattern ineligible for the table without changing which prefilter the
// backtracker picks -- the controls below still report `Literal` -- so the
// distinction this file exists to draw survives. The group is never read.

// The reported case, which *was* reached through the reverse-inner literal
// prefilter and now declines it -- see `each_case_still_takes_the_path_its_comment_names`.
// `(?:ab)+`
// is fixed-width so `one_width` holds and `node_chars_within` is skipped. Walking
// backward from `xyzzy`, the loop's give-back edge is its **last** class, `b`, and
// the predecessor `[bc]` requires `b` or `c` -- they overlap, so the loop must stay
// able to give an iteration back. Judged forward the edge looks like `a`, which is
// disjoint from `[bc]`, and the loop was wrongly fixed atomic.
regex!(ReverseInner, r"([bc](?:ab)+xyzzy)");

// A lookbehind body: `mla` re-directs correctly, so this reaches the same defect from
// an ordinary forward pattern.
regex!(Lookbehind, r"(abab(?<=b(?:ab)+))", dialect = DotNet);

// Longer fixed-width body, to show the defect is about the edges differing rather
// than about a two-character body specifically.
regex!(ThreeWide, r"([cd](?:abc)+zzz)");

#[test]
fn a_backward_walked_loop_tests_its_own_trailing_edge() {
    for h in [
        "aababxyzzy",
        "ababxyzzy",
        "babxyzzy",
        "cababxyzzy",
        "aabababxyzzy",
        "aabab",
        "xyzzy",
        "aababxyzz",
    ] {
        agree(ReverseInner.is_match(h), r"([bc](?:ab)+xyzzy)", h);
    }
    // The one that started it: `[bc]` takes the `b` at 1, `(?:ab)+` takes 2..6.
    assert!(ReverseInner.is_match("aababxyzzy"));
    assert_eq!(
        ReverseInner
            .find("aababxyzzy")
            .map(|m| (m.start(), m.end())),
        Some((2, 10))
    );
}

#[test]
fn the_defect_does_not_depend_on_the_body_being_two_wide() {
    for h in [
        "cabcabczzz",
        "abcabczzz",
        "dabcabczzz",
        "cabczzz",
        "cabcabc",
    ] {
        agree(ThreeWide.is_match(h), r"([cd](?:abc)+zzz)", h);
    }
}

#[test]
fn a_lookbehind_body_reaches_the_same_comparison() {
    // `regex` has no lookbehind, so this one is pinned against the known-correct
    // answer that PCRE, Perl and .NET all give: `abab` matches at 0..4.
    assert!(Lookbehind.is_match("abab"));
    assert_eq!(
        Lookbehind.find("abab").map(|m| (m.start(), m.end())),
        Some((0, 4))
    );
}

// The fix must decline only what is unsound. Each of these keeps its atomicity in the
// backward direction -- the body's first and last classes coincide, so the direction
// the edge is taken from cannot matter. They are here so that widening the fix into a
// blanket refusal shows up as lost work rather than passing silently.
regex!(SameEdges, r"([c](?:aa)+zzz)");
regex!(WithinOneClass, r"([c](?:a|aa)+zzz)");

/// The controls are the half of this file that no match result can check: a fix
/// widened into a blanket refusal answers every haystack above correctly and
/// merely stops optimising, which is what "shows up as lost work rather than
/// passing silently" was asking for and did not get.
///
/// It also corrects the comments on the defect cases. They say they are "reached
/// through the reverse-inner literal prefilter"; that was true before the fix,
/// and the fix works by making the loop refuse to be fixed atomic, which is what
/// then makes the prefilter decline. Selecting no prefilter is the *evidence*
/// that the loop can still give an iteration back.
#[test]
fn each_case_still_takes_the_path_its_comment_names() {
    for (pat, dialect, strategy) in [
        // The loop stays give-back-able, so the backward-walking prefilter is
        // declined and the generic scan runs.
        (r"([bc](?:ab)+xyzzy)", Dialect::Pcre, SearchStrategy::None),
        (r"([cd](?:abc)+zzz)", Dialect::Pcre, SearchStrategy::None),
        // Lookbehind uses the shared non-regular execution budget, so a
        // CPS-validating reverse prefilter is declined, while the non-CPS
        // forward literal scan remains available.
        (
            r"(abab(?<=b(?:ab)+))",
            Dialect::DotNet,
            SearchStrategy::Literal,
        ),
        // The controls: edges that coincide, so the direction the edge is taken
        // from cannot matter, atomicity survives and the literal scan is kept.
        (r"([c](?:aa)+zzz)", Dialect::Pcre, SearchStrategy::None),
        (r"([c](?:a|aa)+zzz)", Dialect::Pcre, SearchStrategy::None),
    ] {
        assert_compiles_to(pat, dialect, strategy);
    }
}

#[test]
fn a_body_whose_edges_coincide_stays_atomic() {
    for h in ["caazzz", "caaaazzz", "caaazzz", "czzz", "caa"] {
        agree(SameEdges.is_match(h), r"([c](?:aa)+zzz)", h);
        agree(WithinOneClass.is_match(h), r"([c](?:a|aa)+zzz)", h);
    }
}
