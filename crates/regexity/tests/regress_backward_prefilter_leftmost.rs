#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::unwrap_used,
    clippy::panic,
    clippy::regex_creation_in_loops,
    dead_code,
    reason = "test/bench/example code"
)]
//! A prefilter that matches a prefix *backward* has to report the leftmost
//! start, because that is what `find` promises.
//!
//! The reverse-inner heuristic looks for a required literal inside the pattern,
//! scans for it, and then runs the nodes before it right-to-left to learn where
//! the match begins. The first answer that walk produces is the one reported —
//! so it has to be the *longest* prefix, since a longer prefix means an earlier
//! start.
//!
//! A greedy loop offers its longest answer first and gets this right by
//! accident of order. A lazy one offers its shortest, which is the *rightmost*
//! start, and a match beginning further left is never seen at all. The pattern
//! still matches; it matches in the wrong place, and only when the prefilter is
//! in play — so this is invisible to any test that does not compare against an
//! oracle or against the same pattern compiled without the heuristic.
//!
//! Found by `regexity_fuzz`'s `heuristic_parity` target, which compiles each
//! pattern twice and compares.

use regexity::{Regex, regex};

include!("support/strategy.rs");

#[track_caller]
fn agree(ours: Option<(usize, usize)>, pat: &str, haystack: &str) {
    let theirs = regex::Regex::new(pat)
        .unwrap()
        .find(haystack)
        .map(|m| (m.start(), m.end()));
    assert_eq!(ours, theirs, "`{pat}` on {haystack:?}");
}

// The reported case. `[^a]` is a broad leading set, which is what lets the
// single-character `b` act as the inner literal; `{1,3}` under `(?U)` is lazy,
// so the backward walk stops at one character and reports a start three bytes
// too far right.
regex!(LazyBounded, r"(?mU)(?:[^a]{1,3}b\d)");
regex!(GreedyBounded, r"(?m)(?:[^a]{1,3}b\d)");
// The unbounded forms of the same shape. The capture on the lazy form keeps the
// DFA tier from claiming it, so it continues to exercise the prefilter fix.
regex!(LazyOpen, r"(?U)([^a]+)b\d");
regex!(GreedyOpen, r"[^a]+b\d");
// Explicitly lazy rather than flag-driven, so the case survives a change to how
// `(?U)` is parsed.
regex!(LazyExplicit, r"[^a]{1,3}?b\d");
// A lazy loop whose repeat count is fixed has only one count to offer, so the
// order it would offer them in never arises and the prefilter is still allowed.
// Kept so that a fix which simply banned every lazy loop would be visible as
// this case losing its prefilter rather than as silence.
regex!(LazyFixedCount, r"(?U)[^a]{2}b\d");

#[test]
fn a_lazy_prefix_still_reports_the_leftmost_start() {
    // Multi-byte leading characters matter: they are what make the wrong start
    // land at a different byte offset than the right one by more than one.
    for h in [
        "\u{2167} b1",
        "\u{2167} b1aaaa",
        "\u{4e2d}\u{488}b1",
        "xxb1",
        "xb1",
        " b1",
        "b1",
        "xxxxb1",
        "aab1",
    ] {
        agree(
            LazyBounded.find(h).map(|m| (m.start(), m.end())),
            r"(?mU)(?:[^a]{1,3}b\d)",
            h,
        );
        agree(
            LazyExplicit.find(h).map(|m| (m.start(), m.end())),
            r"[^a]{1,3}?b\d",
            h,
        );
        agree(
            LazyOpen.find(h).map(|m| (m.start(), m.end())),
            r"(?U)([^a]+)b\d",
            h,
        );
    }
}

#[test]
fn the_greedy_forms_are_unaffected() {
    // These went through the prefilter before and still do; they are here so a
    // fix that disabled the heuristic outright would have to say so.
    for h in ["\u{2167} b1", "xxb1", "b1", "xxxxb1"] {
        agree(
            GreedyBounded.find(h).map(|m| (m.start(), m.end())),
            r"(?m)(?:[^a]{1,3}b\d)",
            h,
        );
        agree(
            GreedyOpen.find(h).map(|m| (m.start(), m.end())),
            r"[^a]+b\d",
            h,
        );
    }
}

#[test]
fn a_lazy_loop_with_a_fixed_count_is_still_correct() {
    for h in ["\u{2167} b1", "xxb1", "xb1", "xxxb1", "b1"] {
        agree(
            LazyFixedCount.find(h).map(|m| (m.start(), m.end())),
            r"(?U)[^a]{2}b\d",
            h,
        );
    }
}

// The trailing class-pair heuristic matches its prefix backward the same way and
// so carries the same requirement. The pair has to be two *small* ASCII classes
// for that heuristic to fire at all -- at most eight bytes then at most three --
// so `\w\d` is far too wide and `[0-2][a-c]` is the shape that reaches it.
// The two class-pair patterns carry a capture group around their leading loop,
// which is load-bearing: without it the DFA tier claims them and selects no
// prefilter at all, so the row below would stop distinguishing the declined
// heuristic from the kept one. A capture makes a pattern ineligible for the
// table. It has to sit on the loop rather than around the whole pattern --
// wrapping the pattern hides the trailing class pair from the detector, and the
// greedy control stops reporting `TrailingClassPair`, which would be the same
// silent loss by another route. The group is never read.
regex!(LazyClassPair, r"([^a]{1,3}?)[0-2][a-c]");
regex!(GreedyClassPair, r"([^a]{1,3})[0-2][a-c]");

#[test]
fn a_class_pair_prefix_reports_the_leftmost_start_too() {
    for h in [
        "\u{2167} 0a",
        "\u{4e2d}\u{488}0a",
        "bb0a",
        "b0a",
        "0a",
        "bbbb0a",
        "aa0a",
    ] {
        agree(
            LazyClassPair.find(h).map(|m| (m.start(), m.end())),
            r"([^a]{1,3}?)[0-2][a-c]",
            h,
        );
        agree(
            GreedyClassPair.find(h).map(|m| (m.start(), m.end())),
            r"([^a]{1,3})[0-2][a-c]",
            h,
        );
    }
}

/// Which prefilter each case reaches, so that a threshold moving elsewhere shows
/// up here rather than as these tests quietly passing on the generic path.
///
/// The `FirstSet` rows are the fix: with a lazy variable-count prefix there is
/// no safe way to run the prefix backward, so the backward heuristic is given up
/// and the search falls back to scanning for the pattern's first set. Without the
/// fix each of them takes `ReverseInner` or `TrailingClassPair` and answers with
/// the wrong start.
#[test]
fn each_case_still_selects_the_prefilter_its_comment_names() {
    for (pat, strategy) in [
        // Declined -- lazy, variable count.
        (r"(?mU)(?:[^a]{1,3}b\d)", SearchStrategy::FirstSet),
        (r"[^a]{1,3}?b\d", SearchStrategy::FirstSet),
        (r"(?U)([^a]+)b\d", SearchStrategy::FirstSet),
        (r"([^a]{1,3}?)[0-2][a-c]", SearchStrategy::FirstSet),
        // Kept -- greedy, so the backward walk offers its longest answer first.
        (
            r"(?m)(?:[^a]{1,3}b\d)",
            SearchStrategy::ReverseInner { precheck: true },
        ),
        (r"[^a]+b\d", SearchStrategy::ReverseInner { precheck: true }),
        (r"([^a]{1,3})[0-2][a-c]", SearchStrategy::TrailingClassPair),
        // Kept -- lazy, but a fixed count has only one answer to order.
        (
            r"(?U)[^a]{2}b\d",
            SearchStrategy::ReverseInner { precheck: true },
        ),
    ] {
        assert_compiles_to(pat, Dialect::Pcre, strategy);
    }
}
