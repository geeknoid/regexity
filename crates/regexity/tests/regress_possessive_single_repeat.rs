#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::unwrap_used,
    clippy::panic,
    reason = "test/bench/example code"
)]
//! `X{1}+` is `(?>X)`, and the degenerate-count rewrite used to discard that.
//!
//! `reduce_loop` unwraps a `{1,1}` loop to its bare child, which is right for
//! greedy and lazy quantifiers — one iteration, and nothing about the count to
//! remember. A possessive `{1}+` is not about the count: it is a commitment not
//! to backtrack into the child. Unwrapping it made the child backtrackable
//! again, so `(?:a|ab){1}+c` retried the alternation and matched "abc", where
//! PCRE and Java report no match.
//!
//! `regex` has no possessive quantifiers, so expectations are pinned to those.

use regexity::{Regex, regex};

// The alternation is where the discarded barrier shows: committed to `a`, the
// `c` cannot be reached, and `ab` must not be tried.
regex!(AltOnce, r"(?:a|ab){1}+c", dialect = Pcre);
regex!(AltOnceGroup, r"(?>a|ab)c", dialect = Pcre);
// The same shape written with an explicit `{1,1}`.
regex!(AltOnceRange, r"(?:a|ab){1,1}+c", dialect = Pcre);
// A nested loop under `{1}+`: the barrier must survive around the whole body.
regex!(LoopOnce, r"(?:a+){1}+ab", dialect = Pcre);

// Controls. Greedy and lazy `{1}` must still unwrap and still backtrack, and a
// single-character unit has no alternative to commit to either way.
regex!(AltOnceGreedy, r"(?:a|ab){1}c", dialect = Pcre);
regex!(AltOnceLazy, r"(?:a|ab){1}?c", dialect = Pcre);
regex!(CharOnce, r"a{1}+ab", dialect = Pcre);

fn span<R: Regex>(r: &R, hay: &str) -> Option<(usize, usize)> {
    r.find(hay).map(|m| (m.start(), m.end()))
}

/// Committed to the first alternative, `c` never follows, and the barrier
/// forbids trying `ab`. `(?>a|ab)c` is the same pattern spelled as an atomic
/// group and must agree.
#[test]
fn a_possessive_single_repeat_keeps_its_barrier() {
    assert_eq!(span(&AltOnce, "abc"), None);
    assert_eq!(span(&AltOnceGroup, "abc"), None);
    assert_eq!(span(&AltOnceRange, "abc"), None);
    // Not vacuous: with `a` first and `c` next, the committed branch is the
    // right one and the pattern matches.
    assert_eq!(span(&AltOnce, "ac"), Some((0, 2)));
    assert_eq!(span(&AltOnceGroup, "ac"), Some((0, 2)));
}

/// `(?:a+){1}+` takes every `a` and cannot give one back, so `ab` cannot follow
/// however many `a` there are.
#[test]
fn a_loop_under_a_possessive_single_repeat_cannot_give_back() {
    assert_eq!(span(&LoopOnce, "aaab"), None);
    // The `b` alone after the committed run leaves nothing for the literal `a`.
    assert_eq!(span(&LoopOnce, "aab"), None);
}

/// The controls: a searching `{1}` still backtracks into the alternation, and a
/// single character has nothing to commit to.
#[test]
fn searching_single_repeats_and_single_characters_are_unaffected() {
    assert_eq!(span(&AltOnceGreedy, "abc"), Some((0, 3)));
    assert_eq!(span(&AltOnceLazy, "abc"), Some((0, 3)));
    assert_eq!(span(&CharOnce, "aab"), Some((0, 3)));
}
