//! Structural admission checks on selected public matching/counting bindings.

use proc_macro2::{Delimiter, TokenStream, TokenTree};
use regexity_macros_impl::dialect::Dialect;
use regexity_macros_impl::{AdvancePlan, BackendDecline, CountKernel, PlanBackend, RegexBuilder};

fn ident(token: &TokenTree, name: &str) -> bool {
    matches!(token, TokenTree::Ident(value) if value == name)
}

fn has_ident(tokens: TokenStream, name: &str) -> bool {
    tokens.into_iter().any(|token| match token {
        TokenTree::Group(group) => has_ident(group.stream(), name),
        token => ident(&token, name),
    })
}

fn function_bodies(tokens: TokenStream, name: &str) -> Vec<TokenStream> {
    let tokens: Vec<_> = tokens.into_iter().collect();
    let mut bodies = Vec::new();
    for (index, token) in tokens.iter().enumerate() {
        if ident(token, "fn") && tokens.get(index + 1).is_some_and(|next| ident(next, name)) {
            let body = tokens[index + 2..]
                .iter()
                .find_map(|token| match token {
                    TokenTree::Group(group) if group.delimiter() == Delimiter::Brace => {
                        Some(group.stream())
                    }
                    _ => None,
                })
                .expect("function body");
            bodies.push(body);
        }
    }
    bodies
}

fn module_body(tokens: TokenStream, name: &str) -> Option<TokenStream> {
    let tokens: Vec<_> = tokens.into_iter().collect();
    let modules: Vec<_> = tokens
        .windows(3)
        .filter_map(|window| {
            if ident(&window[0], "mod")
                && ident(&window[1], name)
                && let TokenTree::Group(group) = &window[2]
                && group.delimiter() == Delimiter::Brace
            {
                return Some(group.stream());
            }
            None
        })
        .collect();
    assert!(modules.len() <= 1, "unique module {name}");
    modules.into_iter().next()
}

#[expect(
    clippy::panic,
    reason = "a missing or invalid test witness must fail explicitly"
)]
fn selected_module(tokens: TokenStream) -> TokenStream {
    let binding: Vec<_> = public_binding(tokens.clone()).into_iter().collect();
    assert!(matches!(&binding[0], TokenTree::Punct(punct) if punct.as_char() == '@'));
    let TokenTree::Ident(module) = &binding[4] else {
        panic!("public binding must name its selected module");
    };
    module_body(tokens, &module.to_string()).expect("public binding module exists")
}

fn module_calls(tokens: TokenStream) -> Vec<(String, String)> {
    let tokens: Vec<_> = tokens.into_iter().collect();
    let mut calls = Vec::new();
    for window in tokens.windows(5) {
        if let (
            TokenTree::Ident(module),
            TokenTree::Punct(first),
            TokenTree::Punct(second),
            TokenTree::Ident(function),
            TokenTree::Group(arguments),
        ) = (&window[0], &window[1], &window[2], &window[3], &window[4])
            && first.as_char() == ':'
            && second.as_char() == ':'
            && arguments.delimiter() == Delimiter::Parenthesis
        {
            calls.push((module.to_string(), function.to_string()));
        }
    }
    for token in tokens {
        if let TokenTree::Group(group) = token {
            calls.extend(module_calls(group.stream()));
        }
    }
    calls
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "the fixture helper accepts owned inputs to keep matcher and builder call sites uniform"
)]
fn entry_bodies(module: TokenStream, entry: &str) -> Vec<TokenStream> {
    let body = only_body(module.clone(), entry);
    let mut bodies = vec![body.clone()];
    for (child, function) in module_calls(body) {
        if let Some(child) = module_body(module.clone(), &child) {
            bodies.extend(entry_bodies(child, &function));
        }
    }
    bodies
}

fn only_body(tokens: TokenStream, name: &str) -> TokenStream {
    let mut bodies = function_bodies(tokens, name);
    assert_eq!(bodies.len(), 1, "exactly one selected {name} entry");
    bodies.pop().expect("selected body")
}

fn public_binding(tokens: TokenStream) -> TokenStream {
    let tokens: Vec<_> = tokens.into_iter().collect();
    let bindings: Vec<_> = tokens
        .windows(3)
        .filter_map(|window| {
            if ident(&window[0], "impl_regex")
                && matches!(&window[1], TokenTree::Punct(punct) if punct.as_char() == '!')
                && let TokenTree::Group(group) = &window[2]
            {
                return Some(group.stream());
            }
            None
        })
        .collect();
    assert_eq!(bindings.len(), 1, "one top-level public Regex binding");
    bindings.into_iter().next().expect("public binding")
}

fn declined(pattern: &str, dialect: Dialect) {
    let (tokens, facts) = RegexBuilder::new("NullableSoftAdmission", pattern)
        .dialect(dialect)
        .build_reporting()
        .expect("nullable fixture compiles");
    eprintln!(
        "{pattern}: primary={:?}, Find={:?}, Count={:?}, advance={:?}, binding={}",
        facts.backends.chosen,
        facts.plans.find.backend,
        facts.plans.count.backend,
        facts.operations.count().plan.advance,
        public_binding(tokens.clone())
    );
    let module = selected_module(tokens.clone());
    for count in function_bodies(module.clone(), "count") {
        eprintln!("selected Count body: {count}");
    }
    assert_ne!(facts.backends.chosen, PlanBackend::Reverse, "{pattern}");
    assert_ne!(facts.plans.find.backend, PlanBackend::Reverse, "{pattern}");
    assert_ne!(
        facts.plans.count.backend,
        PlanBackend::CountKernel(CountKernel::Reverse),
        "{pattern}"
    );
    assert_ne!(
        facts.operations.count().plan.advance,
        AdvancePlan::SingleResult,
        "{pattern}"
    );
    let binding = public_binding(tokens);
    assert!(!has_ident(binding.clone(), "rtl"));
    for run in entry_bodies(module.clone(), "run_from") {
        assert!(!has_ident(run.clone(), "find_start"), "{pattern}: {run}");
        assert!(!has_ident(run, "dfa_find_any_start"), "{pattern}");
    }
    let counts = function_bodies(module.clone(), "count");
    if has_ident(binding.clone(), "ltr_count")
        || has_ident(binding.clone(), "ltr_memo")
        || has_ident(binding.clone(), "ltr_span_memo")
        || has_ident(binding, "ltr_operations_count")
    {
        assert_eq!(counts.len(), 1, "selected Count entry: {pattern}");
        let bound_counts = entry_bodies(module, "count");
        for count in &bound_counts {
            for forbidden in [
                "single_count",
                "dfa_find_any_start",
                "reverse_end_finite_matches",
                "find_start",
            ] {
                assert!(!has_ident(count.clone(), forbidden), "{pattern}: {count}");
            }
        }
        assert!(
            bound_counts.iter().any(|count| {
                [
                    "compact_count_spans",
                    "count_spans",
                    "count_matches",
                    "count_spans_indexed",
                    "count_spans_indexed_shortcut",
                ]
                .iter()
                .any(|helper| has_ident(count.clone(), helper))
            }),
            "selected nullable Count must retain bound forward iteration: {pattern}: {bound_counts:?}"
        );
    } else {
        assert!(
            counts.is_empty(),
            "cursor-backed Count has no hidden selected body: {pattern}"
        );
    }
}

#[test]
fn nullable_pcre_soft_ends_decline_reverse() {
    for pattern in [
        r"((?:ab)*)\Z",
        r"((?:ab)*?)\Z",
        r"(ab)*\Z",
        r"(((ab)*)?)\Z",
        r"((?:a|ab)*)(b?)\Z",
        r"((?:|ab)*)\Z",
        r"((?:ab|\x{e9})*)\Z",
    ] {
        declined(pattern, Dialect::Pcre);
    }
}

#[test]
fn nullable_java_any_terminator_soft_end_declines_reverse() {
    for pattern in [r"((?:ab)*)\Z", r"((?:ab)*?)\Z"] {
        declined(pattern, Dialect::Java);
    }
}

#[test]
fn nullable_pcre_optional_count_declines_reverse() {
    declined(r"((ab)?)\Z", Dialect::Pcre);
}

#[test]
fn nullable_java_optional_count_declines_reverse() {
    declined(r"((ab)?)\Z", Dialect::Java);
}

#[test]
fn forcing_unsafe_nullable_reverse_is_rejected() {
    for dialect in [Dialect::Pcre, Dialect::Java] {
        let (tokens, facts) = RegexBuilder::new("UnsafeForced", r"((?:ab)*)\Z")
            .dialect(dialect)
            .force_backend(PlanBackend::Reverse)
            .build_reporting()
            .expect("documented ordinary fallback still compiles");
        assert_ne!(facts.backends.chosen, PlanBackend::Reverse);
        assert_eq!(
            facts.backends.decline_reason(PlanBackend::Reverse),
            Some(BackendDecline::Other(
                "final-terminator anchors require forward-ordered search"
            ))
        );
        for run in entry_bodies(selected_module(tokens), "run_from") {
            assert!(!has_ident(run, "find_start"));
        }
    }
}

#[test]
fn nonnullable_soft_ends_also_decline_reverse_to_preserve_forward_priority() {
    for (pattern, dialect) in [
        (r"((?:ab)+)\Z", Dialect::Pcre),
        (r"((?:ab)+?)\Z", Dialect::Pcre),
        (r"((?:ab)+)\Z", Dialect::Java),
        (r"\n\Z", Dialect::Pcre),
        (r"(a|a\n)\Z", Dialect::Pcre),
        (r"(a|a\n)\Z", Dialect::Java),
    ] {
        let (tokens, facts) = RegexBuilder::new("SafeSoftReverse", pattern)
            .dialect(dialect)
            .force_backend(PlanBackend::Reverse)
            .build_reporting()
            .expect("nonnullable fixture");
        assert_ne!(facts.backends.chosen, PlanBackend::Reverse, "{pattern}");
        assert_ne!(facts.plans.find.backend, PlanBackend::Reverse, "{pattern}");
        assert_ne!(
            facts.plans.count.backend,
            PlanBackend::CountKernel(CountKernel::Reverse),
            "{pattern}"
        );
        assert_eq!(
            facts.backends.decline_reason(PlanBackend::Reverse),
            Some(BackendDecline::Other(
                "final-terminator anchors require forward-ordered search"
            )),
            "{pattern}"
        );
        let binding = public_binding(tokens.clone());
        assert!(!has_ident(binding, "rtl"), "{pattern}");
        let runs = entry_bodies(selected_module(tokens), "run_from");
        for run in runs {
            assert!(!has_ident(run.clone(), "find_start"), "{pattern}: {run}");
            assert!(!has_ident(run, "dfa_find_any_start"), "{pattern}");
        }
    }
}

#[test]
fn strict_nullable_end_retains_reverse_single_result_count() {
    let (tokens, facts) = RegexBuilder::new("StrictNullableReverse", r"((?:ab)*)\z")
        .dialect(Dialect::Pcre)
        .build_reporting()
        .expect("strict fixture");
    assert_eq!(facts.backends.chosen, PlanBackend::Reverse);
    assert_eq!(facts.plans.find.backend, PlanBackend::Reverse);
    assert_eq!(
        facts.plans.count.backend,
        PlanBackend::CountKernel(CountKernel::Reverse)
    );
    assert_eq!(
        facts.operations.count().plan.advance,
        AdvancePlan::SingleResult
    );
    let binding = public_binding(tokens.clone());
    assert!(has_ident(binding, "ltr_count"));
    let module = selected_module(tokens);
    assert!(
        entry_bodies(module.clone(), "run_from")
            .into_iter()
            .any(|run| has_ident(run, "find_start"))
    );
    let count = only_body(module, "count");
    // A nullable body always matches at strict EOF, and strict EOF permits
    // only one nonoverlapping result, even on the empty input.
    assert_eq!(count.to_string(), "1");
}
