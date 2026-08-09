//! Live operation admission and generated public capture wiring for heldout layouts.

use regexity_macros_impl::dialect::Dialect;
use regexity_macros_impl::{PlanBackend, RegexBuilder, RegexOperation};

#[test]
fn facts_only_preserves_fixed_capture_operation_availability() {
    for pattern in [
        r"()(ab)()((c)(d))([e-f]{2})(\x{e9})(\x{1f980})()",
        r"(?i:(k)(s))(a)(b)(c)(d)(e)(f)",
        r"(?i:(k))(a)(b)(c)",
    ] {
        let builder = RegexBuilder::new("FixedCaptureFacts", pattern)
            .dialect(Dialect::Rust)
            .force_operation_backend(RegexOperation::Captures, PlanBackend::Span);
        let (_, reported) = builder
            .build_reporting()
            .expect("fixed capture fixture compiles");
        let facts_only = builder
            .codegen_facts()
            .expect("fixed capture facts compile");
        assert_eq!(facts_only, reported, "{pattern}");
    }
}

#[test]
fn heldout_live_admission_inventory() {
    use PlanBackend::{Cps, Nfa, OnePass, Span};

    let patterns = [
        r"()(ab)()((c)(d))([e-f]{2})(\x{e9})(\x{1f980})()",
        r"(\x{e9})([\x{3b1}-\x{3b3}]{2})(\x{1f980})(a)(b)(c)(d)(e)",
        r"(?-u:\b)(a)(b)(c)(d)(e)(f)(g)(h)(?-u:\b)",
        r"(?m)^(a)(b)(c)(d)(e)(f)(g)(h)$",
        r"\A()(a)(b)(c)(d)(e)(f)(g)(h)()\z",
        r"(?i:(k)(s))(a)(b)(c)(d)(e)(f)",
        r"(a){2}(b)(c)(d)(e)(f)(g)(h)",
        r"(a+)(a?)(b)(c)(d)(e)(f)(g)(h)",
        r"(a+?)(a?)(b)(c)(d)(e)(f)(g)(h)",
        r"()(a)()((b)(c))(d)(e)",
        r"(\x{e9})(a)(b)(c)(d)(e)(f)(g)",
        r"(\x{1f980})(a)(b)(c)(d)(e)(f)(g)",
        r"([\x{3b1}-\x{3b3}])(a)(b)(c)(d)(e)(f)(g)",
        r"([\x{3b1}-\x{3b3}]{2})(a)(b)(c)(d)",
        r"(?i:(k))(a)(b)(c)",
        r"(a{1,2})(b)(c)(d)",
    ];
    let actual: Vec<_> = patterns
        .iter()
        .map(|pattern| {
            let (tokens, facts) = RegexBuilder::new("AdmissionInventory", *pattern)
                .dialect(Dialect::Rust)
                .force_operation_backend(RegexOperation::Captures, PlanBackend::Span)
                .build_reporting()
                .expect("inventory fixture compiles");
            let source = tokens.to_string();
            (
                *pattern,
                facts.backends.chosen,
                facts.operations.captures().backends.chosen,
                source.contains("actual_end"),
                source.contains("expected_end"),
            )
        })
        .collect();

    let expected = [
        (OnePass, OnePass, false, false),
        (OnePass, OnePass, false, false),
        (OnePass, Span, true, false),
        (Cps, Cps, false, false),
        (OnePass, Span, true, false),
        (OnePass, OnePass, false, false),
        (OnePass, Span, false, true),
        (Nfa, Nfa, false, false),
        (Nfa, Nfa, false, false),
        (OnePass, Span, true, false),
        (OnePass, Span, true, false),
        (OnePass, Span, true, false),
        (OnePass, Span, true, false),
        (Cps, Cps, false, false),
        (OnePass, Span, false, true),
        (OnePass, Span, false, true),
    ];
    assert_eq!(
        actual
            .iter()
            .map(|(_, primary, captures, fixed, tagged)| (*primary, *captures, *fixed, *tagged))
            .collect::<Vec<_>>(),
        expected,
        "Every fixture remains represented, including compact/ambiguous/context declines: {actual:#?}"
    );
}

fn live_span(pattern: &str) -> String {
    let (tokens, facts) = RegexBuilder::new("HeldoutCaptureProof", pattern)
        .dialect(Dialect::Rust)
        .force_operation_backend(RegexOperation::Captures, PlanBackend::Span)
        .build_reporting()
        .expect("heldout operation is admitted");
    assert_eq!(facts.backends.chosen, PlanBackend::OnePass, "{pattern}");
    assert_eq!(
        facts.operations.captures().backends.chosen,
        PlanBackend::Span,
        "{pattern}"
    );
    let tokens = tokens.to_string();
    assert!(tokens.contains("run_captures_from"), "{pattern}");
    assert!(tokens.contains("run_dfa_find_from"), "{pattern}");
    tokens
}

#[test]
fn fixed_layouts_reach_the_live_operation_and_guarded_offset_publisher() {
    for pattern in [
        r"\A(a)(b)(c)(d)(e)(f)(g)(h)",
        r"(?P<outer>(a)(?P<middle>(b)(c)))(d)(e)(f)(g)(h)",
        r"()(a)()((b)(c))(d)(e)",
        r"(\x{e9})(a)(b)(c)(d)(e)(f)(g)",
        r"(\x{1f980})(a)(b)(c)(d)(e)(f)(g)",
        r"([\x{3b1}-\x{3b3}])(a)(b)(c)(d)(e)(f)(g)",
        r"(?-u:\b)(a)(b)(c)(d)(e)(f)(g)(h)(?-u:\b)",
        r"\A()(a)(b)(c)(d)(e)(f)(g)(h)()\z",
    ] {
        let tokens = live_span(pattern);
        assert!(
            tokens.contains("actual_end") && tokens.contains("end - start !="),
            "live fixed-offset publisher must retain its width and expected-end fallback: {pattern}"
        );
    }
}

#[test]
fn ascii_class_leaf_reports_the_actual_operation_without_assuming_primary_admission() {
    let pattern = r"([a-c]{2})(d)(e)(f)(g)(h)(i)(j)";
    let (tokens, facts) = RegexBuilder::new("ClassLeafAdmission", pattern)
        .dialect(Dialect::Rust)
        .force_operation_backend(RegexOperation::Captures, PlanBackend::Span)
        .build_reporting()
        .expect("class leaf matcher compiles");
    assert!(
        !tokens.to_string().contains("actual_end"),
        "fixed capture proof requires an admitted OnePass operation: {pattern}"
    );
    assert_eq!(facts.backends.chosen, PlanBackend::Cps, "{pattern}");
}

#[test]
fn variable_width_and_repeated_captures_keep_expected_end_tagged_confirmation() {
    for pattern in [
        r"(?i:(k))(a)(b)(c)",
        r"(a){2}(b)(c)(d)(e)(f)(g)(h)",
        r"(a{1,2})(b)(c)(d)",
    ] {
        let tokens = live_span(pattern);
        assert!(
            tokens.contains("expected_end"),
            "variable-width or repeated capture requires tagged confirmation: {pattern}"
        );
        assert!(!tokens.contains("actual_end"), "{pattern}");
    }
}

#[test]
fn unsupported_contexts_are_not_admitted_to_the_fixed_offset_publisher() {
    for (pattern, dialect) in [
        (r"((ab)|(a))(c?)(d?)(e?)(f?)(g?)(h?)", Dialect::Rust),
        (r"(?=(a))(a)(b)", Dialect::Pcre),
        (r"(?<=(a))(b)(c)", Dialect::Pcre),
        (r"(?>(a|ab))(c)", Dialect::Pcre),
        (r"(a)\K(b)(c)", Dialect::Pcre),
    ] {
        let (tokens, _) = RegexBuilder::new("HeldoutDecline", pattern)
            .dialect(dialect)
            .force_backend(PlanBackend::OnePass)
            .build_reporting()
            .expect("unsupported proof shape still has a semantic matcher");
        assert!(
            !tokens.to_string().contains("actual_end"),
            "context-dependent capture cannot use fixed offsets: {pattern}"
        );
    }
}
