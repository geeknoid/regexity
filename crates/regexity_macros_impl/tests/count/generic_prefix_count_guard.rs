//! The public Count binding must actually contain the retained prefix guard.

use regexity_macros_impl::{
    CountKernel, LoweringMode, PlanBackend, RegexBuilder, RegexOperation, dialect::Dialect,
};

#[path = "../support/expression_corpus.rs"]
mod expression_corpus;
#[path = "../support/selected_count.rs"]
mod selected_count;
#[macro_use]
#[path = "../../../regexity/tests/support/prefix_guard_expression.rs"]
mod expression;

macro_rules! expression_constant {
    ($pattern:literal) => {
        const EXPRESSION_ONE: &str = $pattern;
    };
}
with_prefix_guard_expression!(expression_constant);

fn count_body(pattern: &str, forced: bool) -> String {
    let builder = RegexBuilder::new("PrefixGuardContract", pattern).dialect(Dialect::Rust);
    let builder = if forced {
        builder.force_operation_backend(
            RegexOperation::Count,
            PlanBackend::CountKernel(CountKernel::Deterministic),
        )
    } else {
        builder
    };
    let (tokens, facts) = builder.build_reporting().expect("prefix fixture compiles");
    assert_eq!(facts.operations.count().backends.chosen, PlanBackend::Dfa);
    assert_eq!(facts.plans.count.lowering, LoweringMode::SharedGenerated);
    assert_eq!(facts.plans.count.backend, PlanBackend::Dfa);
    selected_count::body(tokens, "PrefixGuardContract")
}

#[expect(
    clippy::panic,
    reason = "a missing or invalid test witness must fail explicitly"
)]
fn assert_rejection_before_dfa(body: &str, guard_name: &str, candidate_call: &str) {
    let guard = body.find(guard_name).unwrap_or_else(|| {
        panic!("the bound Count body must consult retained cover {guard_name}: {body}")
    });
    let scan = body
        .find("count_f_find_end (bytes , from , COUNT_TERMINATOR)")
        .unwrap_or_else(|| panic!("Count runs the repeated whole-input end search: {body}"));
    assert!(guard < scan, "{body}");
    assert!(body.contains("return 0 ;"), "{body}");
    for required in [
        "let mut from = 0usize",
        "DfaOutcome :: Found (end)",
        "DfaOutcome :: NoMatch => break",
        "DfaOutcome :: Quit =>",
        "debug_assert ! (end > from)",
        "count += 1 ; from = end",
    ] {
        assert!(body.contains(required), "{required}: {body}");
    }
    assert!(body.contains(candidate_call), "{body}");
    for forbidden in [
        ":: find_end (",
        "count_matches",
        "let mut caps",
        "slots",
        "find_span_captures",
        "& bytes [from",
        "& bytes [start",
    ] {
        assert!(!body.contains(forbidden), "{forbidden}: {body}");
    }
}

#[test]
fn forced_generic_dfa_count_keeps_its_inner_literal_cover_before_scanning() {
    let body = count_body(
        r"(prefix-one.*[ab].*c|prefix-two.*[xy].*z|prong-three.*[uv].*w)",
        true,
    );
    assert_rejection_before_dfa(
        &body,
        "REQUIRED_LITERALS",
        "| bytes : & [u8] , from : usize | count_f_find_end (bytes , from , COUNT_TERMINATOR)",
    );
    assert!(
        body.contains(". contains (bytes , 0) { return 0 ; }"),
        "{body}"
    );
    let inner_cover = quote::quote! {
        ::regexity::RequiredLiterals::new(
            &[b"efix-one" as &[u8], b"efix-two" as &[u8], b"ong-three" as &[u8]]
        )
    }
    .to_string();
    // Reduction factors the common "pr" out of all three branches, and the
    // DFA walk scans for it between candidates. That start scan is not a
    // replacement for the independent inner cover.
    let scanner = quote::quote! {
        let next_end = |bytes: &[u8], from: usize| count_f_find_end(bytes, from, COUNT_TERMINATOR);
    }
    .to_string();
    assert!(body.contains(&inner_cover), "{body}");
    assert!(body.contains(&scanner), "{body}");
    assert!(
        body.find(&inner_cover)
            .expect("test fixture must compile or produce the expected match")
            < body
                .find(&scanner)
                .expect("test fixture must compile or produce the expected match"),
        "{body}"
    );
    assert!(!body.contains("REQUIRED_LITERAL_FIRST_BYTES"), "{body}");
}

#[test]
fn exact_expression_one_naturally_selects_the_guarded_dfa_count() {
    expression_corpus::assert_contains(EXPRESSION_ONE);
    let body = count_body(EXPRESSION_ONE, false);
    assert_rejection_before_dfa(
        &body,
        "REQUIRED_LITERAL",
        "match count_f_find_end (bytes , from , COUNT_TERMINATOR)",
    );
    // Both literal branches require '#', 'M', and sixteen consecutive spaces.
    // These independent rejection conditions must dominate the actual scanner.
    let byte_cover = quote::quote! {
        if !::regexity::contains_byte(bytes, 0, 35u8) { return 0; }
        if !::regexity::contains_byte(bytes, 0, 77u8) { return 0; }
    }
    .to_string();
    let literal_cover = quote::quote! {
        static REQUIRED_LITERAL: ::regexity::OnceLock<::regexity::Substring> =
            ::regexity::OnceLock::new();
        if !REQUIRED_LITERAL
            .get_or_init(|| ::regexity::Substring::new_count_prefix(b"                "))
            .contains(bytes, 0)
        {
            return 0;
        }
    }
    .to_string();
    // The table walk scans its idle start state for the two exact
    // prefixes, so the DFA run follows the complete cover directly.
    assert!(
        body.starts_with(&byte_cover),
        "full mandatory cover: {body}"
    );
    assert!(
        body.contains(&literal_cover),
        "full mandatory cover: {body}"
    );
    let dfa_loop = "let mut count = 0usize ; let mut from = 0usize ; \
         while bytes . len () - from >= MIN_LEN { match count_f_find_end";
    assert!(
        body.find(&literal_cover)
            .expect("test fixture must compile or produce the expected match")
            < body
                .find(dfa_loop)
                .expect("test fixture must compile or produce the expected match"),
        "the DFA run must follow the complete cover: {body}"
    );
    assert!(!body.contains("find_end_prefiltered"), "{body}");
    assert!(!body.contains("REQUIRED_LITERAL_FIRST_BYTES"), "{body}");
}

#[test]
fn folded_dfa_prefixes_do_not_get_a_case_sensitive_rejection_guard() {
    for pattern in [
        r"(?i:(xy.*[ab].*c))",
        r"(?i:((?:prefix-one|prefix-two).*[ab].*c))",
    ] {
        let body = count_body(pattern, true);
        assert!(!body.contains("REQUIRED_LITERAL_ALTERNATION"), "{body}");
        assert!(!body.contains("RequiredLiterals"), "{body}");
        assert!(!body.contains("REQUIRED_LITERAL_FIRST_BYTES"), "{body}");
    }
}
