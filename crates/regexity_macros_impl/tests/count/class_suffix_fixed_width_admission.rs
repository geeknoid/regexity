//! Selected public Count entry points must actually invoke admitted descriptors.

use regexity_macros_impl::RegexBuilder;
use regexity_macros_impl::dialect::Dialect;
use regexity_macros_impl::proc_macro2::{Delimiter, TokenStream, TokenTree};

fn count_bodies(tokens: TokenStream) -> Vec<String> {
    let tokens: Vec<_> = tokens.into_iter().collect();
    let mut result = Vec::new();
    for (index, token) in tokens.iter().enumerate() {
        if matches!(token, TokenTree::Ident(name) if name == "fn")
            && matches!(tokens.get(index + 1), Some(TokenTree::Ident(name)) if name == "count")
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
            result.extend(count_bodies(group.stream()));
        }
    }
    result
}

fn count(pattern: &str, dialect: Dialect) -> Vec<String> {
    let (tokens, _) = RegexBuilder::new("HeldoutCountAdmission", pattern)
        .dialect(dialect)
        .build_reporting()
        .expect("heldout public matcher compiles");
    let tokens: Vec<_> = tokens.into_iter().collect();
    assert!(
        tokens.windows(3).any(|window| {
            matches!(&window[0], TokenTree::Ident(name) if name == "impl_regex")
                && matches!(&window[1], TokenTree::Punct(mark) if mark.as_char() == '!')
                && matches!(&window[2], TokenTree::Group(group)
                if group.stream().to_string().contains(
                    "HeldoutCountAdmission , __regexity_heldoutcountadmission"
                ))
        }),
        "public trait binding did not select the inspected module: {pattern}"
    );
    let selected_module = tokens
        .windows(3)
        .find_map(|window| match window {
            [
                TokenTree::Ident(keyword),
                TokenTree::Ident(name),
                TokenTree::Group(group),
            ] if keyword == "mod"
                && name == "__regexity_heldoutcountadmission"
                && group.delimiter() == Delimiter::Brace =>
            {
                Some(group.stream())
            }
            _ => None,
        })
        .expect("public matcher binds an emitted module");
    count_bodies(selected_module)
}

#[test]
fn public_count_admits_general_suffix_and_outer_greedy_descriptors() {
    for minimum in [1, 2, 8, 33] {
        for suffix in [
            "!",
            r"!\?",
            "!a!a",
            "!a!ab",
            "!abcdefg",
            "!01234567890123456789012345678901",
        ] {
            for pattern in [
                format!("[a-f0-3]{{{minimum},}}{suffix}"),
                format!("(?:[a-f0-3]{{{minimum},}}{suffix})+"),
            ] {
                let bodies = count(&pattern, Dialect::Rust);
                assert!(
                    bodies
                        .iter()
                        .any(|body| body.contains("CLASS_RUN_SUFFIX")
                            && body.contains("finder . find")),
                    "public Count bypassed suffix descriptor: {pattern}: {bodies:?}"
                );
            }
        }
    }
}

#[test]
fn public_count_admits_fixed_widths_including_captured_lazy_and_atomic() {
    for width in [2, 4, 7, 8, 16, 33] {
        for pattern in [
            format!("[a-f0-3]{{{width}}}"),
            format!("([a-f0-3]{{{width}}}?)"),
            format!("(?>[a-f0-3]{{{width}}})"),
        ] {
            let bodies = count(&pattern, Dialect::Pcre);
            assert!(
                bodies
                    .iter()
                    .any(|body| (body.contains("FIXED_CLASS_RUN_SCANNER")
                        && body.contains("find_run"))
                        || (width > 8 && body.contains("shift_and_count"))),
                "public Count bypassed exact fixed-width routes: {pattern}: {bodies:?}"
            );
        }
    }
}

#[test]
fn fixed_width_one_keeps_an_exact_public_count_route() {
    let bodies = count("[a-f0-3]{1}", Dialect::Rust);
    assert!(
        bodies
            .iter()
            .any(|body| body.contains("count_byte_set") || body.contains("COUNTER . count")),
        "width-one normalization lost an exact public route: {bodies:?}"
    );
}

#[test]
fn selected_fixed_ascii_range_count_calls_the_late_run_scanner() {
    for width in [2, 4, 7, 8] {
        let pattern = format!(r"[\x00-\x7f]{{{width}}}");
        let bodies = count(&pattern, Dialect::Rust);
        assert!(
            bodies.iter().any(|body| {
                body.contains("FIXED_CLASS_RUN_SCANNER")
                    && body.contains("RangeScanner")
                    && body.contains("find_run")
            }),
            "selected public ASCII Count bypassed the scanner: {pattern}: {bodies:?}"
        );
    }
}

#[test]
fn unsafe_nullable_lazy_included_nonascii_and_continuation_suffixes_decline() {
    for pattern in [
        r"[a-f0-3]*!",
        r"[a-f0-3]+?!",
        r"(?:[a-f0-3]+!)*",
        r"(?:[a-f0-3]+!)+?",
        r"[a-f0-3]+ab",
        "[a-f0-3]+\u{e9}",
        r"[\p{L}0-3]+!",
        r"(?:[a-f0-3]+!)+[a-f0-3]",
        r"(?>[a-f0-3]+)ab",
        r"(?>[a-f0-3]+!)+!",
    ] {
        let bodies = count(pattern, Dialect::Pcre);
        assert!(
            bodies.iter().all(|body| !body.contains("CLASS_RUN_SUFFIX")),
            "unsafe suffix Count admission: {pattern}: {bodies:?}"
        );
    }
}

#[test]
fn fixed_width_proof_declines_nonfixed_nullable_and_unicode_classes() {
    for pattern in [
        r"[a-f0-3]{0}",
        r"[a-f0-3]{2,8}",
        r"[a-f0-3]{8,}",
        r"[\p{L}0-3]{8}",
        r"[^a]{8}",
        r"[a-f0-3]{8}!",
    ] {
        let bodies = count(pattern, Dialect::Rust);
        assert!(
            bodies
                .iter()
                .all(|body| !body.contains("FIXED_CLASS_RUN_SCANNER")),
            "unsafe fixed-width Count admission: {pattern}: {bodies:?}"
        );
    }
}

#[test]
fn original_three_seeds_and_safe_atomics_use_live_suffix_count_route() {
    for pattern in [
        r"[A-Za-z]+ Holmes",
        r"[a-z]+ ",
        r"(?:[a-z]+ )+",
        r"(?>[a-f0-3]+)!",
        r"(?>(?:[a-f0-3]+!)+)",
    ] {
        let bodies = count(pattern, Dialect::Pcre);
        assert!(
            bodies
                .iter()
                .any(|body| body.contains("CLASS_RUN_SUFFIX") && body.contains("finder . find")),
            "selected public Count missed suffix descriptor: {pattern}: {bodies:?}"
        );
    }
}
