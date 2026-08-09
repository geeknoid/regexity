//! Admission evidence paired with the independent nullable/anchor runtime cases.

use regexity_macros_impl::dialect::Dialect;
use regexity_macros_impl::proc_macro2::{Delimiter, TokenStream, TokenTree};
use regexity_macros_impl::{PlanBackend, RegexBuilder};

fn function_bodies(tokens: TokenStream, name: &str) -> Vec<String> {
    let tokens: Vec<_> = tokens.into_iter().collect();
    let mut bodies = Vec::new();
    for (index, token) in tokens.iter().enumerate() {
        if let TokenTree::Group(group) = token {
            bodies.extend(function_bodies(group.stream(), name));
        }
        if !matches!(token, TokenTree::Ident(ident) if ident == "fn")
            || !matches!(tokens.get(index + 1), Some(TokenTree::Ident(ident)) if ident == name)
        {
            continue;
        }
        if let Some(body) = tokens[index + 2..].iter().find_map(|token| match token {
            TokenTree::Group(group) if group.delimiter() == Delimiter::Brace => {
                Some(group.stream().to_string())
            }
            _ => None,
        }) {
            bodies.push(body);
        }
    }
    bodies
}

#[test]
fn admitted_cps_capture_entry_reaches_the_vector_presence_guard() {
    let pattern =
        r"(?P<left>[a-m]{3})[^q]|(?P<right>z)()()()()()()()()()()()()()()()()()()()()()()()()";
    let (tokens, facts) = RegexBuilder::new("AdmittedCaptureGuard", pattern)
        .dialect(Dialect::Rust)
        .build_reporting()
        .expect("runtime guard fixture compiles");
    assert_eq!(facts.plans.captures.backend, PlanBackend::Cps);
    assert!(
        tokens.to_string().contains("RangeScanner :: new"),
        "the guarded runtime fixture must construct the shared scanner"
    );
    assert!(
        function_bodies(tokens.clone(), "run_captures_from")
            .into_iter()
            .chain(function_bodies(tokens.clone(), "run_from"))
            .any(|body| body.contains(". find (bytes , from) . is_none")),
        "the guard must be in the executed capture entry, not an unused helper: {:?}",
        function_bodies(tokens, "run_from")
            .iter()
            .map(|body| body.chars().take(1600).collect::<String>())
            .collect::<Vec<_>>()
    );
    assert!(
        tokens
            .to_string()
            .contains("impl_regex ! (@ ltr_span_memo AdmittedCaptureGuard"),
        "the public capture macro arm must select run_from: {}",
        tokens.to_string().split("impl_regex").last().unwrap_or("")
    );
}

#[test]
fn nullable_alternative_cannot_acquire_a_mandatory_presence_guard() {
    let (tokens, facts) = RegexBuilder::new(
        "NullableCaptureGuard",
        r"(?P<left>[a-m]{3})[^q]|(?P<empty>)()()()()()()()()()()()()()()()()()",
    )
    .dialect(Dialect::Rust)
    .build_reporting()
    .expect("nullable runtime fixture compiles");
    assert_eq!(facts.plans.captures.backend, PlanBackend::Cps);
    let bodies = function_bodies(tokens, "run_from");
    assert!(!bodies.is_empty());
    assert!(
        bodies
            .iter()
            .all(|body| !body.contains(". find (bytes , from) . is_none")),
        "an empty alternative provides no required byte or class"
    );
}

#[test]
fn nullable_nfa_proof_is_in_actual_run_from_for_capture_erased_searches() {
    for pattern in [r"(?:pq|rs)*", r"(?mR)^(?:pq|rs)*$"] {
        let (tokens, facts) = RegexBuilder::new("ForcedNullableNfa", pattern)
            .dialect(Dialect::Rust)
            .force_backend(PlanBackend::Nfa)
            .build_reporting()
            .expect("nullable NFA runtime fixture compiles");
        assert_eq!(facts.plans.find.backend, PlanBackend::Nfa, "{pattern}");
        assert!(
            function_bodies(tokens.clone(), "run_from")
                .iter()
                .any(|body| body.contains("(from , from ,")
                    && body.contains("NCAPS")
                    && body.contains("let pos = from")),
            "empty-span proof must be inside run_from: {pattern}"
        );
        assert!(
            function_bodies(tokens.clone(), "run_find_from")
                .iter()
                .any(|body| body.contains("run_span_from")
                    && body.contains("Option :: None ; NCAPS")
                    && !body.contains("run_from ("))
                && tokens.to_string().contains("@ ltr_operations"),
            "public Find must erase captures through the ordered span entry: {pattern}"
        );
        assert!(
            function_bodies(tokens.clone(), "run_captures_from")
                .iter()
                .any(|body| body.contains("run_from (bytes , from)")),
            "public Captures must retain the tagged entry: {pattern}"
        );
        assert!(
            function_bodies(tokens.clone(), "run_is_match")
                .iter()
                .any(|body| body.contains("let pos = from")
                    && body.contains("run_span_from (bytes , from) . is_some")),
            "existence must retain its epsilon proof and erased fallback: {pattern}"
        );
        assert!(
            function_bodies(tokens, "run_span_from")
                .iter()
                .any(|body| !body.contains("run_from (")
                    && (body.contains("direct_find_span") || body.contains("compact_find_span"))),
            "span entry must reach the ordered capture-erased NFA walk: {pattern}"
        );
    }
}
