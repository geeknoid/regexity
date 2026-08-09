#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::unwrap_used,
    clippy::panic,
    clippy::regex_creation_in_loops,
    reason = "test/bench/example code"
)]
//! A greedy loop is made atomic when nothing that follows it can start with a
//! character the body can start with, which proves that giving an iteration
//! back is useless. That argument is only about *how many* iterations run.
//!
//! When the body can match more than one width, the iteration count is not the
//! only choice the loop makes: it can re-match the same iteration at a
//! different length and end somewhere else without giving anything back. So the
//! disjointness argument does not license atomicity for a variable-width body,
//! and applying it there loses matches outright.
//!
//! Every case is checked against the `regex` crate, because the bug this pins
//! is a *silent* wrong answer -- it produces no error, only a `false`.

use regexity::{Regex, regex};

#[track_caller]
fn agree(ours: bool, pat: &str, haystack: &str) {
    let theirs = regex::Regex::new(pat)
        .expect("test fixture must compile or produce the expected match")
        .is_match(haystack);
    assert_eq!(ours, theirs, "`{pat}` on {haystack:?}");
}

// The reported case. The body starts with `a`, the continuation is `c`, so the
// loop was made atomic; taking `a` on the only iteration then leaves `bc`,
// which `c` cannot match, and atomicity forbids re-matching that iteration as
// `ab`.
regex!(PlusShorterFirst, r"^(?:a|ab)+c$");
regex!(StarShorterFirst, r"^(?:a|ab)*c$");
regex!(BoundedShorterFirst, r"^(?:a|ab){1,3}c$");
regex!(CountedShorterFirst, r"^(?:a|ab){1,30}c$");
regex!(UnanchoredShorterFirst, r"(?:a|ab)+c");

#[test]
fn a_variable_width_body_may_rematch_an_iteration() {
    for h in ["abc", "ac", "aabc", "abac", "aaabc"] {
        agree(PlusShorterFirst.is_match(h), r"^(?:a|ab)+c$", h);
        agree(StarShorterFirst.is_match(h), r"^(?:a|ab)*c$", h);
        agree(UnanchoredShorterFirst.is_match(h), r"(?:a|ab)+c", h);
    }
    for h in ["abc", "ac", "aabc"] {
        agree(BoundedShorterFirst.is_match(h), r"^(?:a|ab){1,3}c$", h);
        agree(CountedShorterFirst.is_match(h), r"^(?:a|ab){1,30}c$", h);
    }
}

// Writing the longer branch first happens to work, which is exactly why the bug
// stayed hidden: the greedy-first path is the one that wins, so atomicity never
// has to be undone.
regex!(PlusLongerFirst, r"^(?:ab|a)+c$");

#[test]
fn the_same_body_written_longer_first_still_agrees() {
    for h in ["abc", "ac", "aabc", "abac"] {
        agree(PlusLongerFirst.is_match(h), r"^(?:ab|a)+c$", h);
    }
}

// Variable width does not need an alternation -- an optional tail gives the
// body two lengths just as well.
regex!(OptionalTail, r"^(?:ab?)+c$");
regex!(NestedLoopBody, r"^(?:a+)+c$");

#[test]
fn other_variable_width_bodies_agree() {
    for h in ["abc", "ac", "abbc", "aabc", "aac"] {
        agree(OptionalTail.is_match(h), r"^(?:ab?)+c$", h);
        agree(NestedLoopBody.is_match(h), r"^(?:a+)+c$", h);
    }
}

// The cases atomicity is actually for. These bodies have one width, so the
// iteration count is the only choice and the optimisation stays sound; they are
// here so that a fix that simply disables the pass is not mistaken for correct.
regex!(FixedWidthAlt, r"^(?:ab|ba)+c$");
regex!(FixedWidthClass, r"^(?:[ab][ab])+c$");
regex!(SingleCharLoop, r"^a+c$");

#[test]
fn fixed_width_bodies_still_agree() {
    for h in ["abc", "abbac", "bac", "aac", "c", "ac", "aaac", "ababc"] {
        agree(FixedWidthAlt.is_match(h), r"^(?:ab|ba)+c$", h);
        agree(FixedWidthClass.is_match(h), r"^(?:[ab][ab])+c$", h);
        agree(SingleCharLoop.is_match(h), r"^a+c$", h);
    }
}

// A capture inside the body records *which* branch ran, so a wrong choice is
// visible even when some match is still found.
regex!(CapturingBody, r"^(?:(a)|(ab))+c$");

#[test]
fn a_variable_width_body_reports_the_same_captures() {
    for h in ["abc", "ac", "aabc"] {
        let ours = CapturingBody.captures(h).map(|c| {
            (
                c.get(1).map(|m| (m.start(), m.end())),
                c.get(2).map(|m| (m.start(), m.end())),
            )
        });
        let re = regex::Regex::new(r"^(?:(a)|(ab))+c$")
            .expect("test fixture must compile or produce the expected match");
        let theirs = re.captures(h).map(|c| {
            (
                c.get(1).map(|m| (m.start(), m.end())),
                c.get(2).map(|m| (m.start(), m.end())),
            )
        });
        assert_eq!(ours, theirs, "captures for {h:?}");
    }
}

// The other half of the same argument, and the one the width test alone does
// not cover. When every character the body matches is one it could start with,
// a blocked path has consumed the whole maximal run and there is nowhere else
// to end -- so atomicity is licensed on *position*. `min` is not a position, it
// is a count, and a variable-width body can re-divide that same run into more
// iterations without ending anywhere new. `(?:aa|a){2,}x` on "aax" is the case:
// greedy takes the run as a single `aa`, reaches `x` with a count of 1, and the
// match needs the run re-divided as `a`+`a`.
regex!(MinTwoRun, r"(?:aa|a){2,}");
regex!(MinTwoRunTail, r"(?:aa|a){2,}x");
regex!(ExactThreeRun, r"(?:aa|a){3}");
regex!(ExactThreeRunTail, r"(?:aa|a){3}x");

#[test]
fn a_minimum_count_is_not_settled_by_where_the_run_ends() {
    for h in ["a", "aa", "aaa", "aaaa", "aaaaa"] {
        agree(MinTwoRun.is_match(h), r"(?:aa|a){2,}", h);
        agree(ExactThreeRun.is_match(h), r"(?:aa|a){3}", h);
    }
    for h in ["x", "ax", "aax", "aaax", "aaaax", "aaaaax"] {
        agree(MinTwoRunTail.is_match(h), r"(?:aa|a){2,}x", h);
        agree(ExactThreeRunTail.is_match(h), r"(?:aa|a){3}x", h);
    }
}

#[test]
fn a_minimum_count_reports_the_same_extents() {
    for (h, want) in [
        ("aa", Some((0, 2))),
        ("aaa", Some((0, 3))),
        ("a", None),
        ("aaaa", Some((0, 4))),
    ] {
        let got = MinTwoRun.find(h).map(|m| (m.start(), m.end()));
        assert_eq!(got, want, "`(?:aa|a){{2,}}` on {h:?}");
    }
    for (h, want) in [("aax", Some((0, 3))), ("aaax", Some((0, 4))), ("ax", None)] {
        let got = MinTwoRunTail.find(h).map(|m| (m.start(), m.end()));
        assert_eq!(got, want, "`(?:aa|a){{2,}}x` on {h:?}");
    }
}
