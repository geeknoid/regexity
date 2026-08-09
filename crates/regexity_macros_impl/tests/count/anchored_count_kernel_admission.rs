//! Admission checks on the selected Count descriptor and its emitted body.

use regexity_macros_impl::dialect::Dialect;
use regexity_macros_impl::{
    AdvancePlan, CapturePlan, CountKernel, FallbackPlan, PlanBackend, RegexBuilder, RegexOperation,
};

#[path = "../support/selected_count.rs"]
mod selected_count;

#[test]
fn disjoint_class_prefixes_scan_before_counting_unicode_minimums() {
    for pattern in [r"\A\w{2,}@", r"\A[\w./-]{3,}@"] {
        let tokens = RegexBuilder::new("DisjointPrefix", pattern)
            .dialect(Dialect::Rust)
            .build()
            .expect("disjoint prefix compiles");
        let source = tokens.to_string();
        let body = selected_count::body(tokens, "DisjointPrefix");
        assert!(body.contains("count_disjoint_prefix_unicode"), "{body}");
        assert!(body.contains("count_disjoint_prefix_ascii"), "{body}");
        assert!(source.contains("SKIP . run_end"), "{source}");
        assert!(source.contains("single_count_f_is_match"), "{source}");
    }
    for pattern in [
        r"\A\w+@",
        r"\A\S{2,}@",
        r"\A[a-z]{2,}@",
        r"\A\w{2,}@@",
        r"\A\w{2,4}@",
    ] {
        let tokens = RegexBuilder::new("OtherDisjointPrefix", pattern)
            .dialect(Dialect::Rust)
            .build()
            .expect("other prefix compiles");
        let body = selected_count::body(tokens, "OtherDisjointPrefix");
        assert!(!body.contains("count_disjoint_prefix_unicode"), "{body}");
    }
    let tokens = RegexBuilder::new("ForcedDisjointPrefix", r"\A\w{2,}@")
        .dialect(Dialect::Rust)
        .force_operation_backend(RegexOperation::Count, PlanBackend::Cps)
        .build()
        .expect("forced disjoint prefix compiles");
    let body = selected_count::body(tokens, "ForcedDisjointPrefix");
    assert!(!body.contains("count_disjoint_prefix_unicode"), "{body}");
}

#[test]
fn whole_unicode_classes_emit_direct_runs_and_terminal_rejection() {
    for pattern in [r"\A[\w.!/]+\z", r"\A[\d:]+\z"] {
        let tokens = RegexBuilder::new("WholeUnicodeClass", pattern)
            .dialect(Dialect::Rust)
            .build()
            .expect("whole class compiles");
        let source = tokens.to_string();
        assert!(
            source.contains("fn matches_class_run"),
            "{pattern}: {source}"
        );
        assert!(source.contains("TAIL . run_end"), "{pattern}: {source}");
        assert!(source.contains("bytes . last"), "{pattern}: {source}");
        assert!(source.contains("last . is_ascii"), "{pattern}: {source}");
    }
    for pattern in [
        r"\A[a-z:/]+\z",
        r"\A[A-Z]\w*\z",
        r"\A[\w:/]+(?:-[\w:/]+)*\z",
        r"\A[\w:/]+[!?]?\z",
        r"\A[\w:/]*\z",
    ] {
        let source = RegexBuilder::new("OtherWholeClass", pattern)
            .dialect(Dialect::Rust)
            .build()
            .expect("other class compiles")
            .to_string();
        assert!(
            !source.contains("fn matches_class_run"),
            "{pattern}: {source}"
        );
    }
}

#[test]
fn exact_anchored_nonspace_tables_validate_the_unicode_prefix_once() {
    for pattern in [r"\A\S+@", r"\A[^\s]+@"] {
        let (tokens, facts) = RegexBuilder::new("NonspacePrefix", pattern)
            .dialect(Dialect::Rust)
            .build_reporting()
            .expect("nonspace prefix compiles");
        let source = tokens.to_string();
        let body = selected_count::body(tokens, "NonspacePrefix");
        assert_eq!(
            facts.operations.count().plan.advance,
            AdvancePlan::SingleResult
        );
        assert_eq!(facts.operations.count().plan.captures, CapturePlan::Erased);
        assert!(body.contains("count_nonspace_prefix_unicode"), "{body}");
        assert!(body.contains("count_nonspace_prefix_ascii"), "{body}");
        assert!(source.contains("SKIP . run_end"), "{source}");
        assert!(source.contains("single_count_f_is_match"), "{source}");
    }

    for pattern in [
        r"\A\w+@",
        r"\A\s+@",
        r"\A[a-z]+@",
        r"\A\S+",
        r"\A\S+@@",
        r"\A\S+\t",
    ] {
        let tokens = RegexBuilder::new("OtherPrefix", pattern)
            .dialect(Dialect::Rust)
            .build()
            .expect("other prefix compiles");
        let body = selected_count::body(tokens, "OtherPrefix");
        assert!(!body.contains("count_nonspace_prefix_unicode"), "{body}");
    }
    let tokens = RegexBuilder::new("ForcedPrefix", r"\A\S+@")
        .dialect(Dialect::Rust)
        .force_operation_backend(RegexOperation::Count, PlanBackend::Cps)
        .build()
        .expect("forced prefix compiles");
    let body = selected_count::body(tokens, "ForcedPrefix");
    assert!(!body.contains("count_nonspace_prefix_unicode"), "{body}");
}

#[test]
fn forward_whitespace_records_scan_class_runs_directly() {
    for pattern in [
        r"\A\s*(\w+)\s+(\d+)\s+(.+)\z",
        r"\A\s*(\d+)\s+(\S+)\s*\z",
        r"\A\s*([a-z.-]+)\s+([0-9]+)\s+([A-Z]+)\s*\z",
    ] {
        let (tokens, _) = RegexBuilder::new("BulkRecord", pattern)
            .dialect(Dialect::Rust)
            .build_reporting()
            .expect("record compiles");
        let source = tokens.to_string();
        let body = selected_count::body(tokens, "BulkRecord");
        assert!(body.contains("count_forward_record"), "{pattern}: {body}");
        assert!(source.contains("fn record_space_end"), "{pattern}");
        assert!(source.contains("fn record_run_0"), "{pattern}");
        assert!(source.contains("MEMBERS . run_end"), "{pattern}");
        assert!(
            !body.contains("count_anchored_whitespace_record"),
            "{pattern}"
        );
        assert!(!body.contains("is_ascii (bytes)"), "{pattern}");
        assert!(!body.contains("bytes . is_ascii"), "{pattern}");
    }
    for pattern in [
        r"\A\s*.*\s+from\s+(\S+)\s+lookup\s+(\S+)\s*\z",
        r"\A\s*(\w+)\s+(.+)\s*\z",
    ] {
        let (tokens, _) = RegexBuilder::new("OtherRecord", pattern)
            .dialect(Dialect::Rust)
            .build_reporting()
            .expect("record compiles");
        assert!(!tokens.to_string().contains("fn record_run_"));
    }
}

#[expect(
    clippy::panic,
    reason = "a missing or invalid test witness must fail explicitly"
)]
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
        let body = selected_count::body(tokens, "HeldoutAnchored");
        assert!(
            body.contains("single_count_f_is_match (bytes , 0"),
            "{pattern}: {body}"
        );
        assert_eq!(source.matches("fn single_count_f_is_match").count(), 1);
        assert!(source.contains("single_count_f_find_any_end (bytes , from , terminator)"));
        assert!(source.contains("single_count_f_walk :: < true ,"));
        assert!(source.contains("& SINGLE_COUNT_F_CLASSES"));
        assert!(source.contains("& SINGLE_COUNT_F_TRANS"));
        for forbidden in ["run_from", "find_span", "captures", "entry ("] {
            assert!(!body.contains(forbidden), "{pattern}: {body}");
        }
    }
}

#[test]
fn selected_generic_end_count_uses_boolean_existence_not_span_replay() {
    {
        let pattern = r" (?P<version>\d+\.\d+\.\d+)\n$";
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
        let body = selected_count::body(tokens, "HeldoutEnd");
        assert!(body.contains("dfa_find_any_start"), "{pattern}: {body}");
        assert!(body.contains("single_count_r_tables"), "{pattern}: {body}");
        assert!(
            body.contains("DfaOutcome :: Found (_) => true"),
            "{pattern}: {body}"
        );
        assert!(
            body.contains("DfaOutcome :: NoMatch => false"),
            "{pattern}: {body}"
        );
        assert!(
            body.contains("DfaOutcome :: Quit => run_from (bytes , 0) . is_some"),
            "{pattern}: {body}"
        );
        assert_eq!(body.matches("run_from").count(), 1, "{pattern}: {body}");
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
