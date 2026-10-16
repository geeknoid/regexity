//! Attribute held-out witnesses to operation entry points, not unused helpers.

use regexity_macros_impl::dialect::Dialect;
use regexity_macros_impl::proc_macro2::{Delimiter, TokenStream, TokenTree};
use regexity_macros_impl::{PlanBackend, RegexBuilder};

fn bodies(tokens: TokenStream, name: &str) -> Vec<String> {
    let tokens: Vec<_> = tokens.into_iter().collect();
    let mut result = Vec::new();
    for (index, token) in tokens.iter().enumerate() {
        if matches!(token, TokenTree::Ident(ident) if ident == "fn")
            && matches!(tokens.get(index + 1), Some(TokenTree::Ident(ident)) if ident == name)
            && let Some(body) = tokens[index + 2..].iter().find_map(|token| match token {
                TokenTree::Group(group) if group.delimiter() == Delimiter::Brace => {
                    Some(group.stream().to_string())
                }
                _ => None,
            })
        {
            result.push(body);
        }
        if let TokenTree::Group(group) = token {
            result.extend(bodies(group.stream(), name));
        }
    }
    result
}

fn nfa(pattern: &str) -> TokenStream {
    let (tokens, facts) = RegexBuilder::new("TangerineAdmission", pattern)
        .dialect(Dialect::Rust)
        .force_backend(PlanBackend::Nfa)
        .build_reporting()
        .expect("held-out NFA witness compiles");
    assert_eq!(facts.backends.chosen, PlanBackend::Nfa, "{pattern}");
    tokens
}

#[test]
fn ordered_tail_span_is_called_by_selected_nfa_find_and_count_routes() {
    for pattern in [
        r#"(?:\w="[^"]*"|\w=\w|\w)+"#,
        r"(?:[g-m]~\{[^{}]{2,}\}|[g-m]@'[g-m]+'|[g-m])+",
        r"(?:[^~; \t\r\n]~\{[^{}]+\}|[^~; \t\r\n])+",
    ] {
        let tokens = nfa(pattern);
        let span = bodies(tokens.clone(), "compact_find_span");
        assert!(
            span.iter()
                .any(|body| body.contains("'alternatives") && body.contains("find_class_run")),
            "selected NFA span did not run the ordered-tail recognizer: {pattern}"
        );
        let find = bodies(tokens.clone(), "run_from");
        assert!(
            find.iter().any(|body| body.contains("compact_find_span")),
            "public Find bypassed admitted structural span: {pattern}"
        );
        let count = bodies(tokens.clone(), "compact_count_spans");
        assert!(
            count.iter().any(|body| body.contains("compact_find_span")),
            "Count bypassed admitted structural span: {pattern}"
        );
        assert!(
            bodies(tokens, "count")
                .iter()
                .any(|body| body.contains("compact_count_spans")),
            "public Count bypassed the admitted structural counter: {pattern}"
        );
    }
}

#[test]
fn captures_lazy_nullable_and_bare_first_decline_ordered_tail_span() {
    for pattern in [
        r"(?:(?<key>[g-m])~\{(?<value>[^{}]{2,})\}|(?<bare>[g-m]))+",
        r"(?:[g-m]~\{[^{}]{2,}\}|[g-m])*",
        r"(?:[g-m]~\{[^{}]{2,}\}|[g-m])+?",
        r"(?:[g-m]~\{[^{}]{2,}\}|[g-m]?)+",
        r"(?:[g-m]|[g-m]~\{[^{}]{2,}\})+",
    ] {
        let tokens = nfa(pattern);
        assert!(
            !bodies(tokens, "compact_find_span")
                .iter()
                .any(|body| body.contains("'alternatives")),
            "unsafe structural span admission: {pattern}"
        );
    }
}

#[test]
fn nullable_capture_witnesses_select_the_tagged_nfa_not_a_forcing_fallback() {
    for pattern in [
        r"(a?)*",
        r"((a?)*)",
        r"((a?)*)b",
        r"((?:(a?)|(b?))*)",
        r"(?:(?<outer>(?<inner>a)?))*",
    ] {
        let (_, facts) = RegexBuilder::new("TangerineTaggedAdmission", pattern)
            .dialect(Dialect::Rust)
            .force_backend(PlanBackend::Nfa)
            .build_reporting()
            .expect("nullable tagged witness compiles");
        assert_eq!(facts.backends.chosen, PlanBackend::Nfa, "{pattern}");
        assert_eq!(facts.plans.captures.backend, PlanBackend::Nfa, "{pattern}");
    }
}

#[test]
fn byte_class_count_minima_really_call_the_mask_scanner() {
    for minimum in (1..=33).chain([47, 63, 64, 65]) {
        for class in ["[a-f0-9]", "[qxz]"] {
            let pattern = format!("{class}{{{minimum},}}");
            let (tokens, _) = RegexBuilder::new("TangerineCountAdmission", &pattern)
                .dialect(Dialect::Rust)
                .build_reporting()
                .expect("positive class-run fixture compiles");
            assert!(
                bodies(tokens, "count")
                    .iter()
                    .any(|body| body.contains("count_runs")),
                "Count emitted but did not call class mask counter: {pattern}"
            );
        }
    }
}

#[test]
fn uniform_high_class_primary_count_does_not_bypass_the_mask_scanner() {
    let (tokens, _) = RegexBuilder::new("TangerineComplementCount", r#"[^";]+"#)
        .dialect(Dialect::Rust)
        .build_reporting()
        .expect("uniform-high class-run fixture compiles");
    let count = bodies(tokens, "count");
    let calls: Vec<_> = count
        .iter()
        .map(|body| {
            body.split_whitespace()
                .filter(|token| token.contains("count") || token.contains("run"))
                .collect::<Vec<_>>()
        })
        .collect();
    assert!(
        count.iter().any(|body| body.contains("count_runs")),
        "the primary uniform-high class route bypassed the selected Count acceleration: {calls:?}"
    );
}

#[test]
fn unicode_pair_span_and_existence_use_the_utf8_aware_start_filter() {
    let (tokens, _) = RegexBuilder::new("TangerinePairAdmission", r"(?:\p{L}+:\p{L}+|\p{L})+")
        .dialect(Dialect::Rust)
        .build_reporting()
        .expect("Unicode pair witness compiles");
    for name in ["run_span_from", "run_is_match"] {
        assert!(
            bodies(tokens.clone(), name).iter().any(|body| {
                body.contains("PREFIXES")
                    && body.contains("WIDTHS")
                    && body.contains("RangeScanner")
            }),
            "{name} bypassed UTF-8-aware structural candidate admission"
        );
    }
}

#[test]
fn pure_class_nfa_operations_call_the_scanner_instead_of_unused_helpers() {
    let patterns = (1..=33)
        .chain([65])
        .map(|minimum| format!("[a-f0-9]{{{minimum},}}"))
        .chain([r"\p{L}+".to_owned()]);
    for pattern in patterns {
        let tokens = nfa(&pattern);
        assert!(
            bodies(tokens.clone(), "class_find_span")
                .iter()
                .any(|body| body.contains("find_run") || body.contains("find_class_run")),
            "missing admitted class span scanner: {pattern}"
        );
        assert!(
            bodies(tokens.clone(), "run_from")
                .iter()
                .any(|body| body.contains("class_find_span")),
            "Find emitted a class helper but did not call it: {pattern}"
        );
        assert!(
            bodies(tokens, "run_is_match").iter().any(|body| {
                body.contains("class_span_scanner") || body.contains("contains_class_run")
            }),
            "IsMatch emitted a class helper but did not call it: {pattern}"
        );
    }
}

#[test]
fn pure_class_nfa_shortcut_declines_captures_nullable_lazy_and_unicode_minima() {
    for pattern in [
        r"(?<run>[a-f0-9]+)",
        r"[a-f0-9]*",
        r"[a-f0-9]+?",
        r"\p{L}{2,}",
    ] {
        assert!(
            bodies(nfa(pattern), "class_find_span").is_empty(),
            "unsafe pure class shortcut admission: {pattern}"
        );
    }
}
