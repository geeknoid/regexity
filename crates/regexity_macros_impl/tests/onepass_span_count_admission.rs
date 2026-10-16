//! Attribution of actual callable Count entries, not unused generated helpers.

use proc_macro2::{Delimiter, TokenStream, TokenTree};
use regexity_macros_impl::dialect::Dialect;
use regexity_macros_impl::{PlanBackend, RegexBuilder, RegexOperation};

fn functions(tokens: TokenStream, name: &str) -> Vec<String> {
    let trees: Vec<_> = tokens.into_iter().collect();
    let mut bodies = Vec::new();
    for (i, tree) in trees.iter().enumerate() {
        if matches!(tree, TokenTree::Ident(ident) if ident == "fn")
            && matches!(trees.get(i + 1), Some(TokenTree::Ident(ident)) if ident == name)
        {
            let body = trees[i + 2..]
                .iter()
                .find_map(|tree| match tree {
                    TokenTree::Group(group) if group.delimiter() == Delimiter::Brace => {
                        Some(group.stream().to_string())
                    }
                    _ => None,
                })
                .expect("generated function has a body");
            bodies.push(body);
        }
        if let TokenTree::Group(group) = tree {
            bodies.extend(functions(group.stream(), name));
        }
    }
    bodies
}

fn fallback(pattern: &str, forced: bool, compact: bool) {
    let builder = RegexBuilder::new("HeldoutSpanCount", pattern).dialect(Dialect::Rust);
    let builder = if forced {
        builder.force_backend(PlanBackend::OnePass)
    } else {
        builder
    };
    let (tokens, facts) = builder.build_reporting().expect("heldout pattern compiles");
    assert_eq!(facts.backends.chosen, PlanBackend::OnePass, "{pattern}");
    assert_eq!(facts.plans.count.backend, PlanBackend::Span, "{pattern}");
    assert_eq!(
        facts.operations.count().backends.chosen,
        PlanBackend::Span,
        "{pattern}"
    );
    let counts = functions(tokens.clone(), "count");
    assert!(
        counts
            .iter()
            .any(|body| body.contains("count_spans") && body.contains("run_span_from")),
        "{pattern}: {counts:?}"
    );
    let walks = functions(tokens.clone(), "walk_span");
    assert_eq!(walks.len(), 1, "{pattern}: {walks:?}");
    assert_eq!(
        walks[0].contains("onepass_find_span"),
        compact,
        "{pattern}: {walks:?}"
    );
    assert!(!walks[0].contains("Caps"), "{pattern}");
    assert!(!walks[0].contains("slots"), "{pattern}");
    assert!(!walks[0].contains("caps ["), "{pattern}");
    let spans = functions(tokens.clone(), "run_span_from");
    assert!(
        spans.iter().any(|body| body.contains("walk_span")),
        "{pattern}"
    );
    assert!(
        tokens
            .to_string()
            .contains("impl_regex ! (@ ltr_operations_count"),
        "{pattern}"
    );
}

#[test]
fn automatically_selected_direct_fallback_entries_are_span_not_dfa() {
    for (pattern, compact) in [
        (r"(?m)^", false),
        (r#"[^ -~]|[&"]"#, true),
        (r"^[0-9]|[^a-zA-Z0-9$_]", true),
        (r"(?:^|, )", false),
    ] {
        fallback(pattern, false, compact);
    }
}

#[test]
fn forced_direct_fallback_entries_are_actually_callable() {
    for (pattern, compact) in [
        (r"(?m)^", false),
        (r#"[^ -~]|[&"]"#, true),
        (r"(?:^|, )", false),
        (r"(?P<whole>a(?P<b>b)?c?z)", false),
    ] {
        fallback(pattern, true, compact);
    }
}

#[test]
fn compact_generated_count_uses_capture_free_runtime_walk() {
    fallback(
        r"(a(b)?(c)?(d)?(e)?(f)?(g)?(h)?(i)?(j)?(k)?(l)?(m)?z)",
        true,
        true,
    );
}

#[test]
fn specialized_nonempty_count_is_not_replaced_by_fallback() {
    let (tokens, facts) = RegexBuilder::new("PreservedSpecialized", r" (NAME|ID)=")
        .dialect(Dialect::Rust)
        .build_reporting()
        .expect("captured pair compiles");
    assert_eq!(facts.backends.chosen, PlanBackend::OnePass);
    assert!(
        matches!(facts.plans.count.backend, PlanBackend::CountKernel(_)),
        "{facts:?}"
    );
    let counts = functions(tokens.clone(), "count");
    assert!(
        counts
            .iter()
            .any(|body| body.contains("count_disjoint_suffix_literals")),
        "{counts:?}"
    );
    assert!(functions(tokens, "walk_span").is_empty());
}

#[test]
fn operation_specific_dfa_request_is_not_misreported_as_onepass_span() {
    let (tokens, facts) = RegexBuilder::new("ForcedCountOperation", r"(a(b)*c?z)")
        .dialect(Dialect::Rust)
        .force_operation_backend(RegexOperation::Count, PlanBackend::Dfa)
        .build_reporting()
        .expect("operation request compiles");
    assert_eq!(facts.plans.count.backend, PlanBackend::Dfa);
    assert_eq!(facts.operations.count().backends.chosen, PlanBackend::Dfa);
    let counts = functions(tokens.clone(), "count");
    let searches = functions(tokens, "run_from");
    assert!(
        counts.iter().any(|body| body.contains("dfa"))
            || (counts.iter().any(|body| body.contains("run_from"))
                && searches.iter().any(|body| body.contains("dfa"))),
        "forced operation must reach a callable DFA Count entry: {counts:?}, {searches:?}"
    );
}

#[test]
fn exact_literal_set_wrapper_count_has_no_redundant_required_scan() {
    for pattern in [
        r"((abc|ab[cd]){5})!",
        r"((\x{3b1}\x{3b2}|\x{3b1}[\x{3b2}\x{3b3}]){4})!",
    ] {
        let (tokens, facts) = RegexBuilder::new("CountSpanLiteralSet", pattern)
            .dialect(Dialect::Rust)
            .build_reporting()
            .expect("exact literal alternatives compile");
        assert_eq!(facts.plans.count.backend, PlanBackend::Span);
        let counts = functions(tokens.clone(), "count");
        let outer = counts.last().expect("outer callable Count");
        assert!(
            outer.contains("spanonly :: count (bytes)"),
            "{pattern}: {outer}"
        );
        for redundant in ["contains_byte", "REQUIRED", "find_byte", "return 0"] {
            assert!(!outer.contains(redundant), "{pattern}: {outer}");
        }
        assert!(
            counts.iter().any(|body| body.contains(". count (bytes)")),
            "{pattern}: {counts:?}"
        );
    }
}
