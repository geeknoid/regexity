//! Only single-answer, capture-independent leaves may defer capture publication.

use regexity_macros_impl::dialect::Dialect;
use regexity_macros_impl::proc_macro2::{Delimiter, TokenStream, TokenTree};
use regexity_macros_impl::{PlanBackend, RegexBuilder};

fn capture_bodies(tokens: TokenStream) -> Vec<String> {
    let tokens: Vec<_> = tokens.into_iter().collect();
    let mut bodies = Vec::new();
    for (index, token) in tokens.iter().enumerate() {
        if matches!(token, TokenTree::Ident(ident) if ident == "fn")
            && matches!(tokens.get(index + 1), Some(TokenTree::Ident(name)) if name.to_string().contains("capopen"))
        {
            let body = tokens[index + 2..]
                .iter()
                .find_map(|token| match token {
                    TokenTree::Group(group) if group.delimiter() == Delimiter::Brace => Some(
                        group
                            .stream()
                            .to_string()
                            .split_whitespace()
                            .collect::<String>(),
                    ),
                    _ => None,
                })
                .expect("capture function body");
            bodies.push(body);
        } else if let TokenTree::Group(group) = token {
            bodies.extend(capture_bodies(group.stream()));
        }
    }
    bodies
}

fn build(pattern: &str) -> Vec<String> {
    let (tokens, facts) = RegexBuilder::new("LeafPublication", pattern)
        .dialect(Dialect::Pcre)
        .force_backend(PlanBackend::Cps)
        .build_reporting()
        .expect("capture fixture compiles");
    assert_eq!(facts.backends.chosen, PlanBackend::Cps);
    let bodies = capture_bodies(tokens);
    assert!(!bodies.is_empty(), "capture path missing: {pattern}");
    bodies
}

#[test]
fn all_effect_free_leaf_kinds_match_before_publishing() {
    for pattern in [
        r"()", r"(a)", r"([^x])", r"([a-z])", r"(abc)", r"(^)", r"(\b)",
    ] {
        for body in build(pattern) {
            let matched = body
                .find("(bytes,caps,pos)?;")
                .expect("leaf failure propagates");
            let saved = body.find("letprev=caps[").expect("prior slot saved");
            let published = body
                .find("Some((pos,end))")
                .expect("complete endpoint published");
            assert!(matched < saved && saved < published, "{pattern}: {body}");
            assert!(body.contains("ifr.is_none(){caps["), "{pattern}: {body}");
            assert!(body.contains("]=prev;"), "{pattern}: {body}");
            assert!(!body.contains("Some((pos,pos))"), "{pattern}: {body}");
        }
    }
}

#[test]
fn unicode_and_backward_leaves_use_the_same_transactional_capture_path() {
    for pattern in [
        r"(\x{1f980})",
        r"(?<=(\x{e9}))x",
        r"(?<=([a-z]))x",
        r"(?<=(ab))x",
    ] {
        assert!(
            build(pattern)
                .iter()
                .any(|body| body.contains("Some((pos,end))")),
            "{pattern}"
        );
    }
}

#[test]
fn nested_capture_backreference_and_lookaround_keep_the_general_path() {
    for pattern in [r"((a))", r"(a)(\1)", r"((?=a))a", r"((?!x))a", r"(a+)a"] {
        assert!(
            build(pattern)
                .iter()
                .any(|body| body.contains("Some((pos,pos))")),
            "capture-dependent or multi-answer child must retain open/close: {pattern}"
        );
    }
}
