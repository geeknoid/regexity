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
        builder.force_operation_backend(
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

fn assert_rejection_before_dfa(body: &str, guard_name: &str) {
    let guard = body.find(guard_name).unwrap_or_else(|| {
        panic!("the bound Count body must consult the retained literal cover: {body}")
    });
    let scan = body
        .find("find_end (")
        .unwrap_or_else(|| panic!("the original whole-input DFA scan remains: {body}"));
    assert!(guard < scan, "{body}");
    assert!(body.contains("return 0 ;"), "{body}");
    assert!(body.contains("let mut from = 0usize"), "{body}");
}

#[test]
fn forced_generic_dfa_count_keeps_its_inner_literal_cover_before_scanning() {
    let body = count_body(
        r"(prefix-one.*[ab].*c|prefix-two.*[xy].*z|prong-three.*[uv].*w)",
        true,
    );
    assert_rejection_before_dfa(&body, "REQUIRED_LITERAL_ALTERNATION");
    assert!(body.contains("\"efix-one\""), "{body}");
    assert!(body.contains("\"efix-two\""), "{body}");
    assert!(body.contains("\"ong-three\""), "{body}");
    assert!(
        body.contains("false)) . find (bytes , 0) . is_none () { return 0 ; }"),
        "{body}"
    );
}

#[test]
fn exact_expression_one_naturally_selects_the_guarded_dfa_count() {
    let canonical = include_str!("../../../expressions.json");
    assert!(
        canonical.contains(&format!("\"expression\":{EXPRESSION_ONE:?}")),
        "fixture must retain the canonical expression's whitespace and flags"
    );
    let body = count_body(EXPRESSION_ONE, false);
    assert_rejection_before_dfa(&body, "REQUIRED_LITERAL_FIRST_BYTES");
    assert!(
        body.starts_with("static REQUIRED_LITERAL_FIRST_BYTES"),
        "{body}"
    );
    assert!(
        body.contains("if ! required_found { return 0 ; }"),
        "{body}"
    );
    assert!(
        body.contains(r#"b"\n                    # Match colors\n                    ""#),
        "{body}"
    );
    assert!(
        body.contains(r#"b" # Match numbers\n                    \n                        ""#),
        "{body}"
    );
}

#[test]
fn folded_dfa_prefixes_do_not_get_a_case_sensitive_rejection_guard() {
    for pattern in [
        r"(?i:(xy.*[ab].*c))",
        r"(?i:((?:prefix-one|prefix-two).*[ab].*c))",
    ] {
        let body = count_body(pattern, true);
        assert!(!body.contains("REQUIRED_LITERAL_ALTERNATION"), "{body}");
        assert!(!body.contains("REQUIRED_LITERAL_FIRST_BYTES"), "{body}");
    }
}
