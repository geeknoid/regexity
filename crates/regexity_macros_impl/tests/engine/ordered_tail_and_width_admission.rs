//! Independent attribution guards for the held-out semantic witnesses.

use regexity_macros_impl::dialect::Dialect;
use regexity_macros_impl::{PlanBackend, RegexBuilder};

/// The dense start sets of these witnesses select the table primary
/// naturally, so the Pike primary that carries the ordered tail is pinned.
fn generated(pattern: &str) -> String {
    RegexBuilder::new("HeldoutAdmission", pattern)
        .dialect(Dialect::Rust)
        .force_backend(PlanBackend::Nfa)
        .build_reporting()
        .expect("held-out fixture compiles")
        .0
        .to_string()
}

#[test]
fn excluded_marker_repetitions_reach_ordered_tail_lowering_after_atomic_reduction() {
    for pattern in [
        r"(?:[a-h]#\[[^\[\]]*\]|[a-h]@'[a-h]+'|[a-h])+",
        r"(?:[a-h]#\[[^\[\]]+\]|[a-h])+",
        r"(?:[^\s~;]~\{[^{}]*\}|[^\s~;])+",
    ] {
        assert!(
            generated(pattern).contains("'alternatives"),
            "ordered deterministic tail lowering was not admitted: {pattern}"
        );
    }
}

#[test]
fn ordered_tail_lowering_declines_captures_nullable_lazy_and_reordered_branches() {
    for pattern in [
        r"(?:(?<key>[a-h])#\[(?<value>[^\[\]]*)\]|(?<bare>[a-h]))+",
        r"(?:[a-h]#ab|[a-h])*",
        r"(?:[a-h]#ab|[a-h])+?",
        r"(?:[a-h]#ab|[a-h]?)+",
        r"(?:[a-h]|[a-h]#ab)+",
    ] {
        assert!(
            !generated(pattern).contains("'alternatives"),
            "unsafe ordered-tail admission: {pattern}"
        );
    }
}

#[test]
fn bounded_priority_witnesses_really_use_cps_for_capture_recovery() {
    for pattern in [
        r"(a|abc|b){0,2}?c",
        r"(?<part>a|ab|b){0,3}?c",
        r"(?<part>a?|b){1,3}c",
        r"(?:(?<first>ab)|(?<second>a)){1,3}bc",
    ] {
        let facts = RegexBuilder::new("BoundedHeldout", pattern)
            .dialect(Dialect::Rust)
            .force_backend(PlanBackend::Cps)
            .codegen_facts()
            .expect("forced CPS fixture compiles");
        assert_eq!(facts.backends.chosen, PlanBackend::Cps, "{pattern}");
        assert_eq!(facts.plans.captures.backend, PlanBackend::Cps, "{pattern}");
    }
}

#[test]
fn dense_onepass_witness_is_not_an_advisory_force_fallback() {
    let facts = RegexBuilder::new("DenseOnepass", r"a(?<optional>b)?(?<run>c)?z")
        .dialect(Dialect::Rust)
        .force_backend(PlanBackend::OnePass)
        .codegen_facts()
        .expect("held-out onepass fixture compiles");
    assert_eq!(facts.backends.chosen, PlanBackend::OnePass);
    assert_eq!(facts.plans.captures.backend, PlanBackend::OnePass);
}

#[test]
fn fixed_byte_width_dfa_witnesses_recover_starts_from_the_proven_width() {
    for (pattern, width) in [(r"[a-c]{97}[de]", 98), (r"(?:\x{e9}[ab]|\x{3bb}[cd])", 3)] {
        let (tokens, facts) = RegexBuilder::new("FixedWidthHeldout", pattern)
            .dialect(Dialect::Rust)
            .force_backend(PlanBackend::Dfa)
            .build_reporting()
            .expect("fixed-width DFA fixture compiles");
        assert_eq!(
            facts.operations.find().backends.chosen,
            PlanBackend::Dfa,
            "{pattern}"
        );
        let tokens = tokens.to_string();
        assert!(tokens.contains("find_end"), "{pattern}");
        assert!(tokens.contains(&format!("end - {width}")), "{pattern}");
    }
}

#[test]
fn dfa_candidate_scan_requires_nonnullable_ascii_first_set() {
    for pattern in [r"(?<word>a[bc]{2,4})", r"(?<word>[ab][cd]{2,4})"] {
        let (tokens, facts) = RegexBuilder::new("DfaPrefixHeldout", pattern)
            .dialect(Dialect::Rust)
            .force_backend(PlanBackend::Dfa)
            .build_reporting()
            .expect("ASCII prefix fixture compiles");
        assert_eq!(facts.backends.chosen, PlanBackend::Dfa, "{pattern}");
        let tokens = tokens.to_string();
        assert!(tokens.contains("let candidate ="), "{pattern}");
        assert!(tokens.contains("find_byte_set"), "{pattern}");
        assert!(tokens.contains("run_span_from_unfiltered"), "{pattern}");
    }
    for pattern in [
        r"(?<word>a[bc]{2,4})?",
        r"(?<word>\x{e9}[bc]{2,4})",
        r"\A(?<word>a[bc]{2,4})",
    ] {
        let (tokens, _) = RegexBuilder::new("ExcludedDfaPrefixHeldout", pattern)
            .dialect(Dialect::Rust)
            .force_backend(PlanBackend::Dfa)
            .build_reporting()
            .expect("excluded prefix fixture compiles");
        assert!(!tokens.to_string().contains("let candidate ="), "{pattern}");
    }
}
