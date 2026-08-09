//! Admission proofs inspect actual generated function bodies and public macro bindings.

use proc_macro2::{Delimiter, TokenStream, TokenTree};
use regexity_macros_impl::dialect::Dialect;
use regexity_macros_impl::{
    BackendDecline, CapturePlan, CountKernel, FallbackPlan, PlanBackend, RegexBuilder,
    ValidatorPlan,
};

fn function_bodies(tokens: TokenStream, name: &str) -> Vec<String> {
    let tokens: Vec<_> = tokens.into_iter().collect();
    let mut bodies = Vec::new();
    for (index, token) in tokens.iter().enumerate() {
        if matches!(token, TokenTree::Ident(ident) if ident == "fn")
            && matches!(tokens.get(index + 1), Some(TokenTree::Ident(ident)) if ident == name)
        {
            let body = tokens[index + 2..].iter().find_map(|token| match token {
                TokenTree::Group(group) if group.delimiter() == Delimiter::Brace => {
                    Some(group.stream().to_string())
                }
                _ => None,
            });
            bodies.push(body.expect("generated function has a body"));
        }
        if let TokenTree::Group(group) = token {
            bodies.extend(function_bodies(group.stream(), name));
        }
    }
    bodies
}

fn unique_body(tokens: &TokenStream, name: &str) -> String {
    let bodies = function_bodies(tokens.clone(), name);
    assert_eq!(bodies.len(), 1, "expected unique {name} body: {bodies:#?}");
    bodies.into_iter().next().expect("one function")
}

fn generated_module(tokens: &TokenStream, name: &str) -> TokenStream {
    let tokens: Vec<_> = tokens.clone().into_iter().collect();
    tokens
        .windows(3)
        .find_map(|window| {
            if let [
                TokenTree::Ident(keyword),
                TokenTree::Ident(module),
                TokenTree::Group(body),
            ] = window
                && keyword == "mod"
                && module == name
                && body.delimiter() == Delimiter::Brace
            {
                Some(body.stream())
            } else {
                None
            }
        })
        .expect("the exact named generated module exists")
}

#[test]
fn general_prefixes_bind_public_count_to_the_cached_constructor() {
    let mut admissions = Vec::new();
    for pattern in [
        r"xy[/:](?:X|YZ)",
        r"qr[/:](?:qr|qrqr)",
        r"qr[/:](?:qrqr|qr)",
        r"aa[ab](?:aa|aaaa)",
        r"long-prefix[/:](?:tail|tailtail)",
        r"uv[/:]a{1,3}",
    ] {
        for forced in [false, true] {
            let mut builder = RegexBuilder::new("HeldoutPrefix", pattern).dialect(Dialect::Rust);
            if forced {
                builder = builder.force_backend(PlanBackend::CountKernel(
                    CountKernel::CommonPrefixClassSuffix,
                ));
            }
            let (tokens, facts) = builder.build_reporting().expect("finite prefix compiles");
            let source = tokens.to_string();
            let module = generated_module(&tokens, "__regexity_heldoutprefix");
            let count = unique_body(&module, "count");
            let admitted = count.contains("count_common_prefix_class_suffixes");
            admissions.push((pattern, forced, admitted, facts.plans.count.backend));
            assert!(
                !admitted
                    || (count.contains("Substring :: new_count_prefix")
                        && count.contains("PREFIX_FINDER . get_or_init")),
                "an admitted public Count body must own its cached constructor: {pattern} forced={forced}\n{count}"
            );
            assert!(
                !admitted || source.contains("@ ltr_memo HeldoutPrefix , __regexity_heldoutprefix"),
                "the public implementation must bind the module count function: {source}"
            );
            assert!(
                !admitted
                    || facts.operations.count().dispatch.iter().any(|arm| {
                        arm.backend
                            == PlanBackend::CountKernel(CountKernel::CommonPrefixClassSuffix)
                    })
                    || facts.plans.count.backend
                        == PlanBackend::CountKernel(CountKernel::CommonPrefixClassSuffix),
                "{pattern}: {facts:#?}"
            );
            assert!(!count.contains("count_few_literals"), "{count}");
            if pattern == r"uv[/:]a{1,3}" {
                assert!(
                    count.contains("count_spans")
                        && count.contains("run_forward")
                        && count.contains("REQUIRED_LITERAL")
                        // Either the plain prefix or the prefix with each
                        // separator.
                        && count.contains("b\"uv"),
                    "bounded-repeat control must bind its guarded CPS counter: {count}"
                );
            }
        }
    }
    assert_eq!(
        admissions
            .iter()
            .map(|(_, _, admitted, _)| *admitted)
            .collect::<Vec<_>>(),
        [
            true, true, true, true, false, false, true, true, true, true, false, false
        ],
        "every default and forced fixture has an explicit actual-admission expectation: {admissions:#?}"
    );
    for (pattern, _, admitted, backend) in admissions {
        if !admitted {
            let expected = if pattern == r"uv[/:]a{1,3}" {
                PlanBackend::Cps
            } else {
                PlanBackend::CountKernel(CountKernel::Literal)
            };
            assert_eq!(
                backend, expected,
                "ordered-longest and bounded-repeat controls retain their distinct kernels"
            );
        }
    }
}

#[test]
fn unsupported_and_nullable_prefix_languages_do_not_claim_the_finite_kernel() {
    for pattern in [
        r"x[/:](?:a|bb)",
        r"\x{e9}q[/:](?:a|bb)",
        r"uv[/:]a{0,3}",
        r"uv[/:]{0,1}(?:a|bb)",
        r"(?:uv[/:](?:a|bb))?",
        r"uv[/:]a+",
    ] {
        let (tokens, facts) = RegexBuilder::new("HeldoutPrefixDecline", pattern)
            .dialect(Dialect::Rust)
            .force_backend(PlanBackend::CountKernel(
                CountKernel::CommonPrefixClassSuffix,
            ))
            .build_reporting()
            .expect("declined optimization still compiles");
        assert!(
            !tokens.to_string().contains("new_count_prefix"),
            "{pattern} must not emit an unused or invalid cached-prefix constructor"
        );
        assert_ne!(
            facts.plans.count.backend,
            PlanBackend::CountKernel(CountKernel::CommonPrefixClassSuffix),
            "{pattern}"
        );
    }
}

#[test]
fn actual_hybrid_capture_body_publishes_the_ordered_span_without_replay() {
    let (tokens, facts) = RegexBuilder::new("HeldoutHybrid", r"ab[cd]+|ef[gh]+|ij[kl]+")
        .dialect(Dialect::Rust)
        .build_reporting()
        .expect("default hybrid fixture compiles");
    let source = tokens.to_string();
    let module = generated_module(&tokens, "__regexity_heldouthybrid");
    let captures = unique_body(&module, "run_captures_from");
    assert!(
        source.contains("@ ltr_span_operations HeldoutHybrid , __regexity_heldouthybrid"),
        "{source}"
    );
    assert!(
        captures.contains("run_span_from_unfiltered")
            && captures.contains("None ; NCAPS")
            && !captures.contains("run_from ("),
        "actual public capture entry must promote the verified span: {captures}"
    );
    let span = unique_body(&module, "run_span_from_unfiltered");
    assert!(
        span.contains("f_find_end")
            && span.contains("helpers :: find_start")
            && span.contains("DfaSpanOutcome :: Found")
            && span.contains("DfaSpanOutcome :: Quit")
            && span.contains("run_from (bytes , from)"),
        "span source must really use ordered forward/reverse DFA tables: {span}"
    );
    assert_eq!(facts.plans.captures.captures, CapturePlan::Inline);
    assert_eq!(facts.plans.captures.validator, ValidatorPlan::Exact);
    assert_eq!(facts.plans.captures.fallback, FallbackPlan::None);
    assert_eq!(facts.plans.replacement, facts.plans.captures);
}

#[test]
fn forced_dfa_and_ordinary_words_report_their_actual_routes() {
    let (tokens, facts) = RegexBuilder::new("HeldoutForced", r"ab[cd]+|ef[gh]+|ij[kl]+")
        .dialect(Dialect::Rust)
        .force_backend(PlanBackend::Dfa)
        .build_reporting()
        .expect("forced DFA fixture compiles");
    assert_eq!(facts.backends.chosen, PlanBackend::Dfa);
    let module = generated_module(&tokens, "__regexity_heldoutforced");
    let run = unique_body(&module, "run_from");
    assert!(
        tokens
            .to_string()
            .contains("@ ltr_operations_count HeldoutForced , __regexity_heldoutforced")
            && run.contains("f_find_end")
            && run.contains("helpers :: find_start"),
        "forced eager DFA is a separate, actually bound route: {run}"
    );
    let (words, facts) = RegexBuilder::new("HeldoutWords", r"\w+")
        .dialect(Dialect::Rust)
        .build_reporting()
        .expect("word control compiles");
    assert_eq!(
        facts.backends.chosen,
        PlanBackend::CountKernel(CountKernel::ClassRun)
    );
    assert_eq!(facts.plans.find.backend, facts.backends.chosen);
    assert_eq!(facts.plans.count.backend, facts.backends.chosen);
    let module = generated_module(&words, "__regexity_heldoutwords");
    assert!(
        words
            .to_string()
            .contains("@ ltr_operations_count HeldoutWords , __regexity_heldoutwords")
    );
    assert!(unique_body(&module, "run_span_from").contains("find_class_run"));
    assert!(unique_body(&module, "count").contains("count_class_runs"));
    assert!(
        !words
            .to_string()
            .contains("@ ltr_span_operations HeldoutWords"),
        "ordinary words are not evidence for the hybrid capture proof"
    );
}

#[test]
fn unicode_boundary_declines_the_standalone_dfa_without_a_quit_fallback() {
    let pattern = r"\b(?:ab[cd]+|ef[gh]+|ij[kl]+)\b";
    let default = RegexBuilder::new("HeldoutBoundaryDefault", pattern)
        .dialect(Dialect::Rust)
        .codegen_facts()
        .expect("boundary semantic control compiles");
    assert_eq!(default.backends.chosen, PlanBackend::Nfa);

    let (tokens, facts) = RegexBuilder::new("HeldoutQuitting", pattern)
        .dialect(Dialect::Rust)
        .force_backend(PlanBackend::Dfa)
        .build_reporting()
        .expect("declined standalone DFA retains a semantic matcher");
    let module = generated_module(&tokens, "__regexity_heldoutquitting");
    assert_eq!(facts.backends.chosen, PlanBackend::Nfa);
    assert_eq!(
        facts.backends.decline_reason(PlanBackend::Dfa),
        Some(BackendDecline::Other("DFA requires a non-ASCII fallback"))
    );
    assert!(function_bodies(module, "run_span_from_unfiltered").is_empty());
    assert!(
        !tokens
            .to_string()
            .contains("@ ltr_span_operations HeldoutQuitting"),
        "boundary semantics use the reported NFA, not an alleged hybrid Quit path"
    );
}

#[test]
fn semantic_captures_and_start_reset_decline_group_zero_promotion() {
    for pattern in [
        r"(ab[cd]+)|(ef[gh]+)|(ij[kl]+)",
        r"ab\Kcd|ef\Kgh",
        r"(?<x>a|b)\k<x>",
        r"(?=(?<x>ab|ef))\k<x>",
    ] {
        let (tokens, facts) = RegexBuilder::new("HeldoutSemantic", pattern)
            .dialect(Dialect::Pcre)
            .force_backend(PlanBackend::Dfa)
            .build_reporting()
            .expect("semantic fallback compiles");
        let captures = function_bodies(tokens, "run_captures_from");
        assert!(
            captures.iter().all(|body| {
                !(body.contains("run_span_from_unfiltered") && body.contains("None ; NCAPS"))
            }),
            "semantic captures cannot be replaced by empty slots: {pattern}: {captures:#?}"
        );
        if pattern.contains("\\k") || pattern.contains("\\K") {
            assert_ne!(facts.backends.chosen, PlanBackend::Dfa, "{pattern}");
        }
    }
}
