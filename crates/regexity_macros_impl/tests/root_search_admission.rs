//! Inspect the public binding and reachable Count driver, not advisory DFA text.

use std::collections::{BTreeMap, BTreeSet};

use regexity_macros_impl::dialect::Dialect;
use regexity_macros_impl::proc_macro2::{Delimiter, TokenStream, TokenTree};
use regexity_macros_impl::{ComplexityBound, LoweringMode, PlanBackend, RegexBuilder};

fn ident(token: &TokenTree, expected: &str) -> bool {
    matches!(token, TokenTree::Ident(name) if name == expected)
}

fn modules(tokens: TokenStream) -> BTreeMap<String, TokenStream> {
    let tokens = tokens.into_iter().collect::<Vec<_>>();
    tokens
        .windows(3)
        .filter_map(|window| match window {
            [keyword, TokenTree::Ident(name), TokenTree::Group(body)]
                if ident(keyword, "mod") && body.delimiter() == Delimiter::Brace =>
            {
                Some((name.to_string(), body.stream()))
            }
            _ => None,
        })
        .collect()
}

fn functions(tokens: TokenStream) -> BTreeMap<String, TokenStream> {
    let tokens = tokens.into_iter().collect::<Vec<_>>();
    let mut result = BTreeMap::new();
    for (index, window) in tokens.windows(2).enumerate() {
        if let [keyword, TokenTree::Ident(name)] = window
            && ident(keyword, "fn")
            && let Some(body) = tokens[index + 2..].iter().find_map(|token| match token {
                TokenTree::Group(body) if body.delimiter() == Delimiter::Brace => {
                    Some(body.stream())
                }
                _ => None,
            })
        {
            result.insert(name.to_string(), body);
        }
    }
    result
}

fn identifiers(tokens: TokenStream) -> BTreeSet<String> {
    let mut result = BTreeSet::new();
    for token in tokens {
        match token {
            TokenTree::Ident(name) => {
                result.insert(name.to_string());
            }
            TokenTree::Group(group) => result.extend(identifiers(group.stream())),
            _ => {}
        }
    }
    result
}

fn public_binding(tokens: TokenStream, type_name: &str) -> Option<(String, String)> {
    let tokens = tokens.into_iter().collect::<Vec<_>>();
    for window in tokens.windows(3) {
        if let [name, TokenTree::Punct(bang), TokenTree::Group(arguments)] = window
            && ident(name, "impl_regex")
            && bang.as_char() == '!'
        {
            let arguments = arguments.stream().into_iter().collect::<Vec<_>>();
            if let [
                TokenTree::Punct(at),
                TokenTree::Ident(directive),
                owner,
                TokenTree::Punct(comma),
                TokenTree::Ident(module),
                ..,
            ] = arguments.as_slice()
                && at.as_char() == '@'
                && ident(owner, type_name)
                && comma.as_char() == ','
            {
                return Some((directive.to_string(), module.to_string()));
            }
        }
    }
    for token in tokens {
        if let TokenTree::Group(group) = token
            && let Some(binding) = public_binding(group.stream(), type_name)
        {
            return Some(binding);
        }
    }
    None
}

fn count_driver(tokens: TokenStream) -> BTreeSet<String> {
    let (directive, module) =
        public_binding(tokens.clone(), "RootProbe").expect("actual public Regex binding");
    let explicit_count = match directive.as_str() {
        "ltr" | "ltr_prefilter" => false,
        "ltr_count"
        | "ltr_prefilter_count"
        | "ltr_memo"
        | "ltr_span_memo"
        | "ltr_operations_count"
        | "ltr_span_operations"
        | "ltr_span_operations_count" => true,
        _ => panic!("unrecognized public Count binding: {directive}"),
    };
    let mut body = modules(tokens)
        .remove(&module)
        .expect("the bound module is emitted");
    for _ in 0..8 {
        let local = functions(body.clone());
        let entry = if explicit_count { "count" } else { "run_from" };
        let count = local.get(entry).expect("selected module has bound entry");
        let calls = identifiers(count.clone());
        let nested = modules(body.clone());
        if let Some((_, child)) = nested.into_iter().find(|(name, child)| {
            calls.contains(name) && functions(child.clone()).contains_key("count")
        }) {
            body = child;
            continue;
        }
        let mut pending = vec![entry.to_owned()];
        let mut visited = BTreeSet::new();
        let mut reachable = BTreeSet::new();
        if !explicit_count {
            reachable.insert("count_matches".to_owned());
        }
        while let Some(name) = pending.pop() {
            if visited.insert(name.clone()) {
                let calls =
                    identifiers(local.get(&name).expect("reachable local function").clone());
                pending.extend(
                    calls
                        .iter()
                        .filter(|name| local.contains_key(*name))
                        .cloned(),
                );
                reachable.extend(calls);
            }
        }
        return reachable;
    }
    panic!("Count helper nesting unexpectedly exceeds the inspection bound");
}

#[test]
fn unicode_boundary_public_count_is_cps_not_advisory_dfa() {
    let (tokens, facts) = RegexBuilder::new("RootProbe", r"(\b.*a.*b)")
        .dialect(Dialect::Rust)
        .build_reporting()
        .expect("ordinary boundary fixture compiles");
    assert_eq!(facts.backends.chosen, PlanBackend::Cps);
    assert_eq!(
        facts.plans.count.backend,
        PlanBackend::Span
    );
    assert_eq!(facts.operations.count().backends.chosen, PlanBackend::Span);
    assert_eq!(facts.plans.count.lowering, LoweringMode::SharedGenerated);
    let search_degree = facts
        .backends
        .iter()
        .find(|attempt| attempt.backend == PlanBackend::Cps)
        .expect("selected CPS search")
        .complexity
        .proven_degree()
        .expect("bounded CPS search");
    assert_eq!(
        facts
            .operations
            .count()
            .backends
            .iter()
            .find(|attempt| attempt.backend == PlanBackend::Span)
            .expect("selected Span attempt")
            .complexity,
        ComplexityBound::PolynomialBytes {
            degree: search_degree + 1
        }
    );
    let calls = count_driver(tokens);
    assert!(calls.contains("count_matches"), "{calls:?}");
    assert!(calls.contains("run_from"), "{calls:?}");
    assert!(calls.contains("run_forward"), "{calls:?}");
    assert!(!calls.contains("run_forward_skip_run"), "{calls:?}");
    assert!(
        facts
            .backends
            .iter()
            .any(|attempt| { attempt.backend == PlanBackend::Dfa && attempt.outcome.is_err() })
    );
}

#[test]
fn leading_position_assertions_never_skip_a_failed_entire_run() {
    for (pattern, dialect) in [
        (r"(\B.*a.*b)", Dialect::Rust),
        (r"(?m)(^.*a.*b)", Dialect::Rust),
        (r"(\A.*a.*b)", Dialect::Rust),
        (r"((?-u:\b).*a.*b)", Dialect::Rust),
        (r"((?=a).*a.*b)", Dialect::Pcre),
        (r"((?<=x).*a.*b)", Dialect::Pcre),
    ] {
        let (tokens, _) = RegexBuilder::new("RootProbe", pattern)
            .dialect(dialect)
            .build_reporting()
            .expect("supported assertion fixture compiles");
        let calls = count_driver(tokens);
        assert!(
            !calls.contains("run_forward_skip_run"),
            "{pattern}: {calls:?}"
        );
    }
}

#[test]
fn unconditional_cps_run_keeps_the_failed_run_optimization() {
    let (tokens, facts) = RegexBuilder::new("RootProbe", r"(.*a.*b)\b")
        .dialect(Dialect::Rust)
        .build_reporting()
        .expect("unconditional run fixture compiles");
    assert_eq!(facts.backends.chosen, PlanBackend::Cps);
    let calls = count_driver(tokens);
    assert!(calls.contains("run_forward_skip_run"), "{calls:?}");
}

#[test]
fn bounded_priority_is_admitted_to_each_compatible_forced_backend() {
    for backend in [PlanBackend::Cps, PlanBackend::Nfa, PlanBackend::Dfa] {
        let (_, facts) = RegexBuilder::new("BoundedProbe", r"(a|abc|b){0,2}?c")
            .dialect(Dialect::Rust)
            .force_backend(backend)
            .build_reporting()
            .expect("bounded ordered alternation is supported");
        assert_eq!(facts.backends.chosen, backend);
    }
    let (_, facts) = RegexBuilder::new("OnePassProbe", r"(a|b){0,2}?c")
        .dialect(Dialect::Rust)
        .force_backend(PlanBackend::OnePass)
        .build_reporting()
        .expect("disjoint bounded alternation is one-pass compatible");
    assert_eq!(facts.backends.chosen, PlanBackend::OnePass);
}
