#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::unwrap_used,
    clippy::panic,
    reason = "test/bench/example code"
)]
//! Where the atomicity pass may carry a loop's successors, and where it may not.
//!
//! `reduce::atomicity` fixes a greedy loop atomic when nothing that runs after it
//! could ever want a character back. "After it" is a chain of enclosing scopes,
//! and each kind of scope either passes its own successors inward or does not:
//!
//! | scope | passes successors inward? | because |
//! |---|---|---|
//! | concatenation | yes, its own remainder | the next element runs next |
//! | capturing group | yes | a close hands control straight on |
//! | alternation branch | yes | one branch runs, all lead to the same place |
//! | loop body | only when the outer loop ends the pattern | otherwise the next iteration and the outer continuation are alternatives |
//! | lookaround body | **no** | control returns to the assertion's position |
//!
//! Missing a safe "yes" loses an optimization, which is [P1] and costs a factor
//! of `n`. Passing only the next iteration through a body that also has an outer
//! continuation can fix a loop atomic while it still has a useful second answer,
//! and that is a **wrong match**, silently. This file is the behavioural guard
//! on that distinction; the reducer's unit tests pin the same decisions at the
//! level of the tree.
//!
//! The lookaround "no" is the one exception: it is a conservative choice rather
//! than a soundness boundary, because the tail of a lookaround body is
//! unconditionally atomic anyway -- nothing follows it inside an assertion that
//! merely has to succeed. It has no behavioural test here because there is no
//! behaviour to guard; it is pinned against the tree instead, with the reasoning
//! written out there.
//!
//! Every expectation here was taken from two independent engines that agree --
//! JavaScript via `node` and Python's `re` -- and not from this crate.
//!
//! [P1]: ../../docs/TODO.md

use regexity::{Captures, Regex, regex};

// The guard patterns. `[ab]b*` is the body that makes the difference: its next
// iteration can open with a `b`, so the trailing `b*` genuinely must be able to
// give one back, and `{3}` supplies the count that forces it to.
regex!(LoopBody, r"(?:[ab]b*){3}c", dialect = Pcre);
regex!(CaptureInLoopBody, r"(?:([ab]b*)){3}c", dialect = Pcre);
regex!(LookaroundBody, r"(?=(?:[ab]b*){3}c)[ab]+c", dialect = Pcre);
regex!(OuterContinuation, r"(?:ab*){1,2}b", dialect = Pcre);

// The patterns the fix is *for*: a loop last in a group, judged against what
// follows the group.
regex!(CaptureClose, r"(b*)c", dialect = Pcre);
regex!(AlternationBranch, r"(?:a|(b*))c", dialect = Pcre);
regex!(BranchInsideCapture, r"((?:x|b*))c", dialect = Pcre);
regex!(P1Pattern, r"(_?\w+?b*)1", dialect = Pcre);

// An access-log line, which is where the reverse-prefilter hole below showed up.
regex!(
    LogLine,
    r#"^(\S+) (\S+) \[([^\]]+)\] "(\w+) ([^ ]+)" (\d{3}) (\d+)$"#,
    multi_line
);

fn span<R: Regex>(re: &R, haystack: &str) -> Option<(usize, usize)> {
    re.find(haystack).map(|m| (m.start(), m.end()))
}

fn group1<'h, R: Regex>(re: &R, haystack: &'h str) -> Option<&'h str> {
    let caps: Captures<'h, str> = re.captures(haystack)?;
    caps.get(1).map(|m| m.as_str())
}

/// The case that would break first if a loop body inherited what follows the
/// loop. `c` cannot match a `b`, so a pass that handed the body its outer
/// successors would fix `b*` atomic -- and then the first iteration swallows all
/// three `b`s, the second has nothing to open with, and the match is lost.
///
/// The answer requires the run to be re-divided one `b` per iteration, which is
/// exactly the second answer atomicity forbids.
#[test]
fn a_loop_body_keeps_the_backtracking_its_own_iterations_need() {
    assert_eq!(span(&LoopBody, "bbbc"), Some((0, 4)));
    assert_eq!(span(&LoopBody, "abbbc"), Some((0, 5)));
    // Two `b`s cannot make three iterations, so this is a real mismatch rather
    // than an assertion that passes because everything matches.
    assert_eq!(span(&LoopBody, "bbc"), None);
}

/// A terminal repeated body may use its next iteration as the follow set, but a
/// body with an outer continuation may not. The final `b` here only matches if
/// the body's `b*` gives one byte back.
#[test]
fn an_outer_continuation_keeps_a_body_loop_non_atomic() {
    assert_eq!(span(&OuterContinuation, "ab"), Some((0, 2)));
}

/// The two rules composing: a capture passes successors inward, while this loop
/// body has an outer `c` continuation and therefore keeps the conservative empty
/// scope. The nested capture must pass that same scope onward.
#[test]
fn a_capture_inside_a_loop_body_does_not_reach_past_the_loop() {
    assert_eq!(span(&CaptureInLoopBody, "bbbc"), Some((0, 4)));
    // The last iteration's text, so one `b` -- which is only true if the run was
    // re-divided rather than swallowed whole.
    assert_eq!(group1(&CaptureInLoopBody, "bbbc"), Some("b"));
}

/// A counted loop inside a lookahead needs its backtracking for the same reason
/// a bare one does, and the assertion boundary must not launder that away.
#[test]
fn a_counted_loop_inside_a_lookahead_still_backtracks() {
    assert_eq!(span(&LookaroundBody, "bbbc"), Some((0, 4)));
    assert_eq!(span(&LookaroundBody, "bbc"), None);
}

/// The fix itself, as behaviour: making these loops atomic must not disturb the
/// span or the captured text. Greedy and atomic agree on every one of these --
/// which is the point, since the follower cannot match a `b` and so the loop
/// never had a second answer worth keeping.
#[test]
fn a_loop_last_in_a_group_still_captures_what_it_did_before() {
    assert_eq!(span(&CaptureClose, "bbc"), Some((0, 3)));
    assert_eq!(group1(&CaptureClose, "bbc"), Some("bb"));
    // A zero-width match of the loop is still reachable.
    assert_eq!(span(&CaptureClose, "c"), Some((0, 1)));
    assert_eq!(group1(&CaptureClose, "c"), Some(""));

    assert_eq!(span(&AlternationBranch, "bbc"), Some((0, 3)));
    assert_eq!(group1(&AlternationBranch, "bbc"), Some("bb"));

    assert_eq!(span(&BranchInsideCapture, "bbc"), Some((0, 3)));
    assert_eq!(group1(&BranchInsideCapture, "bbc"), Some("bb"));
}

/// P1's own pattern. The capture must still hold the whole run: the fix changes
/// how long the match takes and nothing about what it says.
#[test]
fn terminal_digit_after_lazy_word_preserves_capture_text() {
    assert_eq!(span(&P1Pattern, "bbbb1"), Some((0, 5)));
    assert_eq!(group1(&P1Pattern, "bbbb1"), Some("bbbb"));
    assert_eq!(span(&P1Pattern, "bbbb"), None);
}

/// A loop that is a capturing group's whole body must have its atomicity
/// *validated* per direction, not merely derived.
///
/// `reduce` records atomicity for the direction it reduced in;
/// `reduce::atomicity_valid` re-checks it for a matcher that walks the other way,
/// which is what lets `emit` gate a reverse inner-literal prefilter. That check
/// answered `true` without looking whenever the loop was not a direct child of a
/// concatenation -- safe only for as long as nothing produced such loops.
/// Carrying successors across a capture close produces them constantly, and
/// `\[([^\]]+)\] "` is the shape that exposed it: forward, `[^\]]+` is atomic
/// because `]` follows it; backward, what precedes it is `[`, which `[^\]]`
/// contains, so a backward walk must be able to give a character back. Allowed
/// to run atomic, the prefilter consumed the whole bracketed field, could not
/// give the `[` back, and found no candidate at all.
///
/// The whole line is used rather than the two-token core because a prefilter is
/// only chosen when there is enough pattern around it to be worth one.
#[test]
fn a_reverse_prefilter_rechecks_a_loop_inside_a_group() {
    let line = r#"127.0.0.1 - [10/Oct/2000:13:55:36 -0700] "GET /a.gif" 200 2326"#;
    assert_eq!(span(&LogLine, line), Some((0, line.len())));

    let caps = LogLine.captures(line).expect("the line must match");
    let fields: Vec<&str> = (1..caps.len())
        .filter_map(|i| caps.get(i).map(|m| m.as_str()))
        .collect();
    assert_eq!(
        fields,
        vec![
            "127.0.0.1",
            "-",
            "10/Oct/2000:13:55:36 -0700",
            "GET",
            "/a.gif",
            "200",
            "2326",
        ]
    );
}
