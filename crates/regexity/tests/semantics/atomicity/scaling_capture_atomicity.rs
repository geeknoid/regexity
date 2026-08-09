#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::unwrap_used,
    clippy::panic,
    reason = "test/bench/example code"
)]
//! Capturing groups preserve the loop atomicity and scaling of `_?\w+?b*1`.
//!
//! The trailing `b*` can be atomic because `b` and `1` are disjoint, even when
//! a capturing group closes right after `b*`. Structural and semantic guards
//! live in `reduce::tests::atomicity::follow_scopes`,
//! `tests/semantics_atomicity/loop_atomicity_scopes.rs`, and the geometric
//! complexity harness.

use regexity::{Regex as _, regex};
use regexity_macros_impl::dialect::Dialect;
use regexity_macros_impl::{CodegenFacts, ComplexityBound, RegexBuilder};

// All three reduce `b*` to an atomic loop across the capture boundary.
regex!(NoGroup, r"_?\w+?b*1", dialect = Pcre);
regex!(NonCapturing, r"(?:_?\w+?b*)1", dialect = Pcre);
regex!(Capturing, r"(_?\w+?b*)1", dialect = Pcre);

/// Capturing must not degrade `_?\w+?b*1` compared to the bare or non-capturing
/// forms: all three must agree on every input and retain a proven worst-case
/// complexity bound at compile time.
#[test]
fn capturing_group_preserves_atomicity_and_parity() {
    for n in [1usize, 16, 128, 512] {
        let mismatch = "b".repeat(n);
        assert_eq!(NoGroup.find(&mismatch), None);
        assert_eq!(NonCapturing.find(&mismatch), None);
        assert_eq!(Capturing.find(&mismatch), None);

        let matched = format!("_{}1", "b".repeat(n));
        let expected = Some((0, matched.len()));
        assert_eq!(
            NoGroup.find(&matched).map(|m| (m.start(), m.end())),
            expected
        );
        assert_eq!(
            NonCapturing.find(&matched).map(|m| (m.start(), m.end())),
            expected
        );
        let caps = Capturing.captures(&matched).expect("captured form matches");
        assert_eq!(caps.get(0).map(|m| (m.start(), m.end())), expected);
        assert_eq!(
            caps.get(1).map(|m| (m.start(), m.end())),
            Some((0, matched.len() - 1))
        );
    }

    let facts = |pattern: &str| {
        RegexBuilder::new("Probe", pattern)
            .dialect(Dialect::Pcre)
            .codegen_facts()
            .expect("PCRE atomicity fixture compiles")
    };
    let bare = facts(r"_?\w+?b*1");
    let non_capturing = facts(r"(?:_?\w+?b*)1");
    let capturing = facts(r"(_?\w+?b*)1");
    let chosen_complexity = |facts: &CodegenFacts| -> ComplexityBound {
        facts
            .backends
            .iter()
            .find(|attempt| attempt.backend == facts.backends.chosen)
            .expect("the chosen backend is recorded")
            .complexity
    };

    for (label, facts) in [
        ("bare", &bare),
        ("non_capturing", &non_capturing),
        ("capturing", &capturing),
    ] {
        let complexity = chosen_complexity(facts);
        assert!(
            complexity.worst_case_is_proven(),
            "{label} must retain a proven worst-case complexity bound: {complexity:?} (strategy: {:?})",
            facts.strategy,
        );
    }
}
