//! Bind prefix-shortcut receipts to the public Count, not an unused generated item.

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

fn mode() -> String {
    let mode =
        env::var("REGEXITY_NULLABLE_PREFIX_COUNT_ROUTE").unwrap_or_else(|_| "shortcut".to_owned());
    assert!(
        ["generic", "delegated", "shortcut"].contains(&mode.as_str()),
        "REGEXITY_NULLABLE_PREFIX_COUNT_ROUTE must be generic, delegated, or shortcut"
    );
    mode
}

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
    let tokens: Vec<_> = tokens.into_iter().collect();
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
        .expect("bound generated item body")
}

fn build(pattern: &str, label: &str, forced: bool) -> TokenStream {
    let builder = RegexBuilder::new("Probe", pattern).dialect(Dialect::Rust);
    let builder = if forced {
        builder.force_backend(PlanBackend::Nfa)
    } else {
        builder
    };
    let (tokens, facts) = builder
        .build_reporting()
        .expect("nullable fixture compiles");
    if forced {
        assert_eq!(facts.backends.chosen, PlanBackend::Nfa);
    }
    if let Some(directory) = env::var_os("REGEXITY_NULLABLE_PREFIX_EVIDENCE_DIR") {
        let directory = PathBuf::from(directory);
        fs::write(directory.join(format!("{label}.rs")), tokens.to_string())
            .expect("retain complete generated source");
        fs::write(
            directory.join(format!("{label}.facts.txt")),
            format!("{facts:#?}"),
        )
        .expect("retain exact compiler facts");
    }
    tokens
}

fn bound_natural_compact_count(tokens: TokenStream) -> TokenStream {
    let public = selected_count::body(tokens.clone(), "Probe");
    assert!(
        public.contains("__regexity_probespanonly :: count (bytes)"),
        "natural public Count must enter the captured wrapper: {public}"
    );
    let root = named_body(tokens, "mod", "__regexity_probe");
    let wrapper = named_body(root, "mod", "__regexity_probespanonly");
    let count = compact(named_body(wrapper.clone(), "fn", "count"));
    if mode() == "generic" {
        assert!(
            count.contains("count_spans(") && count.contains("run_from"),
            "{count}"
        );
        assert!(!count.contains("self::__regexity_probespanonly::count(bytes)"));
    } else {
        assert_eq!(count, "self::__regexity_probespanonly::count(bytes)");
    }
    let nested = named_body(wrapper, "mod", "__regexity_probespanonly");
    let count = compact(named_body(nested.clone(), "fn", "count"));
    assert!(
        count.contains("compact_count_spans(bytes,MIN_LEN,"),
        "{count}"
    );
    let find = named_body(nested.clone(), "fn", "compact_find_span").to_string();
    assert!(
        !find.contains("IndexedSpanShortcut") && !find.contains("prefix_shortcut"),
        "the Count-only proof must not replace Find validation: {find}"
    );
    named_body(nested, "fn", "compact_count_spans")
}

fn bound_forced_compact_count(tokens: TokenStream) -> TokenStream {
    let public = selected_count::body(tokens.clone(), "Probe");
    assert!(
        public.contains("compact_count_spans"),
        "heldout must actually select table Count, not direct walking: {public}"
    );
    let root = named_body(tokens, "mod", "__regexity_probe");
    named_body(root, "fn", "compact_count_spans")
}

#[expect(
    clippy::panic,
    reason = "a missing or invalid test witness must fail explicitly"
)]
fn prefix_literals(tokens: TokenStream) -> Vec<String> {
    let tokens: Vec<_> = tokens.into_iter().collect();
    let mut result = Vec::new();
    for pair in tokens.windows(2) {
        if let [TokenTree::Ident(name), TokenTree::Group(arguments)] = pair
            && name == "starts_with"
            && arguments.delimiter() == Delimiter::Parenthesis
        {
            let arguments: Vec<_> = arguments.stream().into_iter().collect();
            let [TokenTree::Literal(literal)] = arguments.as_slice() else {
                panic!("mandatory prefix must be one exact byte-string literal");
            };
            result.push(literal.to_string());
        }
    }
    for token in tokens {
        if let TokenTree::Group(group) = token {
            result.extend(prefix_literals(group.stream()));
        }
    }
    result
}

fn assert_kernel(body: TokenStream, eligible: bool, prefixes: &[String], label: &str) {
    let source = body.to_string();
    let packed = compact(body.clone());
    let shortcut = eligible && mode() == "shortcut";
    if shortcut {
        assert!(
            packed.contains("count_spans(bytes,true,min_len,")
                && packed.contains("shortcut(bytes,from)")
                && packed.contains("compact_find_span(bytes,from)"),
            "actual Count must execute the shortcut before native validation: {source}"
        );
        assert!(
            packed.contains("IndexedSpanShortcut::Match{start:from,end:from,}"),
            "{source}"
        );
        assert!(
            packed.contains("Option::None"),
            "prefix hits retain full validation: {source}"
        );
        assert_eq!(prefix_literals(body), prefixes, "{label}: {source}");
    } else {
        assert!(
            packed.contains("count_spans(bytes,true,min_len,")
                && packed.contains("prepare(bytes,from)?")
                && packed.contains("direct_find_span_with_workspace(bytes,from,workspace)"),
            "baseline or ineligible Count must retain the native walker: {source}"
        );
        assert!(!packed.contains("prefix_shortcut"), "{source}");
    }
    if let Some(directory) = env::var_os("REGEXITY_NULLABLE_PREFIX_EVIDENCE_DIR") {
        fs::write(
            PathBuf::from(directory).join(format!("{label}.count.txt")),
            source,
        )
        .expect("retain resolved Count descendant");
    }
}

fn literal(bytes: &[u8]) -> String {
    regexity_macros_impl::proc_macro2::Literal::byte_string(bytes).to_string()
}

fn indexed_pattern(distinct: usize, duplicates: usize) -> (String, Vec<String>) {
    let mut branches = Vec::new();
    let mut prefixes = Vec::new();
    for index in 0..distinct {
        let index_byte = u8::try_from(index).expect("small ASCII fixture");
        let prefix = format!(
            "{}{}",
            char::from(b'A' + index_byte),
            char::from(b'a' + index_byte)
        );
        let tail = if index == 0 { r"\w+" } else { r"[0-9]+" };
        branches.push(format!("(?P<branch{index}>{prefix}{tail})"));
        prefixes.push(literal(prefix.as_bytes()));
    }
    for index in 0..duplicates {
        branches.push(format!("(?P<duplicate{index}>Aa{index}[0-9]+)"));
    }
    (format!("({}|())", branches.join("|")), prefixes)
}

#[test]
fn natural_expression8_count_binds_the_literal_prefix_shortcut() {
    assert_eq!(CORPUS_PATTERN.len(), 802);
    assert!(!CORPUS_PATTERN.contains("(?x"));
    let tokens = build(CORPUS_PATTERN, "expression8", false);
    assert_kernel(
        bound_natural_compact_count(tokens),
        true,
        &[literal(b"\n "), literal(b" #")],
        "expression8",
    );
}

#[test]
fn natural_wrapper_route_is_structural_not_a_corpus_identity_patch() {
    for (label, pattern) in [
        (
            "renamed",
            CORPUS_PATTERN.replace("WHITESPACES", "HORIZONTAL"),
        ),
        ("digits", CORPUS_PATTERN.replace("[0-9]+", "[2-7]+")),
        (
            "comment",
            CORPUS_PATTERN.replace("decimal integer", "decimal numeral"),
        ),
    ] {
        assert_ne!(pattern, CORPUS_PATTERN);
        assert_kernel(
            bound_natural_compact_count(build(&pattern, label, false)),
            true,
            &[literal(b"\n "), literal(b" #")],
            label,
        );
    }
}

#[test]
fn unreachable_same_named_factory_cannot_satisfy_the_natural_count_receipt() {
    let tokens = build(CORPUS_PATTERN, "unused-control", false);
    let expected = bound_natural_compact_count(tokens.clone()).to_string();
    let mut with_decoy = tokens;
    with_decoy.extend(
        "mod unused { fn compact_count_spans() { pike_count_spans_indexed_prefix_shortcut(); } }"
            .parse::<TokenStream>()
            .expect("test fixture must compile or produce the expected match"),
    );
    assert_eq!(
        bound_natural_compact_count(with_decoy).to_string(),
        expected
    );
}

#[test]
fn sixteen_distinct_prefixes_are_allowed_and_duplicates_do_not_consume_the_cap() {
    for (label, distinct, duplicates) in [("cap16", 16, 0), ("dedup", 2, 24)] {
        let (pattern, prefixes) = indexed_pattern(distinct, duplicates);
        assert_kernel(
            bound_forced_compact_count(build(&pattern, label, true)),
            true,
            &prefixes,
            label,
        );
    }
}

#[test]
fn seventeen_distinct_prefixes_keep_the_full_indexed_walker() {
    let (pattern, _) = indexed_pattern(17, 0);
    assert_kernel(
        bound_forced_compact_count(build(&pattern, "cap17", true)),
        false,
        &[],
        "cap17",
    );
}

#[test]
fn any_unclassified_earlier_branch_declines_the_complete_negative_prefix_proof() {
    for (label, pattern) in [
        ("long-s-leading", r"((?i:s)\w+|ab[0-9]+|())"),
        ("kelvin-leading", r"((?i:k)\w+|ab[0-9]+|())"),
        ("class-leading", r"(\w+|ab[0-9]+|())"),
        ("nullable-loop", r"(a*|ab\w+|())"),
        ("outer-boundary", r"(?:(ab\w+|cd[0-9]+|()))\b"),
        ("nonnullable", r"(ab\w+|cd[0-9]+)"),
    ] {
        assert_kernel(
            bound_forced_compact_count(build(pattern, label, true)),
            false,
            &[],
            label,
        );
    }
}

#[test]
fn leading_anchors_and_boundaries_provide_only_necessary_literal_prefixes() {
    let pattern = r"(^ab\w+|\bac[0-9]+|())";
    assert_kernel(
        bound_forced_compact_count(build(pattern, "original-context", true)),
        true,
        &[literal(b"ab"), literal(b"ac")],
        "original-context",
    );
}

#[test]
fn collected_ascii_before_a_fold_set_is_a_safe_partial_necessary_prefix() {
    assert_kernel(
        bound_forced_compact_count(build(r"(a(?i:s)\w+|bb[0-9]+|())", "partial", true)),
        true,
        &[literal(b"a"), literal(b"bb")],
        "partial",
    );
}

#[test]
fn captured_pure_empty_stops_the_proof_before_unclassified_lower_priority_branches() {
    assert_kernel(
        bound_forced_compact_count(build(
            r"(ab\w+|cd[0-9]+|(?P<empty>)|(?i:s)\w+)",
            "after-empty",
            true,
        )),
        true,
        &[literal(b"ab"), literal(b"cd")],
        "after-empty",
    );
}
