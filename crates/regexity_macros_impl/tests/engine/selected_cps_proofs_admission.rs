//! Actual selected routes, not a backend request used as a coverage proxy.

use regexity_macros_impl::dialect::Dialect;
use regexity_macros_impl::{
    BackendDecline, CountKernel, PlanBackend, RegexBuilder, RegexOperation, SearchStrategy,
};

#[path = "../support/selected_count.rs"]
mod selected_count;

const SELECTED: &[&str] = &[
    r".* -> \(.*\)",
    r".* repository .* does not exist.*",
    r#".*bind.*""#,
    r".*puppet_stack\.rb.*in.*`stack'",
    r".*checkstylemeta-.*\.xml",
    r".*note:.*is clipping its content",
    r".+/jenkins-test-harness-.+[.]jar",
];

#[test]
fn automatic_route_is_cps_with_search_proofs_and_honest_dfa_decline() {
    for &pattern in SELECTED {
        let (tokens, facts) = RegexBuilder::new("SelectedCps", pattern)
            .dialect(Dialect::Rust)
            .build_reporting()
            .expect("original CPS fixture compiles");
        assert_eq!(facts.backends.chosen, PlanBackend::Cps, "{pattern}");
        assert_eq!(facts.plans.find.backend, PlanBackend::Cps, "{pattern}");
        assert_ne!(facts.strategy, SearchStrategy::Disabled, "{pattern}");
        assert!(
            facts
                .backends
                .iter()
                .any(|attempt| attempt.backend == PlanBackend::Dfa
                    && attempt.outcome == Err(BackendDecline::NotCompetitive)),
            "{pattern}: {:?}",
            facts.backends
        );
        let source = tokens.to_string();
        assert!(!source.contains("dfa_try_find_span"), "{pattern}");
        assert!(!source.contains("pike_find_span"), "{pattern}");
    }
}

#[test]
fn explicitly_forced_cps_remains_the_disabled_search_diagnostic() {
    for &pattern in SELECTED {
        let (tokens, facts) = RegexBuilder::new("ForcedCps", pattern)
            .dialect(Dialect::Rust)
            .force_backend(PlanBackend::Cps)
            .build_reporting()
            .expect("forced diagnostic compiles");
        assert_eq!(facts.backends.chosen, PlanBackend::Cps, "{pattern}");
        assert_eq!(facts.strategy, SearchStrategy::Disabled, "{pattern}");
        assert_eq!(
            facts.plans.count.backend,
            PlanBackend::NotGenerated,
            "{pattern}"
        );
        assert!(
            !tokens.to_string().contains("run_forward_skip_run"),
            "{pattern}"
        );
    }
}

#[test]
fn heuristics_opt_out_is_preserved_when_cps_is_selected() {
    for &pattern in SELECTED {
        let facts = RegexBuilder::new("NoSearchProofs", pattern)
            .dialect(Dialect::Rust)
            .heuristics(false)
            .codegen_facts()
            .expect("heuristics opt-out compiles");
        assert_eq!(facts.strategy, SearchStrategy::Disabled, "{pattern}");
    }
}

#[test]
fn assertion_prefixes_do_not_enable_failed_run_skipping() {
    for pattern in [
        r"\b(?s:.)*needle",
        r"\B(?s:.)*needle",
        r"\b(?s:.)*?needle",
        r"(?m)^(?s:.)*needle",
        r"(?m)^(?s:.)*?needle",
    ] {
        let (tokens, _) = RegexBuilder::new("NoUnprovedRestart", pattern)
            .dialect(Dialect::Pcre)
            .reduce(false)
            .dfa(false)
            .build_reporting()
            .expect("assertion/commitment guard fixture compiles");
        assert!(
            !tokens.to_string().contains("run_forward_skip_run"),
            "{pattern}"
        );
    }
}

#[test]
fn lazy_atomic_prefix_declines_failed_run_skipping() {
    let (tokens, _) = RegexBuilder::new("AtomicLaterStart", r"(?>[ab]*?)ab")
        .dialect(Dialect::Pcre)
        .reduce(false)
        .dfa(false)
        .build_reporting()
        .expect("lazy atomic prefix compiles");
    assert!(!tokens.to_string().contains("run_forward_skip_run"));
}

#[test]
fn proof_positive_broad_runs_do_use_failed_run_skipping() {
    let (tokens, facts) = RegexBuilder::new("RetryableRun", r".*note:.*is clipping its content")
        .dialect(Dialect::Rust)
        .build_reporting()
        .expect("proof-positive broad run compiles");
    assert_eq!(facts.backends.chosen, PlanBackend::Cps);
    assert!(tokens.to_string().contains("run_forward_skip_run"));
}

#[test]
fn unavailable_count_force_is_reported_instead_of_silently_lost() {
    let forced = PlanBackend::CountKernel(CountKernel::Deterministic);
    let builder = RegexBuilder::new("ForcedCount", r"(a+)\1").dialect(Dialect::Pcre);
    for request in [
        builder.clone().force_backend(forced),
        builder.force_operation_backend(RegexOperation::Count, forced),
    ] {
        let facts = request
            .codegen_facts()
            .expect("advisory Count request compiles");
        assert_eq!(facts.backends.chosen, PlanBackend::Cps);
        assert_eq!(facts.plans.count.backend, PlanBackend::Cps);
        let attempts = facts.operations.count().backends;
        assert!(
            attempts
                .iter()
                .any(|attempt| attempt.backend == forced && attempt.outcome.is_err()),
            "an unavailable advisory request must retain its decline: {attempts:?}"
        );
    }
}

#[test]
fn literal_chain_count_force_is_admitted_and_actually_bound() {
    let forced = PlanBackend::CountKernel(CountKernel::Deterministic);
    let builder = RegexBuilder::new("ForcedChain", r".*note:.*is clipping its content")
        .dialect(Dialect::Rust);
    for request in [
        builder.clone(),
        builder.clone().force_backend(forced),
        builder.force_operation_backend(RegexOperation::Count, forced),
    ] {
        let (tokens, facts) = request.build_reporting().expect("literal chain compiles");
        assert_eq!(facts.backends.chosen, PlanBackend::Cps);
        assert_eq!(facts.plans.count.backend, forced);
        assert_eq!(facts.operations.count().backends.chosen, forced);
        let body = selected_count::body(tokens, "ForcedChain");
        assert!(
            body.contains("GREEDY_CHAIN_FINDERS . get_or_init"),
            "{body}"
        );
        assert!(body.contains("finders [1 ..]"), "{body}");
        assert!(!body.contains("count_spans"), "{body}");
    }
}

#[test]
fn actual_bound_count_function_keeps_its_required_content_guard() {
    let (tokens, facts) = RegexBuilder::new("BoundCount", r".*note:.*is clipping its content")
        .dialect(Dialect::Rust)
        .force_operation_backend(RegexOperation::Count, PlanBackend::Cps)
        .build_reporting()
        .expect("required-content Count fixture compiles");
    assert_eq!(facts.backends.chosen, PlanBackend::Cps);
    assert_eq!(facts.plans.count.backend, PlanBackend::Cps);
    assert_eq!(facts.operations.count().backends.chosen, PlanBackend::Cps);
    let body = selected_count::body(tokens, "BoundCount");
    let guard = body
        .find("REQUIRED_LITERAL")
        .expect("required-content guard");
    let fallback = body.find("count_spans").expect("CPS Count fallback");
    assert!(
        guard < fallback
            && body.contains("b\"is clipping its content\"")
            && (body.contains(". find (bytes , 0) . is_none () { return 0 ; }")
                || body.contains(". contains (bytes , 0) { return 0 ; }")),
        "required-content rejection must be in the actual Count body, not an unused helper: {body}"
    );
}

#[test]
fn budgeted_leading_unbounded_run_keeps_failed_run_skipping() {
    let (tokens, facts) = RegexBuilder::new("BudgetedRunSkip", r".*(?=\s(?:[Ee]\d+|\d+)$)")
        .dialect(Dialect::DotNet)
        .build_reporting()
        .expect("budgeted lookahead pattern compiles");
    assert_eq!(facts.backends.chosen, PlanBackend::Cps);
    assert_eq!(facts.strategy, SearchStrategy::None);
    assert!(tokens.to_string().contains("run_forward_skip_run"));
}
