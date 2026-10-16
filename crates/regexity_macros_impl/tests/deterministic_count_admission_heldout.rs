//! Actual selected Count facts and the nonempty forward-only lowering boundary.

use proc_macro2::{TokenStream, TokenTree};
use regexity_macros_impl::dialect::Dialect;
use regexity_macros_impl::{CountKernel, PlanBackend, RegexBuilder, RegexOperation};

fn count_body(tokens: TokenStream) -> Option<String> {
    let tokens: Vec<_> = tokens.into_iter().collect();
    for (index, window) in tokens.windows(4).enumerate() {
        if matches!(&window[0], TokenTree::Ident(ident) if ident == "fn")
            && matches!(&window[1], TokenTree::Ident(ident) if ident == "count")
        {
            // The return type lies between the argument group and body group.
            for token in &tokens[index + 3..] {
                if let TokenTree::Group(body) = token
                    && body.delimiter() == proc_macro2::Delimiter::Brace
                {
                    return Some(body.stream().to_string());
                }
            }
        }
    }
    for token in tokens {
        if let TokenTree::Group(group) = token
            && let Some(body) = count_body(group.stream())
        {
            return Some(body);
        }
    }
    None
}

#[test]
fn compiled_nonempty_deterministic_count_uses_forward_end_and_keeps_quit_replay() {
    let (tokens, facts) = RegexBuilder::new("HeldoutSelected", r"(.*a.*b)")
        .dialect(Dialect::Rust)
        .force_backend(PlanBackend::Dfa)
        .force_operation_backend(
            RegexOperation::Count,
            PlanBackend::CountKernel(CountKernel::Deterministic),
        )
        .build_reporting()
        .expect("selected deterministic fixture");
    assert_eq!(facts.backends.chosen, PlanBackend::Dfa);
    assert_eq!(
        facts.operations.count().backends.chosen,
        PlanBackend::CountKernel(CountKernel::Deterministic)
    );
    assert_eq!(
        facts.plans.count.backend,
        facts.operations.count().backends.chosen
    );
    let body = count_body(tokens).expect("actual emitted Count body");
    assert!(body.contains("find_end"), "{body}");
    assert!(body.contains("count_f_tables"), "{body}");
    assert!(body.contains("DfaOutcome :: Quit"), "{body}");
    assert!(body.contains("run_from (bytes , from)"), "{body}");
    assert!(!body.contains("find_start"), "{body}");
    assert!(!body.contains("count_matches"), "{body}");
}

#[test]
fn forced_deterministic_without_compiled_dfa_keeps_original_fallback() {
    let (tokens, facts) = RegexBuilder::new("HeldoutForced", r"(\b.*a.*b)")
        .dialect(Dialect::Rust)
        .force_operation_backend(
            RegexOperation::Count,
            PlanBackend::CountKernel(CountKernel::Deterministic),
        )
        .build_reporting()
        .expect("Unicode-boundary deterministic candidate is eligible");
    assert_eq!(
        facts.operations.count().backends.chosen,
        PlanBackend::CountKernel(CountKernel::Deterministic)
    );
    let body = count_body(tokens).expect("actual forced Count body");
    assert!(body.contains("count_matches"), "{body}");
    assert!(!body.contains("count_f_tables"), "{body}");
    assert!(body.contains("run_from"), "{body}");
}

#[test]
fn ordinary_selected_count_facts_match_the_actual_reported_plan() {
    let facts = RegexBuilder::new("HeldoutOrdinary", r"(.*a.*b)")
        .dialect(Dialect::Rust)
        .codegen_facts()
        .expect("ordinary selected fixture");
    assert_eq!(facts.operations.count().backends.chosen, PlanBackend::Dfa);
    assert_eq!(
        facts.plans.count.backend,
        facts.operations.count().backends.chosen
    );
}

#[test]
fn nullable_and_non_dfa_patterns_decline_the_nonempty_end_only_lowering() {
    for (name, pattern, dialect) in [
        ("HeldoutNullable", r"(.*a.*b)?", Dialect::Rust),
        ("HeldoutNullablePrefix", r"(https?://)?", Dialect::Rust),
        ("HeldoutBackref", r"(a+)\1", Dialect::Pcre),
    ] {
        let (tokens, facts) = RegexBuilder::new(name, pattern)
            .dialect(dialect)
            .build_reporting()
            .expect("fallback fixture compiles");
        assert_eq!(
            facts.operations.count().backends.chosen,
            facts.plans.count.backend
        );
        let body = count_body(tokens).expect("actual fallback Count body");
        assert!(!body.contains("count_f_tables"), "{name}: {body}");
        if dialect == Dialect::Pcre {
            assert_ne!(facts.backends.chosen, PlanBackend::Dfa);
        }
    }
}
