//! The public Count binding must actually contain the retained prefix guard.

use regexity_macros_impl::{
    CountKernel, LoweringMode, PlanBackend, RegexBuilder, RegexOperation, dialect::Dialect,
};

#[path = "support/selected_count.rs"]
mod selected_count;
#[macro_use]
#[path = "../../regexity/tests/support/prefix_guard_expression.rs"]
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

fn assert_rejection_before_dfa(body: &str, guard_name: &str, candidate_call: &str) {
    let guard = body.find(guard_name).unwrap_or_else(|| {
        panic!("the bound Count body must consult retained cover {guard_name}: {body}")
    });
    let scan = body
        .find("let next_end =")
        .expect("Count binds the repeated whole-input end search");
    assert!(guard < scan, "{body}");
    assert!(body.contains("return 0 ;"), "{body}");
    assert!(body.contains("let mut from = 0usize"), "{body}");
    for required in [
        ":: regexity :: helpers :: find_end_prefiltered (& count_f_tables () , bytes , from , COUNT_TERMINATOR ,",
        "move | bytes : & [u8] , from : usize |",
        "while from < bytes . len ()",
        "let end = match next_end (bytes , from)",
        "DfaOutcome :: Found (end) => end",
        "DfaOutcome :: NoMatch => break",
        "DfaOutcome :: Quit =>",
        "run_from (bytes , from)",
        "debug_assert ! (end > from)",
        "count += 1 ; from = end",
    ] {
        assert!(body.contains(required), "{required}: {body}");
    }
    assert!(body.contains(candidate_call), "{body}");
    for forbidden in [
        "find_end (",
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
        "REQUIRED_LITERAL_ALTERNATION",
        "| bytes , start | { f . find (bytes , start) }",
    );
    assert!(body.contains("\"efix-one\""), "{body}");
    assert!(body.contains("\"efix-two\""), "{body}");
    assert!(body.contains("\"ong-three\""), "{body}");
    assert!(
        body.contains("false)) . find (bytes , 0) . is_none () { return 0 ; }"),
        "{body}"
    );
    let inner_cover = quote::quote! {
        ::regexity::LiteralSet::new(&["efix-one", "efix-two", "ong-three"], false)
    }
    .to_string();
    // Reduction factors the common "pr" out of all three branches. It is a
    // candidate start, not a replacement for the independent inner cover.
    let scanner = quote::quote! {
        let next_end = {
            static SUBSTR: ::regexity::OnceLock<::regexity::Substring> =
                ::regexity::OnceLock::new();
            let f = SUBSTR.get_or_init(|| ::regexity::Substring::new(b"pr"));
            move |bytes: &[u8], from: usize| {
                ::regexity::helpers::find_end_prefiltered(
                    &count_f_tables(), bytes, from, COUNT_TERMINATOR,
                    |bytes, start| { f.find(bytes, start) },
                )
            }
        };
    }
    .to_string();
    assert!(body.contains(&inner_cover), "{body}");
    assert!(body.contains(&scanner), "{body}");
    assert!(
        body.find(&inner_cover).unwrap() < body.find(&scanner).unwrap(),
        "{body}"
    );
}

#[test]
fn exact_expression_one_naturally_selects_the_guarded_dfa_count() {
    let canonical = include_str!("../../../expressions.json");
    assert!(
        canonical.contains(&format!("\"expression\":{EXPRESSION_ONE:?}")),
        "fixture must retain the canonical expression's whitespace and flags"
    );
    let body = count_body(EXPRESSION_ONE, false);
    assert_rejection_before_dfa(
        &body,
        "REQUIRED_LITERAL",
        "| bytes , start | { pf . find (bytes , start) }",
    );
    // Both literal branches require '#', 'M', and sixteen consecutive spaces.
    // These independent rejection conditions must dominate the actual scanner.
    let cover = quote::quote! {
        if !::regexity::contains_byte(bytes, 0, 35) { return 0; }
        if !::regexity::contains_byte(bytes, 0, 35u8) { return 0; }
        if !::regexity::contains_byte(bytes, 0, 77u8) { return 0; }
        static REQUIRED_LITERAL: ::regexity::OnceLock<::regexity::Substring> =
            ::regexity::OnceLock::new();
        if REQUIRED_LITERAL
            .get_or_init(|| ::regexity::Substring::new(b"                "))
            .find(bytes, 0)
            .is_none()
        {
            return 0;
        }
        if bytes.len() < MIN_LEN { return 0; }
    }
    .to_string();
    let scanner = quote::quote! {
        let next_end = {
            static PREFILTER: ::regexity::OnceLock<::regexity::Prefilter> =
                ::regexity::OnceLock::new();
            let pf = PREFILTER.get_or_init(|| ::regexity::Prefilter::new(
                &[
                    "\n                    # Match colors\n                    ",
                    " # Match numbers\n                    \n                        "
                ],
                false
            ));
            move |bytes: &[u8], from: usize| {
                ::regexity::helpers::find_end_prefiltered(
                    &count_f_tables(), bytes, from, COUNT_TERMINATOR,
                    |bytes, start| { pf.find(bytes, start) },
                )
            }
        };
    }
    .to_string();
    assert!(body.starts_with(&cover), "full mandatory cover: {body}");
    assert!(
        body[cover.len()..].trim_start().starts_with(&scanner),
        "exact two-prefix scanner must follow the complete cover: {body}"
    );
    assert_eq!(body.matches("Prefilter :: new").count(), 1, "{body}");
    assert_eq!(body.matches("find_end_prefiltered").count(), 1, "{body}");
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
        assert!(!body.contains("REQUIRED_LITERAL_FIRST_BYTES"), "{body}");
    }
}
