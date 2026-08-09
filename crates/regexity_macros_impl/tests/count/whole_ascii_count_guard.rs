//! Inspect the public builder's actual Count body, not just admission facts.

use proc_macro2::{Delimiter, TokenStream, TokenTree};
use regexity_macros_impl::RegexBuilder;
use regexity_macros_impl::dialect::Dialect;

fn count_body(tokens: TokenStream) -> Option<String> {
    let tokens: Vec<_> = tokens.into_iter().collect();
    for (index, window) in tokens.windows(2).enumerate() {
        if matches!(&window[0], TokenTree::Ident(name) if name == "fn")
            && matches!(&window[1], TokenTree::Ident(name) if name == "count")
        {
            for token in &tokens[index + 2..] {
                if let TokenTree::Group(group) = token
                    && group.delimiter() == Delimiter::Brace
                {
                    return Some(group.stream().to_string());
                }
            }
        }
    }
    for token in tokens {
        if let TokenTree::Group(group) = token
            && let Some(body) = count_body(group.stream())
        {
            return Some(body);
        }
    }
    None
}

fn body(pattern: &str) -> String {
    let tokens = RegexBuilder::new("GuardContract", pattern)
        .dialect(Dialect::Pcre)
        .build()
        .expect("PCRE fixture compiles through the public builder");
    count_body(tokens).expect("actual emitted Count method")
}

fn shortcut(body: &str) -> bool {
    ((body.contains("all (| & byte | byte < 0x80") && body.contains(">> byte) & 1"))
        || (body.contains("OUTSIDE_ASCII_CLASS") && body.contains("u128 :: MAX")))
        && body.contains("return 1")
}

fn declines(patterns: &[&str]) {
    for pattern in patterns {
        let body = body(pattern);
        assert!(
            !shortcut(&body),
            "{pattern:?}: unsound whole-input Count shortcut: {body}"
        );
        assert!(
            body.contains("run_from")
                || body.contains("run_span_from")
                || body.contains("run_forward")
                || body.contains("direct_find_span")
                || body.contains("compact_count_spans"),
            "{pattern:?}: Count must still search the matcher: {body}"
        );
    }
}

#[test]
fn capture_dependent_patterns_decline_the_actual_count_shortcut() {
    declines(&[
        r"(a+)\1",
        r"(a+)\g{-1}",
        r"()a+\1",
        r"(a)?b+\1",
        r"(?:(a)|(b))+\1",
        r"(?<part>[ab]+)\k<part>",
    ]);
}

fn default_count(pattern: &str, route: &str) {
    let tokens = RegexBuilder::new("GuardContract", pattern)
        .dialect(Dialect::Pcre)
        .build()
        .expect("default Count fixture compiles");
    assert!(count_body(tokens.clone()).is_none());
    let source = tokens.to_string();
    assert!(!shortcut(&source), "{source}");
    assert!(source.contains("pub fn run_from"), "{source}");
    assert!(
        source.contains(&format!(
            "impl_regex ! (@ {route} GuardContract , __regexity_guardcontract , str , true)"
        )),
        "the public matcher must use the default iterator Count: {source}"
    );
}

#[test]
fn nullable_backreferences_use_the_default_matcher_iteration_count() {
    default_count(r"(a*)\1", "ltr");
}

#[test]
fn match_start_reset_uses_the_reset_aware_default_count() {
    default_count(r"a+(\K)a", "ltr_reset");
}

#[test]
fn captured_nullable_assertions_decline_the_actual_count_shortcut() {
    declines(&[
        r"(a+)((?=b))",
        r"((?<=b))a+",
        r"a+((?!b))",
        r"a+(\B)",
        r"a+(\b)",
        r"a+($)",
    ]);
}

#[test]
fn committed_prefixes_and_atomic_children_decline_the_actual_count_shortcut() {
    declines(&[r"(a++)a", r"(?>(?>a+))a", r"(a++){2,}", r"(a*+)a+"]);
}

#[test]
fn safe_split_ascii_runs_retain_a_guarded_public_count_shortcut() {
    // The capture-free form selects the table primary, whose own count
    // walks every run, so the captured form keeps the span count here.
    let body = body(r"([\w+.-]+):?(\w+)");
    assert!(shortcut(&body), "{body}");
    assert!(body.contains("bytes . len () >= 2"), "{body}");
    assert!(
        body.contains("run_from") || body.contains("count_f_find_end"),
        "UTF-8 and nonclass fallback: {body}"
    );
}

#[test]
fn disjoint_optional_atomic_colons_retain_the_proof_but_overlapping_ones_do_not() {
    let body = body(r"([\w+.-]+)(:*+)(\w+)");
    assert!(shortcut(&body), "{body}");
    assert!(
        body.contains("byte < 0x80") || body.contains("u128 :: MAX"),
        "non-ASCII must decline: {body}"
    );
    assert!(body.contains("bytes . len () >= 2"), "{body}");
    declines(&[r"(a*+)a+", r"(a?+)a+"]);
}

#[test]
fn a_terminal_atomic_loop_retains_its_selected_exact_run_count_kernel() {
    let body = body(r"a(a++)");
    assert!(
        body.contains("count_repeated_byte_runs (bytes , 97u8 , 2)"),
        "{body}"
    );
}
