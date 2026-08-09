//! Actual selected Count facts and the nonempty forward-only lowering boundary.

use regexity_macros_impl::dialect::Dialect;
use regexity_macros_impl::{
    ComplexityBound, CountKernel, LoweringMode, PlanBackend, RegexBuilder, RegexOperation,
};

#[path = "../support/selected_count.rs"]
mod selected_count;

#[test]
fn nonempty_hybrid_counts_skip_start_recovery_and_keep_original_quit_context() {
    for pattern in [
        r"(?i)\b((?:pre\.)?[AB]map|[AB]map\s{1,2}flag|(?:un)?flag|t[uv]ne)\b",
        r"(?i)\b([AB]map\s{1,2}flag|(?:pre\.)?[AB]map|(?:un)?flag|t[uv]ne)\b",
        r"(?i)\b((?:pre\.)?[KS]map|[KS]map\s{1,2}flag|(?:un)?flag|t[uv]ne)\b",
    ] {
        let tokens = RegexBuilder::new("HybridEndCount", pattern)
            .dialect(Dialect::Rust)
            .build()
            .expect("held-out hybrid matcher");
        let body = selected_count::body(tokens, "HybridEndCount");
        let proof = body
            .find("let ascii = :: regexity :: is_ascii (bytes)")
            .expect("one ASCII eligibility check");
        let walk = body
            .find("count_f_find_end_ascii")
            .expect("ASCII end search");
        assert!(proof < walk, "{pattern}: {body}");
        assert!(
            body.contains("let mut from = _prefix_count_start"),
            "{pattern}: {body}"
        );
        assert!(!body.contains("count_f_find_end ("), "{pattern}: {body}");
        assert!(body.contains("DfaOutcome :: Quit"), "{pattern}: {body}");
        assert!(
            body.contains("count_run_span_from (bytes , from)"),
            "{pattern}: {body}"
        );
        assert!(!body.contains("count_spans"), "{pattern}: {body}");
        assert!(!body.contains("unreachable !"), "{pattern}: {body}");
        assert!(!body.contains("find_start"), "{pattern}: {body}");
    }
}

#[test]
fn compiled_nonempty_deterministic_count_uses_forward_end_and_keeps_quit_replay() {
    // Keep the memoized primary matcher so the forced Count route retains its
    // Quit replay branch. The class prevents the exact-literal chain shortcut.
    let (tokens, facts) = RegexBuilder::new("HeldoutSelected", r"(xy.*[ab].*c)")
        .dialect(Dialect::Rust)
        .force_operation_backend(
            RegexOperation::Count,
            PlanBackend::CountKernel(CountKernel::Deterministic),
        )
        .build_reporting()
        .expect("selected deterministic fixture");
    assert_eq!(facts.backends.chosen, PlanBackend::Cps);
    assert_eq!(facts.operations.count().backends.chosen, PlanBackend::Dfa);
    assert_eq!(facts.plans.count.lowering, LoweringMode::SharedGenerated);
    assert_eq!(
        facts
            .operations
            .count()
            .backends
            .iter()
            .find(|attempt| attempt.backend == PlanBackend::Dfa)
            .expect("selected DFA attempt")
            .complexity,
        ComplexityBound::PolynomialBytes { degree: 2 }
    );
    assert_eq!(facts.operations.count().work.worst_case_per_byte, None);
    assert_eq!(
        facts.plans.count.backend,
        facts.operations.count().backends.chosen
    );
    let source = tokens.to_string();
    let body = selected_count::body(tokens, "HeldoutSelected");
    assert!(body.contains("count_f_find_end"), "{body}");
    assert!(source.contains("count_f_tables"), "{source}");
    assert!(body.contains("DfaOutcome :: Quit"), "{body}");
    assert!(body.contains("run_from (bytes , from)"), "{body}");
    assert!(
        body.contains(
            "DfaOutcome :: Quit => { let :: core :: option :: Option :: Some ((_ , end , _)) = run_from (bytes , from)"
        ),
        "{body}"
    );
    assert!(!body.contains("unreachable !"), "{body}");
    assert!(!body.contains("find_start"), "{body}");
    assert!(!body.contains("count_matches"), "{body}");
}

#[test]
fn nonquitting_dfa_count_retains_the_exact_restart_bound() {
    let (tokens, facts) = RegexBuilder::new("HeldoutNonquitting", r"(.*[ab].*c)")
        .dialect(Dialect::Rust)
        .force_backend(PlanBackend::Dfa)
        .force_operation_backend(
            RegexOperation::Count,
            PlanBackend::CountKernel(CountKernel::Deterministic),
        )
        .build_reporting()
        .expect("nonquitting DFA fixture");
    assert_eq!(facts.backends.chosen, PlanBackend::Dfa);
    assert_eq!(facts.operations.count().backends.chosen, PlanBackend::Dfa);
    assert_eq!(facts.plans.count.backend, PlanBackend::Dfa);
    assert_eq!(facts.plans.count.lowering, LoweringMode::SharedGenerated);
    assert_eq!(
        facts
            .operations
            .count()
            .backends
            .iter()
            .find(|attempt| attempt.backend == PlanBackend::Dfa)
            .expect("selected DFA attempt")
            .complexity,
        ComplexityBound::LinearWithRestart {
            max_validation_bytes: None,
            max_candidates: None,
        }
    );
    assert_eq!(facts.operations.count().work.worst_case_per_byte, None);
    let body = selected_count::body(tokens, "HeldoutNonquitting");
    assert!(body.contains("count_f_find_end (bytes , from"), "{body}");
    assert!(
        body.contains(r#"unreachable ! ("nonquitting DFA returned Quit")"#),
        "{body}"
    );
    for forbidden in ["run_from", "find_start", "count_matches"] {
        assert!(!body.contains(forbidden), "{body}");
    }
}

#[test]
fn forced_deterministic_without_compiled_dfa_keeps_original_fallback() {
    let (tokens, facts) = RegexBuilder::new("HeldoutForced", r"(\b.*a.*b)")
        .dialect(Dialect::Rust)
        .force_operation_backend(
            RegexOperation::Count,
            PlanBackend::CountKernel(CountKernel::Deterministic),
        )
        .build_reporting()
        .expect("Unicode-boundary deterministic candidate is eligible");
    assert_eq!(facts.operations.count().backends.chosen, PlanBackend::Span);
    assert_eq!(facts.backends.chosen, PlanBackend::Cps);
    assert_eq!(facts.plans.count.backend, PlanBackend::Span);
    assert_eq!(facts.plans.count.lowering, LoweringMode::SharedGenerated);
    // The generic iterator restarts the cubic CPS bound; this is not the
    // primary search's independently selected, narrower work bound.
    assert_eq!(
        facts
            .operations
            .count()
            .backends
            .iter()
            .find(|attempt| attempt.backend == PlanBackend::Span)
            .expect("selected Span attempt")
            .complexity,
        ComplexityBound::PolynomialBytes { degree: 4 }
    );
    assert_eq!(facts.operations.count().work.worst_case_per_byte, None);
    let body = selected_count::body(tokens, "HeldoutForced");
    assert!(body.contains("count_matches"), "{body}");
    assert!(!body.contains("count_f_tables"), "{body}");
    assert!(body.contains("run_from"), "{body}");
}

#[test]
fn ordinary_selected_count_facts_match_the_actual_reported_plan() {
    let (tokens, facts) = RegexBuilder::new("HeldoutOrdinary", r"(.*a.*b)")
        .dialect(Dialect::Rust)
        .build_reporting()
        .expect("ordinary selected fixture");
    assert_eq!(
        facts.operations.count().backends.chosen,
        PlanBackend::CountKernel(CountKernel::Deterministic)
    );
    assert_eq!(
        facts.plans.count.backend,
        facts.operations.count().backends.chosen
    );
    let body = selected_count::body(tokens, "HeldoutOrdinary");
    assert!(
        body.contains("GREEDY_CHAIN_FINDERS . get_or_init"),
        "{body}"
    );
    assert!(body.contains("finders [1 ..]"), "{body}");
    assert!(
        body.contains(r#"b"a""#) && body.contains(r#"b"b""#),
        "{body}"
    );
    assert!(!body.contains("count_matches"), "{body}");
    assert!(!body.contains("run_from"), "{body}");
}

#[test]
fn nullable_and_non_dfa_patterns_decline_the_nonempty_end_only_lowering() {
    for (name, pattern, dialect) in [
        ("HeldoutNullable", r"(.*a.*b)?", Dialect::Rust),
        ("HeldoutNullablePrefix", r"(https?://)?", Dialect::Rust),
        ("HeldoutBackref", r"(a+)\1", Dialect::Pcre),
    ] {
        let (tokens, facts) = RegexBuilder::new(name, pattern)
            .dialect(dialect)
            .build_reporting()
            .expect("fallback fixture compiles");
        assert_eq!(
            facts.operations.count().backends.chosen,
            facts.plans.count.backend
        );
        let body = selected_count::body(tokens, name);
        assert!(!body.contains("count_f_tables"), "{name}: {body}");
        if dialect == Dialect::Pcre {
            assert_ne!(facts.backends.chosen, PlanBackend::Dfa);
        }
    }
}
