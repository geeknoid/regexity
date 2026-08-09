//! Check the actual emitted Count entry, not just a recognizer's availability.

use core::fmt::Write;

use proc_macro2::{Delimiter, TokenStream, TokenTree};
use regexity_macros_impl::dialect::Dialect;
use regexity_macros_impl::{CountKernel, PlanBackend, RegexBuilder, RegexOperation};

fn count_bodies(tokens: TokenStream) -> Vec<String> {
    let tokens: Vec<_> = tokens.into_iter().collect();
    let module = tokens
        .windows(3)
        .find_map(|window| match window {
            [
                TokenTree::Ident(keyword),
                TokenTree::Ident(name),
                TokenTree::Group(body),
            ] if keyword == "mod"
                && name == "__regexity_heldoutchain"
                && body.delimiter() == Delimiter::Brace =>
            {
                Some(body.stream())
            }
            _ => None,
        })
        .expect("the public shim's selected module exists");
    let tokens: Vec<_> = module.into_iter().collect();
    let mut bodies = Vec::new();
    for (index, token) in tokens.iter().enumerate() {
        if matches!(token, TokenTree::Ident(name) if name == "fn")
            && matches!(tokens.get(index + 1), Some(TokenTree::Ident(name)) if name == "count")
        {
            let body = tokens[index + 2..].iter().find_map(|token| match token {
                TokenTree::Group(group) if group.delimiter() == Delimiter::Brace => {
                    Some(group.stream().to_string())
                }
                _ => None,
            });
            bodies.push(body.expect("count has a body"));
        }
    }
    bodies
}

fn admitted(builder: RegexBuilder) -> String {
    // Force the DFA primary to make this an admission test, independently of
    // the ordinary planner's Span/AST family-selection thresholds.
    selected_entry(builder.force_backend(PlanBackend::Dfa))
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "the fixture helper accepts owned inputs to keep matcher and builder call sites uniform"
)]
fn selected_entry(builder: RegexBuilder) -> String {
    let (tokens, facts) = builder.build_reporting().expect("heldout chain compiles");
    assert!(
        matches!(
            facts.plans.count.backend,
            PlanBackend::Dfa | PlanBackend::CountKernel(CountKernel::Deterministic)
        ),
        "chain keeps its deterministic Count family: {:?}\npublic module: {tokens}",
        facts.plans
    );
    let output = tokens.to_string();
    // These runtime shim variants call this module's `count`, not find_iter.
    assert!(
        [
            "@ ltr_count HeldoutChain , __regexity_heldoutchain",
            "@ ltr_operations_count HeldoutChain , __regexity_heldoutchain",
            "@ ltr_span_operations HeldoutChain , __regexity_heldoutchain",
            "@ ltr_prefilter_count HeldoutChain , __regexity_heldoutchain",
            "@ ltr_memo HeldoutChain , __regexity_heldoutchain",
            "@ ltr_span_memo HeldoutChain , __regexity_heldoutchain"
        ]
        .iter()
        .any(|route| output.contains(route)),
        "public Count must call the emitted module's counter: {output}"
    );
    let bodies = count_bodies(tokens);
    assert_eq!(bodies.len(), 1, "one selected Count entry: {bodies:?}");
    let body = &bodies[0];
    assert!(
        body.contains("GREEDY_CHAIN_FINDERS . get_or_init"),
        "{body}"
    );
    assert!(body.contains("finders [1 ..]"), "{body}");
    assert!(!body.contains("count_spans"), "{body}");
    assert!(!body.contains("dfa_count"), "{body}");
    body.clone()
}

fn rust(pattern: &str) -> RegexBuilder {
    RegexBuilder::new("HeldoutChain", pattern).dialect(Dialect::Rust)
}

fn declined(builder: RegexBuilder, pattern: &str) {
    for builder in [builder.clone(), builder.force_backend(PlanBackend::Dfa)] {
        let output = builder
            .build()
            .expect("fallback fixture compiles")
            .to_string();
        assert!(
            !output.contains("GREEDY_CHAIN_FINDERS"),
            "unsafe shape entered ordered-existence Count: {pattern}\n{output}"
        );
    }
}

#[test]
fn actual_count_entry_admits_two_and_many_arbitrary_length_slices() {
    for pattern in [
        r".*ax.*long_marker",
        r".*aba.*bab.*ababa",
        r"(?s).*q.*seventeen_letters.*uv.*terminal_marker.*",
        r".*a_very_long_exact_slice_0123456789.*x.*unrelated_tail",
    ] {
        admitted(rust(pattern));
    }
}

#[test]
fn capture_only_wrappers_and_multibyte_slices_reach_actual_counter() {
    for pattern in [
        r"(.*)(ax)(.*)(long_marker)(.*)",
        r"(?P<head>.*)(?P<first>aba)(?P<middle>.*)(?P<last>bab)(?P<tail>.*)",
        ".*\u{03bb}\u{732b}.*\u{00e9}.*\u{1f4a1}.*",
    ] {
        admitted(rust(pattern));
    }
}

#[test]
fn multibyte_literal_chain_reaches_the_public_dfa_count_entry() {
    admitted(rust(".*\u{03bb}\u{732b}.*\u{00e9}.*\u{1f4a1}"));
}

#[test]
fn ordinary_selection_reaches_the_actual_structural_chain_body() {
    selected_entry(rust(r".*ax.*long_marker"));
}

#[test]
fn forced_count_kernel_selects_the_actual_structural_chain_body() {
    let family = PlanBackend::CountKernel(CountKernel::Deterministic);
    let builder = rust(r".*ax.*long_marker").force_backend(family);
    let (tokens, facts) = builder.build_reporting().expect("Count family facts");
    assert_eq!(
        facts.plans.count.backend, family,
        "{:?}\npublic module: {tokens}",
        facts.plans
    );
    selected_entry(builder);
}

#[test]
fn forced_count_operation_selects_the_actual_structural_chain_body() {
    let family = PlanBackend::CountKernel(CountKernel::Deterministic);
    let builder = rust(r".*ax.*long_marker").force_operation_backend(RegexOperation::Count, family);
    let (tokens, facts) = builder.build_reporting().expect("Count family facts");
    assert_eq!(
        facts.plans.count.backend, family,
        "{:?}\npublic module: {tokens}",
        facts.plans
    );
    selected_entry(builder);
}

#[test]
fn equivalent_class_derived_and_scoped_gaps_are_admitted() {
    for pattern in [
        r"[^\n]*aba[^\n]*bab[^\n]*",
        r"[\s\S]*aba[\s\S]*bab[\s\S]*",
        r"(?s:.*)aba(?s:.*)bab(?s:.*)",
        r"(?s)(?-s:.*)aba(?-s:.*)bab",
    ] {
        admitted(rust(pattern));
    }
}

#[test]
fn custom_line_terminator_is_used_in_selected_count_body() {
    let custom = admitted(rust(r".*ax.*long_marker").line_terminator(b';'));
    assert!(
        custom.contains("& [59u8]"),
        "custom terminator, not a hard-coded newline: {custom}"
    );
    let global = admitted(rust(r"(?s).*ax.*long_marker").line_terminator(b';'));
    assert!(!global.contains("find_byte_set"), "{global}");
    declined(
        rust(r".*ax;.*long_marker").line_terminator(b';'),
        "literal crosses the configured line terminator",
    );
}

#[test]
fn atomic_lazy_mixed_and_line_crossing_shapes_decline() {
    for pattern in [
        r"(?>.*)aba.*bab",
        r"(?>.*aba).*bab",
        r".*+aba.*bab",
        r".*aba.*+bab",
        r"(?>.*aba.*bab)",
    ] {
        declined(
            RegexBuilder::new("HeldoutChain", pattern).dialect(Dialect::Pcre),
            pattern,
        );
    }
    for pattern in [
        r".*?aba.*bab",
        r".*aba.*?bab",
        r"(?s:.*)aba(?-s:.*)bab",
        r".*aba(?s:.*)bab",
        ".*aba\n.*bab",
        r".*aba[^x]*bab",
    ] {
        declined(rust(pattern), pattern);
    }
}

#[test]
fn committed_final_gap_exception_does_not_extend_past_a_following_guard() {
    // Reduction may commit an unconditional last gap, but a following guard
    // invalidates that terminal-only proof.
    admitted(rust(r".*ax.*long_marker.*"));
    for pattern in [
        r".*aba.*bab.*\b",
        r".*aba.*bab.*+\z",
        r".*aba.*bab(?>.*)tail",
        r".*aba(?>.*)bab.*",
    ] {
        declined(
            RegexBuilder::new("HeldoutChain", pattern).dialect(Dialect::Pcre),
            pattern,
        );
    }
}

#[test]
fn boundary_guards_folding_nullable_and_bounded_shapes_decline() {
    for pattern in [
        r"\b.*aba.*bab\b",
        r".*\baba.*bab\b",
        r"(?i:.*aba.*bab)",
        r"(?:.*aba.*bab)?",
        r".*aba.{0,2}bab",
        r".{1,}aba.*bab",
        r".*aba.+bab",
        r"aba.*bab",
        r".*aba",
    ] {
        declined(rust(pattern), pattern);
    }
}

#[test]
fn byte_and_right_to_left_modes_do_not_enter_utf8_forward_chain_count() {
    declined(rust(r".*aba.*bab").bytes(true), "bytes");
    declined(
        RegexBuilder::new("HeldoutChain", r".*aba.*bab")
            .dialect(Dialect::DotNet)
            .right_to_left(true),
        "right to left",
    );
}

#[test]
fn selected_count_family_matrix_has_reachable_chain_bodies() {
    let mut witnesses = 0;
    let mut matrix = String::new();
    for dialect in [Dialect::Rust, Dialect::Pcre] {
        for pattern in [
            r".*a.*b",
            r".*aba.*bab",
            r".*ax.*long_marker",
            r".*aba.*bab.*ababa",
            r"(?s).*q.*seventeen_letters.*uv.*terminal_marker.*",
            ".*\u{03bb}\u{732b}.*\u{00e9}.*\u{1f4a1}.*",
            r"(?s).*aba.*bab",
            r"(.*)(aba)(.*)(bab)",
            r"[^\n]*aba[^\n]*bab",
        ] {
            let builder = RegexBuilder::new("HeldoutChain", pattern).dialect(dialect);
            let variants = [
                builder.clone(),
                builder.clone().force_backend(PlanBackend::Dfa),
                builder.clone().reduce(false),
                builder
                    .clone()
                    .reduce(false)
                    .force_backend(PlanBackend::Dfa),
                builder
                    .clone()
                    .force_backend(PlanBackend::CountKernel(CountKernel::Deterministic)),
                builder
                    .clone()
                    .force_operation_backend(RegexOperation::Count, PlanBackend::Dfa),
                builder.force_operation_backend(
                    RegexOperation::Count,
                    PlanBackend::CountKernel(CountKernel::Deterministic),
                ),
            ];
            for (variant, builder) in variants.into_iter().enumerate() {
                let (tokens, facts) = builder.build_reporting().expect("matrix fixture");
                let reached = count_bodies(tokens)
                    .iter()
                    .any(|body| body.contains("GREEDY_CHAIN_FINDERS"));
                witnesses += usize::from(reached);
                writeln!(
                    matrix,
                    "{dialect:?} {pattern} mode={variant} Count={:?} chain={reached}",
                    facts.plans.count.backend
                )
                .expect("format matrix");
            }
        }
    }
    assert!(
        witnesses > 0,
        "no actual Count chain body reached:\n{matrix}"
    );
}
