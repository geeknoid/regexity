#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::unwrap_used,
    clippy::panic,
    clippy::regex_creation_in_loops,
    dead_code,
    reason = "test/bench/example code"
)]
//! `LoopKind::Atomic` in the tree means "backtracking into this loop cannot
//! help". That is a claim about the node which runs *after* the loop, so it is
//! only true of one direction of travel, which is why `reduce` takes the
//! direction as an argument.
//!
//! The reverse inner-literal and trailing class-pair prefilters walk part of the
//! pattern backward while the tree they walk was reduced forward. Trusting the
//! recorded atomicity there honours a decision made about the wrong neighbour,
//! and the loop then refuses to give back characters the other direction still
//! needs.
//!
//! Every case is checked against the `regex` crate, because the bug this pins is
//! a *silent* wrong answer -- no error, just a `false` where a match exists.

use regexity::{Regex, regex};

include!("support/strategy.rs");

#[track_caller]
fn agree(ours: bool, pat: &str, haystack: &str) {
    let theirs = regex::Regex::new(pat).unwrap().is_match(haystack);
    assert_eq!(ours, theirs, "`{pat}` on {haystack:?}");
}

// The patterns whose prefilter this file is about are wrapped in a capture
// group, which is load-bearing: without it the DFA tier claims them, and a
// table selects no prefilter and has no notion of atomicity, so both the
// strategy assertions and the answers would stop saying anything about the
// backward walk. A capture makes a pattern ineligible for the table without
// changing which prefilter the backtracker picks. The group is never read.

// The reported case. Forward, `c+` is followed by `_` and is safely atomic.
// Backward from the `_` it is followed by `z|cc`, whose first set contains `c`,
// so the backward walk must be able to hand a `c` back to the alternation. It
// cannot, so the prefilter is now declined outright rather than trusted.
regex!(Reported, r"((?:z|cc)c+_)");

// Anchored, to show the defect is in the prefix walk itself and not in choosing
// where to start: a search that only ever begins at 0 got this wrong too.
regex!(Anchored, r"^((?:z|cc)c+_)");

// Branches of equal length, so the alternation compiles to a sequential chain
// rather than a first-byte switch. The dispatch shape is not what matters.
regex!(EqualBranches, r"((?:zz|cc)c+_)");

// A two-character literal, so the run the prefilter selects is longer than one.
regex!(LongerLiteral, r"((?:z|cc)c+__)");

// Trailing class pair rather than an inner literal: the other backward-walking
// prefilter, `detect_trailing_classpair`. Like `Reported` it now declines rather
// than mis-walking -- see `each_case_still_selects_the_prefilter_its_comment_names`.
regex!(ClassPair, r"((?:z|cc)c+[_-][ab])");

#[test]
fn a_backward_prefilter_prefix_can_still_backtrack_into_a_loop() {
    for h in [
        "ccc_", "cccc_", "ccccc_", "cc_", "zc_", "zcc_", "ccc", "c_", "xccc_", " ccc_", "cccc",
    ] {
        agree(Reported.is_match(h), r"((?:z|cc)c+_)", h);
        agree(Anchored.is_match(h), r"^((?:z|cc)c+_)", h);
    }
    // The one that started it: `cc` at 0..2, `c+` takes index 2, `_` matches.
    assert!(Reported.is_match("ccc_"));
    assert!(Anchored.is_match("ccc_"));
}

#[test]
fn the_defect_does_not_depend_on_the_alternation_dispatch_shape() {
    for h in ["zzccc_", "ccc_", "cccc_", "zzc_", "zzcc_", "cc_"] {
        agree(EqualBranches.is_match(h), r"((?:zz|cc)c+_)", h);
    }
    assert!(EqualBranches.is_match("ccc_"));
}

#[test]
fn the_defect_does_not_depend_on_the_literal_being_one_character() {
    for h in ["ccc__", "cccc__", "cc__", "zc__", "ccc_", "ccc___"] {
        agree(LongerLiteral.is_match(h), r"((?:z|cc)c+__)", h);
    }
    assert!(LongerLiteral.is_match("ccc__"));
}

#[test]
fn the_trailing_class_pair_prefilter_walks_its_prefix_backward_too() {
    for h in [
        "ccc_a", "cccc-b", "cc_a", "zc-b", "ccc_", "ccc_c", "ccccc-a",
    ] {
        agree(ClassPair.is_match(h), r"((?:z|cc)c+[_-][ab])", h);
    }
    assert!(ClassPair.is_match("ccc_a"));
}

// The check that declines these prefilters must decline only what is unsound.
// Each of these keeps a backward-walked prefix whose atomicity does hold in that
// direction -- either because the loop runs last in the backward walk (nothing
// follows it to backtrack for) or because its class really is disjoint from its
// backward neighbour. They are here so that widening the guard into a blanket
// refusal is visible as lost work rather than passing silently.
regex!(LoopRunsLast, r"\w+foo");
regex!(DisjointBackward, r"[a-y]+cc_");
regex!(TwoLoops, r"\d{3}-\d{4}abc");

/// The controls above are the load-bearing half of this file, and asserting a
/// match result does not make them so: a guard widened into a blanket refusal
/// answers every haystack correctly and merely stops prefiltering. This says
/// which prefilter each one still selects, so lost work fails rather than passes.
///
/// The four cases the defect is about are here too, reporting the *absence* of a
/// backward-walking prefilter. That is the shape of the fix -- the atomicity the
/// forward reduction recorded cannot be re-derived backward, so the prefilter
/// declines and the generic path runs. Their file comments say they are "reached
/// through" the reverse-inner and trailing class-pair prefilters; that describes
/// the pre-fix behaviour, which is why they returned a wrong answer.
#[test]
fn each_case_still_selects_the_prefilter_its_comment_names() {
    for (pat, strategy) in [
        // Declined: the prefix walks backward into a loop that must stay able to
        // give a character back.
        (r"((?:z|cc)c+_)", SearchStrategy::None),
        (r"((?:zz|cc)c+_)", SearchStrategy::None),
        (r"((?:z|cc)c+__)", SearchStrategy::None),
        (r"((?:z|cc)c+[_-][ab])", SearchStrategy::None),
        // Anchored: there is nowhere to scan to, so no prefilter is chosen at all
        // and the defect had to be in the prefix walk itself.
        (r"^((?:z|cc)c+_)", SearchStrategy::AnchoredStart),
        // Accepted: atomicity that holds backward too, so the work is kept.
        (r"\w+foo", SearchStrategy::ReverseInner { precheck: true }),
        (
            r"[a-y]+cc_",
            SearchStrategy::ReverseInner { precheck: true },
        ),
        (
            r"\d{3}-\d{4}abc",
            SearchStrategy::ReverseInner { precheck: true },
        ),
    ] {
        assert_compiles_to(pat, Dialect::Pcre, strategy);
    }
}

#[test]
fn a_prefix_whose_atomicity_holds_backward_still_matches() {
    for h in ["barfoo", "foo", "xfoo", "a_foo"] {
        agree(LoopRunsLast.is_match(h), r"\w+foo", h);
    }
    for h in ["aacc_", "acc_", "cc_", "aaccc_", "abccc_"] {
        agree(DisjointBackward.is_match(h), r"[a-y]+cc_", h);
    }
    for h in ["123-4567abc", "12-4567abc", "123-4567ab", "x123-4567abc"] {
        agree(TwoLoops.is_match(h), r"\d{3}-\d{4}abc", h);
    }
}
