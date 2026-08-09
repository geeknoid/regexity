//! Natural public Count reachability, independently paired with runtime parity.

use std::env;
use std::fs;
use std::path::PathBuf;

use regexity_macros_impl::dialect::Dialect;
use regexity_macros_impl::proc_macro2::{Delimiter, TokenStream, TokenTree};
use regexity_macros_impl::{PlanBackend, RegexBuilder};

#[path = "../support/selected_count.rs"]
mod selected_count;

include!("../../../regexity/tests/support/nullable_expression8.rs");

macro_rules! corpus_pattern {
    ($pattern:literal) => {
        const CORPUS_PATTERN: &str = $pattern;
    };
}

nullable_expression8!(corpus_pattern);

#[expect(
    clippy::needless_pass_by_value,
    reason = "the fixture helper accepts owned inputs to keep matcher and builder call sites uniform"
)]
fn compact(tokens: TokenStream) -> String {
    tokens.to_string().split_whitespace().collect()
}

#[expect(
    clippy::panic,
    reason = "a missing or invalid test witness must fail explicitly"
)]
fn named_body(tokens: TokenStream, keyword: &str, name: &str) -> TokenStream {
    let tokens = tokens.into_iter().collect::<Vec<_>>();
    let index = tokens
        .windows(2)
        .position(|pair| {
            matches!(&pair[0], TokenTree::Ident(ident) if ident == keyword)
                && matches!(&pair[1], TokenTree::Ident(ident) if ident == name)
        })
        .unwrap_or_else(|| panic!("missing directly bound {keyword} {name}"));
    tokens[index + 2..]
        .iter()
        .find_map(|token| match token {
            TokenTree::Group(body) if body.delimiter() == Delimiter::Brace => Some(body.stream()),
            _ => None,
        })
        .expect("named generated item has a body")
}

fn build(pattern: &str, label: &str) -> TokenStream {
    let (tokens, facts) = RegexBuilder::new("Probe", pattern)
        .dialect(Dialect::Rust)
        .build_reporting()
        .expect("natural captured nullable fixture compiles");
    if let Some(directory) = env::var_os("REGEXITY_NULLABLE_COUNT_EVIDENCE_DIR") {
        let directory = PathBuf::from(directory);
        fs::write(directory.join(format!("{label}.rs")), tokens.to_string())
            .expect("retain exact generated source");
        fs::write(
            directory.join(format!("{label}.facts.txt")),
            format!("{facts:#?}"),
        )
        .expect("retain exact compiler diagnostics");
    }
    tokens
}

#[expect(
    clippy::panic,
    reason = "a missing or invalid test witness must fail explicitly"
)]
fn assert_nullable_binding(tokens: TokenStream) {
    let public_count = selected_count::body(tokens.clone(), "Probe");
    assert!(
        public_count.contains("__regexity_probespanonly :: count (bytes)"),
        "actual public Count must enter the captured nullable wrapper: {public_count}"
    );
    let root = named_body(tokens, "mod", "__regexity_probe");
    let wrapper = named_body(root, "mod", "__regexity_probespanonly");
    let wrapper_count = compact(named_body(wrapper.clone(), "fn", "count"));
    // The baseline is deliberately checked as generic, not credited with delegation.
    let expected =
        env::var("REGEXITY_NULLABLE_COUNT_ROUTE").unwrap_or_else(|_| "delegated".to_owned());
    match expected.as_str() {
        "generic" => {
            assert!(wrapper_count.contains("count_spans("), "{wrapper_count}");
            assert!(wrapper_count.contains("run_from"), "{wrapper_count}");
            assert!(!wrapper_count.contains("self::__regexity_probespanonly::count(bytes)"));
        }
        "delegated" => {
            assert_eq!(
                wrapper_count, "self::__regexity_probespanonly::count(bytes)",
                "Count must descend into the nested same-named NFA, not recreate a workspace per match"
            );
        }
        _ => panic!("REGEXITY_NULLABLE_COUNT_ROUTE must be generic or delegated"),
    }
    let nested = named_body(wrapper, "mod", "__regexity_probespanonly");
    let count = compact(named_body(nested.clone(), "fn", "count"));
    assert!(
        count.contains("compact_count_spans(bytes,MIN_LEN,"),
        "{count}"
    );
    let compact_count = compact(named_body(nested, "fn", "compact_count_spans"));
    assert!(
        compact_count.contains("workspace.get_or_insert_with(NativeSpanWorkspace::new)")
            && compact_count.contains("direct_find_span_with_workspace(bytes,from,workspace)")
            && compact_count.contains("compact_find_span(bytes,from)"),
        "the bound nested Count must reuse the native workspace: {compact_count}"
    );
}

#[test]
fn natural_corpus_nullable_wrapper_reaches_the_nested_retained_workspace() {
    assert_eq!(CORPUS_PATTERN.len(), 802);
    let reference = regex::Regex::new(CORPUS_PATTERN).expect("default non-verbose Rust syntax");
    assert_eq!(reference.find("").map(|m| m.range()), Some(0..0));
    assert_nullable_binding(build(CORPUS_PATTERN, "expression8"));
}

#[test]
fn nullable_count_delegation_is_structural_not_a_corpus_identity_patch() {
    for (label, pattern) in [
        (
            "renamed",
            CORPUS_PATTERN.replace("WHITESPACES", "HORIZONTAL"),
        ),
        ("digits", CORPUS_PATTERN.replace("[0-9]+", "[2-7]+")),
        (
            "words",
            CORPUS_PATTERN.replace("decimal integer", "decimal numeral"),
        ),
    ] {
        assert_ne!(pattern, CORPUS_PATTERN);
        assert_nullable_binding(build(&pattern, label));
    }
}

#[test]
fn forcing_the_outer_nfa_is_not_a_nullable_wrapper_reachability_witness() {
    let (tokens, facts) = RegexBuilder::new("Probe", CORPUS_PATTERN)
        .dialect(Dialect::Rust)
        .force_backend(PlanBackend::Nfa)
        .build_reporting()
        .expect("forced NFA control compiles");
    assert_eq!(facts.backends.chosen, PlanBackend::Nfa);
    let root = named_body(tokens, "mod", "__regexity_probe");
    assert!(
        !root.to_string().contains("mod __regexity_probespanonly"),
        "outer forcing must not be mistaken for coverage of the selected wrapper"
    );
}
