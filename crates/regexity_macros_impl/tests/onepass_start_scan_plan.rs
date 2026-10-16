//! Compiler attribution for the independent `onepass_start_scan` runtime matrix.

use regexity_macros_impl::{PlanBackend, RegexBuilder};

const ONEPASS_PATTERNS: &[&str] = &[
    r"(a(?:b?c?)z)",
    r"(?P<whole>a(?P<b>b)?(?P<c>c)?z)",
    r"(a(?:b|c)d?z)",
    r"(a(?:(b)c|(d)e)z)",
    r"(a(?:(b)|(c))?z)",
    r"([ab](c)?z)",
    r"(a(b)*c?z)",
    r"(a(b){1,3}c?z)",
    r"(a(?:bc)?(?:de)?z)",
    r"((a)b?)(c?)z",
    r"(a(?:bc|de)+z)",
    r"(a(b)?(c)?(d)?(e)?(f)?(g)?(h)?(i)?(j)?(k)?(l)?(m)?z)",
    r"(\x{e9}(b)?z)",
    r"(a(\x{e9})?z)",
    r"(?m)^(a(b)?z)$",
    r"\A(a(b)?z)",
    r"(a(b)?z)\z",
];

// A force request is advisory: retain these as semantic exclusion guards, not
// purported coverage of a backend that the compiler actually declined.
const FALLBACK_PATTERNS: &[&str] = &[
    r"(a(?:b?c?)z)|(a(?:d?e?)y)",
    r"(a(?:b?c?)z|a(?:d?e?)y)",
    r"(a(?:b?c?)z){1,3}",
    r"(a(b)?z)?",
    r"(a(b)?z)*",
    r"(a|ab)",
    r"(ab|a)",
];

#[test]
fn runtime_matrix_has_seventeen_proven_onepass_and_seven_fallback_patterns() {
    for (patterns, backend) in [
        (ONEPASS_PATTERNS, PlanBackend::OnePass),
        (FALLBACK_PATTERNS, PlanBackend::Dfa),
    ] {
        for &pattern in patterns {
            let facts = RegexBuilder::new("OnepassStartScanProof", pattern)
                .force_backend(PlanBackend::OnePass)
                .codegen_facts()
                .expect("runtime matrix pattern compiles");
            assert_eq!(facts.backends.chosen, backend, "{pattern}");
            assert_eq!(facts.plans.find.backend, backend, "{pattern}");
            assert_eq!(facts.plans.captures.backend, backend, "{pattern}");
        }
    }
}

#[test]
fn bounded_repeat_onepass_admission_keeps_the_capture_walk_and_candidate_scan() {
    let (tokens, facts) = RegexBuilder::new("BoundedRepeatOnepass", r"(a(b){1,3}c?z)")
        .force_backend(PlanBackend::OnePass)
        .build_reporting()
        .expect("bounded repeat compiles");
    assert_eq!(facts.plans.captures.backend, PlanBackend::OnePass);
    let source = tokens.to_string();
    assert!(source.contains(r#"Substring :: new (b"a")"#), "{source}");
    assert!(
        source.contains("let at = next_candidate (bytes , search) ?"),
        "{source}"
    );
    assert!(source.contains("walk (bytes , at)"), "{source}");
    assert!(source.contains("let mut caps : Caps"), "{source}");
    assert!(
        source.contains("caps [2] = match (slots [4 as usize] , slots [5 as usize] ,)"),
        "{source}"
    );
    assert!(source.contains("Some ((start , end , caps))"), "{source}");
    assert!(
        source.contains("impl_regex ! (@ ltr_operations_count"),
        "{source}"
    );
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
        r"(a(?:(b)|(c))?z)",
        r"(a(b)?(c)?(d)?(e)?(f)?(g)?(h)?(i)?(j)?(k)?(l)?(m)?z)",
    ] {
        let (tokens, facts) = RegexBuilder::new("MandatoryByte", pattern)
            .force_backend(PlanBackend::OnePass)
            .build_reporting()
            .expect("candidate scan fixture compiles");
        assert_eq!(facts.backends.chosen, PlanBackend::OnePass, "{pattern}");
        assert!(
            tokens.to_string().contains("find_byte_set (bytes , start"),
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
        assert_eq!(
            facts.backends.chosen,
            if pattern.starts_with(r"\A") {
                PlanBackend::OnePass
            } else {
                PlanBackend::Dfa
            },
            "{pattern}"
        );
        assert!(
            !tokens.to_string().contains("find_byte_set (bytes , start"),
            "unsound mandatory leading-byte scan: {pattern}"
        );
    }
}

#[test]
fn multiple_viable_leading_bytes_do_not_become_a_single_byte_scan() {
    let (tokens, facts) = RegexBuilder::new("MultipleLeading", r"([ab](c)?z)")
        .force_backend(PlanBackend::OnePass)
        .build_reporting()
        .expect("multiple leading bytes compile");
    assert_eq!(facts.backends.chosen, PlanBackend::OnePass);
    assert!(
        !tokens.to_string().contains("find_byte_set (bytes , start"),
        "a scan for only one leading byte would skip the other viable start"
    );
}
