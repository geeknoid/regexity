//! The public Count binding must actually contain the retained prefix guard.

use regexity_macros_impl::{
    CountKernel, LoweringMode, PlanBackend, RegexBuilder, RegexOperation, dialect::Dialect,
};

#[path = "support/selected_count.rs"]
mod selected_count;
#[macro_use]
#[path = "../../regexity/tests/support/prefix_guard_expression.rs"]
mod expression;

macro_rules! expression_constant {
    ($pattern:literal) => {
        const EXPRESSION_ONE: &str = $pattern;
    };
}
with_prefix_guard_expression!(expression_constant);

fn count_body(pattern: &str, forced: bool) -> String {
    let builder = RegexBuilder::new("PrefixGuardContract", pattern).dialect(Dialect::Rust);
    let builder = if forced {
        builder.force_backend(PlanBackend::Dfa).force_operation_backend(
            RegexOperation::Count,
            PlanBackend::CountKernel(CountKernel::Deterministic),
        )
    } else {
        builder
    };
    let (tokens, facts) = builder.build_reporting().expect("prefix fixture compiles");
    assert_eq!(facts.operations.count().backends.chosen, PlanBackend::Dfa);
    assert_eq!(facts.plans.count.lowering, LoweringMode::SharedGenerated);
    selected_count::body(tokens, "PrefixGuardContract")
}

fn assert_rejection_before_dfa(body: &str) {
    let guard = body
        .find("REQUIRED_LITERAL_ALTERNATION")
        .unwrap_or_else(|| panic!("the bound Count body must consult the retained literal cover: {body}"));
    let scan = body
        .find("find_end (")
        .unwrap_or_else(|| panic!("the original whole-input DFA scan remains: {body}"));
    assert!(guard < scan, "{body}");
    assert!(body.contains(". find (bytes , 0) . is_none () { return 0 ; }"), "{body}");
    assert!(body.contains("let mut from = 0usize"), "{body}");
}

#[test]
fn forced_generic_dfa_count_checks_the_actual_prefix_cover_before_scanning() {
    let body = count_body(r"(?:prefix-one[0-9]+|prefix-two[a-z]+)", true);
    assert_rejection_before_dfa(&body);
    assert!(body.contains("\"prefix-one\""), "{body}");
    assert!(body.contains("\"prefix-two\""), "{body}");
    assert!(body.contains("false"), "{body}");
}

#[test]
fn exact_expression_one_naturally_selects_the_guarded_dfa_count() {
    let canonical = include_str!("../../../expressions.json");
    assert!(
        canonical.contains(&format!("\"expression\":{EXPRESSION_ONE:?}")),
        "fixture must retain the canonical expression's whitespace and flags"
    );
    assert_rejection_before_dfa(&count_body(EXPRESSION_ONE, false));
}

#[test]
fn folded_dfa_prefixes_do_not_get_a_case_sensitive_rejection_guard() {
    for pattern in [
        r"(?i:prefix-one[0-9]+|prefix-two[a-z]+)",
        r"(?i:prefix-one)[0-9]+|prefix-two[a-z]+",
    ] {
        let body = count_body(pattern, true);
        assert!(!body.contains("REQUIRED_LITERAL_ALTERNATION"), "{body}");
    }
}
