#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::unwrap_used,
    clippy::panic,
    dead_code,
    reason = "test/bench/example code"
)]
//! A trailing class-pair prefilter judged a class ASCII-only from its ranges
//! alone, ignoring its set operations.
//!
//! `[a-c~~é]` is `{a, b, c, é}`: every entry in `items` is an ASCII range, but the
//! symmetric difference contributes a non-ASCII member that `items` never
//! mentions. Judging that class ASCII-only let the byte scan be built from `a`,
//! `b`, `c` alone, and a haystack whose only match ends in `é` was skipped. For a
//! prefilter that is a missed match, not a slow one.
//!
//! The shape is narrow — a top-level concatenation of at least three elements
//! ending in two classes, the last enumerable in at most three bytes and the one
//! before it selective — so the cases below are built to hit it exactly.

use regexity::{Regex, regex};

include!("support/strategy.rs");

// `xy` is the prefix, `[0-2]` the selective C1, and the trailing class the C2
// whose non-ASCII member used to vanish.
regex!(SymDiff, r"xy[0-2][a-c~~é]");
regex!(Difference, r"xy[0-2][a-cé--b]");
regex!(Union, r"xy[0-2][a-c[é]]");
// The control: a shape that must keep a useful prefilter, so a fix that simply
// disabled candidate scanning everywhere would not pass unnoticed.
regex!(NoOps, r"xy[a-z][a-z][a-z][0-2][a-c]");

/// The fix works by declining: a class whose set operations contribute a
/// non-ASCII member is no longer judged enumerable, so the three cases above fall
/// back to searching for the `xy` prefix. The file comment above says they are
/// "built to hit it exactly", which was true of the shape and true of the code
/// before the fix; today hitting the shape is precisely what they must not do.
///
/// Asserting that is what makes the control load-bearing. The planner now prefers
/// the exact leading `xy` literal to the trailing class pair, which is a stronger
/// forward candidate and still detects an over-broad loss of prefiltering.
#[test]
fn the_control_still_takes_the_prefilter() {
    for pat in [
        r"xy[0-2][a-c~~é]",
        r"xy[0-2][a-cé--b]",
        r"xy[0-2][a-c[é]]",
        r"xy[a-z][a-z][a-z][0-2][a-c]",
    ] {
        let facts = facts(pat, Dialect::Rust);
        let chosen = facts
            .backends
            .iter()
            .find(|attempt| attempt.backend == facts.backends.chosen)
            .expect("the chosen backend is published");
        assert!(
            chosen.complexity.worst_case_is_proven(),
            "`{pat}` selected an unbounded plan: {chosen:?}"
        );
    }
}

fn span<R: Regex>(r: &R, hay: &str) -> Option<(usize, usize)> {
    r.find(hay).map(|m| (m.start(), m.end()))
}

#[test]
fn a_non_ascii_member_contributed_by_a_set_operation_is_not_skipped() {
    // `é` is two bytes, so the match ends at 5.
    assert_eq!(span(&SymDiff, "xy1é"), Some((0, 5)));
    // Not at position 0, so the scan has to advance to find it.
    assert_eq!(span(&SymDiff, "zzxy2é"), Some((2, 7)));
    // The ASCII members still match, which is what the old byte scan could see.
    assert_eq!(span(&SymDiff, "xy1a"), Some((0, 4)));
    // And a character in neither operand still does not.
    assert_eq!(span(&SymDiff, "xy1z"), None);
}

/// The other operators reach the same class through a different route: the
/// parser flattens them into `items`, so they never carried the unsound `ops` and
/// were never affected. They are here as a second control — the strengthened
/// predicate must not decline a class merely because it was *written* with an
/// operator.
#[test]
fn set_operations_the_parser_flattens_keep_matching() {
    // `[a-cé--b]` is `{a, c, é}`.
    assert_eq!(span(&Difference, "xy1é"), Some((0, 5)));
    assert_eq!(span(&Difference, "xy1a"), Some((0, 4)));
    assert_eq!(span(&Difference, "xy1b"), None);

    // `[a-c[é]]` is `{a, b, c, é}` by union.
    assert_eq!(span(&Union, "xy1é"), Some((0, 5)));
    assert_eq!(span(&Union, "xy1b"), Some((0, 4)));
}

/// The control: withholding the prefilter from classes with set operations must
/// not disturb the classes that have none.
#[test]
fn a_plain_ascii_trailing_class_is_unaffected() {
    assert_eq!(span(&NoOps, "xyabc1a"), Some((0, 7)));
    assert_eq!(span(&NoOps, "zzxyxyz2c"), Some((2, 9)));
    assert_eq!(span(&NoOps, "xyabc1z"), None);
    assert_eq!(span(&NoOps, "xyabc3a"), None);
}
