//! Admission checks complement the independent native public-API contracts.

use proc_macro2::{Delimiter, TokenStream, TokenTree};
use regexity_macros_impl::{PlanBackend, RegexBuilder, dialect::Dialect};

fn functions(tokens: TokenStream, output: &mut Vec<(String, String)>) {
    let items = tokens.into_iter().collect::<Vec<_>>();
    for (index, pair) in items.windows(2).enumerate() {
        if matches!(&pair[0], TokenTree::Ident(word) if word == "fn")
            && let TokenTree::Ident(name) = &pair[1]
            && let Some(body) = items[index + 2..].iter().find_map(|token| match token {
                TokenTree::Group(body) if body.delimiter() == Delimiter::Brace => Some(body),
                _ => None,
            })
        {
            output.push((name.to_string(), body.stream().to_string()));
        }
    }
    for token in items {
        if let TokenTree::Group(group) = token {
            functions(group.stream(), output);
        }
    }
}

fn emitted(pattern: &str, bytes: bool) -> Vec<(String, String)> {
    let (tokens, facts) = RegexBuilder::new("BoundedWindowRoute", pattern)
        .dialect(Dialect::Rust)
        .bytes(bytes)
        .force_backend(PlanBackend::Cps)
        .build_reporting()
        .expect("route fixture compiles");
    assert_eq!(facts.backends.chosen, PlanBackend::Cps);
    assert!(!facts.operations.find().dispatch.banded);
    let mut result = Vec::new();
    functions(tokens, &mut result);
    result
}

#[test]
fn required_ascii_suffix_guards_precede_bounded_unicode_scans() {
    for pattern in [
        "!([^/]{0,4})X",
        "!([^/]{1,4})X",
        "!([^/]{0,50})X",
        "!([^/]{1,50})X",
    ] {
        let functions = emitted(pattern, false);
        let guards = functions
            .iter()
            .filter(|(_, body)| body.contains("let candidate_floor"))
            .collect::<Vec<_>>();
        assert!(!guards.is_empty(), "{pattern}: candidate path disabled");
        for (name, body) in guards {
            assert!(name.contains("vloop"), "{name}");
            let guard = body.find("let candidate_floor").expect("guard");
            let scan = body.find("let scan_end").expect("native bounded scan");
            assert!(guard < scan, "{pattern}: rejection must precede scan");
            assert!(body.contains("candidate_floor >= candidate_limit"));
            assert!(body.contains("saturating_mul (4usize)"));
            assert!(body.contains("saturating_add (1usize)"));
            assert!(body.contains("scan_to"));
        }
    }
}

#[test]
fn ineligible_routes_keep_their_distinct_native_lowerings() {
    for (pattern, bytes) in [
        ("!([^/]{0,4}?)X", false),
        ("!([^/]{1,4})\\z", false),
        ("!([^/]{1,4})\\b", false),
        ("!([^/]{1,4})X", true),
        ("!([a-z]{1,4})X", false),
        ("!([^/]+)X", false),
    ] {
        assert!(
            emitted(pattern, bytes)
                .iter()
                .all(|(_, body)| !body.contains("let candidate_floor")),
            "{pattern}/{bytes}: ineligible guard emitted"
        );
    }
}

#[test]
fn ascii_cap_keeps_unicode_scalar_fallback_and_full_haystack_continuations() {
    let functions = emitted("!([^/]{1,50})X", false);
    let capped = functions
        .iter()
        .filter(|(name, body)| name.contains("vloop") && body.contains("is_ascii"))
        .collect::<Vec<_>>();
    assert!(!capped.is_empty(), "ASCII cap path disabled");
    for (_, body) in capped {
        assert!(body.contains("scan_end - pos <= 50usize"));
        assert!(body.contains("pos + 50usize"));
        assert!(body.contains("let mut c = 0usize"));
        assert!(body.contains("(bytes , caps , p)"));
    }
}
