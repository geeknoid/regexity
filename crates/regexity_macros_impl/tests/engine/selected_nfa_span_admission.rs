//! Scoped emitted-call-path witnesses for the selected NFA span/capture split.

use std::collections::BTreeMap;

use proc_macro2::{Delimiter, TokenStream, TokenTree};
use regexity_macros_impl::{PlanBackend, RegexBuilder, dialect::Dialect};

fn has_ident(tokens: TokenStream, name: &str) -> bool {
    tokens.into_iter().any(|token| {
        ident(&token, name)
            || matches!(token, TokenTree::Group(group) if has_ident(group.stream(), name))
    })
}

fn ident(token: &TokenTree, expected: &str) -> bool {
    matches!(token, TokenTree::Ident(name) if name == expected)
}

#[expect(
    clippy::panic,
    reason = "a missing or invalid test witness must fail explicitly"
)]
fn named_body(tokens: TokenStream, keyword: &str, name: &str) -> TokenStream {
    let tokens: Vec<_> = tokens.into_iter().collect();
    for (index, pair) in tokens.windows(2).enumerate() {
        if ident(&pair[0], keyword) && ident(&pair[1], name) {
            return tokens[index + 2..]
                .iter()
                .find_map(|token| match token {
                    TokenTree::Group(group) if group.delimiter() == Delimiter::Brace => {
                        Some(group.stream())
                    }
                    _ => None,
                })
                .expect("named item has a body");
        }
    }
    panic!("missing {keyword} {name}");
}

fn calls(tokens: TokenStream, callee: &str) -> bool {
    let tokens: Vec<_> = tokens.into_iter().collect();
    tokens.windows(2).any(|pair| {
        ident(&pair[0], callee)
            && matches!(&pair[1], TokenTree::Group(group) if group.delimiter() == Delimiter::Parenthesis)
    }) || tokens.into_iter().any(|token| {
        matches!(token, TokenTree::Group(group) if calls(group.stream(), callee))
    })
}

fn binding(tokens: TokenStream) -> TokenStream {
    let tokens: Vec<_> = tokens.into_iter().collect();
    tokens
        .windows(3)
        .find_map(|triple| match triple {
            [name, TokenTree::Punct(mark), TokenTree::Group(group)]
                if ident(name, "impl_regex") && mark.as_char() == '!' =>
            {
                Some(group.stream())
            }
            _ => None,
        })
        .expect("generated public matcher invokes impl_regex")
}

fn assert_binding(tokens: TokenStream, arm: &str) {
    let tokens: Vec<_> = binding(tokens).into_iter().collect();
    assert!(matches!(&tokens[0], TokenTree::Punct(mark) if mark.as_char() == '@'));
    assert!(
        ident(&tokens[1], arm),
        "wrong actual public binding: {tokens:?}"
    );
    assert!(ident(&tokens[2], "Probe"));
    assert!(ident(&tokens[4], "__regexity_probe"));
}

fn program(pattern: &str) -> (TokenStream, TokenStream) {
    let (tokens, facts) = RegexBuilder::new("Probe", pattern)
        .dialect(Dialect::Rust)
        .force_backend(PlanBackend::Nfa)
        .build_reporting()
        .expect("forced regular fixture compiles");
    assert_eq!(facts.backends.chosen, PlanBackend::Nfa, "{pattern}");
    assert_binding(tokens.clone(), "ltr_span_memo");
    let module = named_body(tokens.clone(), "mod", "__regexity_probe");
    (tokens, module)
}

fn assert_separated(module: TokenStream, erased: &str, tagged: &str) {
    let span = named_body(module.clone(), "fn", "run_span_from");
    let captures = named_body(module, "fn", "run_from");
    assert!(calls(span.clone(), erased));
    assert!(!calls(span.clone(), tagged));
    assert!(!calls(span, "run_from"));
    assert!(calls(captures.clone(), tagged));
    assert!(!calls(captures, erased));
}

#[test]
fn direct_tagged_public_entries_reach_distinct_executable_walks() {
    let (_, module) = program("(a|ab)");
    assert_separated(
        module.clone(),
        "direct_find_span",
        "direct_find_span_captures",
    );
    let erased = named_body(module.clone(), "fn", "direct_find_span");
    let tagged = named_body(module.clone(), "fn", "direct_find_span_captures");
    assert!(!erased.is_empty());
    assert!(!tagged.is_empty());
    let count = named_body(module, "fn", "count");
    assert!(calls(count.clone(), "count_spans"));
    assert!(calls(count.clone(), "direct_find_span"));
    assert!(!calls(count, "direct_find_span_captures"));
}

#[test]
fn wide_tagged_public_entries_reach_erased_and_history_native_walks() {
    let (_, module) = program(r"((ab|a)+)(b?)(c?)(d?)(e?)");
    assert_separated(
        module.clone(),
        "compact_find_span",
        "compact_find_span_captures",
    );
    let erased = named_body(module.clone(), "fn", "compact_find_span");
    let tagged = named_body(module.clone(), "fn", "compact_find_span_captures");
    assert!(calls(erased.clone(), "direct_find_span"));
    assert!(calls(tagged, "direct_find_span_captures"));
    assert!(!calls(erased, "direct_find_span_captures"));
    assert!(!has_ident(module.clone(), "PikeTables"));
    assert!(calls(
        named_body(module, "fn", "count"),
        "compact_count_spans"
    ));
}

#[test]
fn direct_tagged_count_keeps_its_existing_erased_span_binding() {
    let (_, module) = program(r"(a+)");
    assert_separated(
        module.clone(),
        "direct_find_span",
        "direct_find_span_captures",
    );
    let count = named_body(module, "fn", "count");
    assert!(calls(count.clone(), "count_spans"), "{count}");
    assert!(calls(count.clone(), "direct_find_span"), "{count}");
    assert!(!calls(count.clone(), "run_from"));
    assert!(!calls(count, "direct_find_span_captures"));
}

#[test]
fn automatic_lazy_candidate_is_dfa_not_evidence_for_selected_nfa_count() {
    let (tokens, facts) = RegexBuilder::new("Probe", "(a+?)b")
        .dialect(Dialect::Rust)
        .build_reporting()
        .expect("automatic lazy captured fixture compiles");
    assert_eq!(facts.backends.chosen, PlanBackend::Dfa);
    assert_eq!(facts.operations.count().backends.chosen, PlanBackend::Dfa);
    let module = named_body(tokens, "mod", "__regexity_probe");
    assert!(!has_ident(module.clone(), "direct_find_span_captures"));
    assert!(!has_ident(module, "direct_find_span"));
}

#[test]
fn exact_selected_loss_fixtures_bind_the_actual_nfa_span_program() {
    for pattern in [
        r#""[^"]*""#,
        r"(?:https?://)?(?:[a-z0-9-]+\.){4}[a-z]{2,8}/Z",
    ] {
        let (tokens, facts) = RegexBuilder::new("Probe", pattern)
            .dialect(Dialect::Rust)
            .force_backend(PlanBackend::Nfa)
            .build_reporting()
            .expect("exact selected-loss fixture compiles");
        assert_eq!(facts.backends.chosen, PlanBackend::Nfa);
        let public = binding(tokens.clone());
        assert!(has_ident(public.clone(), "ltr_span_memo") || has_ident(public, "ltr_span"));
        let module = named_body(tokens, "mod", "__regexity_probe");
        let span = named_body(module.clone(), "fn", "run_span_from");
        assert!(
            calls(span.clone(), "direct_find_span") || calls(span.clone(), "compact_find_span")
        );
        assert!(!calls(span.clone(), "run_from"));
        assert!(!calls(span, "compact_find_span_captures"));
        assert!(!has_ident(module, "run_captures_from"));
    }
}

#[test]
fn forced_nfa_terminal_rejection_keeps_native_entries_and_heuristic_controls() {
    for (pattern, bytes, heuristics, guarded) in [
        (r"[a-z]*needle\z", false, true, true),
        (r"([a-z]*)(needle)\z", false, true, true),
        (r"[a-z]*needle\z", false, false, false),
        (r"[a-z]*needle\z", true, true, false),
        (r"(?:[a-z]*needle)?\z", false, true, false),
        (r"(?m:[a-z]*needle$)", false, true, false),
    ] {
        let (tokens, facts) = RegexBuilder::new("Probe", pattern)
            .dialect(Dialect::Rust)
            .bytes(bytes)
            .heuristics(heuristics)
            .force_backend(PlanBackend::Nfa)
            .build_reporting()
            .expect("forced NFA terminal fixture compiles");
        if !heuristics {
            assert_eq!(facts.backends.chosen, PlanBackend::Cps);
            assert!(!has_ident(tokens, "terminal_byte"));
            continue;
        }
        assert_eq!(facts.backends.chosen, PlanBackend::Nfa, "{pattern}/{bytes}");
        let module = named_body(tokens, "mod", "__regexity_probe");
        for entry in ["run_span_from", "run_from"] {
            let body = named_body(module.clone(), "fn", entry);
            assert_eq!(
                has_ident(body.clone(), "terminal_byte"),
                guarded,
                "{pattern}/{bytes}/{heuristics}/{entry}: {body}"
            );
            if guarded {
                assert!(!body.to_string().contains("512"), "{body}");
            }
        }
        let span = named_body(module, "fn", "run_span_from");
        assert!(
            calls(span.clone(), "positional_find_span")
                || calls(span.clone(), "direct_find_span")
                || calls(span, "compact_find_span")
        );
    }
}

fn arguments(tokens: TokenStream) -> Vec<TokenStream> {
    let mut arguments = vec![TokenStream::new()];
    let mut closure = false;
    for token in tokens {
        if matches!(&token, TokenTree::Punct(mark) if mark.as_char() == '|') {
            closure = !closure;
        }
        if matches!(&token, TokenTree::Punct(mark) if mark.as_char() == ',') && !closure {
            arguments.push(TokenStream::new());
        } else {
            arguments
                .last_mut()
                .expect("current argument")
                .extend([token]);
        }
    }
    arguments
}

fn substitute(tokens: TokenStream, values: &BTreeMap<String, TokenStream>) -> TokenStream {
    let mut result = TokenStream::new();
    let mut tokens = tokens.into_iter().peekable();
    while let Some(token) = tokens.next() {
        if matches!(&token, TokenTree::Punct(mark) if mark.as_char() == '$')
            && let Some(TokenTree::Group(group)) = tokens.peek()
        {
            let repeated: Vec<_> = group.stream().into_iter().collect();
            assert_eq!(repeated.len(), 2, "only the assoc repetition is supported");
            assert!(ident(&repeated[1], "assoc"));
            result.extend(
                values
                    .get("assoc")
                    .expect("supplied associated items")
                    .clone(),
            );
            tokens.next();
            assert!(matches!(tokens.next(), Some(TokenTree::Punct(mark)) if mark.as_char() == '*'));
            continue;
        }
        if matches!(&token, TokenTree::Punct(mark) if mark.as_char() == '$')
            && let Some(TokenTree::Ident(name)) = tokens.peek()
            && let Some(value) = values.get(&name.to_string())
        {
            result.extend(value.clone());
            tokens.next();
            continue;
        }
        result.extend([match token {
            TokenTree::Group(group) => TokenTree::Group(proc_macro2::Group::new(
                group.delimiter(),
                substitute(group.stream(), values),
            )),
            token => token,
        }]);
    }
    result
}

#[expect(
    clippy::panic,
    reason = "a missing or invalid test witness must fail explicitly"
)]
fn expand_binding(invocation: TokenStream) -> TokenStream {
    let source: TokenStream = include_str!("../../../regexity/src/impl_regex.rs")
        .parse()
        .expect("runtime binder tokenizes");
    let tokens: Vec<_> = source.into_iter().collect();
    let body = tokens
        .windows(4)
        .find_map(|items| match items {
            [
                keyword,
                TokenTree::Punct(mark),
                name,
                TokenTree::Group(group),
            ] if ident(keyword, "macro_rules")
                && mark.as_char() == '!'
                && ident(name, "impl_regex") =>
            {
                Some(group.stream())
            }
            _ => None,
        })
        .expect("actual impl_regex macro exists");
    let invocation: Vec<_> = invocation.into_iter().collect();
    let supplied = arguments(invocation[2..].iter().cloned().collect());
    let tokens: Vec<_> = body.into_iter().collect();
    tokens
        .windows(4)
        .find_map(|items| match items {
            [
                TokenTree::Group(matcher),
                TokenTree::Punct(eq),
                TokenTree::Punct(gt),
                TokenTree::Group(expansion),
            ] if eq.as_char() == '=' && gt.as_char() == '>' => {
                let matcher: Vec<_> = matcher.stream().into_iter().collect();
                if matcher.get(1).map(TokenTree::to_string) != Some(invocation[1].to_string()) {
                    return None;
                }
                let parameters = arguments(matcher[2..].iter().cloned().collect());
                if parameters.len() != supplied.len() {
                    return None;
                }
                let values = parameters
                    .into_iter()
                    .zip(&supplied)
                    .map(|(parameter, value)| {
                        let parameter: Vec<_> = parameter.into_iter().collect();
                        if matches!(&parameter[0], TokenTree::Group(_)) {
                            let supplied: Vec<_> = value.clone().into_iter().collect();
                            assert_eq!(supplied.len(), 1);
                            let TokenTree::Group(group) = &supplied[0] else {
                                panic!("associated items are supplied as a group");
                            };
                            return ("assoc".to_owned(), group.stream());
                        }
                        assert!(
                            matches!(&parameter[0], TokenTree::Punct(mark) if mark.as_char() == '$')
                        );
                        (parameter[1].to_string(), value.clone())
                    })
                    .collect();
                Some(substitute(expansion.stream(), &values))
            }
            _ => None,
        })
        .expect("actual named macro arm exists")
}

#[test]
fn forwarding_span_arm_keeps_supplied_existence_count_and_associated_items() {
    let forwarding = expand_binding(quote::quote! {
        @common_span Matcher, module, str, names,
        |bytes, start| existence_override(bytes, start),
        { const ASSOC_OVERRIDE: bool = true; }, haystack,
        { count_override(haystack) }
    });
    let implementation = expand_binding(binding(forwarding));
    for supplied in [
        "existence_override",
        "count_override",
        "ASSOC_OVERRIDE",
        "run_from",
        "run_span_from",
    ] {
        assert!(
            has_ident(implementation.clone(), supplied),
            "{supplied}: {implementation}"
        );
    }
}

#[test]
fn implementation_span_arm_uses_supplied_capture_and_sum_paths_not_defaults() {
    let implementation = expand_binding(quote::quote! {
        @common_span Matcher, module, str, names, capture_override, sum_override,
        |bytes, start| existence_override(bytes, start),
        {}, haystack, { count_override(haystack) }
    });
    for supplied in [
        "capture_override",
        "sum_override",
        "existence_override",
        "count_override",
    ] {
        assert!(
            has_ident(implementation.clone(), supplied),
            "{supplied}: {implementation}"
        );
    }
    assert!(
        !has_ident(implementation.clone(), "run_from"),
        "{implementation}"
    );
    // Find is deliberately span-only even when the other supplied paths differ.
    assert!(has_ident(implementation, "run_span_from"));
}

#[test]
#[should_panic(expected = "actual named macro arm exists")]
fn span_arm_inspection_rejects_an_unknown_directive_instead_of_reusing_an_arm() {
    expand_binding(quote::quote! { @missing_span_arm Matcher, module });
}

#[test]
#[should_panic(expected = "actual named macro arm exists")]
fn span_arm_inspection_rejects_wrong_arity_instead_of_selecting_the_first_overload() {
    expand_binding(quote::quote! { @common_span Matcher, module });
}

#[test]
fn actual_public_span_binder_routes_find_is_match_captures_and_count() {
    let (generated, _) = program("(a|ab)");
    let mut common = expand_binding(binding(generated));
    for _ in 0..3 {
        if has_ident(common.clone(), "impl") {
            break;
        }
        common = expand_binding(binding(common));
    }
    let tokens: Vec<_> = common.into_iter().collect();
    let implementation = tokens
        .into_iter()
        .find_map(|token| match token {
            TokenTree::Group(group) if group.delimiter() == Delimiter::Brace => {
                Some(group.stream())
            }
            _ => None,
        })
        .expect("public Regex implementation exists");
    let find = named_body(implementation.clone(), "fn", "find_at");
    assert!(calls(find.clone(), "run_span_from"));
    assert!(!calls(find, "run_from"));
    for method in ["captures_at", "captures_read_at"] {
        let body = named_body(implementation.clone(), "fn", method);
        assert!(calls(body.clone(), "run_from"));
        assert!(!calls(body, "run_span_from"));
    }
    for method in ["is_match", "is_match_at"] {
        let body = named_body(implementation.clone(), "fn", method);
        assert!(calls(body.clone(), "run_span_from"));
        assert!(calls(body.clone(), "is_some"));
        assert!(!calls(body, "run_from"));
    }
    let count = named_body(implementation, "fn", "count");
    assert!(calls(count.clone(), "count"));
    assert!(!calls(count.clone(), "run_from"));
    assert!(!calls(count, "run_span_from"));
}

#[test]
fn capture_publication_body_bulk_refills_group_storage() {
    let source: TokenStream = include_str!("../../../regexity/src/captures.rs")
        .parse()
        .expect("capture publication tokenizes");
    let implementation = source
        .into_iter()
        .filter_map(|token| match token {
            TokenTree::Group(group) if group.delimiter() == Delimiter::Brace => {
                Some(group.stream())
            }
            _ => None,
        })
        .find(|body| {
            body.clone()
                .into_iter()
                .any(|token| ident(&token, "from_spans"))
        })
        .expect("Captures implementation contains from_spans");
    let body = named_body(implementation, "fn", "from_spans");
    assert!(calls(body.clone(), "with_capacity"));
    assert!(calls(body.clone(), "refill"));
    let tokens: Vec<_> = body.clone().into_iter().collect();
    assert!(tokens.into_iter().any(|token| {
        let TokenTree::Group(group) = token else {
            return false;
        };
        let tokens: Vec<_> = group.stream().into_iter().collect();
        tokens.windows(4).any(|items| {
            matches!(items, [receiver, TokenTree::Punct(dot), method, TokenTree::Group(args)]
                if ident(receiver, "groups") && dot.as_char() == '.' && ident(method, "refill")
                    && has_ident(args.stream(), "first") && has_ident(args.stream(), "spans"))
        })
    }));
    assert!(!calls(body.clone(), "push"));
    assert!(!calls(body, "set"));
}
