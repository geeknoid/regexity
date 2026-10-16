//! Admission checks on the selected Count descriptor and its emitted body.

use regexity_macros_impl::dialect::Dialect;
use regexity_macros_impl::{
    AdvancePlan, CapturePlan, CountKernel, FallbackPlan, PlanBackend, RegexBuilder, RegexOperation,
};

fn count_body(source: &str) -> &str {
    let declaration = source
        .rsplit_once("pub fn count")
        .expect("selected Count entry")
        .1;
    let start = declaration.find('{').expect("Count body starts");
    let mut depth = 0;
    for (index, byte) in declaration.bytes().enumerate().skip(start) {
        match byte {
            b'{' => depth += 1,
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    return &declaration[start..=index];
                }
            }
            _ => {}
        }
    }
    panic!("unterminated Count body");
}

#[test]
fn automatic_anchored_count_selects_an_erased_single_result_boolean_body() {
    for pattern in [
        r"\A(?P<whole>(?:ivy|elm)+)(?P<tail>[!?]?)\z",
        r"\A((?:ab|ba)+)(c?)",
        r"\A((?:ab|ba)*)",
    ] {
        let (tokens, facts) = RegexBuilder::new("HeldoutAnchored", pattern)
            .dialect(Dialect::Rust)
            .build_reporting()
            .expect("anchored fixture compiles");
        let selected = facts.operations.count();
        assert_eq!(selected.plan, facts.plans.count, "{pattern}");
        assert_eq!(
            selected.plan.backend,
            PlanBackend::CountKernel(CountKernel::Anchored),
            "{pattern}"
        );
        assert_eq!(
            selected.plan.advance,
            AdvancePlan::SingleResult,
            "{pattern}"
        );
        assert_eq!(selected.plan.captures, CapturePlan::Erased, "{pattern}");
        assert_ne!(
            selected.plan.fallback,
            FallbackPlan::CaptureReplay,
            "{pattern}"
        );
        assert_ne!(
            facts.plans.captures.captures,
            CapturePlan::Erased,
            "{pattern}"
        );
        let source = tokens.to_string();
        let body = count_body(&source);
        assert!(body.contains("dfa_is_match"), "{pattern}: {body}");
        assert!(body.contains("single_count_f_tables"), "{pattern}: {body}");
        for forbidden in ["run_from", "find_span", "captures", "entry ("] {
            assert!(!body.contains(forbidden), "{pattern}: {body}");
        }
    }
}

#[test]
fn selected_generic_end_count_uses_boolean_existence_not_span_replay() {
    for pattern in [r" (?P<version>\d+\.\d+\.\d+)\n$"] {
        let (tokens, facts) = RegexBuilder::new("HeldoutEnd", pattern)
            .dialect(Dialect::Rust)
            .force_operation_backend(
                RegexOperation::Count,
                PlanBackend::CountKernel(CountKernel::EndAnchored),
            )
            .build_reporting()
            .expect("end fixture compiles");
        let selected = facts.operations.count();
        assert_eq!(
            selected.plan.backend,
            PlanBackend::CountKernel(CountKernel::EndAnchored),
            "{pattern}"
        );
        assert_eq!(selected.plan.advance, AdvancePlan::SingleResult);
        assert_eq!(selected.plan.captures, CapturePlan::Erased);
        let source = tokens.to_string();
        let body = count_body(&source);
        assert!(body.contains("dfa_is_match"), "{pattern}: {body}");
        assert!(body.contains("single_count_f_tables"), "{pattern}: {body}");
        assert!(!body.contains("run_from"), "{pattern}: {body}");
        assert!(!body.contains("find_span"), "{pattern}: {body}");
    }
}

#[test]
fn unsupported_and_quitting_programs_keep_the_selected_anchored_fallback() {
    for (pattern, dialect) in [
        (r"\A(a+)\1\z", Dialect::Pcre),
        (r"\A(?=ab)(a.)\z", Dialect::Pcre),
        (r"\A(\b\w+\b)\z", Dialect::Rust),
    ] {
        let (tokens, facts) = RegexBuilder::new("HeldoutFallback", pattern)
            .dialect(dialect)
            .force_operation_backend(
                RegexOperation::Count,
                PlanBackend::CountKernel(CountKernel::Anchored),
            )
            .build_reporting()
            .expect("fallback fixture compiles");
        assert_eq!(
            facts.operations.count().plan.backend,
            PlanBackend::CountKernel(CountKernel::Anchored),
            "{pattern}"
        );
        let source = tokens.to_string();
        let body = count_body(&source);
        assert!(!source.contains("SINGLE_COUNT_F"), "{pattern}");
        assert!(!body.contains("dfa_is_match"), "{pattern}: {body}");
        assert!(body.contains("run_from"), "{pattern}: {body}");
    }
}

#[test]
fn single_result_proof_declines_multiline_partial_branches_and_nullable_end_z() {
    for (pattern, dialect) in [
        (r"(?m)^((?:ab|ba)+)$", Dialect::Rust),
        (r"(?mR)^((?:ab|ba)*)$", Dialect::Rust),
        (r"(ax\z)|(by)", Dialect::Rust),
        (r"((?:ab)*)\Z", Dialect::Pcre),
    ] {
        let (tokens, facts) = RegexBuilder::new("HeldoutNotSingle", pattern)
            .dialect(dialect)
            .build_reporting()
            .expect("multi-result fixture compiles");
        assert_ne!(
            facts.operations.count().plan.advance,
            AdvancePlan::SingleResult,
            "{pattern}"
        );
        assert!(!tokens.to_string().contains("SINGLE_COUNT_F"), "{pattern}");
    }
}

#[test]
fn disabled_heuristics_and_reverse_search_do_not_admit_boolean_count_tables() {
    for builder in [
        RegexBuilder::new("HeldoutNoHeuristics", r"\A((?:ab|ba)+)\z")
            .dialect(Dialect::Rust)
            .heuristics(false),
        RegexBuilder::new("HeldoutReverse", r"\A((?:ab|ba)+)\z")
            .dialect(Dialect::DotNet)
            .right_to_left(true),
    ] {
        let (tokens, facts) = builder
            .build_reporting()
            .expect("excluded fixture compiles");
        assert_eq!(facts.operations.count().plan.captures, CapturePlan::Erased);
        assert!(!tokens.to_string().contains("SINGLE_COUNT_F"));
    }
}
