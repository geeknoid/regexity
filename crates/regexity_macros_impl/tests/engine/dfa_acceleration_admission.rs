//! Actual route attribution for the held-out runtime DFA fixtures.

use regexity_macros_impl::{PlanBackend, RegexBuilder, dialect::Dialect};

#[test]
fn wide_and_unicode_fixtures_really_select_dfa_find() {
    for pattern in [
        r"(?-u:[ab]{98})[XYZ]",
        r"(?:\x{e9}|a){3}[XYZ]",
        r"(?:\x{e9}[aX]|\x{3bb}[bY])",
        r"a[abX]*X",
        r"a[abX]*?X",
        r"(?-u:\b)a[abX]*X",
        r"(?m:^a[abX]*X$)",
    ] {
        let facts = RegexBuilder::new("HeldOutDfa", pattern)
            .dialect(Dialect::Rust)
            .force_backend(PlanBackend::Dfa)
            .codegen_facts()
            .expect("held-out DFA fixture compiles");
        assert_eq!(
            facts.operations.find().backends.chosen,
            PlanBackend::Dfa,
            "{pattern}: forcing is advisory, so actual admission is required"
        );
    }
}

#[test]
fn hybrid_capture_fixture_emits_operation_specific_runtime_wiring() {
    for pattern in [r"(a(b|bc)+)z", r"((a|aa)+)z"] {
        let (tokens, facts) = RegexBuilder::new("HeldOutHybrid", pattern)
            .dialect(Dialect::Rust)
            .build_reporting()
            .expect("hybrid capture fixture compiles");
        assert_eq!(
            facts.operations.find().backends.chosen,
            PlanBackend::Dfa,
            "{pattern}"
        );
        let generated = tokens.to_string();
        for entry in [
            "ltr_span_operations",
            "run_span_from_unfiltered",
            "run_captures_from",
        ] {
            assert!(generated.contains(entry), "{pattern}: missing {entry}");
        }
    }
}
