#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::unwrap_used,
    clippy::panic,
    clippy::regex_creation_in_loops,
    reason = "test/bench/example code"
)]
//! Alternation branches that share a leading byte are grouped behind one
//! `match` arm rather than defeating the dispatch entirely.
//!
//! The dispatch is an optimisation, so every test here is differential against
//! the `regex` crate: what matters is not which shape is emitted but that the
//! shape preserves leftmost-first, which decides *which* alternative wins and
//! therefore what the captures say.

use regexity::{Captures, Regex, regex};

fn agree(ours: bool, pat: &str, haystack: &str) {
    let theirs = regex::Regex::new(pat)
        .expect("test fixture must compile or produce the expected match")
        .is_match(haystack);
    assert_eq!(ours, theirs, "`{pat}` on {haystack:?}");
}

fn agree_span(ours: Option<(usize, usize)>, pat: &str, haystack: &str) {
    let theirs = regex::Regex::new(pat)
        .expect("test fixture must compile or produce the expected match")
        .find(haystack)
        .map(|m| (m.start(), m.end()));
    assert_eq!(ours, theirs, "`{pat}` on {haystack:?}");
}

regex!(Shared, r"S[a-z]+e|S[a-z]+d|H[a-z]+e|H[a-z]+d");

#[test]
fn branches_sharing_a_first_byte_still_all_run() {
    for h in [
        "Sherlocke",
        "Sherlockd",
        "Holmese",
        "Holmesd",
        "Sxe",
        "Sxd",
        "Hxe",
        "Hxd",
        "S",
        "H",
        "Wxe",
        "",
        "xSxe",
    ] {
        agree(
            Shared.is_match(h),
            r"S[a-z]+e|S[a-z]+d|H[a-z]+e|H[a-z]+d",
            h,
        );
    }
}

// The whole point of grouping rather than sorting: within a group the branches
// must be tried in the order they were written. `ab` is tried before `abc`, so
// leftmost-first takes the shorter one even though a longer match exists.
regex!(ShorterFirst, r"ab|abc|ax");

#[test]
fn order_within_a_group_selects_the_earlier_branch() {
    for h in ["abc", "ab", "ax", "abd", "a"] {
        agree_span(
            ShorterFirst.find(h).map(|m| (m.start(), m.end())),
            r"ab|abc|ax",
            h,
        );
    }
}

regex!(LongerFirst, r"abc|ab|ax");

#[test]
fn a_longer_branch_written_first_wins_within_its_group() {
    for h in ["abc", "ab", "ax", "abd"] {
        agree_span(
            LongerFirst.find(h).map(|m| (m.start(), m.end())),
            r"abc|ab|ax",
            h,
        );
    }
}

// Which branch runs decides which group is populated, so a wrong choice inside
// a group is visible in the captures even when the overall span is identical.
regex!(Groups, r"(a)(x)|(a)(y)|(b)(x)");

#[test]
fn grouping_preserves_which_capture_group_is_set() {
    for h in ["ax", "ay", "bx", "az"] {
        let ours: Vec<Option<(usize, usize)>> = Groups
            .captures(h)
            .map(|c: Captures<_>| {
                (1..=6)
                    .map(|i| c.get(i).map(|m| (m.start(), m.end())))
                    .collect()
            })
            .unwrap_or_default();
        let re = regex::Regex::new(r"(a)(x)|(a)(y)|(b)(x)")
            .expect("test fixture must compile or produce the expected match");
        let theirs: Vec<Option<(usize, usize)>> = re
            .captures(h)
            .map(|c| {
                (1..=6)
                    .map(|i| c.get(i).map(|m| (m.start(), m.end())))
                    .collect()
            })
            .unwrap_or_default();
        assert_eq!(ours, theirs, "captures for {h:?}");
    }
}

// A single group means the `match` decides nothing, so the dispatch must not be
// emitted at all -- but the answer must obviously still be right.
regex!(OneGroup, r"ab|ac|ad");

#[test]
fn an_alternation_with_one_shared_byte_still_matches() {
    for h in ["ab", "ac", "ad", "ae", "a", "b"] {
        agree(OneGroup.is_match(h), r"ab|ac|ad", h);
    }
}

// Backtracking has to be able to leave the group: if `Sx` fails at the trailing
// `!`, the search must resume rather than treat the arm as conclusive.
regex!(Backtracks, r"(?:Sa|Sb|Hc)!");

#[test]
fn a_failing_group_arm_does_not_end_the_search() {
    for h in ["Sa!", "Sb!", "Hc!", "Sa?Sb!", "SaSb!", "Sa"] {
        agree(Backtracks.is_match(h), r"(?:Sa|Sb|Hc)!", h);
    }
}
