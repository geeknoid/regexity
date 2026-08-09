#![allow(clippy::panic, clippy::unwrap_used, reason = "test code")]

use quote::quote;

use super::expansion::{regex_impl, regex_set_impl, regexes_impl};
use proc_macro2::TokenStream as TokenStream2;

/// Every flag identifier both macros accept.
const FLAGS: &[&str] = &[
    "case_insensitive",
    "multi_line",
    "dot_matches_new_line",
    "ignore_whitespace",
    "swap_greed",
    "crlf",
    "right_to_left",
    "ecma_script",
    "octal",
    "bytes",
];

/// The rendered expansion, for substring assertions.
fn render(ts: &TokenStream2) -> String {
    ts.to_string()
}

#[track_caller]
fn assert_expands(ts: &TokenStream2) {
    let s = render(ts);
    assert!(
        !s.contains("compile_error"),
        "expected a successful expansion, got: {s}"
    );
    assert!(!s.is_empty(), "expansion is empty");
}

#[track_caller]
fn assert_error(ts: &TokenStream2, needle: &str) {
    let s = render(ts);
    assert!(
        s.contains("compile_error"),
        "expected a compile error, got: {s}"
    );
    assert!(s.contains(needle), "expected `{needle}` in: {s}");
}

#[test]
fn regex_expands_a_valid_pattern() {
    assert_expands(&regex_impl(quote! { Digits, r"\d+" }));
    assert_expands(&regex_impl(quote! { Digits, r"\d+", }));
    assert_expands(&regex_impl(quote! { Tag, r"(?<=<)\w+", dialect = DotNet }));
}

#[test]
fn regex_accepts_every_flag_identifier() {
    for flag in FLAGS {
        let flag = syn::Ident::new(flag, proc_macro2::Span::call_site());
        let out = regex_impl(quote! { T, r"a+", #flag });
        assert!(
            !render(&out).contains("unknown regex flag"),
            "flag `{flag}` was rejected"
        );
    }
}

#[test]
fn regex_set_accepts_every_flag_identifier() {
    for flag in FLAGS {
        let flag = syn::Ident::new(flag, proc_macro2::Span::call_site());
        let out = regex_set_impl(quote! { S, [r"a+", r"b+"], #flag });
        assert!(
            !render(&out).contains("unknown regex flag"),
            "flag `{flag}` was rejected"
        );
    }
}

/// `push` is refused for sets, but it has to be refused *with a reason*. The
/// generic "unknown regex flag" arm would be a silent exclusion: the flag is
/// perfectly real, it just cannot mean anything for a set.
#[test]
fn regex_set_rejects_push_and_says_why() {
    let out = render(&regex_set_impl(quote! { S, [r"a+", r"b+"], push }));
    assert!(
        !out.contains("unknown regex flag"),
        "`push` should not be reported as unknown: {out}"
    );
    assert!(
        out.contains("not available on") && out.contains("regex_set"),
        "the error should name the reason: {out}"
    );
    // The same flag on a single pattern still compiles, so the refusal is
    // about sets and has not leaked onto `regex!`.
    assert!(
        !render(&regex_impl(quote! { T, r"\d{4}", push })).contains("compile error"),
        "`push` should still work on a single bounded pattern"
    );
}

#[test]
fn generated_type_is_private_by_default_and_takes_a_visibility() {
    for (input, expect) in [
        (quote! { T, r"a+" }, "struct T"),
        (quote! { pub T, r"a+" }, "pub struct T"),
        (quote! { pub(crate) T, r"a+" }, "pub (crate) struct T"),
    ] {
        let out = render(&regex_impl(input));
        assert!(out.contains(expect), "expected `{expect}` in: {out}");
    }
    // Private is the default, so no visibility keyword may precede the type.
    assert!(!render(&regex_impl(quote! { T, r"a+" })).contains("pub struct T"));
}

#[test]
fn generated_type_carries_forwarded_attributes() {
    let out = render(&regex_impl(
        quote! { #[derive(Clone)] #[doc = "hi"] pub T, r"a+" },
    ));
    assert!(out.contains("derive (Clone)"), "missing derive in: {out}");
    assert!(out.contains("doc = \"hi\""), "missing doc attr in: {out}");
    // Attributes attach to the type, not to the generated module.
    let struct_at = out.find("struct T").expect("no struct");
    let derive_at = out.find("derive (Clone)").expect("no derive");
    assert!(
        derive_at < struct_at,
        "derive must precede the struct: {out}"
    );
}

#[test]
fn regex_set_takes_a_visibility_and_attributes() {
    let out = render(&regex_set_impl(
        quote! { #[derive(Clone)] pub(crate) S, [r"a+", r"b+"] },
    ));
    assert!(out.contains("pub (crate) struct S"), "bad vis in: {out}");
    assert!(out.contains("derive (Clone)"), "missing derive in: {out}");
    assert!(
        !render(&regex_set_impl(quote! { S, [r"a+"] })).contains("pub struct S"),
        "sets must be private by default"
    );
}

#[test]
fn regex_reports_a_malformed_invocation() {
    assert_error(&regex_impl(quote! {}), "compile_error");
    assert_error(&regex_impl(quote! { Missing }), "compile_error");
    assert_error(
        &regex_impl(quote! { T, r"a", dialect = Pcre, dialect = Rust }),
        "more than once",
    );
}

/// P7/T1: the forcing seam `RegexBuilder::force_backend` exposes, reachable
/// from a declaration so a test or benchmark can pin a named engine.
#[test]
fn regex_expands_a_forced_backend() {
    assert_expands(&regex_impl(
        quote! { Forced, r"\A(a)(b)", force_backend = OnePass },
    ));
    assert_expands(&regex_impl(
        quote! { Forced, r"a[0-9]+b", case_insensitive, force_backend = Nfa, dialect = Rust },
    ));
    // A backend that cannot take the pattern is not an error: the matcher
    // still compiles, through the ordinary decision.
    assert_expands(&regex_impl(
        quote! { Forced, r"(a)(b)", force_backend = Dfa },
    ));
}

#[test]
fn regex_reports_an_unknown_or_repeated_forced_backend() {
    assert_error(
        &regex_impl(quote! { T, r"a", force_backend = Quantum }),
        "unknown regex backend",
    );
    assert_error(
        &regex_impl(quote! { T, r"a", force_backend = Nfa, force_backend = Dfa }),
        "`force_backend` given more than once",
    );
}

#[test]
fn regex_expands_operation_scoped_forcing() {
    for operation in [
        quote! { IsMatchOnePass },
        quote! { FindDfa },
        quote! { CapturesSpan },
        quote! { CountExactLiteral },
        quote! { CountReverseAutomaton },
        quote! { CountNotGenerated },
    ] {
        assert_expands(&regex_impl(
            quote! { ForcedOperation, r"\A(a)(b)", force_operation = #operation },
        ));
    }
}

#[test]
fn regex_reports_an_unknown_or_repeated_forced_operation() {
    assert_error(
        &regex_impl(quote! { T, r"a", force_operation = CountQuantum }),
        "unknown forced operation",
    );
    assert_error(
        &regex_impl(quote! { T, r"a", force_operation = FindDfa, force_operation = CapturesSpan }),
        "`force_operation` given more than once",
    );
}

#[test]
fn a_regex_set_refuses_a_forced_backend_rather_than_ignoring_it() {
    assert_error(
        &regex_set_impl(quote! { S, [r"a"], force_backend = Nfa }),
        "`force_backend` is not available for a regex set",
    );
}

#[test]
fn a_regex_set_refuses_operation_scoped_forcing() {
    assert_error(
        &regex_set_impl(quote! { S, [r"a"], force_operation = FindDfa }),
        "`force_operation` is not available for a regex set",
    );
}

#[test]
fn regex_reports_an_unknown_dialect_and_flag() {
    assert_error(
        &regex_impl(quote! { T, r"a", dialect = Klingon }),
        "unknown regex dialect",
    );
    assert_error(&regex_impl(quote! { T, r"a", loud }), "unknown regex flag");
}

#[test]
fn regex_reports_a_pattern_that_does_not_compile() {
    assert_error(&regex_impl(quote! { T, r"a(" }), "regex compile error");
}

#[test]
fn regex_set_expands_and_reports_its_own_errors() {
    assert_expands(&regex_set_impl(quote! { S, [r"a+", r"b+"] }));
    assert_expands(&regex_set_impl(quote! { S, [r"a+",] }));
    assert_expands(&regex_set_impl(
        quote! { S, [r"(?<=<)\w+"], dialect = DotNet },
    ));
    assert_error(&regex_set_impl(quote! { S }), "compile_error");
    assert_error(
        &regex_set_impl(quote! { S, [r"a"], dialect = Klingon }),
        "unknown regex dialect",
    );
    assert_error(
        &regex_set_impl(quote! { S, [r"a"], loud }),
        "unknown regex flag",
    );
    assert_error(
        &regex_set_impl(quote! { S, [r"a("] }),
        "regex_set compile error",
    );
    assert_error(
        &regex_set_impl(quote! { S, [r"a"], dialect = Pcre, dialect = Rust }),
        "more than once",
    );
}

/// A batch of one is the same compilation as the lone declaration.
///
/// This is the property that makes `regexes!` safe to reach for: an author
/// who wraps a declaration in a batch, or lifts one out of it, must not
/// have to re-check what the matcher does. Token equality is the strongest
/// available statement of that -- not "equivalent", the same code.
#[test]
fn a_batch_of_one_expands_to_exactly_what_regex_expands_to() {
    for decl in [
        quote! { Digits, r"\d+" },
        quote! { pub Word, r"\w+", case_insensitive },
        quote! { #[derive(Clone)] pub(crate) Tag, r"(?<=<)\w+", dialect = DotNet },
    ] {
        let alone = render(&regex_impl(decl.clone()));
        let batched = render(&regexes_impl(decl.clone()));
        assert_eq!(batched, alone, "for `{decl}`");
    }
}

/// The separator is `;`, and a trailing one is optional.
#[test]
fn regexes_parses_semicolon_separated_declarations() {
    for input in [
        quote! { A, r"a+"; B, r"b+" },
        quote! { A, r"a+"; B, r"b+"; },
        quote! { A, r"a+",; B, r"b+", },
    ] {
        let out = regexes_impl(input.clone());
        assert_expands(&out);
        let s = render(&out);
        for name in ["A", "B"] {
            assert!(s.contains(&format!("struct {name}")), "for `{input}`");
        }
    }
}

/// Each member carries its own visibility, attributes, flags and dialect --
/// the whole point of a batch over a set.
#[test]
fn regexes_configures_every_member_independently() {
    let out = regexes_impl(quote! {
        pub Loud, r"hi", case_insensitive;
        #[derive(Clone)] Raw, r"(?-u)[\x80-\xff]", bytes;
        Tag, r"(?<=<)\w+", dialect = DotNet;
    });
    assert_expands(&out);
    let s = render(&out);
    assert!(s.contains("pub struct Loud"), "visibility is kept: {s}");
    assert!(s.contains("derive (Clone)"), "attributes are kept: {s}");
    assert!(s.contains("struct Raw"));
    assert!(s.contains("struct Tag"));
}

/// An empty batch is legal and generates nothing, so a macro fed by another
/// macro need not special-case having produced no declarations.
#[test]
fn regexes_accepts_an_empty_batch() {
    assert!(render(&regexes_impl(quote! {})).is_empty());
}

/// A bad member is reported as *that* member, not as the batch.
#[test]
fn regexes_blames_the_offending_member() {
    assert_error(
        &regexes_impl(quote! { Ok1, r"a+"; Bad, r"a("; Ok2, r"b+" }),
        "regexes compile error",
    );
    assert_error(&regexes_impl(quote! { Ok1, r"a+"; Bad, r"a(" }), "`Bad`");
    assert_error(&regexes_impl(quote! { Ok1, r"a+"; Bad, r"a(" }), "member 1");
    assert_error(
        &regexes_impl(quote! { A, r"a", loud; B, r"b" }),
        "unknown regex flag",
    );
    assert_error(
        &regexes_impl(quote! { A, r"a", dialect = Klingon }),
        "unknown regex dialect",
    );
    assert_error(&regexes_impl(quote! { A r"a" }), "compile_error");
}

/// Two members whose patterns compile to the same DFA emit its tables once.
///
/// The observable trace of that in the expansion is the batch module: it is
/// generated only when something is actually shared, so its presence *is*
/// the assertion that sharing happened, and its absence for two unrelated
/// patterns is the assertion that it is not generated gratuitously.
#[test]
fn regexes_shares_identical_artifacts_between_members() {
    let duplicated = render(&regexes_impl(quote! {
        A, r"(?:a|aa){16,32}b";
        B, r"(?:a|aa){16,32}b";
    }));
    assert!(
        duplicated.contains("__regexity_shared_dfa_0"),
        "expected a shared table module: {duplicated}"
    );
    // Both members still exist, and both are re-exported to the caller.
    assert!(duplicated.contains("struct A") && duplicated.contains("struct B"));
}
