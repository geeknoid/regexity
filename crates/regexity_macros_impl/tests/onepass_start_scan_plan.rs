//! Compiler attribution for the independent onepass_start_scan runtime matrix.

use regexity_macros_impl::{PlanBackend, RegexBuilder};

const PATTERNS: &[&str] = &[
    r"(a(?:b?c?)z)",
    r"(?P<whole>a(?P<b>b)?(?P<c>c)?z)",
    r"(a(?:b|c)d?z)",
    r"(a(?:(b)c|(d)e)z)",
    r"(a(b){1,3}c?z)",
    r"(a(b)*c?z)",
    r"(a(?:bc)?(?:de)?z)",
    r"((a)b?)(c?)z",
    r"(a(?:b?c?)z)|(a(?:d?e?)y)",
    r"(a(?:b?c?)z|a(?:d?e?)y)",
    r"(a(?:bc|de)+z)",
    r"(a(?:b?c?)z){1,3}",
    r"(a(b)?(c)?(d)?(e)?(f)?(g)?(h)?(i)?(j)?(k)?(l)?(m)?z)",
    r"(\x{e9}(b)?z)",
    r"(a(\x{e9})?z)",
    r"(?m)^(a(b)?z)$",
    r"\A(a(b)?z)",
    r"(a(b)?z)\z",
    r"(a(b)?z)?",
    r"(a(b)?z)*",
    r"(a|ab)",
    r"(ab|a)",
];

#[test]
fn runtime_matrix_compiles_through_the_requested_onepass_backend() {
    let mut declined = Vec::new();
    for &pattern in PATTERNS {
        let facts = RegexBuilder::new("OnepassStartScanProof", pattern)
            .force_backend(PlanBackend::OnePass)
            .codegen_facts()
            .expect("runtime matrix pattern compiles");
        eprintln!(
            "{pattern:?}: chosen={:?}, Find={:?}, Captures={:?}, Count={:?}",
            facts.backends.chosen,
            facts.plans.find.backend,
            facts.plans.captures.backend,
            facts.plans.count.backend
        );
        if facts.backends.chosen != PlanBackend::OnePass {
            declined.push((pattern, facts.backends.chosen));
        }
    }
    assert!(declined.is_empty(), "OnePass forcing declined: {declined:?}");
}

#[test]
fn original_automatic_workload_uses_onepass_captures() {
    let facts = RegexBuilder::new("AutomaticOptional", r"(a(?:b?c?)z)")
        .codegen_facts()
        .expect("automatic regression pattern compiles");
    assert_eq!(facts.plans.captures.backend, PlanBackend::OnePass);
}

#[test]
fn mandatory_shared_first_byte_emits_a_candidate_scan() {
    for pattern in [
        r"(a(?:b?c?)z)",
        r"(?P<whole>a(?P<b>b)?(?P<c>c)?z)",
        r"(a(?:b?c?)z|a(?:d?e?)y)",
        r"(a(b)?(c)?(d)?(e)?(f)?(g)?(h)?(i)?(j)?(k)?(l)?(m)?z)",
    ] {
        let (tokens, facts) = RegexBuilder::new("MandatoryByte", pattern)
            .force_backend(PlanBackend::OnePass)
            .build_reporting()
            .expect("candidate scan fixture compiles");
        assert_eq!(facts.backends.chosen, PlanBackend::OnePass, "{pattern}");
        assert!(
            tokens
                .to_string()
                .contains("find_byte_set (bytes , start , & [97"),
            "missing mandatory leading 'a' byte scan: {pattern}"
        );
    }
}

#[test]
fn nullable_and_absolute_start_patterns_do_not_emit_the_new_scan() {
    for pattern in [r"(a(b)?z)?", r"(a(b)?z)*", r"\A(a(b)?z)"] {
        let (tokens, facts) = RegexBuilder::new("ExcludedStart", pattern)
            .force_backend(PlanBackend::OnePass)
            .build_reporting()
            .expect("excluded scan fixture compiles");
        assert_eq!(facts.backends.chosen, PlanBackend::OnePass, "{pattern}");
        assert!(
            !tokens
                .to_string()
                .contains("find_byte_set (bytes , start , & [97"),
            "unsound mandatory leading-byte scan: {pattern}"
        );
    }
}
