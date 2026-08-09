//! Boundary tests for the tuning constants.
//!
//! A tuning constant is a number chosen by measurement, and the argument for
//! the number lives in a doc comment. What makes it a *decision* rather than an
//! accident is a test at the boundary: `value` on one side, `value ± 1` on the
//! other, asserted on the consequence a user could observe. Without one, moving
//! the constant is free and the doc comment quietly stops describing the code
//! — which is exactly what happened to the unroll-limit rationale in
//! `regexity_differential_tests/specs.rs`, corrected alongside these tests.
//!
//! `MAX_UNROLL` and `MAX_EMIT_FUNCS` already have such tests, in
//! `emit::tests::emitter`. This file covers `MEMO_THRESHOLD`, which had none.

#![allow(
    clippy::unwrap_used,
    reason = "test code: failures are assertions, and a panic is the intended report"
)]

use regexity_macros_impl::dialect::Dialect;
use regexity_macros_impl::{ComplexityBound, PlanBackend, RegexBuilder};

/// A chain of `k` ambiguity points followed by a literal that the chain cannot
/// reach. Each `(?:a|aa)` is a place the matcher can carry on in two ways, which
/// is what `MEMO_THRESHOLD` counts.
fn ambiguous_chain(k: usize) -> String {
    format!("{}x", "(?:a|aa)".repeat(k))
}

/// Whether the compiled matcher carries a failure-memoization table.
///
/// Asserted on the emitted code rather than on wall-clock time. The two shapes
/// give identical answers and differ only in how many attempts they make, so a
/// behavioural test cannot separate them and a timing test measures the machine
/// — which is why `regress_exponential_backtracking.rs` can pin that
/// memoization *works* but not where the threshold is.
fn memoizes(pattern: &str) -> bool {
    RegexBuilder::new("T", pattern)
        .force_backend(PlanBackend::Cps)
        .build()
        .expect("test fixture must compile or produce the expected match")
        .to_string()
        .contains("Memo :: new")
}

/// The observable boundary is between 12 and 13 chained points. It is one above
/// `MEMO_THRESHOLD == 12` because the trailing alternation has nothing after it
/// to fail into and so is not a memo point; what matters is that the step
/// exists, is a single pattern wide, and moves when the constant moves.
#[test]
fn the_memo_threshold_is_a_step_one_pattern_wide() {
    assert!(
        !memoizes(&ambiguous_chain(12)),
        "12 chained ambiguity points should stay below the memo threshold, so \
         ordinary patterns pay nothing for the machinery"
    );
    assert!(
        memoizes(&ambiguous_chain(13)),
        "13 chained ambiguity points should cross the memo threshold; if this \
         fails, MEMO_THRESHOLD moved and the doc comment in emit/tuning.rs and \
         the 16-copy case in regress_exponential_backtracking.rs both need \
         re-deriving"
    );
}

/// The threshold is a floor, not a window: everything comfortably above it
/// memoizes and everything comfortably below it does not.
#[test]
fn the_memo_threshold_is_monotonic_around_the_boundary() {
    for k in 1..=12 {
        assert!(!memoizes(&ambiguous_chain(k)), "{k} points memoized");
    }
    for k in 13..=20 {
        assert!(memoizes(&ambiguous_chain(k)), "{k} points did not memoize");
    }
}

/// Unbounded regular ambiguity is routed to the bounded automaton floor rather
/// than relying on CPS memoization.
#[test]
fn unbounded_ambiguity_uses_the_bounded_floor_below_the_memo_threshold() {
    // Nested unbounded loops: the number of ways to split a run of `a` between
    // the inner and outer loop grows with the haystack, so no count of
    // *pattern*-level points bounds the cost and the threshold cannot be waited
    // for. The capture is load-bearing -- without it the reduction pass folds
    // `(?:a+)+` down to `a+` and there is nothing left to memoize, which is the
    // right answer and a different one.
    let facts = RegexBuilder::new("T", "(a+)+$")
        .force_backend(PlanBackend::Cps)
        .codegen_facts()
        .expect("the forced unbounded CPS request should fall back safely");
    let chosen = facts
        .backends
        .iter()
        .find(|attempt| attempt.backend == facts.backends.chosen)
        .expect("the chosen backend is published");
    assert_eq!(facts.backends.chosen, PlanBackend::Nfa);
    assert!(
        chosen.complexity.worst_case_is_proven()
            && !matches!(
                chosen.complexity,
                ComplexityBound::Backtracking | ComplexityBound::Unspecified
            ),
        "nested unbounded regular loops must use a published bounded floor: {chosen:?}"
    );
}

/// `from_name` was tested only as a round-trip against `name()`, where renaming
/// both sides cancels out and the aliases are covered by nothing. These are the
/// spellings the `dialect = ...` macro argument promises to accept.
#[test]
fn dialect_names_and_aliases_are_pinned_literally() {
    const EXPECTED: &[(&str, Dialect)] = &[
        ("Rust", Dialect::Rust),
        ("regex", Dialect::Rust),
        ("re2", Dialect::Rust),
        ("Go", Dialect::Go),
        ("golang", Dialect::Go),
        ("DotNet", Dialect::DotNet),
        ("net", Dialect::DotNet),
        ("csharp", Dialect::DotNet),
        ("Pcre", Dialect::Pcre),
        ("perl", Dialect::Pcre),
        ("pcre2", Dialect::Pcre),
        ("JavaScript", Dialect::JavaScript),
        ("ecmascript", Dialect::JavaScript),
        ("js", Dialect::JavaScript),
        ("Python", Dialect::Python),
        ("py", Dialect::Python),
        ("Java", Dialect::Java),
    ];

    for &(spelling, dialect) in EXPECTED {
        assert_eq!(
            Dialect::from_name(spelling),
            Some(dialect),
            "{spelling} should name {dialect:?}"
        );
        // The documented promise is that the canonical spelling is accepted
        // case-insensitively, and the aliases with it.
        assert_eq!(
            Dialect::from_name(&spelling.to_ascii_uppercase()),
            Some(dialect)
        );
        assert_eq!(
            Dialect::from_name(&spelling.to_ascii_lowercase()),
            Some(dialect)
        );
    }

    assert_eq!(Dialect::from_name("nonsense"), None);
    // Not an alias of anything, and a plausible thing to try: silently resolving
    // it would hand the user a dialect they did not ask for.
    assert_eq!(Dialect::from_name(""), None);
    assert_eq!(Dialect::from_name("c#"), None);

    // Every canonical name appears above, so adding a dialect without adding a
    // literal expectation for it fails here rather than passing vacuously.
    for &dialect in Dialect::all() {
        assert!(
            EXPECTED
                .iter()
                .any(|&(spelling, d)| d == dialect && spelling == dialect.name()),
            "{dialect:?} has no literal expectation in this test"
        );
    }
}
