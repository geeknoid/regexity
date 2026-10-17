//! Structural attribution complements the independent public capture oracle.

use proc_macro2::{Delimiter, TokenStream, TokenTree};
use regexity_macros_impl::dialect::Dialect;
use regexity_macros_impl::{PlanBackend, RegexBuilder};

fn function_body(tokens: TokenStream, name: &str) -> Option<String> {
    let tokens: Vec<_> = tokens.into_iter().collect();
    for (index, token) in tokens.iter().enumerate() {
        if let TokenTree::Ident(ident) = token
            && ident == "fn"
            && matches!(tokens.get(index + 1), Some(TokenTree::Ident(ident)) if ident == name)
        {
            return tokens[index + 2..].iter().find_map(|token| match token {
                TokenTree::Group(group) if group.delimiter() == Delimiter::Brace => {
                    Some(group.stream().to_string())
                }
                _ => None,
            });
        }
        if let TokenTree::Group(group) = token
            && let Some(body) = function_body(group.stream(), name)
        {
            return Some(body);
        }
    }
    None
}

fn build(pattern: &str, force: bool) -> TokenStream {
    let builder = RegexBuilder::new("FixedCaptureRoute", pattern).dialect(Dialect::Rust);
    let builder = if force {
        builder.force_backend(PlanBackend::OnePass)
    } else {
        builder
    };
    let (tokens, facts) = builder.build_reporting().expect("capture witness compiles");
    assert_eq!(facts.backends.chosen, PlanBackend::OnePass, "{pattern}");
    assert_eq!(
        facts.plans.captures.backend,
        PlanBackend::OnePass,
        "{pattern}"
    );
    tokens
}

fn assert_fixed_route(tokens: &TokenStream, groups: usize, packed: bool) {
    let source = tokens.to_string();
    assert_eq!(source.contains("OnePassTables"), packed);
    assert!(
        source.contains("impl_regex ! (@ ltr_operations_count"),
        "{source}"
    );
    let captures = function_body(tokens.clone(), "run_captures_from").expect("capture entry");
    assert_eq!(captures, "run_from (bytes , from)");
    let run = function_body(tokens.clone(), "run_from").expect("capture publisher");
    assert!(run.contains("run_span_from (bytes , from) ?"), "{run}");
    assert!(!run.contains("slots"), "{run}");
    assert!(!run.contains("is_match"), "{run}");
    assert_eq!(run.matches("caps [").count(), groups + 1, "{run}");
    assert!(run.contains("Some ((start , end , caps))"), "{run}");
    let span = function_body(tokens.clone(), "run_span_from").expect("span driver");
    assert!(span.contains("walk_span (bytes"), "{span}");
    assert!(!span.contains("is_match"), "{span}");
    let walk = function_body(tokens.clone(), "walk_span").expect("complete capture-free walk");
    assert!(!walk.contains("slots"), "{walk}");
    if packed {
        assert!(
            walk.contains("onepass_find_span (& tables () , bytes , at , TERMINATOR)"),
            "{walk}"
        );
    } else {
        assert!(
            walk.contains("one-pass program has no such state"),
            "{walk}"
        );
    }
}

#[test]
fn forced_direct_and_packed_publish_from_complete_capture_free_machine() {
    for (pattern, groups, packed) in [
        (r"\A(a)(b)(c)(d)(e)(f)(g)(h)", 8, false),
        (r"\A(a)(b)(c)(d)(e)(f)(g)(h)(i)(j)(k)(l)", 12, true),
        (
            r"\A(a)(b)(c)(d)(e)(f)(g)(h)(i)(j)(k)(l)(m)(n)(o)(p)(q)(r)(s)(t)(u)(v)(w)(x)(y)(z)(a)(b)",
            28,
            true,
        ),
    ] {
        let tokens = build(pattern, true);
        assert_fixed_route(&tokens, groups, packed);
        assert!(
            tokens
                .to_string()
                .contains(&format!("pub const MIN_LEN : usize = {groups}usize")),
            "{pattern}"
        );
    }
}

#[test]
fn natural_packed_public_capture_operation_uses_the_new_path() {
    let tokens = build(r"\A(a)(b)(c)(d)(e)(f)(g)(h)(i)(j)(k)(l)", false);
    assert_fixed_route(&tokens, 12, true);
}

#[test]
fn raw_forty_group_pattern_retains_literal_newline_and_spaces_in_width() {
    let pattern = r"\A(a)(b)(c)(d)(e)(f)(g)(h)(i)(j)(k)(l)(m)(n)(o)(p)(q)(r)(s)(t)(u)(v)(w)(x)(y)(z)\
     (a)(b)(c)(d)(e)(f)(g)(h)(i)(j)(k)(l)(m)(n)";
    let tokens = build(pattern, true);
    assert_fixed_route(&tokens, 40, true);
    assert!(
        tokens
            .to_string()
            .contains("pub const MIN_LEN : usize = 46usize")
    );
    let pattern = r"\A(a)(b)(c)(d)(e)(f)(g)(h)(i)(j)(k)(l)(m)(n)(o)(p)(q)(r)(s)(t)(u)(v)(w)(x)(y)(z)\
                  (a)(b)(c)(d)(e)(f)(g)(h)(i)(j)(k)(l)(m)(n)";
    let tokens = build(pattern, true);
    assert_fixed_route(&tokens, 40, true);
    assert!(
        tokens
            .to_string()
            .contains("pub const MIN_LEN : usize = 59usize")
    );
}

#[test]
fn named_nested_empty_and_multibyte_captures_have_explicit_offsets() {
    let tokens = build(
        r"(?P<zero>())(?P<outer>(a)(?P<inner>\x{e9})(\x{1f980}))(?P<tail>())",
        true,
    );
    let run = function_body(tokens.clone(), "run_from").expect("fixed publisher");
    assert!(run.contains("run_span_from (bytes , from) ?"), "{run}");
    assert_eq!(run.matches("caps [").count(), 9, "{run}");
    assert!(
        run.contains("start + 0 as usize , start + 0 as usize"),
        "{run}"
    );
    assert!(
        run.contains("start + 1 as usize , start + 3 as usize"),
        "{run}"
    );
    assert!(
        run.contains("start + 3 as usize , start + 7 as usize"),
        "{run}"
    );
    assert!(
        tokens
            .to_string()
            .contains("pub const MIN_LEN : usize = 7usize")
    );
}

#[test]
fn fixed_contexts_still_validate_the_complete_original_machine() {
    for pattern in [
        r"\A()(a)(b)(c)(d)(e)(f)(g)(h)()\z",
        r"(?-u:\b)(a)(b)(c)(d)(e)(f)(g)(h)(?-u:\b)",
    ] {
        let tokens = build(pattern, true);
        let run = function_body(tokens.clone(), "run_from").expect("fixed publisher");
        assert!(
            run.contains("run_span_from (bytes , from) ?"),
            "{pattern}: {run}"
        );
        let span = function_body(tokens, "run_span_from").expect("complete validator");
        assert!(span.contains("walk_span"), "{pattern}: {span}");
    }
}

#[test]
fn repeated_alternate_optional_and_folded_captures_keep_tagged_fallback() {
    for pattern in [
        r"(a){2}(b)(c)(d)(e)(f)(g)(h)",
        r"(a(?:(b)|(c))z)",
        r"(a(b)?z)",
        r"(?i:(k)(s))(a)(b)(c)(d)(e)(f)",
    ] {
        let tokens = build(pattern, true);
        let run = function_body(tokens, "run_from").expect("tagged publisher");
        assert!(run.contains("slots"), "{pattern}: {run}");
        assert!(run.contains("walk (bytes"), "{pattern}: {run}");
        assert!(!run.contains("run_span_from"), "{pattern}: {run}");
    }
}

#[test]
fn nullable_fixed_captures_preserve_zero_minimum_width() {
    let tokens = build(r"(?P<outer>(()()))", true);
    assert_fixed_route(&tokens, 4, true);
    assert!(
        tokens
            .to_string()
            .contains("pub const MIN_LEN : usize = 0usize")
    );
}

#[test]
fn exact_ascii_folded_literal_keeps_its_distinct_complete_literal_route() {
    let tokens = build(r"(?i:(a)(b)(c)(d)(e)(f)(g)(h))", true);
    let run = function_body(tokens.clone(), "run_from").expect("exact literal publisher");
    assert!(run.contains("next_candidate (bytes , from) ?"), "{run}");
    assert!(run.contains("let end = start + MIN_LEN"), "{run}");
    assert_eq!(run.matches("caps [").count(), 9, "{run}");
    assert!(!run.contains("slots"), "{run}");
    assert!(!run.contains("run_span_from"), "{run}");
    let candidate =
        function_body(tokens, "next_candidate").expect("complete folded literal scanner");
    assert!(
        candidate.contains(r#"CiSubstring :: new ("abcdefgh")"#),
        "{candidate}"
    );
}
