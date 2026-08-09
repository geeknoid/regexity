#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::unwrap_used,
    clippy::panic,
    clippy::regex_creation_in_loops,
    dead_code,
    reason = "test/bench/example code"
)]
//! Dispatching a wide alternation on its first byte.
//!
//! An alternation is ordered, so the straightforward emission tries every
//! branch at every position. That is linear in the number of branches, and on
//! the 990-branch date pattern in rebar's `03-date` it is the whole cost of the
//! search. Bucketing the branches by the byte they can begin with turns that
//! into a jump table.
//!
//! The optimisation is invisible in a match result -- it changes which branches
//! are *attempted*, never which one wins -- so every assertion here about
//! answers would still pass with the dispatch deleted. That is deliberate: the
//! answers are the safety property, and the strategy assertions below are what
//! keep the file from silently ceasing to test anything.
//!
//! What can actually go wrong is a branch being left out of a bucket it belongs
//! in, since the search then never tries it and the match is simply never
//! reported. Three ways that happens, and each has a case here:
//!
//! * a branch whose first byte is not knowable is dropped from some arm;
//! * a class is truncated to its ASCII members, so a branch that can start with
//!   a high byte is filed only under low ones;
//! * a branch that matches the empty string is filed under a byte at all, when
//!   it can succeed where there is no byte left to read.
//!
//! Every pattern here is wrapped in a capture group, which is load-bearing.
//! Without it the DFA tier claims most of these alternations, and then neither
//! the strategy assertions nor the answers say anything about the dispatch --
//! the file would pass with the switch deleted. A capture makes the pattern
//! ineligible for the table, so the backtracker emits it and the dispatch is
//! what is under test. The group is never read, and wrapping the whole pattern
//! leaves the reported span unchanged.

include!("support/strategy.rs");

use regexity::Regex;

/// The number of alternations dispatched through a first-byte switch.
#[track_caller]
fn switches(pattern: &str) -> usize {
    facts(pattern, Dialect::Rust).alternation_switches
}

/// The span of a match, as a pair, so the cases below read as spans.
fn span(m: regexity::Match<'_, str>) -> (usize, usize) {
    (m.start(), m.end())
}

/// A branch opening with a character class no longer defeats the switch.
///
/// This is the regression the whole file exists for. `[0-3]` and `[Jj]` are
/// exactly the shapes that appear in the date pattern, and before this a single
/// one of them made the emitter abandon the dispatch for every branch of the
/// alternation.
///
/// Without this assertion the rest of the file passes with the optimisation
/// removed.
#[test]
fn a_class_branch_still_switches() {
    assert_eq!(switches(r"([0-3]x|abc|def)"), 1);
    assert_eq!(switches(r"((?i)[Jj]an\d|feb|mar)"), 1);

    // The control: an alternation whose branches all open with a plain literal
    // switched before this change too, so the cases above are not passing
    // merely because everything does.
    //
    // It has to be a shape the emitter actually sees. An alternation of bare
    // literals never gets here at all -- `abc|def|ghi` is recognised earlier as
    // a literal set and searched by a prefilter, which is why the branches here
    // carry something a literal set cannot express.
    assert_eq!(switches("(a.c|def|ghi)"), 1);
}

/// A branch that could begin with anything does not defeat the switch either;
/// it is tried in every arm.
///
/// `.` can start with any byte, so the only sound placement is everywhere. If
/// it were instead filed under no arm, `zq` below would not be found.
#[test]
fn an_unknowable_branch_is_tried_everywhere() {
    regexity::regex!(DotBranch, r"(abc|.q|def)");
    assert_eq!(switches("(abc|.q|def)"), 1);

    // `z` selects no arm, so this only matches if the unclassifiable branch is
    // also tried when the byte matches nothing.
    assert_eq!(DotBranch.find("zq").map(span), Some((0, 2)));
    // `a` selects the `abc` arm, so this only matches if the unclassifiable
    // branch is in that arm too.
    assert_eq!(DotBranch.find("aq").map(span), Some((0, 2)));
    // And the classifiable branches still work.
    assert_eq!(DotBranch.find("abc").map(span), Some((0, 3)));
    assert_eq!(DotBranch.find("def").map(span), Some((0, 3)));
}

/// A branch that can match the empty string is tried at the end of the
/// haystack.
///
/// This is the correctness trap the generalization introduces. The switch used
/// to be able to answer `None` outright when `pos == bytes.len()`, because every
/// branch was known to consume a byte. Admitting nullable branches makes that
/// answer wrong: `x*` succeeds on empty input, at a position where there is no
/// byte to switch on at all.
#[test]
fn a_nullable_branch_matches_at_the_end() {
    regexity::regex!(Nullable, r"(abc|x*|def)");

    assert_eq!(Nullable.find("").map(span), Some((0, 0)));
    // Past every other branch, at the very end of a non-empty haystack.
    assert_eq!(Nullable.find("q").map(span), Some((0, 0)));
    assert_eq!(Nullable.find("abc").map(span), Some((0, 3)));
}

/// A class that reaches beyond ASCII is not filed under its ASCII members
/// alone.
///
/// Truncating `[aé]` to `[a]` would drop the branch from every arm but `a`,
/// and `é` is not even one byte -- it arrives as `0xC3`. The branch has to stay
/// unclassified so that it is tried everywhere.
#[test]
fn a_non_ascii_class_is_not_truncated() {
    regexity::regex!(HighClass, r"([aé]z|bc|de)");

    assert_eq!(HighClass.find("éz").map(span), Some((0, 3)));
    assert_eq!(HighClass.find("az").map(span), Some((0, 2)));
    assert_eq!(HighClass.find("bc").map(span), Some((0, 2)));
}

/// Unicode-capable branches use ASCII buckets without consuming the switch's
/// duplication budget.
///
/// Before the high-byte fallback was separate, each `[aé]` branch was treated
/// as wholly unknowable and copied into all 53 ASCII arms. Five such branches
/// exceed the 256-entry budget, so this exact shape pins the distinction.
#[test]
fn unicode_capable_branches_keep_a_wide_ascii_switch() {
    let mut branches: Vec<String> = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0"
        .chars()
        .map(|c| format!("{c}."))
        .collect();
    for i in 0..5 {
        branches.push(format!("[aé]q{i}"));
    }
    let pattern = format!("({})", branches.join("|"));

    assert_eq!(switches(&pattern), 1);
}

/// Leftmost-first order survives the bucketing.
///
/// Alternation is ordered: the first branch that matches wins, even if a later
/// one would match more. Branches sharing a bucket must keep their original
/// relative order, or the shorter-but-later branch starts winning.
#[test]
fn earlier_branches_still_win() {
    regexity::regex!(ShortFirst, r"([ab]|abc)");
    regexity::regex!(LongFirst, r"(abc|[ab])");

    // `[ab]` is written first, so it wins despite `abc` matching more.
    assert_eq!(ShortFirst.find("abc").map(span), Some((0, 1)));
    // Reversed, the longer branch wins -- so the assertion above is about
    // order and not about length.
    assert_eq!(LongFirst.find("abc").map(span), Some((0, 3)));
}

/// A branch is bucketed by every byte its class admits, not just the first.
///
/// `[0-3]` belongs in four arms. Filing it under `0` alone would lose `2x`.
#[test]
fn a_class_branch_joins_every_arm_it_belongs_to() {
    regexity::regex!(Digits, r"([0-3]x|abc)");

    for c in ['0', '1', '2', '3'] {
        let hay = format!("{c}x");
        assert_eq!(Digits.find(&hay).map(span), Some((0, 2)), "digit {c}");
    }
    assert_eq!(Digits.find("4x").map(span), None);
}

/// An alternation offering only one distinct opening byte is left alone.
///
/// A switch on a single key decides nothing -- every branch is in the one arm
/// -- so it would add a byte comparison the branches repeat anyway.
#[test]
fn a_single_key_does_not_switch() {
    assert_eq!(switches("(abc|abd|abe)"), 0);
}

/// The branches that share a bucket agree with an independent reading of the
/// pattern.
///
/// The cases above are hand-picked shapes; this one sweeps a mixed alternation
/// across every position of a haystack built to straddle its buckets, which is
/// where an off-by-one in the arm assignment would show.
#[test]
fn a_mixed_alternation_finds_every_occurrence() {
    regexity::regex!(Mixed, r"([0-3]\w|jan|[Ff]eb|.q|zz)");

    let hay = "0a jan Feb xq zz 3b 9q Jan";
    let got: Vec<_> = Mixed.find_iter(hay).map(|m| (m.start(), m.end())).collect();
    assert_eq!(
        got,
        vec![
            (0, 2),
            (3, 6),
            (7, 10),
            (11, 13),
            (14, 16),
            (17, 19),
            (20, 22)
        ],
        "found {:?}",
        got.iter().map(|&(s, e)| &hay[s..e]).collect::<Vec<_>>()
    );
}
