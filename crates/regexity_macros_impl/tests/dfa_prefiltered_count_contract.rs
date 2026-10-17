//! Attribution of the public Count binding and its candidate-start exclusions.

use regexity_macros_impl::{
    CountKernel, PlanBackend, RegexBuilder, RegexOperation, dialect::Dialect,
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

fn forced_count(pattern: &str) -> String {
    let (tokens, facts) = RegexBuilder::new("PrefilteredCountContract", pattern)
        .dialect(Dialect::Rust)
        .force_operation_backend(
            RegexOperation::Count,
            PlanBackend::CountKernel(CountKernel::Deterministic),
        )
        .build_reporting()
        .expect("Count fixture compiles");
    assert_eq!(facts.operations.count().backends.chosen, PlanBackend::Dfa);
    selected_count::body(tokens, "PrefilteredCountContract")
}

#[test]
fn canonical_expression_one_inspects_actual_scanner_literals() {
    assert!(
        include_str!("../../../expressions.json")
            .contains(&format!("\"expression\":{EXPRESSION_ONE:?}"))
    );
    let (tokens, facts) = RegexBuilder::new("CanonicalPrefilteredCount", EXPRESSION_ONE)
        .dialect(Dialect::Rust)
        .build_reporting()
        .expect("unmodified canonical expression compiles");
    assert_eq!(facts.operations.count().backends.chosen, PlanBackend::Dfa);
    let body = selected_count::body(tokens, "CanonicalPrefilteredCount");
    println!("SCANNER_LITERALS actual bound Count body: {body}");
    assert!(body.contains("find_end_prefiltered ("), "{body}");
    assert!(body.contains("Prefilter :: new"), "{body}");
    assert!(
        body.contains(r#""\n                    # Match colors\n                    ""#),
        "{body}"
    );
    assert!(
        body.contains(r#"" # Match numbers\n                    \n                        ""#),
        "{body}"
    );
    assert!(body.contains("pf . find (bytes , start)"), "{body}");
}

#[test]
fn admitted_prefixes_wire_the_scanner_inside_the_repeated_end_search() {
    for pattern in [
        r"(prefix-one.*[ab].*c|prefix-two.*[xy].*z|prong-three.*[uv].*w)",
        r"(needle.*[ab].*z)",
    ] {
        let body = forced_count(pattern);
        assert!(body.contains("find_end_prefiltered ("), "{pattern}: {body}");
        assert!(body.contains("next_end (bytes , from)"), "{body}");
        assert!(body.contains("DfaOutcome :: Quit"), "{body}");
        assert!(body.contains("run_from (bytes , from)"), "{body}");
        assert!(body.contains("from = end"), "{body}");
    }
}

#[test]
fn folded_prefixes_do_not_use_a_case_sensitive_candidate_scanner() {
    for pattern in [
        r"(?i:(xy.*[ab].*c))",
        r"(?i:((?:prefix-one|prefix-two).*[ab].*c))",
        r"(?i:(kelvin.*[ab].*z))",
    ] {
        let body = forced_count(pattern);
        assert!(
            !body.contains("find_end_prefiltered ("),
            "{pattern}: {body}"
        );
        assert!(body.contains("find_end ("), "{pattern}: {body}");
    }
}

#[test]
fn nullable_patterns_never_enter_the_nonnullable_runner() {
    for pattern in [r"(ab)*", r"(needle.*[ab].*z)?", r"(?:|ab+)"] {
        let tokens = RegexBuilder::new("NullablePrefilterExclusion", pattern)
            .dialect(Dialect::Rust)
            .force_operation_backend(
                RegexOperation::Count,
                PlanBackend::CountKernel(CountKernel::Deterministic),
            )
            .build()
            .expect("nullable fixture compiles");
        let body = selected_count::body(tokens, "NullablePrefilterExclusion");
        assert!(
            !body.contains("find_end_prefiltered ("),
            "{pattern}: {body}"
        );
    }
}
