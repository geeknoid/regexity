//! Tests for the per-pattern emitter entry points.
//!
//! Pins the exact return values of these helpers; see the module doc on the
//! parent for why the differential corpus cannot.

use crate::fast_hash::FastHashMap;
use std::rc::Rc;

use crate::ast::{AnchorKind, BoundaryKind, INFINITE, LoopKind, Node, SingleUnit};
use crate::builder::regex_options::RegexOptions;
use crate::dfa::compile;
use crate::emit::plan::{RequiredLiteralSet, chosen_complexity};
use crate::emit::*;
use crate::parser::parse;
use crate::reduce::reduce;

use super::support::*;

fn assert_native_source_growth(source: &str, builder: &crate::RegexBuilder, fixed_budget: usize) {
    let analyzed = builder
        .analyze()
        .expect("test fixture must compile or produce the expected match");
    let states = analyzed
        .ctx
        .nfa()
        .expect("native regular fallback")
        .insts
        .len();
    let budget = fixed_budget + states * 2_500;
    assert!(
        source.len() < budget,
        "generated {} bytes for {states} states",
        source.len()
    );
    assert!(!source.contains("PikeTables"));
    assert!(!source.contains("OnePassTables"));
}

fn native_span_body(scope: &str) -> String {
    let name = if scope.contains("fn direct_find_span_with_workspace") {
        "direct_find_span_with_workspace"
    } else {
        "direct_find_span"
    };
    direct_item_body(scope, "fn", name)
}

#[test]
fn native_backends_do_not_emit_runtime_pattern_instructions() {
    for (name, backend, pattern) in [
        ("NativePike", PlanBackend::Nfa, r"(a|ab)(?:c|bc){8,12}"),
        ("NativeOnePass", PlanBackend::OnePass, r"([ab]{20})(z?)\z"),
        ("NativeLazy", PlanBackend::LazyDfa, r"[ab]+c"),
    ] {
        let source = crate::RegexBuilder::new(name, pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .force_backend(backend)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(source.contains("match state"), "{backend:?}");
        if backend == PlanBackend::Nfa {
            assert!(source.contains("closed_indices"));
            assert!(
                source.contains("previous < closed_len")
                    || source.contains("previous < closed_states . len ()")
            );
            assert!(!source.contains("closed_states [i] == state"));
        }
        for forbidden in [
            "PikeTables",
            "OnePassTables",
            "LazyDirTables",
            "static TAGS",
            "static ARG_",
            "decode_u32s",
            "pike_find",
            "onepass_find",
        ] {
            assert!(!source.contains(forbidden), "{backend:?}: {forbidden}");
        }
    }
}

fn heldout_capitalized_count_bodies(pattern: &str, unicode: bool, bytes: bool) -> Vec<String> {
    let emitted = crate::RegexBuilder::new("HeldoutCapitalized", pattern)
        .dialect(crate::dialect::Dialect::Rust)
        .unicode(unicode)
        .bytes(bytes)
        .build()
        .expect("test fixture must compile or produce the expected match")
        .to_string();
    assert!(emitted.contains("impl_regex !"), "missing public wrapper");
    emitted
        .split("pub fn count (")
        .skip(1)
        .map(|function| {
            let start = function.find('{').expect("Count function body");
            let mut depth = 0;
            for (offset, ch) in function[start..].char_indices() {
                match ch {
                    '{' => depth += 1,
                    '}' => {
                        depth -= 1;
                        if depth == 0 {
                            return function[start..=start + offset].to_owned();
                        }
                    }
                    _ => {}
                }
            }
            panic!("unterminated Count function: {function}");
        })
        .collect()
}

#[test]
fn heldout_capitalized_unicode_actual_count_admits_derived_whitespace() {
    for pattern in [
        r"(?:[A-Z][a-z]+\s*){1,2}",
        r"(?:[A-Z][a-z]+\s*){2,10}",
        r"(?:[A-Z][a-z]+\s*){10,100}",
        r"((([A-Z])([a-z]+)(\s*)){2,10})",
        r"(?:[A-Z][a-z]+[\t-\r \u{a0}]*){2,10}",
    ] {
        let bodies = heldout_capitalized_count_bodies(pattern, true, false);
        assert!(
            bodies
                .iter()
                .any(|body| body.contains("count_capitalized_token_sequences_with_whitespace")),
            "actual Count did not select Unicode helper: {pattern}: {bodies:?}"
        );
    }
}

#[test]
fn heldout_capitalized_actual_count_preserves_ascii_wrapper() {
    for (pattern, unicode) in [
        (r"(?:[A-Z][a-z]+\s*){2,10}", false),
        (r"(?-u:(?:[A-Z][a-z]+\s*){2,10})", true),
        (r"(?:[A-Z][a-z]+[\t-\r ]*){2,10}", true),
    ] {
        let bodies = heldout_capitalized_count_bodies(pattern, unicode, false);
        assert!(
            bodies
                .iter()
                .any(|body| body.contains("count_capitalized_token_sequences (")),
            "actual Count lost ASCII wrapper: {pattern}: {bodies:?}"
        );
        assert!(
            bodies
                .iter()
                .all(|body| !body.contains("count_capitalized_token_sequences_with_whitespace"))
        );
    }
}

#[test]
fn heldout_capitalized_actual_count_declines_incompatible_three_classes() {
    for pattern in [
        r"(?:[B-DX][m-pz]+\s*){2,10}",
        r"(?:[A-Z_][a-z]+\s*){2,10}",
        r"(?:[A-Z][a-z_]+\s*){2,10}",
        r"(?:[\u{391}-\u{393}][a-z]+\s*){2,10}",
        r"(?:[A-Z][\u{3b1}-\u{3b3}]+\s*){2,10}",
        r"(?:[A-C\u{391}][m-p\u{3b1}]+\s*){2,10}",
        r"(?:[A-Z][a-z]+[ \t]*){2,10}",
        r"(?:[A-Z][a-z]+[\u{85}\u{a0}]*){2,10}",
        r"(?:[A-Z][a-z]+\s*){0,2}",
        r"(?:[A-Z][a-z]+\s*){2,10}?",
        r"(?:[A-Z][a-z]+\s+){2,10}",
        r"\s*(?:[A-Z][a-z]+\s*){2,10}\s*",
    ] {
        let bodies = heldout_capitalized_count_bodies(pattern, true, false);
        assert!(
            bodies
                .iter()
                .all(|body| !body.contains("count_capitalized_token_sequences")),
            "incompatible classes/shape selected helper: {pattern}: {bodies:?}"
        );
    }
}

#[test]
fn heldout_capitalized_byte_count_does_not_use_unicode_decoder() {
    let bodies = heldout_capitalized_count_bodies(r"(?:[A-Z][a-z]+\s*){2,10}", false, true);
    assert!(
        bodies
            .iter()
            .all(|body| !body.contains("count_capitalized_token_sequences_with_whitespace")),
        "{bodies:?}"
    );
}

#[test]
fn legion_v2_empty_survivor_fixture_has_the_required_reduced_ast() {
    for pattern in [r"ax|ay|", r"ax+|ay+|"] {
        let analyzed = crate::RegexBuilder::new("EmptyAstProof", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .analyze()
            .expect("valid shared syntax");
        let Node::Alternate(branches) = &analyzed.root else {
            panic!(
                "fixture must retain a root Alternate: {pattern}: {:?}",
                analyzed.root
            );
        };
        assert!(branches.iter().any(|node| matches!(node, Node::Empty)));
        let required: Vec<_> = branches
            .iter()
            .filter(|node| !matches!(node, Node::Empty))
            .map(crate::emit::analysis::required_ascii_bytes)
            .collect();
        assert!(!required.is_empty());
        assert!(
            required.iter().all(|bytes| bytes.contains(&b'a')),
            "every surviving nonempty branch must require a: {pattern}: {:?}",
            analyzed.root
        );
    }
}

#[test]
fn legion_v2_line_fixtures_reach_exact_bol_and_eol_ast_nodes() {
    for (pattern, expected) in [
        (r"(?m)^", AnchorKind::Bol),
        (r"(?m)$", AnchorKind::Eol),
        (r"(?mR)^", AnchorKind::BolCrlf),
        (r"(?mR)$", AnchorKind::EolCrlf),
        (r"^", AnchorKind::Beginning),
    ] {
        let analyzed = crate::RegexBuilder::new("LineAstProof", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .analyze()
            .expect("valid shared syntax");
        assert!(
            matches!(&analyzed.root, Node::Anchor(kind) if *kind == expected),
            "{pattern}: {:?}",
            analyzed.root
        );
    }
}

#[test]
fn legion_v2_count_union_proof_preserves_negation_and_counts_one_scalar() {
    let analyzed = crate::RegexBuilder::new("UnionAstProof", r"[^a]|[b-d]")
        .dialect(crate::dialect::Dialect::Rust)
        .analyze()
        .expect("valid shared syntax");
    let class = crate::emit::analysis::single_count_class(&analyzed.root)
        .expect("one-character alternatives admit the Count-only class proof");
    for ch in (0..=127).filter_map(char::from_u32).chain([
        '\u{e9}',
        '\u{301}',
        '\u{4e2d}',
        '\u{1f642}',
        '\u{10ffff}',
    ]) {
        assert_eq!(
            class.contains(ch),
            ch != 'a' || ('b'..='d').contains(&ch),
            "{ch:?}"
        );
    }
}

#[test]
fn legion_v3_distinct_witnesses_have_no_common_required_ascii_byte() {
    let analyzed = crate::RegexBuilder::new("DistinctAstProof", r"a[0-9]+|b[0-9]+|")
        .dialect(crate::dialect::Dialect::Rust)
        .analyze()
        .expect("valid shared syntax");
    let Node::Alternate(branches) = &analyzed.root else {
        panic!("expected root Alternate: {:?}", analyzed.root);
    };
    assert!(branches.iter().any(|node| matches!(node, Node::Empty)));
    let required: Vec<_> = branches
        .iter()
        .filter(|node| !matches!(node, Node::Empty))
        .map(crate::emit::analysis::required_ascii_bytes)
        .collect();
    assert_eq!(required.len(), 2);
    assert_eq!(required[0], std::collections::BTreeSet::from([b'a']));
    assert_eq!(required[1], std::collections::BTreeSet::from([b'b']));
    assert!(required[0].is_disjoint(&required[1]));
}

#[test]
fn legion_v3_unicode_and_assertion_branches_do_not_supply_ascii_witnesses() {
    for pattern in [r"ax|\x{1f642}+|", r"ax|\b|"] {
        let analyzed = crate::RegexBuilder::new("UnprovedAstProof", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .analyze()
            .expect("valid shared syntax");
        let Node::Alternate(branches) = &analyzed.root else {
            panic!("expected root Alternate: {pattern}: {:?}", analyzed.root);
        };
        assert!(branches.iter().any(|node| matches!(node, Node::Empty)));
        assert!(
            branches.iter().any(|node| !matches!(node, Node::Empty)
                && crate::emit::analysis::required_ascii_bytes(node).is_empty()),
            "{pattern}: {:?}",
            analyzed.root
        );
    }
}

fn terminal_proof_body(tokens: proc_macro2::TokenStream, name: &str) -> String {
    fn find(tokens: proc_macro2::TokenStream, name: &str) -> Option<String> {
        use proc_macro2::{Delimiter, TokenTree};
        let mut tokens = tokens.into_iter();
        let mut found = None;
        while let Some(token) = tokens.next() {
            match token {
                TokenTree::Ident(ident) if ident == "fn" => {
                    if matches!(tokens.next(), Some(TokenTree::Ident(ident)) if ident == name) {
                        for token in tokens.by_ref() {
                            if let TokenTree::Group(group) = token
                                && group.delimiter() == Delimiter::Brace
                            {
                                found = Some(group.stream().to_string());
                                break;
                            }
                        }
                    }
                }
                TokenTree::Group(group) => {
                    if let Some(body) = find(group.stream(), name) {
                        found = Some(body);
                    }
                }
                _ => {}
            }
        }
        found
    }
    find(tokens, name).unwrap_or_else(|| panic!("missing generated function {name}"))
}

fn public_count_body(source: &str, public_type: &str) -> String {
    public_module_function_body(source, public_type, "count")
}

fn public_module_function_body(source: &str, public_type: &str, function: &str) -> String {
    bound_public_body(source, public_type, Some(function))
}

fn public_module_source(source: &str, public_type: &str) -> String {
    bound_public_body(source, public_type, None)
}

fn direct_item_body(source: &str, kind: &str, name: &str) -> String {
    use proc_macro2::{Delimiter, TokenStream, TokenTree};
    fn ident(token: &TokenTree, name: &str) -> bool {
        matches!(token, TokenTree::Ident(value) if value == name)
    }

    let tokens: Vec<_> = source
        .parse::<TokenStream>()
        .expect("emitted items tokenize")
        .into_iter()
        .collect();
    let matches: Vec<_> = tokens
        .windows(2)
        .enumerate()
        .filter(|(_, pair)| ident(&pair[0], kind) && ident(&pair[1], name))
        .map(|(index, _)| index)
        .collect();
    assert_eq!(matches.len(), 1, "expected one bound {kind} {name}");
    let start = matches[0];
    tokens[start + 2..]
        .iter()
        .take_while(|token| !matches!(token, TokenTree::Punct(mark) if mark.as_char() == ';'))
        .find_map(|token| match token {
            TokenTree::Group(group) if group.delimiter() == Delimiter::Brace => {
                Some(group.stream().to_string())
            }
            _ => None,
        })
        .expect("bound item has a body")
}

fn bound_public_body(source: &str, public_type: &str, function: Option<&str>) -> String {
    use proc_macro2::{TokenStream, TokenTree};
    fn ident(token: &TokenTree, name: &str) -> bool {
        matches!(token, TokenTree::Ident(value) if value == name)
    }

    let tokens: Vec<_> = source
        .parse::<TokenStream>()
        .expect("emitted matcher tokenizes")
        .into_iter()
        .collect();
    let invocations: Vec<Vec<_>> = tokens
        .windows(3)
        .filter_map(|window| match window {
            [name, TokenTree::Punct(mark), TokenTree::Group(group)]
                if ident(name, "impl_regex") && mark.as_char() == '!' =>
            {
                let args: Vec<_> = group.stream().into_iter().collect();
                args.get(2)
                    .is_some_and(|token| ident(token, public_type))
                    .then_some(args)
            }
            _ => None,
        })
        .collect();
    assert_eq!(
        invocations.len(),
        1,
        "expected one public Regex binding for {public_type}"
    );
    let args = &invocations[0];
    assert!(
        [
            "ltr_count",
            "ltr_memo",
            "ltr_span_memo",
            "ltr_operations_count",
            "ltr_span_operations",
            "ltr_prefilter_count",
        ]
        .iter()
        .any(|arm| ident(&args[1], arm)),
        "public implementation must call module::count: {invocation}",
        invocation = args.iter().cloned().collect::<TokenStream>()
    );
    let TokenTree::Ident(module) = &args[4] else {
        panic!("public implementation names its module")
    };
    let module = direct_item_body(source, "mod", &module.to_string());
    match function {
        Some(function) => direct_item_body(&module, "fn", function),
        None => module,
    }
}

fn emitted_count_proof(builder: &crate::RegexBuilder, public_type: &str) -> (String, String) {
    let (tokens, facts) = builder.build_reporting().expect("Count fixture compiles");
    assert_eq!(facts.operations.count().plan, facts.plans.count);
    assert_eq!(facts.plans.count.captures, CapturePlan::Erased);
    let source = tokens.to_string();
    let count = public_count_body(&source, public_type);
    (source, count)
}

#[test]
fn count_body_proof_follows_the_public_module_not_nested_or_unbound_helpers() {
    let source = r"
        mod unused { pub fn count(bytes: &[u8]) -> usize { unused_count(bytes) } }
        mod bound {
            mod long { pub fn count(bytes: &[u8]) -> usize { nested_count(bytes) } }
            pub fn count(bytes: &[u8]) -> usize { selected_count(bytes) }
            mod short { pub fn count(bytes: &[u8]) -> usize { later_count(bytes) } }
        }
        ::regexity::impl_regex!(@ltr_memo Probe, bound, str, true);
        ::regexity::impl_regex!(@ltr_memo Other, unused, str, true);
    ";
    assert_eq!(public_count_body(source, "Probe"), "selected_count (bytes)");
}

#[test]
fn count_callee_proof_follows_the_same_public_module() {
    let source = r"
        mod unused { fn compact_count_spans() { unused_iterator() } }
        mod bound {
            mod nested { fn compact_count_spans() { nested_iterator() } }
            fn count() { compact_count_spans() }
            fn compact_count_spans() { selected_iterator() }
        }
        ::regexity::impl_regex!(@ltr_span_memo Probe, bound, str, true);
    ";
    assert!(public_count_body(source, "Probe").contains("compact_count_spans"));
    assert_eq!(
        public_module_function_body(source, "Probe", "compact_count_spans"),
        "selected_iterator ()"
    );
}

#[test]
#[should_panic(expected = "expected one bound fn compact_count_spans")]
fn count_callee_proof_rejects_an_unbound_helper() {
    public_module_function_body(
        "mod unused { fn compact_count_spans() {} }
         mod bound { fn count() { compact_count_spans() } }
         ::regexity::impl_regex!(@ltr_span_memo Probe, bound, str, true);",
        "Probe",
        "compact_count_spans",
    );
}

#[test]
#[should_panic(expected = "public implementation must call module::count")]
fn count_body_proof_rejects_an_unbound_count_function() {
    public_count_body(
        r"
            mod bound { pub fn count(bytes: &[u8]) -> usize { unused_count(bytes) } }
            ::regexity::impl_regex!(@ltr Probe, bound, str, true);
        ",
        "Probe",
    );
}

#[test]
#[should_panic(expected = "public implementation must call module::count")]
fn count_body_proof_rejects_a_generic_span_counter() {
    public_count_body(
        "mod bound { fn count() {} } ::regexity::impl_regex!(@ltr_span Probe, bound, str, true);",
        "Probe",
    );
}

#[test]
#[should_panic(expected = "expected one public Regex binding")]
fn count_body_proof_rejects_a_missing_public_binding() {
    public_count_body(
        "mod bound { fn count() {} } ::regexity::impl_regex!(@ltr_memo Other, bound, str, true);",
        "Probe",
    );
}

#[test]
#[should_panic(expected = "expected one public Regex binding")]
fn count_body_proof_rejects_duplicate_public_bindings() {
    public_count_body(
        "mod bound { fn count() {} }
         ::regexity::impl_regex!(@ltr_memo Probe, bound, str, true);
         ::regexity::impl_regex!(@ltr_span_memo Probe, bound, str, true);",
        "Probe",
    );
}

#[test]
#[should_panic(expected = "expected one bound mod")]
fn count_body_proof_rejects_a_missing_bound_module() {
    public_count_body(
        "mod other { fn count() {} } ::regexity::impl_regex!(@ltr_memo Probe, absent, str, true);",
        "Probe",
    );
}

#[test]
#[should_panic(expected = "expected one bound mod")]
fn count_body_proof_rejects_duplicate_bound_modules() {
    public_count_body(
        "mod bound { fn count() {} } mod bound { fn count() {} }
         ::regexity::impl_regex!(@ltr_memo Probe, bound, str, true);",
        "Probe",
    );
}

#[test]
#[should_panic(expected = "expected one bound fn count")]
fn count_body_proof_rejects_a_nested_only_counter() {
    public_count_body(
        "mod bound { mod nested { fn count() {} } }
         ::regexity::impl_regex!(@ltr_memo Probe, bound, str, true);",
        "Probe",
    );
}

#[test]
#[should_panic(expected = "expected one bound fn count")]
fn count_body_proof_rejects_duplicate_direct_counters() {
    public_count_body(
        "mod bound { fn count() {} fn count() {} }
         ::regexity::impl_regex!(@ltr_memo Probe, bound, str, true);",
        "Probe",
    );
}

#[test]
#[should_panic(expected = "bound item has a body")]
fn count_body_proof_rejects_a_declaration_before_another_function() {
    public_count_body(
        "mod bound { fn count(); fn decoy() { desired_kernel() } }
         ::regexity::impl_regex!(@ltr_memo Probe, bound, str, true);",
        "Probe",
    );
}

#[test]
#[should_panic(expected = "bound item has a body")]
fn count_body_proof_rejects_an_external_module_before_a_decoy() {
    public_count_body(
        "mod bound; mod decoy { fn count() { desired_kernel() } }
         ::regexity::impl_regex!(@ltr_memo Probe, bound, str, true);",
        "Probe",
    );
}

#[test]
fn terminal_proof_public_count_admits_disjoint_captured_nullable_prefixes() {
    let mut missing_scanners = Vec::new();
    for pattern in [
        r"(\s*)((?:# TAG|# T)(?:: [A-Z][0-9]+)?)",
        r"(\s*?)((?:# T|# TAG)(?:: [A-Z][0-9]+)?)",
        r"(\s{0,3})((?:@TAG|@T)(?:: [A-Z][0-9]+)?)",
    ] {
        let (tokens, facts) = crate::RegexBuilder::new("PrefixProof", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .force_operation_backend(crate::RegexOperation::Count, PlanBackend::Dfa)
            .build_reporting()
            .expect("eligible public Count");
        assert_eq!(facts.operations.count().backends.chosen, PlanBackend::Dfa);
        let count = terminal_proof_body(tokens, "count");
        if !count.contains("find_byte_set") {
            missing_scanners.push((pattern, count.clone()));
        }
        assert!(count.contains("count_f_find_end"), "{pattern}: {count}");
        assert!(count.contains("from = end"), "{pattern}: {count}");
        assert!(!count.contains("run_captures_from"), "{pattern}: {count}");
    }
    assert!(missing_scanners.is_empty(), "{missing_scanners:?}");
}

#[test]
fn terminal_proof_automatic_count_uses_the_structural_prefix_start() {
    let (tokens, facts) = crate::RegexBuilder::new(
        "AutomaticPrefixProof",
        r"(\s*)((?:# [Nn][Oo][Qq][Aa])(?::\s?(([A-Z]+[0-9]+(?:[,\s]+)?)+))?)",
    )
    .dialect(crate::dialect::Dialect::Rust)
    .build_reporting()
    .expect("automatic public Count");
    assert_eq!(facts.operations.count().backends.chosen, PlanBackend::Dfa);
    let count = terminal_proof_body(tokens, "count");
    assert!(
        count.contains("find_byte_set (bytes , from , & [35u8])"),
        "{count}"
    );
    assert!(
        count.contains("count_f_find_end (bytes , from , COUNT_TERMINATOR)"),
        "{count}"
    );
    assert!(!count.contains("count_spans"), "{count}");
}

#[test]
fn terminal_proof_terminal_bound_reaches_the_public_count_loop() {
    for bytes in [false, true] {
        let (tokens, facts) = crate::RegexBuilder::new("CountTailProof", r"([aX]*?)(X)")
            .dialect(crate::dialect::Dialect::Rust)
            .bytes(bytes)
            .force_operation_backend(crate::RegexOperation::Count, PlanBackend::Dfa)
            .build_reporting()
            .expect("terminal Count");
        assert_eq!(facts.operations.count().backends.chosen, PlanBackend::Dfa);
        let count = terminal_proof_body(tokens, "count");
        assert!(
            count.contains("last_byte_from (bytes , 0 , 88u8)"),
            "{count}"
        );
        assert!(count.contains("bytes [..= last]"), "{count}");
        assert!(count.contains("count_f_find_end"), "{count}");
        assert!(
            count.find("bytes [..= last]") < count.find("while"),
            "{count}"
        );
    }
}

#[test]
fn terminal_proof_count_declines_nullable_or_position_dependent_suffix_skip() {
    for pattern in [
        r"(\s*)((?:# TAG)?)",
        r"(\s*)((?:# TAG)\z)",
        r"(\s*)(\b(?:# TAG))",
        r"(\s*)((?:\s+# TAG|# T))",
    ] {
        let tokens = crate::RegexBuilder::new("NoPrefixProof", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .force_operation_backend(crate::RegexOperation::Count, PlanBackend::Dfa)
            .build()
            .expect("regular Count pattern");
        let count = terminal_proof_body(tokens, "count");
        assert!(
            !count.contains("find_byte_set (bytes , from"),
            "{pattern}: {count}"
        );
    }
}

#[test]
fn terminal_proof_tail_cap_is_in_the_actual_dfa_find_body() {
    for pattern in [
        r"[aX]*X",
        r"[aX]*?X",
        r"(?:a|\x{e9}|X)*X",
        r"[a\x00]*\x00",
        r"[a\x7f]*?\x7f",
    ] {
        let tokens = crate::RegexBuilder::new("TailProof", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .force_backend(PlanBackend::Dfa)
            .build()
            .expect("regular DFA pattern");
        let body = terminal_proof_body(tokens, "run_from");
        assert!(body.contains("last_byte_from"), "{pattern}: {body}");
        assert!(body.contains("bytes [..= last]"), "{pattern}: {body}");
        assert!(
            body.find("last_byte_from") < body.find("f_find_end"),
            "{pattern}: {body}"
        );
        assert!(body.contains("from > bytes . len"), "{pattern}: {body}");
    }
}

#[test]
fn terminal_proof_tail_cap_declines_context_and_nonmandatory_ascii_ends() {
    for pattern in [
        r"[aX]*X\z",
        r"\A[aX]*X",
        r"[aX]*X\b",
        r"(?m:^[aX]*X)",
        r"[aX]*X?",
        r"[aX]*\x{e9}",
        r"[aX]*(?:X|Y)",
        r"[aX]*(?i:x)",
    ] {
        let tokens = crate::RegexBuilder::new("NoTailProof", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .force_backend(PlanBackend::Dfa)
            .build()
            .expect("regular DFA pattern");
        let body = terminal_proof_body(tokens, "run_from");
        assert!(!body.contains("bytes [..= last]"), "{pattern}: {body}");
    }
}

#[test]
fn terminal_proof_assertions_and_explicit_cuts_cannot_force_dfa_admission() {
    for pattern in [
        r"(\s*)((?=# TAG)# TAG)",
        r"(\s*)((?<= )# TAG)",
        r"(\s*)((?!BAD)# TAG)",
        r"(\s*)((?># TAG|# T))",
        r"(\s*+)(# TAG)",
        r"(\s*)((# TAG)\3)",
        r"(\s*)(\G# TAG)",
        r"(\s*)(#\KTAG)",
    ] {
        let (tokens, facts) = crate::RegexBuilder::new("UnsafeProof", pattern)
            .dialect(crate::dialect::Dialect::Pcre)
            .force_backend(PlanBackend::Dfa)
            .build_reporting()
            .expect("unsupported engines fall back to a complete matcher");
        assert_ne!(facts.backends.chosen, PlanBackend::Dfa, "{pattern}");
        assert!(
            !tokens.to_string().contains("bytes [..= last]"),
            "{pattern}"
        );
    }
}

#[test]
fn heldout_greedy_chain_analysis_keeps_backtracking_gaps() {
    for pattern in [r".*a.*b", r".*ax.*long_marker", r"(.*)(aba)(.*)(bab)"] {
        let member = crate::RegexBuilder::new("HeldoutChain", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .analyze()
            .expect("chain analysis");
        eprintln!("{pattern} reduced root: {:#?}", member.root);
        assert!(member.ctx.specialized_count, "Count entry enabled");
        assert!(
            !format!("{:?}", member.root).contains("Atomic"),
            "ambiguous greedy gaps must remain backtrackable: {:?}",
            member.root
        );
    }
    for pattern in [
        r"(?s).*q.*seventeen_letters.*uv.*terminal_marker.*",
        r"[^\n]*aba[^\n]*bab[^\n]*",
        r"[\s\S]*aba[\s\S]*bab[\s\S]*",
    ] {
        let member = crate::RegexBuilder::new("HeldoutChain", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .analyze()
            .expect("optional-tail chain analysis");
        eprintln!("{pattern} reduced root: {:#?}", member.root);
        assert!(member.ctx.specialized_count, "Count entry enabled");
    }
}

#[path = "../../../tests/support/selected_count.rs"]
mod selected_count;

#[test]
fn nfa_count_prunes_only_proven_absent_alternatives() {
    let (tokens, facts) = crate::RegexBuilder::new("Selected", r#"(?:\w="[^"]*"|\w=\w|\w)+"#)
        .dfa(false)
        .dialect(crate::dialect::Dialect::Rust)
        .build_reporting()
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(facts.backends.chosen, PlanBackend::Nfa);
    assert_eq!(facts.plans.count.backend, PlanBackend::Span);
    let output = tokens.to_string();
    let count = public_count_body(&output, "Selected");
    assert!(
        count.contains("__regexity_selectedclassrunfallback :: count (bytes)"),
        "{count}"
    );
    let module = public_module_source(&output, "Selected");
    let fallback = direct_item_body(&module, "mod", "__regexity_selectedclassrunfallback");
    let count = direct_item_body(&fallback, "fn", "count");
    let absence = count
        .find("if ! :: regexity :: _private :: contains_byte (bytes , 0 , 61)")
        .expect("test fixture must compile or produce the expected match");
    let pruned = count
        .find("return :: regexity :: _private :: count_class_runs")
        .expect("test fixture must compile or produce the expected match");
    let general = count
        .find("compact_count_spans")
        .expect("test fixture must compile or produce the expected match");
    assert!(absence < pruned && pruned < general, "{count}");
    let iterator = direct_item_body(&fallback, "fn", "compact_count_spans");
    assert!(
        iterator.contains("count_spans (bytes , true , min_len"),
        "{iterator}"
    );
    assert!(
        iterator.contains("compact_find_span (bytes , from)"),
        "{iterator}"
    );
    let span = direct_item_body(&fallback, "fn", "compact_find_span");
    assert!(span.contains("find_class_run"), "{span}");
    assert!(span.contains("starts_with (b\"=\\\"\")"), "{span}");
    assert!(span.contains("starts_with (b\"=\")"), "{span}");
    assert!(span.contains("end = next"), "{span}");
    assert!(!iterator.contains("captures"), "{iterator}");
    assert_eq!(facts.plans.count.captures, CapturePlan::Erased);
    assert_eq!(facts.operations.count().plan, facts.plans.count);
    for pattern in [
        r#"(?:\w="[^"]*"|\w=\w|\w)+"#,
        r"(?:[a-z]:[0-9]|[a-z])+",
        r"(?:[a-z]|[a-z]:[0-9])+",
        r"((?:\w=\w|(\w))+)",
    ] {
        let (tokens, facts) = crate::RegexBuilder::new("Pruned", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .force_backend(PlanBackend::Nfa)
            .build_reporting()
            .expect("test fixture must compile or produce the expected match");
        assert_eq!(facts.backends.chosen, PlanBackend::Nfa);
        assert_eq!(facts.plans.count.backend, PlanBackend::Span);
        let output = tokens.to_string();
        let count = public_count_body(&output, "Pruned");
        assert!(count.contains("contains_byte"), "{pattern}");
        assert!(count.contains("count_class_runs"), "{pattern}");
        assert!(count.contains("compact_count_spans"), "{pattern}");
        assert!(
            count
                .find("contains_byte")
                .expect("test fixture must compile or produce the expected match")
                < count
                    .find("count_class_runs")
                    .expect("test fixture must compile or produce the expected match"),
            "{pattern}: {count}"
        );
        assert!(
            count
                .find("count_class_runs")
                .expect("test fixture must compile or produce the expected match")
                < count
                    .find("compact_count_spans")
                    .expect("test fixture must compile or produce the expected match"),
            "{pattern}: {count}"
        );
        let iterator = public_module_function_body(&output, "Pruned", "compact_count_spans");
        assert!(iterator.contains("count_spans"), "{pattern}: {iterator}");
        assert!(!count.contains("run_from"), "{count}");
        assert!(!iterator.contains("captures"), "{iterator}");
        assert_eq!(facts.plans.count.captures, CapturePlan::Erased);
    }
    for pattern in [
        r"(?:\w=\w|\w)*",
        r"(?:\w=\w|\w)+?",
        r"(?:\w=\w|\w){1,3}",
        r"(?:\w=\w|\w){2,}",
        r"\A(?:\w=\w|\w)+",
        r"(?:\w=\w|\w)+END",
        r"(?:\w=\w|[a-z]|\d+)+",
        r"(?:\w:\w|\w=\w|\w)+",
        r"(?:\w=\w|)+",
    ] {
        let output = crate::RegexBuilder::new("Unpruned", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .force_backend(PlanBackend::Nfa)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(!output.contains("count_class_runs"), "{pattern}");
    }
}

#[test]
fn indexed_count_shortcuts_require_a_shared_first_nonclass_marker() {
    for pattern in [
        r#"(?:\w="[^"]*"|\w=\w|\w)+"#,
        r#"(?:\w|\w="[^"]*"|\w=\w)+"#,
        r"(?:\w=\w|\w)+",
        r"(?:\w=\w|\w=|\w)+",
    ] {
        let builder = crate::RegexBuilder::new("Local", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .force_backend(PlanBackend::Nfa);
        let analyzed = builder
            .analyze()
            .expect("test fixture must compile or produce the expected match");
        let shortcut =
            crate::emit::regex::nfa_class_run_span_shortcut(&analyzed.root, &analyzed.ctx)
                .expect("every alternative leaves the shared class only at '='")
                .to_string();
        assert!(
            shortcut.contains("bytes . get (end) == :: core :: option :: Option :: Some (& 61)"),
            "{pattern}: {shortcut}"
        );
        let (output, count) = emitted_count_proof(&builder, "Local");
        assert!(count.contains("compact_count_spans"), "{count}");
        let iterator = public_module_function_body(&output, "Local", "compact_count_spans");
        let span = public_module_function_body(&output, "Local", "compact_find_span");
        if pattern == r#"(?:\w|\w="[^"]*"|\w=\w)+"# {
            assert!(
                iterator.contains("IndexedSpanShortcut :: Prefix"),
                "{iterator}"
            );
            assert!(iterator.contains(&shortcut), "{iterator}");
            assert!(span.contains("direct_find_span (bytes , from)"), "{span}");
        } else {
            assert!(
                iterator.contains("count_spans (bytes , true , min_len"),
                "{iterator}"
            );
            assert!(
                iterator.contains("compact_find_span (bytes , from)"),
                "{iterator}"
            );
            assert!(span.contains("find_class_run"), "{span}");
            assert!(
                span.contains("starts_with (b\"=\")") || span.contains("starts_with (b\"=\\\"\")"),
                "{span}"
            );
            assert!(span.contains("end = next"), "{span}");
            assert!(span.contains("Some ((start , end))"), "{span}");
            assert!(!span.contains("pike_find_span"), "{span}");
        }
        for body in [&count, &iterator, &span] {
            for forbidden in ["run_from", "captures", "slots"] {
                assert!(!body.contains(forbidden), "{pattern}: {body}");
            }
        }
    }
    for pattern in [
        r"((?:\w=\w|\w)+)",
        r"(?:\w\w=\w|\w)+",
        r"(?:[a-z]=\w|\w)+",
        r"(?:\wa\w|\w)+",
        r"(?:\w:\w|\w=\w|\w)+",
        r"(?:\w?=\w|\w)+",
        r"(?:\w=\w|\w)*",
        r"(?:\w=\w|\w)+?",
        r"(?:\w=\w|\w){1,3}",
        r"(?:\w=\w|\w){2,}",
        r"\A(?:\w=\w|\w)+",
        r"(?:\w=\w|\w)+END",
    ] {
        let builder = crate::RegexBuilder::new("Local", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .force_backend(PlanBackend::Nfa);
        let analyzed = builder
            .analyze()
            .expect("test fixture must compile or produce the expected match");
        assert!(
            crate::emit::regex::nfa_class_run_span_shortcut(&analyzed.root, &analyzed.ctx)
                .is_none(),
            "{pattern}: shared marker shortcut must decline"
        );
        let output = builder
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        let count = public_count_body(&output, "Local");
        assert!(count.contains("compact_count_spans"), "{pattern}: {count}");
        assert!(
            !output.contains("pike_count_spans_indexed_shortcut"),
            "{pattern}"
        );
        assert!(
            !output.contains("pike_count_spans_indexed_prefix_shortcut"),
            "{pattern}"
        );
    }
}

#[test]
fn indexed_prefix_count_is_emitted_for_heldout_nondeterministic_tails() {
    for pattern in [
        r"(?:\w|\w~\w\b)+",
        r"(?:\w~'[^']*'|\w|\w~\w\b)+",
        r"(?:\w~\w\b|\w)+",
    ] {
        let builder = crate::RegexBuilder::new("Heldout", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .force_backend(PlanBackend::Nfa);
        let (output, _) = emitted_count_proof(&builder, "Heldout");
        let iterator = public_module_function_body(&output, "Heldout", "compact_count_spans");
        assert!(
            iterator.contains("IndexedSpanShortcut :: Prefix"),
            "{pattern}: {iterator}"
        );
        let analyzed = builder
            .analyze()
            .expect("test fixture must compile or produce the expected match");
        let shortcut =
            crate::emit::regex::nfa_class_run_span_shortcut(&analyzed.root, &analyzed.ctx)
                .expect("shared excluded marker")
                .to_string();
        assert!(
            shortcut.contains("IndexedSpanShortcut :: Prefix"),
            "{shortcut}"
        );
        assert!(shortcut.contains("prev_char_boundary"), "{shortcut}");
    }
}

#[test]
fn eager_dfa_rejects_terminal_ascii_class_before_span_search() {
    let pattern = r"[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}/part\.[0-9]+$";
    for forced in [false, true] {
        let mut builder =
            crate::RegexBuilder::new("Part", pattern).dialect(crate::dialect::Dialect::Rust);
        if forced {
            builder = builder.force_backend(PlanBackend::Dfa);
        }
        let (tokens, facts) = builder
            .build_reporting()
            .expect("test fixture must compile or produce the expected match");
        assert_eq!(facts.strategy, SearchStrategy::Dfa);
        let output = tokens.to_string();
        let run = public_module_function_body(&output, "Part", "run_from");
        assert!(
            run.find("bytes . len () <")
                .expect("test fixture must compile or produce the expected match")
                < run
                    .find("terminal_byte")
                    .expect("test fixture must compile or produce the expected match"),
            "{run}"
        );
        assert!(
            run.find("terminal_byte . is_ascii")
                .expect("test fixture must compile or produce the expected match")
                < run
                    .find("f_find_end (")
                    .expect("test fixture must compile or produce the expected match"),
            "{run}"
        );
        assert!(run.contains("DfaSpanOutcome :: Found"), "{run}");
        assert!(run.contains("find_start (& r_tables"), "{run}");
        let end = public_module_function_body(&output, "Part", "f_find_end");
        assert!(end.contains("f_walk :: < false , false , false >"), "{end}");
        let walk = public_module_function_body(&output, "Part", "f_walk");
        assert!(walk.contains("f_tables"), "{walk}");
        let tables = public_module_function_body(&output, "Part", "f_tables");
        assert!(tables.contains("trans : & F_TRANS"), "{tables}");
        assert!(tables.contains("eoi_match : & F_EOI"), "{tables}");
    }
    for pattern in [
        r"(?m)[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}/part\.[0-9]+$",
        r"[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}/part\.[0-9]+",
    ] {
        let output = crate::RegexBuilder::new("Part", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .force_backend(PlanBackend::Dfa)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(!output.contains("terminal_byte"), "{pattern}");
    }
    let output = crate::RegexBuilder::new("Part", pattern)
        .dialect(crate::dialect::Dialect::Rust)
        .force_backend(PlanBackend::Dfa)
        .heuristics(false)
        .build()
        .expect("test fixture must compile or produce the expected match")
        .to_string();
    assert!(!output.contains("terminal_byte"));
}

#[test]
fn shared_span_count_rejects_end_suffix_before_scanning_required_alternatives() {
    let pattern = r"-CPT-([a-z0-9]+)-\d+M-(adamw|muon)-lr([0-9._eE+\-]+?)(?:-exp-muonlr([0-9._eE+\-]+))?-eval\.json$";
    let (tokens, facts) = crate::RegexBuilder::new("Checkpoint", pattern)
        .dialect(crate::dialect::Dialect::Rust)
        .build_reporting()
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(facts.plans.count.backend, PlanBackend::Span);
    let count = selected_count::body(tokens, "Checkpoint");
    let suffix = count
        .find("let literal_end")
        .expect("test fixture must compile or produce the expected match");
    let scan = count
        .find("REQUIRED_LITERAL")
        .expect("test fixture must compile or produce the expected match");
    let span = count
        .find("spanonly :: count")
        .expect("test fixture must compile or produce the expected match");
    assert!(suffix < scan && scan < span, "{count}");
}

#[test]
fn reverse_inner_fixed_scanner_filters_literals_by_their_seed_byte() {
    let pattern = r"(?:^|[^A-Za-z0-9])(?:AKIA[A-Z0-9]{16}|ASIA[A-Z0-9]{16}|ghp_[A-Za-z0-9]{36}|github_pat_[A-Za-z0-9_]{40,60}|xoxb-[0-9]{10,13}-[0-9]{10,13}-[A-Za-z0-9]{24}|AIza[0-9A-Za-z_-]{35}|sk_live_[0-9A-Za-z]{24}|SG\.[A-Za-z0-9_-]{22}\.[A-Za-z0-9_-]{43})";
    let (tokens, facts) = crate::RegexBuilder::new("Credential", pattern)
        .build_reporting()
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(facts.strategy, SearchStrategy::ReverseInnerSet);
    let output = tokens.to_string();
    assert!(output.contains("FixedByteSetScanner"));
    for byte in [b'K', b'S', b'_', b'x', b'z', b'.'] {
        assert!(output.contains(&format!("bytes [hit] == {byte}")), "{byte}");
    }
}

#[test]
fn prefix_gap_marker_count_requires_exact_prefix_and_backtrackable_gap() {
    for pattern in [
        r"^https?://(?:www\.)?gitlab\.com/.*/blob/.*",
        r"^abx?://(?:pre\.)?example\.test/[^#]*/item/[^#]*",
        r"^(http)(s)?://(www\.)?(gitlab\.com/)(.*?)(/blob/)(.*?)",
    ] {
        let (tokens, facts) = crate::RegexBuilder::new("Url", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .build_reporting()
            .expect("test fixture must compile or produce the expected match");
        let output = tokens.to_string();
        let count = public_count_body(&output, "Url");
        assert!(
            count.contains("anchored_prefix_gap_marker_match"),
            "{pattern}"
        );
        assert!(output.contains("bytes [at ..] . starts_with"), "{pattern}");
        assert!(!count.contains("count_spans"), "{pattern}");
        assert!(!count.contains("run_from"), "{pattern}");
        assert_eq!(
            chosen_complexity(&facts.operations.count().backends),
            ComplexityBound::LinearBytes
        );
    }
    for pattern in [
        r"^https?://(?:www\.)?gitlab\.com/.*+/blob/.*",
        r"^https?://(?:www\.)?gitlab\.com/.*/blob/.+",
        r"^https?://(?:www\.)?gitlab\.com/.*/blob/.*$",
        r"^https?://(?:www\.)?gitlab\.com/.*/blob/.*x",
        r"(?m)^https?://(?:www\.)?gitlab\.com/.*/blob/.*",
        r"^ab?+bc/[^#]*/item/[^#]*",
        r"^(?>ab|abc)/[^#]*/item/[^#]*",
        r"^abc/[^#]*/it#em/[^#]*",
        r"^abc/[^#]{0,4}/item/[^#]*",
    ] {
        let output = crate::RegexBuilder::new("Url", pattern)
            .dialect(crate::dialect::Dialect::Pcre)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(
            !output.contains("anchored_prefix_gap_marker_match"),
            "{pattern}"
        );
    }
    let pattern = r"^https?://(?:www\.)?gitlab\.com/.*/blob/.*";
    for (heuristics, bytes) in [(false, false), (true, true)] {
        let output = crate::RegexBuilder::new("Url", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .heuristics(heuristics)
            .bytes(bytes)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(!output.contains("anchored_prefix_gap_marker_match"));
    }
    for backend in [PlanBackend::Nfa, PlanBackend::Dfa, PlanBackend::Cps] {
        let output = crate::RegexBuilder::new("Url", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .force_operation_backend(crate::RegexOperation::Count, backend)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(!output.contains("anchored_prefix_gap_marker_match"));
    }
}

#[test]
fn identifier_list_count_requires_unique_identifier_and_spacing_boundaries() {
    for pattern in [
        r"^(?:[(]\s*)?[a-zA-Z_]\w*(?:\s*,\s*[a-zA-Z_]\w*)*(?:\s*[)])?$",
        r"^(?:\[[ \t]*)?[a-c_][a-c0-9_]*(?:[ \t]*;[ \t]*[a-c_][a-c0-9_]*)*(?:[ \t]*\])?$",
        r"^([(]\s*)?([a-zA-Z_])(\w*)(\s*,\s*[a-zA-Z_]\w*)*(\s*[)])?$",
        r"^(\[[ \t]*)?([a-c_])([a-c0-9_]*)([ \t]*;[ \t]*[a-c_][a-c0-9_]*)*([ \t]*\])?$",
    ] {
        let (tokens, facts) = crate::RegexBuilder::new("Identifiers", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .build_reporting()
            .expect("test fixture must compile or produce the expected match");
        let output = tokens.to_string();
        let count = public_count_body(&output, "Identifiers");
        assert!(
            count.contains("anchored_identifier_list_match"),
            "{pattern}"
        );
        assert!(
            output.contains("anchored_identifier_list_vector_match"),
            "{pattern}"
        );
        assert!(output.contains("find_complement"), "{pattern}");
        assert!(
            output.contains("bytes . len () >= 256 && bytes [1] == bytes [2]"),
            "{pattern}"
        );
        assert!(!count.contains("run_from"), "{pattern}");
        assert!(!count.contains("run_span_from"), "{pattern}");
        assert_eq!(
            chosen_complexity(&facts.operations.count().backends),
            ComplexityBound::LinearBytes
        );
    }
    for pattern in [
        r"^(?:[(]\s*?)?[a-zA-Z_]\w*?(?:\s*?,\s*?[a-zA-Z_]\w*?)*(?:\s*?[)])?$",
        r"^(?:[(]\s*)?[a-zA-Z_][\w,]*(?:\s*,\s*[a-zA-Z_][\w,]*)*(?:\s*[)])?$",
        r"^(?:[(][ a]*)?[a-zA-Z_]\w*(?:[ a]*,[ a]*[a-zA-Z_]\w*)*(?:[ a]*[)])?$",
        r"^(?:[(]\s*)?[a-zA-Z_]\w*(?:\s*,\s*[a-z]\w*)*(?:\s*[)])?$",
        r"^(?:[(]\s*)?[a-zA-Z_]\w*(?:\s*,\s*[a-zA-Z_]\d*)*(?:\s*[)])?$",
        r"^(?:[(]\s*)?[a-zA-Z_]\w{0,4}(?:\s*,\s*[a-zA-Z_]\w{0,4})*(?:\s*[)])?$",
        r"^(?:[(]\s*)?[a-zA-Z_]\w*(?:\s*,\s*[a-zA-Z_]\w*){0,4}(?:\s*[)])?$",
        r"^(?:[(]\s*)?[é界]\w*(?:\s*,\s*[é界]\w*)*(?:\s*[)])?$",
        r"(?m)^(?:[(]\s*)?[a-zA-Z_]\w*(?:\s*,\s*[a-zA-Z_]\w*)*(?:\s*[)])?$",
        r"^(?:[(]\s*)?[a-zA-Z_]\w*(?:\s*,\s*[a-zA-Z_]\w*)*(?:\s*[)])?\Z",
        r"^(?>(?:[(]\s*)?[a-zA-Z_]\w*)(?:\s*,\s*[a-zA-Z_]\w*)*(?:\s*[)])?$",
    ] {
        let output = crate::RegexBuilder::new("Identifiers", pattern)
            .dialect(crate::dialect::Dialect::Pcre)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(
            !output.contains("anchored_identifier_list_match"),
            "{pattern}"
        );
    }
    let pattern = r"^(?:[(]\s*)?[a-zA-Z_]\w*(?:\s*,\s*[a-zA-Z_]\w*)*(?:\s*[)])?$";
    for (heuristics, bytes) in [(false, false), (true, true)] {
        let output = crate::RegexBuilder::new("Identifiers", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .heuristics(heuristics)
            .bytes(bytes)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(!output.contains("anchored_identifier_list_match"));
    }
    for backend in [PlanBackend::Nfa, PlanBackend::Dfa, PlanBackend::Cps] {
        let output = crate::RegexBuilder::new("Identifiers", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .force_operation_backend(crate::RegexOperation::Count, backend)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(!output.contains("anchored_identifier_list_match"));
    }
}

#[test]
fn anchored_path_fields_require_unique_splits_and_exact_endings() {
    for pattern in [
        r"^([-.\w]+)/([-.\w]+)/([^@]+\.ya?ml)@(.+)$",
        r"^([a-c0-9_]+)/([a-c0-9_]+)/([^#]+\.to?m)#([^\n]+)$",
        r"^(\w+?)/(\w+?)/([^@]+?\.ya??ml)@(.+?)$",
        r"^([a-c]+)/([a-c]+)/([a-c]+)/([^#]+(\.tom|\.cfg))#([^#]+)$",
    ] {
        let (tokens, facts) = crate::RegexBuilder::new("Fields", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .build_reporting()
            .expect("test fixture must compile or produce the expected match");
        let output = tokens.to_string();
        let count = output
            .rsplit_once("pub fn count")
            .expect("test fixture must compile or produce the expected match")
            .1;
        assert!(count.contains("anchored_path_fields_match"), "{pattern}");
        assert!(
            output.contains("anchored_path_field_vector_skip"),
            "{pattern}"
        );
        assert!(output.contains("FIELD_SCANNER"), "{pattern}");
        assert!(output.contains("find_complement"), "{pattern}");
        assert!(
            output.contains("at - start == 32 && bytes . len () - at >= 224"),
            "{pattern}"
        );
        assert!(!count.contains("run_from"), "{pattern}");
        assert!(!count.contains("run_span_from"), "{pattern}");
        assert_eq!(
            chosen_complexity(&facts.operations.count().backends),
            ComplexityBound::LinearBytes
        );
    }
    for pattern in [
        r"^([\w/]+)/([\w/]+)/([^@]+\.yaml)@(.+)$",
        r"^(\w+)/([a-z]+)/([^@]+\.yaml)@(.+)$",
        r"^(\w+):(\w+)/([^@]+\.yaml)@(.+)$",
        r"^(\w{1,4})/(\w{1,4})/([^@]+\.yaml)@(.+)$",
        r"^(\w+)/(\w+)/([^@]*\.yaml)@(.+)$",
        r"^(\w+)/(\w+)/([^@]++\.yaml)@(.+)$",
        r"^(\w+)/(\w+)/([^#]+\.yaml)@(.+)$",
        r"^(\w+)/(\w+)/([^@]+\.y.*ml)@(.+)$",
        r"^(\w+)/(\w+)/([^@]+\.ya?+aml)@(.+)$",
        r"^(\w+)/(\w+)/([^@]+\.yaml)@(.+)\Z",
        r"(?m)^(\w+)/(\w+)/([^@]+\.yaml)@(.+)$",
        r"^(?>(\w+)/(\w+))/([^@]+\.yaml)@(.+)$",
    ] {
        let output = crate::RegexBuilder::new("Fields", pattern)
            .dialect(crate::dialect::Dialect::Pcre)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(!output.contains("anchored_path_fields_match"), "{pattern}");
    }
    let pattern = r"^(\w+)/(\w+)/([^@]+\.yaml)@(.+)$";
    for (heuristics, bytes) in [(false, false), (true, true)] {
        let output = crate::RegexBuilder::new("Fields", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .heuristics(heuristics)
            .bytes(bytes)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(!output.contains("anchored_path_fields_match"));
    }
    for backend in [PlanBackend::Nfa, PlanBackend::Dfa, PlanBackend::Cps] {
        let output = crate::RegexBuilder::new("Fields", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .force_operation_backend(crate::RegexOperation::Count, backend)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(!output.contains("anchored_path_fields_match"));
    }
}

#[test]
fn headed_segments_count_requires_disjoint_identical_segments() {
    for pattern in [
        r"\A((::)?[a-z]\w*)(::[a-z]\w*)*\z",
        r"^((/)?[A-C][A-C0-9_]*)(/[A-C][A-C0-9_]*)*$",
        r"^((::)??[a-z]\w*?)(::[a-z]\w*?)*?$",
        r"^([a-z]\w*)(::[a-z]\w*)*$",
    ] {
        let (tokens, facts) = crate::RegexBuilder::new("Segments", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .build_reporting()
            .expect("test fixture must compile or produce the expected match");
        let output = tokens.to_string();
        let count = output
            .rsplit_once("pub fn count")
            .expect("test fixture must compile or produce the expected match")
            .1;
        assert!(
            count.contains("anchored_headed_segments_match"),
            "{pattern}"
        );
        assert!(!count.contains("run_from"), "{pattern}");
        assert!(!count.contains("run_span_from"), "{pattern}");
        assert!(!count.contains("REQUIRED_LITERAL"), "{pattern}");
        assert_eq!(
            chosen_complexity(&facts.operations.count().backends),
            ComplexityBound::LinearBytes
        );
    }
    for pattern in [
        r"^((::)?[a-z][\w:]*)(::[a-z][\w:]*)*$",
        r"^((::)?[a-z]\w*)(::[A-Z]\w*)*$",
        r"^((::)?[a-z]\w*)(::[a-z]\d*)*$",
        r"^((::)?[a-z]\w{0,4})(::[a-z]\w{0,4})*$",
        r"^((::)?[a-z]\w*)(::[a-z]\w*){0,4}$",
        r"^((--)?[a-z]\w*)(::[a-z]\w*)*$",
        r"(?m)^((::)?[a-z]\w*)(::[a-z]\w*)*$",
        r"^((::)?[a-z]\w*)(::[a-z]\w*)*\Z",
        r"^(?>((::)?[a-z]\w*))(::[a-z]\w*)*$",
        r"^((::)?[a-z]\w*)(?>(::[a-z]\w*))*$",
        r"^((::)?[é界]\w*)(::[é界]\w*)*$",
    ] {
        let output = crate::RegexBuilder::new("Segments", pattern)
            .dialect(crate::dialect::Dialect::Pcre)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(
            !output.contains("anchored_headed_segments_match"),
            "{pattern}"
        );
    }
    let pattern = r"\A((::)?[a-z]\w*)(::[a-z]\w*)*\z";
    for (heuristics, bytes, rtl) in [
        (false, false, false),
        (true, true, false),
        (true, false, true),
    ] {
        let result = crate::RegexBuilder::new("Segments", pattern)
            .dialect(crate::dialect::Dialect::DotNet)
            .heuristics(heuristics)
            .bytes(bytes)
            .right_to_left(rtl)
            .build();
        match result {
            Ok(output) => assert!(
                !output
                    .to_string()
                    .contains("anchored_headed_segments_match")
            ),
            Err(error) => {
                assert!(rtl, "{error}");
                assert!(error.to_string().contains("right-to-left"), "{error}");
            }
        }
    }
    for backend in [PlanBackend::Nfa, PlanBackend::Dfa, PlanBackend::Cps] {
        let output = crate::RegexBuilder::new("Segments", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .force_operation_backend(crate::RegexOperation::Count, backend)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(!output.contains("anchored_headed_segments_match"));
    }
}

#[test]
fn anchored_keyword_boundaries_require_unique_prefix_stops() {
    for pattern in [
        r"^\s*(cat|cats|printf)\b",
        r"^[ \t]*(get|put|check)\b",
        r"^\s*?(cat|cats|printf)\b",
        r"(?-u:^[ \t]*(cat|cats|printf)\b)",
    ] {
        let (tokens, facts) = crate::RegexBuilder::new("Fields", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .build_reporting()
            .expect("test fixture must compile or produce the expected match");
        let tokens = tokens.to_string();
        assert!(
            tokens.contains("anchored_keyword_boundary_match"),
            "{pattern}"
        );
        let count = tokens
            .rsplit_once("pub fn count")
            .expect("test fixture must compile or produce the expected match")
            .1;
        assert!(!count.contains("REQUIRED_LITERAL"), "{pattern}");
        assert!(!count.contains("contains_byte"), "{pattern}");
        assert_eq!(
            chosen_complexity(&facts.operations.count().backends),
            ComplexityBound::LinearBytes
        );
    }
    for pattern in [
        r"^\s{0,4}(cat|cats|printf)\b",
        r"^[ c]*(cat|cats|printf)\b",
        r"(?m)^\s*(cat|cats|printf)\b",
        r"^\s*(?>cat|cats|printf)\b",
        r"(?>^\s*(cat|cats|printf)\b)",
        r"^\s*(cat|cats|printf)\B",
    ] {
        let output = crate::RegexBuilder::new("Fields", pattern)
            .dialect(crate::dialect::Dialect::Pcre)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(
            !output.contains("anchored_keyword_boundary_match"),
            "{pattern}"
        );
    }
    let pattern = r"^\s*(cat|cats|printf)\b";
    for (heuristics, bytes) in [(false, false), (true, true)] {
        let output = crate::RegexBuilder::new("Fields", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .heuristics(heuristics)
            .bytes(bytes)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(!output.contains("anchored_keyword_boundary_match"));
    }
    for backend in [PlanBackend::Nfa, PlanBackend::Dfa, PlanBackend::Cps] {
        let output = crate::RegexBuilder::new("Fields", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .force_operation_backend(crate::RegexOperation::Count, backend)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(!output.contains("anchored_keyword_boundary_match"));
    }
}

#[test]
fn decimal_units_require_mergeable_runs_and_disjoint_finite_suffixes() {
    for pattern in [
        r"^(-?(?:\d+)?\.?\d+) *(milliseconds?|msecs?|ms|seconds?|secs?|s|minutes?|mins?|m|hours?|hrs?|h|days?|d|weeks?|w|years?|yrs?|y)?$",
        r"^(~?(?:[0-9]+)?:?[0-9]+)[ \t]*(ticks?|tks?|t|cycles?|cycs?|c)?$",
        r"^(~??[a-c]*?:??[a-c]+?)[ \t]*?(ticks??|t)??$",
        r"\A(~?[a-c]*:?[a-c]++)[ \t]*+(ms|t)?\z",
    ] {
        let dialect = if pattern.contains("++") {
            crate::dialect::Dialect::Pcre
        } else {
            crate::dialect::Dialect::Rust
        };
        let (tokens, facts) = crate::RegexBuilder::new("Fields", pattern)
            .dialect(dialect)
            .build_reporting()
            .expect("test fixture must compile or produce the expected match");
        assert!(
            tokens.to_string().contains("anchored_decimal_unit_match"),
            "{pattern}"
        );
        assert_eq!(
            chosen_complexity(&facts.operations.count().backends),
            ComplexityBound::LinearBytes
        );
    }
    let pattern = r"\A(~?[a-c]*:?[a-c]+)[ \t]*(ticks?|t)?\z";
    let mut excluded = Vec::new();
    for (old, new) in [
        ("[a-c]*", "[a-c]*+"),
        ("[a-c]*", "[a-c]{0,4}"),
        ("[a-c]+", "[a-c]*"),
        ("[a-c]+", "[b-d]+"),
        ("[ \\t]*", "[ a]*"),
        (":?", "a?"),
        ("~?", "a?"),
        ("ticks?", "aicks?"),
        ("(ticks?|t)?", "(ticks?|t)?+"),
        ("(ticks?|t)", "(?>ticks?|t)"),
        ("(~?", "(?>~?"),
        (r"\z", "$"),
    ] {
        excluded.push(pattern.replace(old, new));
    }
    excluded.extend([
        format!("(?m){}", pattern.replace(r"\A", "^").replace(r"\z", "$")),
        format!(
            "(?>{})\\z",
            pattern
                .strip_suffix(r"\z")
                .expect("test fixture must compile or produce the expected match")
        ),
        pattern.replace("[a-c]*", "(?:[a-c]+)?+"),
        pattern.replace("[a-c]*", "(?:[a-c]++)?"),
    ]);
    for pattern in excluded {
        let output = crate::RegexBuilder::new("Fields", &pattern)
            .dialect(crate::dialect::Dialect::Pcre)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(!output.contains("anchored_decimal_unit_match"), "{pattern}");
    }
    for (heuristics, bytes) in [(false, false), (true, true)] {
        let output = crate::RegexBuilder::new("Fields", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .heuristics(heuristics)
            .bytes(bytes)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(!output.contains("anchored_decimal_unit_match"));
    }
    for backend in [PlanBackend::Nfa, PlanBackend::Dfa, PlanBackend::Cps] {
        let output = crate::RegexBuilder::new("Fields", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .force_operation_backend(crate::RegexOperation::Count, backend)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(!output.contains("anchored_decimal_unit_match"));
    }
}

#[test]
fn dotted_assignments_require_disjoint_classes_and_nonempty_segments() {
    for pattern in [
        r"^(\w+)\s*=\s*(\w+(?:\.\w+)+)\s*$",
        r"^([a-z0-9]+)[ \t]*:[ \t]*([a-z0-9]+(?:/[a-z0-9]+)+)[ \t]*$",
        r"^(\w+?)\s*?=\s*?(\w+?(?:\.\w+?)+?)\s*?$",
        r"\A([a-c]++)[ \t]*+=[ \t]*+([a-c]++(?:/[a-c]++)++)[ \t]*+\z",
    ] {
        let dialect = if pattern.contains("++") {
            crate::dialect::Dialect::Pcre
        } else {
            crate::dialect::Dialect::Rust
        };
        let (tokens, facts) = crate::RegexBuilder::new("Fields", pattern)
            .dialect(dialect)
            .build_reporting()
            .expect("test fixture must compile or produce the expected match");
        assert!(
            tokens
                .to_string()
                .contains("anchored_dotted_assignment_match"),
            "{pattern}"
        );
        assert_eq!(
            chosen_complexity(&facts.operations.count().backends),
            ComplexityBound::LinearBytes
        );
    }
    let pattern = r"\A([a-c]+)[ \t]*=[ \t]*([a-c]+(?:/[a-c]+)+)[ \t]*\z";
    for (old, new) in [
        ("[a-c]+", "[a-c]{1,4}"),
        ("[a-c]+", "[a-c]*"),
        ("(?:/[a-c]+)+", "(?:/[a-c]+)*"),
        ("(?:/[a-c]+)+", "(?:/[a-c]+){1,4}"),
        ("(?:/[a-c]+)", "(?:/[b-d]+)"),
        ("[ \\t]*", "[ a]*"),
        ("/", "a"),
        ("=", "a"),
        ("([a-c]+", "(?>[a-c]+"),
        (r"\z", "$"),
    ] {
        let excluded = pattern.replace(old, new);
        let output = crate::RegexBuilder::new("Fields", &excluded)
            .dialect(crate::dialect::Dialect::Pcre)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(
            !output.contains("anchored_dotted_assignment_match"),
            "{excluded}"
        );
    }
    for excluded in [
        format!("(?m){}", pattern.replace(r"\A", "^").replace(r"\z", "$")),
        format!(
            "(?>{})\\z",
            pattern
                .strip_suffix(r"\z")
                .expect("test fixture must compile or produce the expected match")
        ),
    ] {
        let output = crate::RegexBuilder::new("Fields", &excluded)
            .dialect(crate::dialect::Dialect::Pcre)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(!output.contains("anchored_dotted_assignment_match"));
    }
    for (heuristics, bytes) in [(false, false), (true, true)] {
        let output = crate::RegexBuilder::new("Fields", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .heuristics(heuristics)
            .bytes(bytes)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(!output.contains("anchored_dotted_assignment_match"));
    }
    for backend in [PlanBackend::Nfa, PlanBackend::Dfa, PlanBackend::Cps] {
        let output = crate::RegexBuilder::new("Fields", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .force_operation_backend(crate::RegexOperation::Count, backend)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(!output.contains("anchored_dotted_assignment_match"));
    }
}

#[test]
fn separated_fields_require_backtrackable_runs_and_absolute_boundaries() {
    for pattern in [
        r"^simple(\w+\d+):(.+):(.+):(.+)$",
        r"^plain([a-z0-9]+[0-9]+);([^\n]+);([^\n]+);([^\n]+)$",
        r"^x([a-c]+?[d-f]+);([^\n]+);([^\n]+)$",
        r"^x([a-c]+?[b-d]+?);([^\n]+?);([^\n]+?)$",
        r"\Ax([a-c]+[b-d]++);([^\n]+);([^\n]++)\z",
    ] {
        let dialect = if pattern.contains("++") {
            crate::dialect::Dialect::Pcre
        } else {
            crate::dialect::Dialect::Rust
        };
        let (tokens, facts) = crate::RegexBuilder::new("Fields", pattern)
            .dialect(dialect)
            .build_reporting()
            .expect("test fixture must compile or produce the expected match");
        assert!(
            tokens
                .to_string()
                .contains("anchored_separated_fields_match"),
            "{pattern}"
        );
        assert_eq!(
            chosen_complexity(&facts.operations.count().backends),
            ComplexityBound::LinearBytes
        );
    }
    for pattern in [
        r"\Ax([a-c]++[b-d]+);([^\n]+);([^\n]+)\z",
        r"\Ax([a-c]{1,4}[b-d]+);([^\n]+);([^\n]+)\z",
        r"\Ax([a-c]*[b-d]+);([^\n]+);([^\n]+)\z",
        r"\Ax([a-c]+[b-d]+);([^\n]++);([^\n]+)\z",
        r"\Ax([a-c]+[b-d]+);([^\n]+);([^\r]+)\z",
        r"\Ax([a-c]+[b-d]+);([^\n]*);([^\n]+)\z",
        r"\Ax([a-c]+[b-d]+);([^\n]+):([^\n]+)\z",
        r"\Ax([a-c;]+[b-d]+);([^\n]+);([^\n]+)\z",
        r"\Ax([a-c]+[b-d]+);([^;]+);([^;]+)\z",
        r"\Ax(?>[a-c]+[b-d]+);([^\n]+);([^\n]+)\z",
        r"\A(?>x([a-c]+[b-d]+);([^\n]+);([^\n]+))\z",
        r"(?m)^x([a-c]+[b-d]+);([^\n]+);([^\n]+)$",
        r"^x([a-c]+[b-d]+);([^\n]+);([^\n]+)$",
    ] {
        let output = crate::RegexBuilder::new("Fields", pattern)
            .dialect(crate::dialect::Dialect::Pcre)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(
            !output.contains("anchored_separated_fields_match"),
            "{pattern}"
        );
    }
    let pattern = r"^simple(\w+\d+):(.+):(.+):(.+)$";
    for (heuristics, bytes) in [(false, false), (true, true)] {
        let output = crate::RegexBuilder::new("Fields", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .heuristics(heuristics)
            .bytes(bytes)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(!output.contains("anchored_separated_fields_match"));
    }
    for backend in [PlanBackend::Nfa, PlanBackend::Dfa, PlanBackend::Cps] {
        let output = crate::RegexBuilder::new("Fields", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .force_operation_backend(crate::RegexOperation::Count, backend)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(!output.contains("anchored_separated_fields_match"));
    }
}

#[test]
fn decimal_fields_require_disjoint_boundaries_and_mergeable_runs() {
    for pattern in [
        r"^\s*(\d*\.?\d+)\s*,\s*(\d*\.?\d+)%\s*,\s*(\d*\.?\d+)%\s*(?:,\s*(\d*\.?\d+)\s*)?$",
        r"^[ \t]*([0-9]*:?[0-9]+)[ \t]*;[ \t]*([0-9]*:?[0-9]+)![ \t]*$",
        r"^[ \t]*([a-c]*:?[a-c]+)[ \t]*;[ \t]*([a-c]*:?[a-c]+)![ \t]*$",
        r"^\s*?(\d*?\.??\d+?)\s*?,\s*?(\d*?\.??\d+?)\s*?$",
        r"^\s*(\d*\.?\d++)\s*,\s*(\d*\.?\d++)\s*\z",
    ] {
        let dialect = if pattern.contains("++") {
            crate::dialect::Dialect::Pcre
        } else {
            crate::dialect::Dialect::Rust
        };
        let (tokens, facts) = crate::RegexBuilder::new("Fields", pattern)
            .dialect(dialect)
            .build_reporting()
            .expect("test fixture must compile or produce the expected match");
        assert!(
            tokens.to_string().contains("anchored_decimal_fields_match"),
            "{pattern}"
        );
        assert_eq!(
            chosen_complexity(&facts.operations.count().backends),
            ComplexityBound::LinearBytes
        );
    }
    let pattern = r"^[ \t]*([0-9]*:?[0-9]+)[ \t]*;[ \t]*([0-9]*:?[0-9]+)![ \t]*\z";
    let mut excluded = Vec::new();
    for (old, new) in [
        ("[0-9]*", "[0-9]*+"),
        ("[0-9]*", "[0-9]{0,4}"),
        ("[0-9]*", "[0-9]+"),
        ("[0-9]+", "[0-9]*"),
        ("[0-9]+", "[1-9]+"),
        (":?", "1?"),
        ("[ \\t]*", "[ 1]*"),
        (";[", "1["),
        (")![", ")1["),
        (":?", ":*"),
        ("([0-9]*", "((?>[0-9]*)"),
        (r"\z", "$"),
    ] {
        excluded.push(pattern.replace(old, new));
    }
    excluded.extend([
        format!("(?m){}", pattern.replace(r"\z", "$")),
        format!(
            "(?>{})\\z",
            pattern
                .strip_suffix(r"\z")
                .expect("test fixture must compile or produce the expected match")
        ),
        pattern.replace("([0-9]*:?[0-9]+)", "(?>[0-9]*:?[0-9]+)"),
    ]);
    for pattern in excluded {
        let output = crate::RegexBuilder::new("Fields", &pattern)
            .dialect(crate::dialect::Dialect::Pcre)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(
            !output.contains("anchored_decimal_fields_match"),
            "{pattern}"
        );
    }
    for (heuristics, bytes) in [(false, false), (true, true)] {
        let output = crate::RegexBuilder::new("Fields", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .heuristics(heuristics)
            .bytes(bytes)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(!output.contains("anchored_decimal_fields_match"));
    }
    for backend in [PlanBackend::Nfa, PlanBackend::Dfa, PlanBackend::Cps] {
        let output = crate::RegexBuilder::new("Fields", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .force_operation_backend(crate::RegexOperation::Count, backend)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(!output.contains("anchored_decimal_fields_match"));
    }
}

#[test]
fn anchored_keyword_fields_require_backtrackable_bodies() {
    for pattern in [
        r"^\s*(at|in)\s.+(:\d+)",
        r"^[ \t]*(on|by)[ \t][^\n]+(;[0-9]+)",
        r"^(\s*?)(at|in)(\s)(.+?)(:\d+?)",
        r"^\s*(at|in)\s.+(:\d++)",
    ] {
        let dialect = if pattern.contains("++") {
            crate::dialect::Dialect::Pcre
        } else {
            crate::dialect::Dialect::Rust
        };
        let (tokens, facts) = crate::RegexBuilder::new("Field", pattern)
            .dialect(dialect)
            .build_reporting()
            .expect("test fixture must compile or produce the expected match");
        assert!(
            tokens.to_string().contains("anchored_keyword_field"),
            "{pattern}"
        );
        assert_eq!(
            chosen_complexity(&facts.operations.count().backends),
            ComplexityBound::LinearBytes
        );
    }
    for pattern in [
        r"^\s*(at|in)\s.{1,4}(:\d+)",
        r"^\s*(at|in)\s.*(:\d+)",
        r"^\s*(at|in)\s.+(:\d*)",
        r"^\s*(at|in)\s.+(:\d{1,4})",
        r"^[ ai]*(at|in)\s.+(:\d+)",
        r"(?m)^\s*(at|in)\s.+(:\d+)",
        r"(?i)^\s*(at|in)\s.+(:\d+)",
        r"^\s*(at|in)\s.++(:\d+)",
        r"^\s*(at|in)\s(?>.+?)(:\d+)",
        r"^\s*(at|in)\s.+(?>:\d+)",
        r"(?>^\s*(at|in)\s.+(:\d+))",
        r"^\s*(at|in)\s.+(:\d+)$",
    ] {
        let output = crate::RegexBuilder::new("Field", pattern)
            .dialect(crate::dialect::Dialect::Pcre)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(!output.contains("anchored_keyword_field"), "{pattern}");
    }
    for (heuristics, bytes) in [(false, false), (true, true)] {
        let output = crate::RegexBuilder::new("Field", r"^\s*(at|in)\s.+(:\d+)")
            .dialect(crate::dialect::Dialect::Rust)
            .heuristics(heuristics)
            .bytes(bytes)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(!output.contains("anchored_keyword_field"));
    }
    for backend in [PlanBackend::Nfa, PlanBackend::Dfa, PlanBackend::Cps] {
        let output = crate::RegexBuilder::new("Field", r"^\s*(at|in)\s.+(:\d+)")
            .dialect(crate::dialect::Dialect::Rust)
            .force_operation_backend(crate::RegexOperation::Count, backend)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(!output.contains("anchored_keyword_field"));
    }
}

fn assert_fixed_end_reverse_module(
    source: &str,
    public_type: &str,
    entry: &str,
    reverse_module: &str,
) {
    let scope = suffix_count_scope(source, public_type);
    let body = direct_item_body(&scope, "fn", entry);
    assert!(
        body.contains(&format!("{reverse_module} :: is_match (bytes)")),
        "{body}"
    );
    let reverse = direct_item_body(&body, "mod", reverse_module);
    assert_fixed_end_reverse_body(&reverse);
}

fn assert_fixed_end_reverse_body(reverse: &str) {
    let entry = direct_item_body(reverse, "fn", "is_match");
    assert!(entry.contains("let len = bytes . len ()"), "{entry}");
    assert!(entry.contains("let from = 0"), "{entry}");
    assert!(entry.contains("find_start (bytes , len , from)"), "{entry}");
    let find = direct_item_body(reverse, "fn", "find_start");
    assert!(find.contains("dfa_find_any_start (& r_tables ()"), "{find}");
    let tables = direct_item_body(reverse, "fn", "r_tables");
    assert!(tables.contains("quit_non_ascii : false"), "{tables}");
    for function in [&entry, &find] {
        for forbidden in ["count_spans", "run_from", "caps", "find_end"] {
            assert!(!function.contains(forbidden), "{function}");
        }
    }
}

fn suffix_count_scope(source: &str, public_type: &str) -> String {
    let scope = public_module_source(source, public_type);
    let count = direct_item_body(&scope, "fn", "count");
    let companion_name = format!("__regexity_{}spanonly", public_type.to_lowercase());
    if count.contains(&format!("{companion_name} :: count (bytes)")) {
        let companion = direct_item_body(&scope, "mod", &companion_name);
        assert_eq!(
            direct_item_body(&companion, "fn", "count"),
            format!("self :: {companion_name} :: count (bytes)")
        );
        let erased = direct_item_body(&companion, "mod", &companion_name);
        assert!(erased.contains("NCAPS : usize = 1 ;"), "{erased}");
        erased
    } else {
        scope
    }
}

fn assert_suffix_boolean_count(scope: &str, entry: &str) {
    let count = direct_item_body(scope, "fn", "count");
    let call = format!("usize :: from ({entry} (bytes))");
    assert_eq!(count.matches(&call).count(), 1, "{count}");
    let validation = count
        .find(&call)
        .expect("test fixture must compile or produce the expected match");
    for guard in [
        "bytes . last ()",
        "contains_byte (bytes",
        "REQUIRED_LITERAL",
        "required_found",
    ] {
        if let Some(at) = count.rfind(guard) {
            assert!(at < validation, "{count}");
        }
    }
    for forbidden in ["count_spans", "run_from", "let mut caps"] {
        assert!(!count.contains(forbidden), "{count}");
    }
}

#[test]
fn segmented_suffixes_require_disjoint_unbounded_segments() {
    let pattern = r"[-_]v?\d+(\.\d+)*(-[a-zA-Z0-9]+(\.\d+)?)?$";
    for admitted in [
        pattern,
        r"[!~]r?[0-9]+(/[0-9]+)*(#[a-zA-Z0-9]+(/[0-9]+)?)?$",
        r"([-_])(v??)(\d+?)(\.\d+?)*?(-[a-zA-Z0-9]+?(\.\d+?)??)??$",
        r"[-_]v?\d++(\.\d++)*(-[a-zA-Z0-9]++(\.\d++)?)?\z",
    ] {
        let dialect = if admitted.contains("++") {
            crate::dialect::Dialect::Pcre
        } else {
            crate::dialect::Dialect::Rust
        };
        let builder = crate::RegexBuilder::new("Segments", admitted).dialect(dialect);
        let analyzed = builder
            .analyze()
            .expect("test fixture must compile or produce the expected match");
        assert!(crate::reduce::min_length(&analyzed.root) > 0, "{admitted}");
        let (tokens, facts) = builder
            .build_reporting()
            .expect("test fixture must compile or produce the expected match");
        let source = tokens.to_string();
        let count = public_count_body(&source, "Segments");
        let hybrid = count.contains("usize :: from (segmented_suffix_hybrid (bytes))");
        if hybrid {
            assert_fixed_end_reverse_module(
                &source,
                "Segments",
                "segmented_suffix_hybrid",
                "__segmented_suffix_reverse",
            );
            let entry = public_module_function_body(&source, "Segments", "segmented_suffix_hybrid");
            assert!(entry.contains("bytes . len () < 1024"), "{entry}");
            assert!(
                entry.contains("bytes [bytes . len () - 1] >= 0x80"),
                "{entry}"
            );
            assert!(entry.contains("segmented_suffix_match (bytes)"), "{entry}");
            assert!(
                entry
                    .find("if bytes . len () < 1024")
                    .expect("test fixture must compile or produce the expected match")
                    < entry
                        .find("bytes [bytes . len () - 1]")
                        .expect("test fixture must compile or produce the expected match"),
                "{entry}"
            );
            assert_suffix_boolean_count(
                &suffix_count_scope(&source, "Segments"),
                "segmented_suffix_hybrid",
            );
        } else {
            assert!(
                count.contains("usize :: from (segmented_suffix_match (bytes))"),
                "{count}"
            );
            assert_suffix_boolean_count(
                &suffix_count_scope(&source, "Segments"),
                "segmented_suffix_match",
            );
        }
        let fast = public_module_function_body(&source, "Segments", "segmented_suffix_match");
        assert!(
            fast.contains("segmented_suffix_base (bytes , bytes . len ())"),
            "{fast}"
        );
        assert!(
            fast.contains("segmented_suffix_release (bytes , true)"),
            "{fast}"
        );
        assert!(
            fast.contains("segmented_suffix_release (bytes , false)"),
            "{fast}"
        );
        let base = public_module_function_body(&source, "Segments", "segmented_suffix_base");
        let release = public_module_function_body(&source, "Segments", "segmented_suffix_release");
        for body in [&base, &release] {
            assert!(body.contains("while pos > 0"), "{body}");
            assert!(body.contains("pos -= 1"), "{body}");
            assert!(body.contains("pos = previous"), "{body}");
            assert!(!body.contains("run_from"), "{body}");
            assert!(!body.contains("count_spans"), "{body}");
        }
        assert!(
            release.contains("segmented_suffix_base (bytes , pos - 1)"),
            "{release}"
        );
        assert!(!count.contains("count_spans"), "{count}");
        // The portfolio's conservative family bound is separate from the
        // fixed-end/constant-branch linear walk proved above.
        assert_eq!(
            chosen_complexity(&facts.operations.count().backends),
            ComplexityBound::LinearWithRestart {
                max_validation_bytes: None,
                max_candidates: None
            }
        );
    }

    for excluded in [
        r"[-_]v?\d+(\.\d+){0,3}(-[a-zA-Z0-9]+(\.\d+)?)?\z",
        r"[-_]v?\d+(\.\d+)+(-[a-zA-Z0-9]+(\.\d+)?)?\z",
        r"[-_]v?\d+(\.[1-9]+)*(-[a-zA-Z0-9]+(\.\d+)?)?\z",
        r"[-_]v?\d+(\.\d+)*(-[a-zA-Z0-9.]+(\.\d+)?)?\z",
        r"[-_]v?\d{1,4}(\.\d+)*(-[a-zA-Z0-9]+(\.\d+)?)?\z",
        r"[-_]v?\d*(\.\d+)*(-[a-zA-Z0-9]+(\.\d+)?)?\z",
        r"[-_]v?\d+(\.\d+)*(-[a-zA-Z0-9]*(\.\d+)?)?\z",
        r"[-_]v?\d+(\.\d+)*(-[a-zA-Z0-9]+(\.[1-9]+)?)?\z",
        r"[-_]v?\d+(\.\d+)*(-[a-zA-Z0-9]+(\.\d+){0,2})?\z",
        r"[-_]v?\d+(\.\d+)*(-[a-zA-Z0-9]+(/\d+)?)?\z",
        r"[-1]v?\d+(\.\d+)*(-[a-zA-Z0-9]+(\.\d+)?)?\z",
        r"[-v]v?\d+(\.\d+)*(-[a-zA-Z0-9]+(\.\d+)?)?\z",
        r"[-.]v?\d+(\.\d+)*(-[a-zA-Z0-9]+(\.\d+)?)?\z",
        r"[-_]1?\d+(\.\d+)*(-[a-zA-Z0-9]+(\.\d+)?)?\z",
        r"[-_].?\d+(\.\d+)*(-[a-zA-Z0-9]+(\.\d+)?)?\z",
        r"[-_]v?\d+(1\d+)*(-[a-zA-Z0-9]+(1\d+)?)?\z",
        r"[-_]v?\d+(\.\d+)*(-[a-zA-Z0-9-]+(\.\d+)?)?\z",
        r"[-_]v?\d+(\.\d+)*(\.[a-zA-Z0-9]+(\.\d+)?)?\z",
        r"[-_]v?\d+(\.\d+)*(-[a-zA-Z0-9é]+(\.\d+)?)?\z",
        r"[-_]v?\d+(\.\d+)*+(-[a-zA-Z0-9]+(\.\d+)?)?\z",
        r"[-_]v?(?>\d+?)(\.\d+)*(-[a-zA-Z0-9]+(\.\d+)?)?\z",
        r"[-_]v?\d+(\.(?>\d+?))*(-[a-zA-Z0-9]+(\.\d+)?)?\z",
        r"[-_]v?\d+(\.\d+)*(-[a-zA-Z0-9]+(\.(?>\d+?))?)?\z",
        r"(?>[-_]v?\d+(\.\d+)*(-[a-zA-Z0-9]+(\.\d+)?)?)\z",
        r"[-_]v?\d+(\.\d+)*(-[a-zA-Z0-9]+(\.\d+)?)?$",
        r"(?m)[-_]v?\d+(\.\d+)*(-[a-zA-Z0-9]+(\.\d+)?)?$",
        r"(?i)[-_]v?\d+(\.\d+)*(-[a-zA-Z0-9]+(\.\d+)?)?\z",
    ] {
        let output = crate::RegexBuilder::new("Segments", excluded)
            .dialect(crate::dialect::Dialect::Pcre)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(!output.contains("segmented_suffix_match"), "{excluded}");
    }
    for (heuristics, bytes) in [(false, false), (true, true)] {
        let output = crate::RegexBuilder::new("Segments", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .heuristics(heuristics)
            .bytes(bytes)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(!output.contains("segmented_suffix_match"));
    }
    for backend in [PlanBackend::Nfa, PlanBackend::Dfa, PlanBackend::Cps] {
        let output = crate::RegexBuilder::new("Segments", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .force_operation_backend(crate::RegexOperation::Count, backend)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(!output.contains("segmented_suffix_match"));
    }
}

#[test]
fn optional_separator_pairs_require_safe_merged_runs() {
    for pattern in [
        r"[+-]\d+:?\d+$",
        r"[!~][0-9]+/?[0-9]+$",
        r"([+-])(\d+?)(:??)(\d+?)$",
        r"![a-c]+/?[a-c]+$",
        r"[+-]\d+:?\d++\z",
    ] {
        let dialect = if pattern.contains("++") {
            crate::dialect::Dialect::Pcre
        } else {
            crate::dialect::Dialect::Rust
        };
        let builder = crate::RegexBuilder::new("Pair", pattern).dialect(dialect);
        assert!(
            crate::reduce::min_length(
                &builder
                    .analyze()
                    .expect("test fixture must compile or produce the expected match")
                    .root
            ) >= 3
        );
        let (tokens, facts) = builder
            .build_reporting()
            .expect("test fixture must compile or produce the expected match");
        let source = tokens.to_string();
        let scope = suffix_count_scope(&source, "Pair");
        let count = direct_item_body(&scope, "fn", "count");
        if count.contains("optional_separator_pair_hybrid (bytes)") {
            assert_fixed_end_reverse_module(
                &source,
                "Pair",
                "optional_separator_pair_hybrid",
                "__optional_separator_reverse",
            );
            let entry = direct_item_body(&scope, "fn", "optional_separator_pair_hybrid");
            assert!(entry.contains("bytes . len () < 1024"), "{entry}");
            assert!(
                entry.contains("bytes [bytes . len () - 1] >= 0x80"),
                "{entry}"
            );
            assert!(
                entry.contains("optional_separator_pair_match (bytes)"),
                "{entry}"
            );
            assert!(
                entry
                    .find("if bytes . len () < 1024")
                    .expect("test fixture must compile or produce the expected match")
                    < entry
                        .find("bytes [bytes . len () - 1]")
                        .expect("test fixture must compile or produce the expected match"),
                "{entry}"
            );
            assert_suffix_boolean_count(&scope, "optional_separator_pair_hybrid");
        } else {
            assert!(
                count.contains("usize :: from (optional_separator_pair_match (bytes))"),
                "{count}"
            );
            assert_suffix_boolean_count(&scope, "optional_separator_pair_match");
        }
        let fast = direct_item_body(&scope, "fn", "optional_separator_pair_match");
        assert!(fast.contains("let mut pos = bytes . len ()"), "{fast}");
        assert!(fast.contains("while pos > 0"), "{fast}");
        assert!(fast.contains("pos -= 1"), "{fast}");
        assert!(fast.contains("pos = previous"), "{fast}");
        assert!(
            fast.contains("prev_char_boundary (bytes , bytes . len ())"),
            "{fast}"
        );
        assert!(fast.contains("if first == pos"), "{fast}");
        assert!(!fast.contains("run_from"), "{fast}");
        assert!(!count.contains("count_spans"), "{count}");
        assert_eq!(
            chosen_complexity(&facts.operations.count().backends),
            if public_count_body(&source, "Pair").contains("spanonly :: count (bytes)") {
                ComplexityBound::LinearBytes
            } else {
                ComplexityBound::LinearWithRestart {
                    max_validation_bytes: None,
                    max_candidates: None,
                }
            },
            "{pattern}"
        );
    }
    for pattern in [
        r"[+-]\d{1,4}:?\d+\z",
        r"[+-]\d{2,}:?\d+\z",
        r"[+-]\d*:?\d+\z",
        r"[+-]\d+:?\d*\z",
        r"[+-][0-9]+:?[1-9]+\z",
        r"[+1]\d+:?\d+\z",
        r"[+-]\d+1?\d+\z",
        r"[+-]\d+:*\d+\z",
        r"[+-]\d+界?\d+\z",
        r"[+-]\d++:?\d+\z",
        r"[+-](?>\d+?):?\d+\z",
        r"[+-]\d+:?\d+$",
        r"(?m)[+-]\d+:?\d+$",
        r"(?>[+-]\d+:?\d+)\z",
    ] {
        let output = crate::RegexBuilder::new("Pair", pattern)
            .dialect(crate::dialect::Dialect::Pcre)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(
            !output.contains("optional_separator_pair_match"),
            "{pattern}"
        );
    }
    for (heuristics, bytes) in [(false, false), (true, true)] {
        let output = crate::RegexBuilder::new("Pair", r"[+-]\d+:?\d+$")
            .dialect(crate::dialect::Dialect::Rust)
            .heuristics(heuristics)
            .bytes(bytes)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(!output.contains("optional_separator_pair_match"));
    }
    for backend in [PlanBackend::Nfa, PlanBackend::Dfa, PlanBackend::Cps] {
        let output = crate::RegexBuilder::new("Pair", r"[+-]\d+:?\d+$")
            .dialect(crate::dialect::Dialect::Rust)
            .force_operation_backend(crate::RegexOperation::Count, backend)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(!output.contains("optional_separator_pair_match"));
    }
}

#[test]
fn reverse_field_chains_preserve_ambiguous_field_prefixes() {
    let admitted = [
        r#"//[@#]\s*sourceMappingURL=([^\s'"]+)\s*$|/\*[@#]\s*sourceMappingURL=[^\s*'"]+\s*\*/\s*$"#,
        r"//[@#][ \t]*sourceURL=([^ \t]+)[ \t]*$|/\*[@#][ \t]*sourceURL=[^ \t*]+[ \t]*\*/[ \t]*$",
        r"(?:![;:]\s*tag=[^\s]+\s*|@[;:]\s*label=[^\s]+\s*)$",
        r"(?:![;:]\s*?tag=[^\s]+?\s*?|@[;:]\s*?label=[^\s]+?\s*?)$",
    ];
    for pattern in admitted {
        let builder =
            crate::RegexBuilder::new("Chains", pattern).dialect(crate::dialect::Dialect::Rust);
        assert!(
            crate::reduce::min_length(
                &builder
                    .analyze()
                    .expect("test fixture must compile or produce the expected match")
                    .root
            ) > 0
        );
        let (tokens, facts) = builder
            .build_reporting()
            .expect("test fixture must compile or produce the expected match");
        let source = tokens.to_string();
        let count = public_count_body(&source, "Chains");
        assert!(
            count.contains("usize :: from (reverse_field_chains_match (bytes))"),
            "{pattern}: {count}"
        );
        assert_suffix_boolean_count(
            &public_module_source(&source, "Chains"),
            "reverse_field_chains_match",
        );
        if count.contains("__field_chain_reverse :: probe (") {
            let scope = suffix_count_scope(&source, "Chains");
            let reverse = direct_item_body(&scope, "mod", "__field_chain_reverse");
            assert_fixed_end_reverse_body(&reverse);
            let probe = direct_item_body(&reverse, "fn", "probe");
            assert!(probe.contains("dfa_probe_any_start"), "{probe}");
        } else {
            assert_fixed_end_reverse_module(
                &source,
                "Chains",
                "reverse_field_chains_match",
                "__field_chain_reverse",
            );
        }
        let entry = public_module_function_body(&source, "Chains", "reverse_field_chains_match");
        assert!(
            entry.contains("__field_chain_reverse :: is_match (bytes)"),
            "{entry}"
        );
        assert!(entry.contains("bytes . len () < 1024"), "{entry}");
        assert!(
            entry
                .find("if bytes . len () < 1024")
                .expect("test fixture must compile or produce the expected match")
                < entry
                    .find("let terminal = bytes [bytes . len () - 1]")
                    .expect("test fixture must compile or produce the expected match"),
            "{entry}"
        );
        for index in 0..2 {
            let branch_name = format!("reverse_field_chain_{index}");
            assert!(entry.contains(&format!("{branch_name} (bytes)")), "{entry}");
            let branch = public_module_function_body(&source, "Chains", &branch_name);
            assert!(branch.contains("let field_end = pos"), "{branch}");
            assert!(
                branch.contains("let floor = pos . saturating_sub (1)"),
                "{branch}"
            );
            assert!(
                branch.contains("last_byte_from (& bytes [.. search_end] , floor"),
                "{branch}"
            );
            assert!(branch.contains("search_end = at"), "{branch}");
            assert!(
                branch.contains("let mut search_end = field_end - 1"),
                "{branch}"
            );
            assert!(
                branch
                    .find("let field_end = pos")
                    .expect("test fixture must compile or produce the expected match")
                    < branch
                        .find("let floor = pos . saturating_sub (1)")
                        .expect("test fixture must compile or produce the expected match"),
                "{branch}"
            );
            assert!(
                branch
                    .find("let floor = pos . saturating_sub (1)")
                    .expect("test fixture must compile or produce the expected match")
                    < branch
                        .find("while let Some (at)")
                        .expect("test fixture must compile or produce the expected match"),
                "{branch}"
            );
            assert!(
                branch.contains(&format!("{branch_name}_prefix (bytes , literal_end -")),
                "{branch}"
            );
            let prefix =
                public_module_function_body(&source, "Chains", &format!("{branch_name}_prefix"));
            assert!(prefix.contains("pos -= 1"), "{prefix}");
            assert!(
                prefix.contains("is_space (ch)")
                    || prefix.contains("ch == ' '")
                    || prefix.contains("9 ..= 9"),
                "{prefix}"
            );
            for body in [&branch, &prefix] {
                assert!(!body.contains("run_from"), "{body}");
                assert!(!body.contains("count_spans"), "{body}");
            }
        }
        assert_eq!(
            chosen_complexity(&facts.operations.count().backends),
            ComplexityBound::LinearWithRestart {
                max_validation_bytes: None,
                max_candidates: None
            }
        );
    }
    for pattern in [
        r"(?:![;:]\s*tag=[^\s]+\s*|@[;:]\s*label=[^\s]+\s*)",
        r"(?m)(?:![;:]\s*tag=[^\s]+\s*|@[;:]\s*label=[^\s]+\s*)$",
        r"(?i)(?:![;:]\s*tag=[^\s]+\s*|@[;:]\s*label=[^\s]+\s*)$",
        r"(?:![;:]\s*tag=[^\s]*\s*|@[;:]\s*label=[^\s]*\s*)$",
        r"(?:![;:]\s*tag=[^\s]{1,4}\s*|@[;:]\s*label=[^\s]{1,4}\s*)$",
        r"(?:![;:]\s*tag=[a-z ]+\s*|@[;:]\s*label=[a-z ]+\s*)$",
        r"(?:![;:][a ]*tag=[^\s]+\s*|@[;:][a ]*label=[^\s]+\s*)$",
    ] {
        let output = crate::RegexBuilder::new("Chains", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(!output.contains("reverse_field_chains_match"), "{pattern}");
    }
    for (heuristics, bytes) in [(false, false), (true, true)] {
        let output = crate::RegexBuilder::new("Chains", admitted[0])
            .dialect(crate::dialect::Dialect::Rust)
            .heuristics(heuristics)
            .bytes(bytes)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(!output.contains("reverse_field_chains_match"));
    }
    for backend in [PlanBackend::Nfa, PlanBackend::Dfa, PlanBackend::Cps] {
        let output = crate::RegexBuilder::new("Chains", admitted[0])
            .dialect(crate::dialect::Dialect::Rust)
            .force_operation_backend(crate::RegexOperation::Count, backend)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(!output.contains("reverse_field_chains_match"));
    }
    let output = crate::RegexBuilder::new(
        "Chains",
        r"(?>![;:]\s*tag=[^\s]+\s*|@[;:]\s*label=[^\s]+\s*)\z",
    )
    .dialect(crate::dialect::Dialect::Pcre)
    .build()
    .expect("test fixture must compile or produce the expected match")
    .to_string();
    assert!(!output.contains("reverse_field_chains_match"));
}

#[test]
fn repeated_suffix_count_requires_a_single_disjoint_terminal_group() {
    for pattern in [
        r"([\n\r][^\S\n\r]*)+$",
        r"([\n\r][ \t]*)+$",
        r"([\n\r][^\S\n\r]*?)+?$",
        r"([;:][ab]*)+$",
        r"(;[界]*)+$",
        r"([;:][ab]*+)+\z",
    ] {
        let dialect = if pattern.contains("*+") {
            crate::dialect::Dialect::Pcre
        } else {
            crate::dialect::Dialect::Rust
        };
        let builder = crate::RegexBuilder::new("Suffix", pattern).dialect(dialect);
        assert!(
            crate::reduce::min_length(
                &builder
                    .analyze()
                    .expect("test fixture must compile or produce the expected match")
                    .root
            ) > 0
        );
        let (tokens, facts) = builder
            .build_reporting()
            .expect("test fixture must compile or produce the expected match");
        let source = tokens.to_string();
        let count = public_count_body(&source, "Suffix");
        if count.contains("repeated_suffix_is_match (bytes)") {
            assert_fixed_end_reverse_module(
                &source,
                "Suffix",
                "repeated_suffix_is_match",
                "__repeated_suffix_reverse",
            );
            let entry = public_module_function_body(&source, "Suffix", "repeated_suffix_is_match");
            assert!(entry.contains("bytes . len () < 1024"), "{entry}");
            assert!(entry.contains("repeated_suffix_matches (bytes)"), "{entry}");
            assert!(
                entry
                    .find("if bytes . len () < 1024")
                    .expect("test fixture must compile or produce the expected match")
                    < entry
                        .find("bytes [bytes . len () - 1]")
                        .expect("test fixture must compile or produce the expected match"),
                "{entry}"
            );
            assert_suffix_boolean_count(
                &public_module_source(&source, "Suffix"),
                "repeated_suffix_is_match",
            );
        } else {
            assert!(
                count.contains("usize :: from (repeated_suffix_matches (bytes))"),
                "{count}"
            );
            assert_suffix_boolean_count(
                &public_module_source(&source, "Suffix"),
                "repeated_suffix_matches",
            );
        }
        let fast = public_module_function_body(&source, "Suffix", "repeated_suffix_matches");
        assert!(fast.contains("last_byte_from (bytes , 0"), "{fast}");
        assert!(fast.contains("let mut at = last + 1"), "{fast}");
        assert!(fast.contains("while at < bytes . len ()"), "{fast}");
        assert!(fast.contains("find_complement (bytes , at)"), "{fast}");
        assert!(fast.contains("at += 1"), "{fast}");
        assert!(fast.contains("at += width"), "{fast}");
        assert!(!fast.contains("run_from"), "{fast}");
        assert!(!count.contains("count_spans"), "{count}");
        assert_eq!(
            chosen_complexity(&facts.operations.count().backends),
            ComplexityBound::LinearWithRestart {
                max_validation_bytes: None,
                max_candidates: None
            }
        );
    }
    for pattern in [
        r"([;:][ab;]*)+\z",
        r"([;:][ab]{0,4})+\z",
        r"([;:][ab]*){2,}\z",
        r"([;:][ab]*)*\z",
        r"(?m)([\n\r][ \t]*)+$",
        r"([;:][ab]*)+$",
        r"([;:][ab]*)++\z",
        r"([;:](?>[ab]*?))+\z",
        r"(界[ab]*)+\z",
    ] {
        let dialect = crate::dialect::Dialect::Pcre;
        let output = crate::RegexBuilder::new("Suffix", pattern)
            .dialect(dialect)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(!output.contains("repeated_suffix_matches"), "{pattern}");
    }
    for (heuristics, bytes, rtl) in [
        (false, false, false),
        (true, true, false),
        (true, false, true),
    ] {
        let result = crate::RegexBuilder::new("Suffix", r"([\n\r][ \t]*)+\z")
            .dialect(crate::dialect::Dialect::DotNet)
            .heuristics(heuristics)
            .bytes(bytes)
            .right_to_left(rtl)
            .build();
        if rtl {
            {
                result.expect_err("operation must reject the invalid input");
            };
            continue;
        }
        let output = result
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(!output.contains("repeated_suffix_matches"));
    }
    for backend in [PlanBackend::Nfa, PlanBackend::Dfa, PlanBackend::Cps] {
        let output = crate::RegexBuilder::new("Suffix", r"([\n\r][ \t]*)+$")
            .dialect(crate::dialect::Dialect::Rust)
            .force_operation_backend(crate::RegexOperation::Count, backend)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(!output.contains("repeated_suffix_matches"));
    }
}

#[test]
fn numeric_keyword_suffixes_require_deterministic_reverse_boundaries() {
    for pattern in [
        r"\s+LIMIT\s+\d+;?$",
        r"[ \t]+(?:LIMIT|TAKE)[ \t]+[0-9]+;?$",
        r"(\s+?)(LIMIT)(\s+?)(\d+?)(;?)$",
        r"\s+(?:工具|界)\s+\d+!?$",
        r"(?>\s+)LIMIT(?>\s+)(?>\d+);?\z",
    ] {
        let dialect = if pattern.contains("(?>") {
            crate::dialect::Dialect::Pcre
        } else {
            crate::dialect::Dialect::Rust
        };
        let builder = crate::RegexBuilder::new("Suffix", pattern).dialect(dialect);
        assert!(
            crate::reduce::min_length(
                &builder
                    .analyze()
                    .expect("test fixture must compile or produce the expected match")
                    .root
            ) > 0
        );
        let (tokens, facts) = builder
            .build_reporting()
            .expect("test fixture must compile or produce the expected match");
        let source = tokens.to_string();
        let scope = suffix_count_scope(&source, "Suffix");
        let count = direct_item_body(&scope, "fn", "count");
        if count.contains("numeric_suffix_is_match (bytes)") {
            assert_fixed_end_reverse_module(
                &source,
                "Suffix",
                "numeric_suffix_is_match",
                "__numeric_suffix_reverse",
            );
            let entry = direct_item_body(&scope, "fn", "numeric_suffix_is_match");
            assert!(entry.contains("bytes . len () < 1024"), "{entry}");
            assert!(entry.contains("numeric . last () . is_some_and"), "{entry}");
            assert!(
                entry.contains("reverse_numeric_suffix_matches (bytes)"),
                "{entry}"
            );
            assert!(
                entry
                    .find("if bytes . len () < 1024")
                    .expect("test fixture must compile or produce the expected match")
                    < entry
                        .find("let numeric =")
                        .expect("test fixture must compile or produce the expected match"),
                "{entry}"
            );
            assert_suffix_boolean_count(&scope, "numeric_suffix_is_match");
        } else {
            assert!(
                count.contains("usize :: from (reverse_numeric_suffix_matches (bytes))"),
                "{count}"
            );
            assert_suffix_boolean_count(&scope, "reverse_numeric_suffix_matches");
        }
        let fast = direct_item_body(&scope, "fn", "reverse_numeric_suffix_matches");
        assert!(fast.contains("let mut pos = bytes . len ()"), "{fast}");
        assert!(fast.contains("while pos > 0"), "{fast}");
        assert!(fast.contains("pos -= 1"), "{fast}");
        assert!(fast.contains("pos = previous"), "{fast}");
        assert!(fast.contains("let start = pos -"), "{fast}");
        assert!(!fast.contains("run_from"), "{fast}");
        assert!(!count.contains("count_spans"), "{count}");
        assert_eq!(
            chosen_complexity(&facts.operations.count().backends),
            if public_count_body(&source, "Suffix").contains("spanonly :: count (bytes)") {
                ComplexityBound::LinearBytes
            } else {
                ComplexityBound::LinearWithRestart {
                    max_validation_bytes: None,
                    max_candidates: None,
                }
            },
            "{pattern}"
        );
    }
    for pattern in [
        r"a+(?:a|ab)b+[0-9]+;?$",
        r"\s+LIMIT[ 0-9]+[0-9]+;?$",
        r"\s+LIMIT\s+[0-9]+1?$",
        r"\s+LIMIT\s+\d{1,4};?$",
        r"(?m)\s+LIMIT\s+\d+;?$",
        r"(?i)\s+LIMIT\s+\d+;?$",
        r"\s*(?:LIMIT|TAKE)\s+\d+;?$",
        r"\s+LIMIT\s+\d+界?$",
        r"\S+LIMIT\s+\d+;?$",
        r"\s+LIMIT\D+\d+;?$",
        r"\s+(?>A|AB)B+[0-9]+;?\z",
    ] {
        let dialect = if pattern.contains("(?>") {
            crate::dialect::Dialect::Pcre
        } else {
            crate::dialect::Dialect::Rust
        };
        let output = crate::RegexBuilder::new("Suffix", pattern)
            .dialect(dialect)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(
            !output.contains("reverse_numeric_suffix_matches"),
            "{pattern}"
        );
    }
    for (heuristics, bytes, rtl) in [
        (false, false, false),
        (true, true, false),
        (true, false, true),
    ] {
        let output = crate::RegexBuilder::new("Suffix", r"\s+LIMIT\s+\d+;?\z")
            .dialect(crate::dialect::Dialect::DotNet)
            .heuristics(heuristics)
            .bytes(bytes)
            .right_to_left(rtl)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(!output.contains("reverse_numeric_suffix_matches"));
    }
    for backend in [PlanBackend::Nfa, PlanBackend::Dfa, PlanBackend::Cps] {
        let output = crate::RegexBuilder::new("Suffix", r"\s+LIMIT\s+\d+;?$")
            .force_operation_backend(crate::RegexOperation::Count, backend)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(!output.contains("reverse_numeric_suffix_matches"));
    }
}

#[test]
fn anchored_terminal_fields_require_a_backtrackable_excluded_prefix() {
    for pattern in [
        r"^(?:non-empty-)?(?:list|array)<[^>]*?([\w\\]+)>$",
        r"^(?:non-empty-)?(?:list|array)<[^>]*([\w\\]+)>$",
        r"^(a|ab)[^>]*?([ab]+)>$",
        r"^工具<[^>]*?([\w\\]+)>$",
        r"^(?:box|bag):[^!]*?([ab]+)!$",
    ] {
        let (tokens, facts) = crate::RegexBuilder::new("Collection", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .build_reporting()
            .expect("test fixture must compile or produce the expected match");
        assert!(
            tokens.to_string().contains("anchored_terminal_end"),
            "{pattern}"
        );
        assert_eq!(
            facts.plans.count.backend,
            PlanBackend::CountKernel(CountKernel::Anchored)
        );
        assert_eq!(
            chosen_complexity(&facts.operations.count().backends),
            ComplexityBound::LinearBytes
        );
    }
    for pattern in [
        r"^list<[^>]{0,4}?([\w\\]+)>$",
        r"^list<[^>]*?([ab>]+)>$",
        r"(?m)^list<[^>]*?([\w\\]+)>$",
        r"(?i)^list<[^>]*?([\w\\]+)>$",
        r"^list<[^>]*+([\w\\]+)>$",
        r"^list<(?>[^>]*)([\w\\]+)>$",
        r"^list<[^>]*?([\w\\]*)>$",
        r"^list<[^>]*?([\w\\]+)>tail$",
    ] {
        let output = crate::RegexBuilder::new("Collection", pattern)
            .dialect(crate::dialect::Dialect::Pcre)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(!output.contains("anchored_terminal_end"), "{pattern}");
    }
}

#[test]
fn anchored_delimited_records_require_an_unrestricted_remainder() {
    for pattern in [
        r#"(?s)^automatic (aggressive )?(vacuum|analyze) of table "([^"]+)"(.*)$"#,
        r#"(?s)^begin (?:x|y) "([^"]+)"(.*)$"#,
        r#"(?s)^(a|ab)([^"]+)".*$"#,
        r#"(?s)^工具 "([^"]+)".*$"#,
        r#"(?s)^begin (?:x|y) "([^"]+?)".*?$"#,
    ] {
        let (tokens, facts) = crate::RegexBuilder::new("Record", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .build_reporting()
            .expect("test fixture must compile or produce the expected match");
        let output = tokens.to_string();
        assert!(output.contains("anchored_record_end"), "{pattern}");
        assert_eq!(
            facts.plans.count.backend,
            PlanBackend::CountKernel(CountKernel::Anchored)
        );
        assert_eq!(
            chosen_complexity(&facts.operations.count().backends),
            ComplexityBound::LinearBytes
        );
    }
    for pattern in [
        r#"^begin (?:x|y) "([^"]+)".*$"#,
        r#"(?s)^begin (?:x|y) "([^"]*)".*$"#,
        r#"(?s)^begin (?:x|y) "([^"]{1,4})".*$"#,
        r#"(?s)^begin (?:x|y) "([a-z]+)".*$"#,
        r#"(?s)^begin (?:x|y) "([^"]+)".+$"#,
        r#"(?s)^begin (?:x|y) "([^"]+)"tail$"#,
        r#"(?is)^begin (?:x|y) "([^"]+)".*$"#,
        r#"(?ms)^begin (?:x|y) "([^"]+)".*$"#,
        r#"(?s)^(?>a|ab)([^"]+)".*$"#,
        r"(?s)^begin ([^界]+)界.*$",
    ] {
        let tokens = crate::RegexBuilder::new("Record", pattern)
            .dialect(crate::dialect::Dialect::DotNet)
            .build()
            .expect("test fixture must compile or produce the expected match");
        assert!(
            !tokens.to_string().contains("anchored_record_end"),
            "{pattern}"
        );
    }
    let pattern = r#"(?s)^begin (?:x|y) "([^"]+)"(.*)$"#;
    for (heuristics, bytes, rtl) in [
        (false, false, false),
        (true, true, false),
        (true, false, true),
    ] {
        let output = crate::RegexBuilder::new("Record", pattern)
            .dialect(crate::dialect::Dialect::DotNet)
            .heuristics(heuristics)
            .bytes(bytes)
            .right_to_left(rtl)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(!output.contains("anchored_record_end"));
    }
    for backend in [PlanBackend::Nfa, PlanBackend::Dfa, PlanBackend::Cps] {
        let output = crate::RegexBuilder::new("Record", pattern)
            .force_operation_backend(crate::RegexOperation::Count, backend)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(!output.contains("anchored_record_end"));
    }
}

#[test]
fn anchored_class_keywords_require_a_unique_prefix_end_and_a_single_tail_unit() {
    for pattern in [
        r"^\s*(create|alter|truncate|drop)\s",
        r"(?-u:^\s*(create|alter|truncate|drop)\s)",
        r"^[ ]*(ab|xy)[bc]",
        r"^[ ]*?(ab|xy)[bc]",
        r"^[é ]*(工具|界)\s",
        r"^[ ]*(a[bc]{1,2}|xy)[bc]",
    ] {
        let (tokens, facts) = crate::RegexBuilder::new("Keyword", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .build_reporting()
            .expect("test fixture must compile or produce the expected match");
        let output = tokens.to_string();
        if pattern.contains("create") {
            assert!(output.contains("anchored_keyword_at"), "{pattern}");
            let count = output
                .rsplit_once("pub fn count")
                .expect("test fixture must compile or produce the expected match")
                .1;
            assert!(!count.contains("REQUIRED_LITERAL"), "{pattern}");
            assert!(!count.contains("contains_byte"), "{pattern}");
            assert!(count.contains("find_complement"), "{pattern}");
        }
        assert_eq!(
            facts.plans.count.backend,
            PlanBackend::CountKernel(CountKernel::Anchored)
        );
        assert_eq!(
            chosen_complexity(&facts.operations.count().backends),
            ComplexityBound::LinearBytes
        );
        let count = output
            .rsplit_once("pub fn count")
            .expect("test fixture must compile or produce the expected match")
            .1;
        assert!(!count.contains("run_from"));
    }
    for pattern in [
        r"(?i:^\s*(create|alter|truncate|drop)\s)",
        r"^[ a]*(a|ab)c",
        r"^[ ]+(a|ab)c",
        r"^[ ]*(a|ab)c$",
        r"^[ ]*(a|ab)c?",
        r"^[ ]*(?>a|ab)c",
        r"(?m:^[ ]*(a|ab)c)",
        r"^[ ]*(a*|ab)c",
        r"^[ ]*(a|ab)(?=c)",
    ] {
        let (tokens, _) = crate::RegexBuilder::new("Keyword", pattern)
            .dialect(crate::dialect::Dialect::DotNet)
            .build_reporting()
            .expect("test fixture must compile or produce the expected match");
        assert!(
            !tokens.to_string().contains("anchored_keyword_at"),
            "{pattern}"
        );
    }
}

#[test]
fn greedy_class_segment_count_requires_the_whole_suffix_to_stay_in_the_prefix_class() {
    for pattern in [
        r"[\w./\\+@-]*[\w-]{2,}\.[A-Za-z][A-Za-z0-9]{0,7}",
        r"([\w./\\+@-]*)([\w-]{2,})\.([A-Za-z])([A-Za-z0-9]{0,7})",
        r"[ab.]*[ab]{2,}\.a[ab]{0,3}",
        r"[ab.X]*[ab.]{2,}\.a[ab]{0,3}",
        r"[ab.]*[ab]{2,3}\.a[ab]{0,3}",
        r"[ab.X]*[ab.]{1,3}?\.a[ab]*?",
        r"[aé界]*[aé]{2,}界a[aé]*",
        r"[aé.]*[aé]{2,}\.é[aé]{0,3}",
    ] {
        let (tokens, facts) = crate::RegexBuilder::new("ClassSegment", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .build_reporting()
            .expect("test fixture must compile or produce the expected match");
        assert!(
            tokens.to_string().contains("class_segment_from"),
            "{pattern}"
        );
        assert_eq!(
            facts.plans.count.backend,
            PlanBackend::CountKernel(CountKernel::Record),
            "{pattern}"
        );
        assert_eq!(
            chosen_complexity(&facts.operations.count().backends),
            ComplexityBound::LinearBytes,
            "{pattern}"
        );
    }
    for pattern in [
        r"[ab.]*?[ab]{2,}\.a[ab]{0,3}",
        r"[ab.]+[ab]{2,}\.a[ab]{0,3}",
        r"[^!]*[ab]{2,}\.a[ab]{0,3}",
        r"[ab.]*[ab]{2,}\.c[ab]{0,3}",
        r"[ab.]*[ab]{2,}\.a[ ]?[ab]?",
        r"[ab.]*[ab]{2,}\.a[ab]+",
        r"[ab.]*[ab]{2,}\.a[ab]{0,3}$",
        r"[ab.&&[^b]]*[ab]{2,}\.a[ab]{0,3}",
        r"[ab.]*[ab]{2,}\.a(?=b)",
        r"(?>[ab.]*)[ab]{2,}\.a",
        r"[ab.]*(?>[ab.]{2,})\.a",
    ] {
        let (tokens, _) = crate::RegexBuilder::new("ClassSegment", pattern)
            .dialect(crate::dialect::Dialect::DotNet)
            .build_reporting()
            .expect("test fixture must compile or produce the expected match");
        assert!(
            !tokens.to_string().contains("class_segment_from"),
            "{pattern}"
        );
    }
    for backend in [PlanBackend::Nfa, PlanBackend::Dfa, PlanBackend::Cps] {
        let (tokens, _) = crate::RegexBuilder::new("ClassSegment", r"[ab.]*[ab]{2,}\.a[ab]{0,3}")
            .force_operation_backend(RegexOperation::Count, backend)
            .build_reporting()
            .expect("test fixture must compile or produce the expected match");
        assert!(
            !tokens.to_string().contains("class_segment_from"),
            "{backend:?}"
        );
    }
    for (heuristics, bytes, right_to_left) in [
        (false, false, false),
        (true, true, false),
        (true, false, true),
    ] {
        let (tokens, _) = crate::RegexBuilder::new("ClassSegment", r"[ab.]*[ab]{2,}\.a[ab]{0,3}")
            .dialect(crate::dialect::Dialect::DotNet)
            .heuristics(heuristics)
            .bytes(bytes)
            .right_to_left(right_to_left)
            .build_reporting()
            .expect("test fixture must compile or produce the expected match");
        assert!(!tokens.to_string().contains("class_segment_from"));
    }
}

#[test]
fn case_sensitive_literal_set_does_not_claim_stale_helper_calibration() {
    for pattern in ["a|baa|b|c", "alpha|bravo|charlie|delta"] {
        let (_, facts) = crate::RegexBuilder::new("OverlapSafeLiteralSet", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .build_reporting()
            .expect("test fixture must compile or produce the expected match");
        assert_eq!(facts.operations.find().plan.backend, PlanBackend::Literal);
        assert_ne!(
            facts.operations.find().work.calibration,
            crate::emit::plan::WorkCalibration::MeasuredHeldOut,
        );
    }
}

#[test]
fn guarded_count_reports_its_callback_and_whole_iteration_bound() {
    for (pattern, finite, cps_available) in [
        (r"(.*Z|a)", false, false),
        (r"(.*Z|a?)", false, false),
        (r"(.*Z|[ab])", false, false),
        (r"(.{0,4}Z|a)", true, true),
        (r"(.{0,4}Z|a?)", true, false),
        (r"([^é]*Z|a*?)", false, false),
    ] {
        for forced in [None, Some(PlanBackend::Cps), Some(PlanBackend::Dfa)] {
            let builder = crate::RegexBuilder::new("GuardedCount", pattern);
            let builder = match forced {
                Some(backend) => builder.force_operation_backend(RegexOperation::Count, backend),
                None => builder,
            };
            let (tokens, facts) = builder
                .build_reporting()
                .expect("test fixture must compile or produce the expected match");
            assert_eq!(facts.backends.chosen, PlanBackend::Dfa, "{pattern}");
            let output = tokens.to_string();
            let count = public_count_body(&output, "GuardedCount");
            let specialized =
                count.contains("suffix_segment_end") || count.contains("unicode_suffix_tail_chars");
            assert_eq!(
                specialized,
                !finite && forced != Some(PlanBackend::Dfa),
                "{pattern}"
            );
            let explicit_cps = cps_available && forced == Some(PlanBackend::Cps);
            assert_eq!(
                facts.plans.count.backend,
                if specialized {
                    PlanBackend::CountKernel(CountKernel::Record)
                } else if explicit_cps {
                    PlanBackend::Cps
                } else {
                    PlanBackend::Dfa
                },
                "{pattern}"
            );
            assert_eq!(facts.operations.count().plan, facts.plans.count);
            assert_eq!(facts.plans.count.captures, CapturePlan::Erased);
            let forward_ends = matches!(pattern, r"(.*Z|a)" | r"(.*Z|[ab])" | r"(.{0,4}Z|a)")
                && !specialized
                && !explicit_cps;
            let nullable_forward_ends =
                matches!(pattern, r"(.*Z|a?)" | r"(.{0,4}Z|a?)" | r"([^é]*Z|a*?)")
                    && !specialized
                    && !explicit_cps;
            if !explicit_cps && !specialized {
                assert_eq!(
                    facts.plans.count.fallback,
                    if forward_ends || nullable_forward_ends {
                        FallbackPlan::None
                    } else {
                        FallbackPlan::CpsValidator
                    },
                    "{pattern}"
                );
                if nullable_forward_ends {
                    assert!(count.contains("count_match_ends"), "{pattern}: {count}");
                    assert!(count.contains("count_f_find_end"), "{pattern}: {count}");
                    for forbidden in ["count_spans", "count_run_span_from", "run_from", "captures"]
                    {
                        assert!(!count.contains(forbidden), "{count}");
                    }
                } else if forward_ends {
                    assert!(
                        count.contains("match count_f_find_end (bytes , from , COUNT_TERMINATOR)"),
                        "{pattern}: {count}"
                    );
                    assert!(count.contains("debug_assert ! (end > from)"), "{count}");
                    assert!(count.contains("from = end"), "{count}");
                    assert!(count.contains("nonquitting DFA returned Quit"), "{count}");
                    let module = public_module_source(&output, "GuardedCount");
                    assert!(module.contains("use self :: { TERMINATOR as COUNT_TERMINATOR , f_tables as count_f_tables , f_find_end as count_f_find_end"),
                        "{module}");
                    let find = public_module_function_body(&output, "GuardedCount", "f_find_end");
                    assert!(
                        find.contains("f_walk :: < false , false , false >"),
                        "{find}"
                    );
                    let walk = public_module_function_body(&output, "GuardedCount", "f_walk");
                    assert!(walk.contains("f_tables"), "{walk}");
                    let tables = public_module_function_body(&output, "GuardedCount", "f_tables");
                    assert!(tables.contains("trans : & F_TRANS"), "{tables}");
                    assert!(tables.contains("quit_non_ascii : false"), "{tables}");
                    for body in [&count, &find, &walk] {
                        for forbidden in ["run_from", "run_forward", "count_spans", "captures"] {
                            assert!(!body.contains(forbidden), "{body}");
                        }
                    }
                } else {
                    assert!(count.contains("count_spans"), "{pattern}: {count}");
                    assert!(count.contains("count_run_span_from"), "{pattern}: {count}");
                    let callback = count_span_callback(&output, "GuardedCount");
                    assert!(callback.contains("f_find_end"), "{callback}");
                    assert!(callback.contains("r_tables ()"), "{callback}");
                    assert!(callback.contains("run_from (bytes , from)"), "{callback}");
                }
            } else if explicit_cps {
                assert!(count.contains("count_spans"), "{count}");
                assert!(count.contains("run_forward :: < NCAPS"), "{count}");
                assert!(!count.contains("count_f_find_end"), "{count}");
            } else {
                assert!(!count.contains("run_from"), "{count}");
                assert!(!count.contains("run_forward"), "{count}");
            }
            let complexity = chosen_complexity(&facts.operations.count().backends);
            if specialized {
                assert_eq!(complexity, ComplexityBound::LinearBytes, "{pattern}");
            } else if finite || forward_ends {
                assert_eq!(
                    complexity,
                    ComplexityBound::LinearWithRestart {
                        max_validation_bytes: finite.then_some(20),
                        max_candidates: None,
                    },
                    "{pattern}"
                );
            } else {
                assert_eq!(
                    complexity,
                    ComplexityBound::PolynomialBytes { degree: 2 },
                    "{pattern}"
                );
            }
            if forced == Some(PlanBackend::Cps) && !explicit_cps {
                assert!(
                    facts
                        .operations
                        .count()
                        .backends
                        .decline_reason(PlanBackend::Cps)
                        .is_some(),
                    "{pattern}"
                );
            }
        }
    }
    for forced in [None, Some(PlanBackend::Cps), Some(PlanBackend::Dfa)] {
        let builder = crate::RegexBuilder::new("QuittingGuardedCount", r"(.*Z\b|a?)");
        let builder = match forced {
            Some(backend) => builder.force_operation_backend(RegexOperation::Count, backend),
            None => builder,
        };
        let (tokens, facts) = builder
            .build_reporting()
            .expect("test fixture must compile or produce the expected match");
        assert_eq!(facts.backends.chosen, PlanBackend::Dfa);
        assert_eq!(facts.plans.count.backend, PlanBackend::Cps);
        let source = tokens.to_string();
        let count = public_count_body(&source, "QuittingGuardedCount");
        assert!(count.contains("count_spans"), "{count}");
        assert!(count.contains("count_run_span_from"), "{count}");
        // The table answers ASCII spans; a quit replays the CPS search.
        let span = count_span_callback(&source, "QuittingGuardedCount");
        assert!(span.contains("run_from (bytes , from)"), "{span}");
        let callback = public_module_function_body(&source, "QuittingGuardedCount", "run_from");
        assert!(callback.contains("run_forward :: < NCAPS"), "{callback}");
        assert!(!callback.contains("find_start"), "{callback}");
        assert_eq!(
            chosen_complexity(&facts.operations.count().backends),
            ComplexityBound::PolynomialBytes { degree: 2 }
        );
        if forced == Some(PlanBackend::Dfa) {
            assert!(
                facts
                    .operations
                    .count()
                    .backends
                    .decline_reason(PlanBackend::Dfa)
                    .is_some()
            );
        }
    }
    for (pattern, max) in [(r".*Z|a", None), (r".{0,4}Z|a", Some(20))] {
        let facts = crate::RegexBuilder::new("ForcedTableCount", pattern)
            .bytes(true)
            .force_backend(PlanBackend::Dfa)
            .codegen_facts()
            .expect("test fixture must compile or produce the expected match");
        assert_eq!(facts.backends.chosen, PlanBackend::Dfa);
        assert_eq!(facts.plans.count.backend, PlanBackend::Dfa);
        assert_eq!(
            chosen_complexity(&facts.operations.count().backends),
            ComplexityBound::LinearWithRestart {
                max_validation_bytes: max,
                max_candidates: None,
            }
        );
    }
}

#[test]
fn unicode_nullable_suffix_count_is_structural_and_linear() {
    for pattern in [
        r"[^é]*Z|a*?",
        r"([^é]*Z|a*?)",
        r"[^😃]*Z|a*?",
        r"[^\u{301}]*Z|a*?",
        r"[^é]*Z|",
    ] {
        let (tokens, facts) = crate::RegexBuilder::new("UnicodeNullableSuffix", pattern)
            .build_reporting()
            .expect("test fixture must compile or produce the expected match");
        assert!(
            tokens.to_string().contains("unicode_suffix_tail_chars"),
            "{pattern}"
        );
        assert_eq!(
            facts.plans.count.backend,
            PlanBackend::CountKernel(CountKernel::Record)
        );
        assert_eq!(facts.plans.count.candidate, CandidateSource::EveryPosition);
        assert_eq!(
            chosen_complexity(&facts.operations.count().backends),
            ComplexityBound::LinearBytes
        );
        assert_ne!(
            facts.operations.count().work.calibration,
            WorkCalibration::MeasuredHeldOut
        );
    }
    for pattern in [
        r"[^é]+Z|a*?",
        r"[^é]*ZZ|a*?",
        r"[^é]*é|a*?",
        r"[^é]*Z|a*",
        r"[^é]*Z|a?",
        r"[^é]*Z|a",
        r"\b[^é]*Z|a*?",
        r"[^é😃]*Z|a*?",
        r"(?i:[^é]*Z)|a*?",
        r"a*?|[^é]*Z",
    ] {
        assert!(
            !crate::RegexBuilder::new("UnicodeSuffixControl", pattern)
                .build()
                .expect("test fixture must compile or produce the expected match")
                .to_string()
                .contains("unicode_suffix_tail_chars"),
            "{pattern}"
        );
    }
    for pattern in [r"(?>[^é]*)Z|a*?", r"(?>[^é]*Z)|a*?", r"[^é]*Z|(?=a)"] {
        assert!(
            !crate::RegexBuilder::new("UnicodeSuffixAtomicControl", pattern)
                .dialect(crate::dialect::Dialect::DotNet)
                .build()
                .expect("test fixture must compile or produce the expected match")
                .to_string()
                .contains("unicode_suffix_tail_chars")
        );
    }
}

#[test]
fn shared_nfa_span_count_reports_whole_iteration_restarts() {
    for (pattern, max, record_marker) in [
        (r"(\b.*Z|a?)", None, Some("suffix_segment_end")),
        (r"(\b[a-z]*Z|a?)", None, Some("unit_suffix_end")),
        (r"(\b.*Z|[ab]?)", None, Some("suffix_segment_end")),
        (r"(\b[^é]*Z|a?)", None, Some("suffix_segment_end")),
        (r"(\b.*?Z|a?)", None, None),
        (r"(\b.{0,4}Z|a?)", Some(20), None),
        (r"(\b[a-z]{0,4}Z|a?)", Some(20), None),
        (r"(\bZ|a?)", Some(4), None),
    ] {
        for forced in [None, Some(PlanBackend::Cps), Some(PlanBackend::Dfa)] {
            let builder = crate::RegexBuilder::new("SharedNfaSpan", pattern);
            let builder = match forced {
                Some(backend) => builder.force_operation_backend(RegexOperation::Count, backend),
                None => builder,
            };
            let (tokens, facts) = builder
                .build_reporting()
                .expect("test fixture must compile or produce the expected match");
            let specialized = forced.is_none() && record_marker.is_some();
            assert_eq!(facts.operations.count().plan, facts.plans.count);
            assert_eq!(facts.plans.count.captures, CapturePlan::Erased);
            assert_eq!(
                facts.plans.count.advance,
                AdvancePlan::NonOverlappingForward
            );
            assert_eq!(
                facts.plans.count.backend,
                if specialized {
                    PlanBackend::CountKernel(CountKernel::Record)
                } else {
                    PlanBackend::Span
                },
                "{pattern}"
            );
            let source = tokens.to_string();
            let count = public_count_body(&source, "SharedNfaSpan");
            if specialized {
                assert!(
                    count.contains(
                        record_marker
                            .expect("test fixture must compile or produce the expected match")
                    ),
                    "{pattern}: {count}"
                );
                assert!(
                    count.contains("is_boundary (bytes , from)"),
                    "{pattern}: {count}"
                );
                assert!(count.contains("suppress_empty"), "{pattern}: {count}");
                assert!(count.contains("decode_char"), "{pattern}: {count}");
                for forbidden in ["count_spans", "run_from", "slots", "captures"] {
                    assert!(!count.contains(forbidden), "{pattern}: {count}");
                }
            } else {
                assert!(
                    count.contains("__regexity_sharednfaspanspanonly :: count (bytes)"),
                    "{pattern}: {count}"
                );
                let parent = public_module_source(&source, "SharedNfaSpan");
                let companion =
                    direct_item_body(&parent, "mod", "__regexity_sharednfaspanspanonly");
                let iterator = direct_item_body(&companion, "fn", "count");
                assert_eq!(
                    iterator.split_whitespace().collect::<String>(),
                    "self::__regexity_sharednfaspanspanonly::count(bytes)",
                    "{pattern}: {iterator}"
                );
                let callback = direct_item_body(&companion, "fn", "run_from");
                assert!(
                    callback
                        .contains("__regexity_sharednfaspanspanonly :: run_from (bytes , from)"),
                    "{pattern}: {callback}"
                );
                assert!(
                    callback.contains(". map (| (start , end , _) | (start , end))"),
                    "{callback}"
                );
                let erased =
                    direct_item_body(&companion, "mod", "__regexity_sharednfaspanspanonly");
                assert!(erased.contains("NCAPS : usize = 1 as usize"), "{erased}");
                let erased_run = direct_item_body(&erased, "fn", "run_from");
                let runner = if matches!(pattern, r"(\b[a-z]*Z|a?)" | r"(\bZ|a?)") {
                    "direct_find_span"
                } else {
                    "compact_find_span"
                };
                assert!(erased_run.contains(runner), "{pattern}: {erased_run}");
                let span = direct_item_body(&erased, "fn", runner);
                let erased_count = direct_item_body(&erased, "fn", "count");
                if runner == "compact_find_span" {
                    assert!(span.contains("direct_find_span"), "{pattern}: {span}");
                    assert!(!erased.contains("PikeTables"), "{pattern}: {erased}");
                    assert!(
                        erased_count.contains("compact_count_spans (bytes , MIN_LEN"),
                        "{pattern}: {erased_count}"
                    );
                    let restart = direct_item_body(&erased, "fn", "compact_count_spans");
                    assert!(
                        restart.contains(":: count_spans (bytes , true , min_len"),
                        "{pattern}: {restart}"
                    );
                    assert!(restart.contains("prepare (bytes , from) ?"), "{restart}");
                    assert!(
                        restart.contains("compact_find_span (bytes , from)"),
                        "{restart}"
                    );
                } else {
                    assert!(
                        erased_count.contains(":: count_spans (bytes , true , MIN_LEN"),
                        "{pattern}: {erased_count}"
                    );
                    assert!(
                        erased_count.contains("direct_find_span (bytes , from)"),
                        "{erased_count}"
                    );
                }
                for body in [
                    &count,
                    &iterator,
                    &callback,
                    &erased_run,
                    &span,
                    &erased_count,
                ] {
                    for forbidden in ["slots", "captures"] {
                        assert!(!body.contains(forbidden), "{pattern}: {body}");
                    }
                }
            }
            assert_eq!(
                chosen_complexity(&facts.operations.count().backends),
                if specialized {
                    ComplexityBound::LinearBytes
                } else {
                    max.map_or(ComplexityBound::PolynomialBytes { degree: 2 }, |max| {
                        ComplexityBound::LinearWithRestart {
                            max_validation_bytes: Some(max),
                            max_candidates: None,
                        }
                    })
                },
                "{pattern}"
            );
            if let Some(backend) = forced {
                assert!(
                    facts
                        .operations
                        .count()
                        .backends
                        .decline_reason(backend)
                        .is_some(),
                    "{pattern}"
                );
            }
        }
    }
}

#[test]
fn nfa_span_count_reports_operation_force_precedence_without_changing_route() {
    for (global, operation, declined) in [
        (None, Some(PlanBackend::Cps), Some(PlanBackend::Cps)),
        (Some(PlanBackend::Nfa), None, Some(PlanBackend::Nfa)),
        (
            Some(PlanBackend::Nfa),
            Some(PlanBackend::Cps),
            Some(PlanBackend::Cps),
        ),
        (
            Some(PlanBackend::Nfa),
            Some(PlanBackend::Dfa),
            Some(PlanBackend::Dfa),
        ),
        (None, Some(PlanBackend::Dfa), Some(PlanBackend::Dfa)),
        (Some(PlanBackend::Nfa), Some(PlanBackend::Span), None),
    ] {
        let mut builder = crate::RegexBuilder::new("NfaForcePrecedence", r"[^é]*Z|");
        if let Some(global) = global {
            builder = builder.force_backend(global);
        }
        if let Some(operation) = operation {
            builder = builder.force_operation_backend(RegexOperation::Count, operation);
        }
        let (tokens, facts) = builder
            .build_reporting()
            .expect("test fixture must compile or produce the expected match");
        assert_eq!(facts.backends.chosen, PlanBackend::Nfa);
        let count = facts.operations.count();
        assert_eq!(count.plan, facts.plans.count);
        assert_eq!(
            count.plan.backend,
            PlanBackend::Span,
            "{global:?}/{operation:?}"
        );
        assert_eq!(count.plan.captures, CapturePlan::Erased);
        assert_eq!(count.plan.advance, AdvancePlan::NonOverlappingForward);
        assert_eq!(
            chosen_complexity(&count.backends),
            ComplexityBound::PolynomialBytes { degree: 2 }
        );
        assert_eq!(count.work.worst_case_per_byte, None);
        let attempts: Vec<_> = count.backends.iter().collect();
        assert_eq!(
            attempts.len(),
            1 + usize::from(declined.is_some()),
            "{global:?}/{operation:?}: {:?}",
            count.backends
        );
        if let Some(declined) = declined {
            let attempt = attempts
                .iter()
                .find(|attempt| attempt.backend == declined)
                .expect("the requested ineligible Count backend is reported");
            assert_eq!(
                attempt.outcome,
                Err(BackendDecline::Other(
                    "no count family for this pattern lowers through this backend"
                ))
            );
            assert_eq!(attempt.complexity, ComplexityBound::Unspecified);
        }
        if operation.is_some() {
            assert!(
                count.backends.decline_reason(PlanBackend::Nfa).is_none(),
                "an operation request must override the global request"
            );
        }
        let body = public_count_body(&tokens.to_string(), "NfaForcePrecedence");
        assert!(
            body.contains("compact_count_spans (bytes , MIN_LEN"),
            "{body}"
        );
        assert!(!body.contains("slots"), "{body}");
    }
}

#[test]
fn portable_nfa_span_count_prices_replay_after_guards_pass() {
    for (pattern, forcing) in [
        (r"[^é]*Z|", &[PlanBackend::Cps, PlanBackend::Dfa][..]),
        (
            r"[^é]*Z|a",
            &[
                PlanBackend::NotGenerated,
                PlanBackend::Cps,
                PlanBackend::Dfa,
            ][..],
        ),
        (r".*Z|", &[PlanBackend::Cps][..]),
        (
            r"\b.*Z|",
            &[
                PlanBackend::NotGenerated,
                PlanBackend::Cps,
                PlanBackend::Dfa,
            ][..],
        ),
    ] {
        for &backend in forcing {
            let builder = crate::RegexBuilder::new("PortableNfaSpan", pattern).dfa(false);
            let builder = if backend == PlanBackend::NotGenerated {
                builder
            } else {
                builder.force_operation_backend(RegexOperation::Count, backend)
            };
            let (tokens, facts) = builder
                .build_reporting()
                .expect("test fixture must compile or produce the expected match");
            assert_eq!(facts.backends.chosen, PlanBackend::Nfa, "{pattern}");
            assert_eq!(facts.operations.count().plan, facts.plans.count);
            assert_eq!(facts.plans.count.captures, CapturePlan::Erased);
            assert_eq!(
                facts.plans.count.advance,
                AdvancePlan::NonOverlappingForward
            );
            let specialized =
                matches!(pattern, r"[^é]*Z|a" | r"\b.*Z|") && backend == PlanBackend::NotGenerated;
            assert_eq!(
                facts.plans.count.backend,
                if specialized {
                    PlanBackend::CountKernel(CountKernel::Record)
                } else {
                    PlanBackend::Span
                },
                "{pattern}"
            );
            assert_eq!(
                chosen_complexity(&facts.operations.count().backends),
                if specialized {
                    ComplexityBound::LinearBytes
                } else {
                    ComplexityBound::PolynomialBytes { degree: 2 }
                },
                "{pattern}"
            );
            if !specialized {
                assert_eq!(facts.operations.count().work.worst_case_per_byte, None);
            }
            let source = tokens.to_string();
            let body = public_count_body(&source, "PortableNfaSpan");
            if specialized {
                let marker = if pattern == r"\b.*Z|" {
                    "word_nullable_tail_chars"
                } else {
                    "UNICODE_UNIT_SUFFIX_SEGMENTS"
                };
                assert!(body.contains(marker), "{pattern}: {body}");
            } else {
                assert!(body.contains("count_spans"), "{pattern}");
                assert!(
                    body.contains("compact_count_spans (bytes , MIN_LEN"),
                    "{pattern}: {body}"
                );
                let iterator =
                    public_module_function_body(&source, "PortableNfaSpan", "compact_count_spans");
                assert!(
                    iterator.contains(":: count_spans (bytes , true , min_len"),
                    "{pattern}: {iterator}"
                );
                assert!(iterator.contains("prepare (bytes , from) ?"), "{iterator}");
                assert!(
                    iterator.contains("compact_find_span (bytes , from)"),
                    "{iterator}"
                );
                let span =
                    public_module_function_body(&source, "PortableNfaSpan", "compact_find_span");
                assert!(span.contains("direct_find_span"), "{pattern}: {span}");
                assert!(!source.contains("PikeTables"), "{pattern}: {source}");
                for reachable in [&body, &iterator, &span] {
                    for forbidden in ["run_from", "captures", "slots"] {
                        assert!(!reachable.contains(forbidden), "{pattern}: {reachable}");
                    }
                }
                let native = native_span_body(&public_module_source(&source, "PortableNfaSpan"));
                assert!(native.contains("byte & 0xC0 != 0x80"), "{native}");
                assert_eq!(facts.plans.count.fallback, FallbackPlan::None);
                if backend != PlanBackend::NotGenerated {
                    assert!(
                        facts
                            .operations
                            .count()
                            .backends
                            .decline_reason(backend)
                            .is_some(),
                        "{pattern}: {backend:?}: {:#?}",
                        facts.operations.count().backends
                    );
                }
            }
        }
    }
    for pattern in [r"[^é]{0,4}Z|", r"\b.{0,4}Z|"] {
        for forced in [None, Some(PlanBackend::Cps), Some(PlanBackend::Dfa)] {
            let builder = crate::RegexBuilder::new("FiniteSpanControl", pattern);
            let builder = match forced {
                Some(backend) => builder.force_operation_backend(RegexOperation::Count, backend),
                None => builder,
            };
            let facts = builder
                .codegen_facts()
                .expect("test fixture must compile or produce the expected match");
            assert_eq!(facts.backends.chosen, PlanBackend::Cps);
            assert_eq!(facts.plans.count.backend, PlanBackend::Cps);
            assert_eq!(
                chosen_complexity(&facts.operations.count().backends),
                ComplexityBound::LinearWithRestart {
                    max_validation_bytes: Some(20),
                    max_candidates: None,
                }
            );
        }
    }
}

#[test]
fn nfa_primary_count_proves_the_complete_iteration() {
    for pattern in [
        r"(?:a|ab)+b|a?",
        r"(?:a|ab)+b|a*?",
        r"(?:a|ab)+b|.",
        r"(?m)^(?:(?:a|ab)+b|a?)",
    ] {
        for forced in [false, true] {
            for bytes in [false, true] {
                let builder = crate::RegexBuilder::new("NfaCountReplay", pattern)
                    .dfa(false)
                    .bytes(bytes);
                let builder = if forced {
                    builder.force_backend(PlanBackend::Nfa)
                } else {
                    builder
                };
                let facts = builder
                    .codegen_facts()
                    .expect("test fixture must compile or produce the expected match");
                assert_eq!(facts.backends.chosen, PlanBackend::Nfa, "{pattern}");
                assert_eq!(
                    facts.plans.count.backend,
                    if !bytes && !forced {
                        PlanBackend::Dfa
                    } else {
                        PlanBackend::Span
                    },
                    "{pattern}/{forced}/{bytes}"
                );
                assert_eq!(
                    chosen_complexity(&facts.operations.count().backends),
                    ComplexityBound::PolynomialBytes { degree: 2 },
                    "{pattern}/{forced}/{bytes}"
                );
                assert_eq!(facts.operations.count().work.worst_case_per_byte, None);
            }
        }
    }
    for (pattern, max) in [
        (r"(?:a|ab){0,4}b|a?", 36),
        (r"abc", 12),
        (r"abc|def|ghi", 12),
    ] {
        for bytes in [false, true] {
            let facts = crate::RegexBuilder::new("FiniteNfaCount", pattern)
                .bytes(bytes)
                .force_backend(PlanBackend::Nfa)
                .codegen_facts()
                .expect("test fixture must compile or produce the expected match");
            assert_eq!(facts.plans.count.backend, PlanBackend::Span);
            assert_eq!(
                chosen_complexity(&facts.operations.count().backends),
                ComplexityBound::LinearWithRestart {
                    max_validation_bytes: Some(max),
                    max_candidates: None,
                }
            );
        }
    }
    let facts = crate::RegexBuilder::new("BeginningNfaCount", r"\A(?:(?:a|ab)+b|a?)")
        .force_backend(PlanBackend::Nfa)
        .codegen_facts()
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        chosen_complexity(&facts.operations.count().backends),
        chosen_complexity(&facts.backends)
    );
    assert!(matches!(
        chosen_complexity(&facts.backends),
        ComplexityBound::LinearBytesTimesStates { .. }
    ));
}

#[test]
fn unit_fallback_suffix_count_is_structural_and_linear() {
    for pattern in [
        r".*Z|a",
        r"(.*Z|a?)",
        r".*Z|[ab]",
        r"(?s:.*)Z|é?",
        r"[^X]*Z|X?",
        r".*Z|(?i:a)",
        r"\b.*Z|a?",
        r"(?-u:\b).*Z|a",
        r"(\b.*Z|a)",
        r"(\b.*Z|[ab])",
        r"(\b[^X]*Z|X?)",
        r"[^é]*Z|a",
        r"([^é]*Z|a?)",
        r"[^😃]*Z|😃",
        r"[^\u{301}]*Z|[ab]?",
        r"\B.*Z|a",
        r"(\B.*Z|a?)",
        r"((?-u:\B).*Z|a)",
        r"((?-u:\B).*Z|a?)",
        r"((?s:\B.*)Z|a?)",
        r"((?-u:\B)(?s:.*)Z|a?)",
        r"(\B[^X]*Z|a?)",
        r"((?-u:\B)[^X]*Z|a?)",
        r"(\b[^é]*Z|a)",
        r"(\b[^é]*Z|a?)",
        r"((?-u:\b)[^é]*Z|a?)",
        r"(\B[^é]*Z|a?)",
        r"((?-u:\B)[^é]*Z|a?)",
        r"(\b[^😃]*Z|é)",
        r"(\B[^😃]*Z|é?)",
        r"((?-u:\B)[^\u{301}]*Z|[a\u{301}]?)",
    ] {
        let (tokens, facts) = crate::RegexBuilder::new("UnitSuffix", pattern)
            .build_reporting()
            .expect("test fixture must compile or produce the expected match");
        assert!(
            tokens.to_string().contains("suffix_segment_end"),
            "{pattern}"
        );
        assert_eq!(
            facts.plans.count.backend,
            PlanBackend::CountKernel(CountKernel::Record),
            "{pattern}"
        );
        assert_eq!(
            chosen_complexity(&facts.operations.count().backends),
            ComplexityBound::LinearBytes,
            "{pattern}"
        );
        assert_eq!(facts.plans.count.candidate, CandidateSource::EveryPosition);
        assert_ne!(
            facts.operations.count().work.calibration,
            WorkCalibration::MeasuredHeldOut
        );
    }
    for pattern in [
        r"a|.*Z",
        r".+Z|a",
        r".*ZZ|a?",
        r".*é|a",
        r".*\n|a?",
        r"(?i:.*Z)|a",
        r".*Z|a??",
        r".*Z|a*",
        r".*Z|ab",
        r".{0,4}Z|a?",
        r".*Z\b|a?",
        r"\B.+Z|a?",
        r"(\B[^é]*Z|a{0,2})",
        r"(\b[^é]+Z|a?)",
        r"(\B[^é]*?Z|a?)",
        r"(\b[^é😃]*Z|a?)",
        r"\b.*Z|a*?",
    ] {
        let tokens = crate::RegexBuilder::new("UnitSuffixControl", pattern)
            .build()
            .expect("test fixture must compile or produce the expected match");
        assert!(
            !tokens.to_string().contains("suffix_segment_end"),
            "{pattern}"
        );
    }
    for pattern in [r"(?>.*)Z|a?", r"(?>.*Z)|a?", r".*Z|(?>ab?)", r".*Z|(?=a)"] {
        let tokens = crate::RegexBuilder::new("UnitSuffixAtomicControl", pattern)
            .dialect(crate::dialect::Dialect::DotNet)
            .build()
            .expect("test fixture must compile or produce the expected match");
        assert!(
            !tokens.to_string().contains("suffix_segment_end"),
            "{pattern}"
        );
    }
    let tokens = crate::RegexBuilder::new("AtomicOptionalUnit", r".*Z|(?>a?)")
        .dialect(crate::dialect::Dialect::DotNet)
        .build()
        .expect("test fixture must compile or produce the expected match");
    assert!(tokens.to_string().contains("suffix_segment_end"));
    for builder in [
        crate::RegexBuilder::new("UnitSuffixBytes", r".*Z|a?").bytes(true),
        crate::RegexBuilder::new("UnitSuffixNoHeuristics", r".*Z|a?").heuristics(false),
        crate::RegexBuilder::new("UnitSuffixReverse", r".*Z|a?")
            .dialect(crate::dialect::Dialect::DotNet)
            .right_to_left(true),
    ] {
        assert!(
            !builder
                .build()
                .expect("test fixture must compile or produce the expected match")
                .to_string()
                .contains("suffix_segment_end")
        );
    }
}

#[test]
fn class_unit_suffix_count_is_structural_and_linear() {
    for pattern in [
        r"(a*Z|a)",
        r"(a*Z|a?)",
        r"([aZ]*Z|a?)",
        r"([a-z]*Z|é?)",
        r"([aé]*Z|a?)",
        r"([aéZ]*Z|é?)",
        r"([^éX]*Z|a?)",
        r"(\B[aZ]*Z|a)",
        r"(\B[aZ]*Z|a?)",
        r"(\b[aéZ]*Z|a?)",
        r"(\B[aéZ]*Z|é?)",
        r"((?-u:\b)[aé]*Z|a?)",
        r"((?-u:\B)[aéZ]*Z|a?)",
        r"(\B[aZ\u{301}]*Z|[a\u{301}]?)",
        r"(\b[^éX]*Z|a?)",
        r"((?-u:\B)[^éX]*Z|a?)",
    ] {
        let (tokens, facts) = crate::RegexBuilder::new("ClassUnitSuffix", pattern)
            .build_reporting()
            .expect("test fixture must compile or produce the expected match");
        let source = tokens.to_string();
        assert!(source.contains("unit_suffix_end"), "{pattern}");
        assert!(
            source.contains("let mut segment_from = from + width"),
            "{pattern}"
        );
        assert_eq!(
            facts.plans.count.backend,
            PlanBackend::CountKernel(CountKernel::Record),
            "{pattern}"
        );
        assert_eq!(
            chosen_complexity(&facts.operations.count().backends),
            ComplexityBound::LinearBytes,
            "{pattern}"
        );
        assert_ne!(
            facts.operations.count().work.calibration,
            WorkCalibration::MeasuredHeldOut
        );
    }
    for pattern in [
        r"([aZ]*?Z|a?)",
        r"([aZ]{0,4}Z|a?)",
        r"([aZ]*ZZ|a?)",
        r"([aZ]*é|a?)",
        r"([aZ]*Z\b|a?)",
        r"([aZ]*Z|a*)",
        r"([aZ]*Z|a{0,2})",
        r"((?i:[aZ]*Z)|a?)",
        r".*\n|a?",
        r"[^Z]*Z|a?",
        r"(\B[^X]*X|a?)",
    ] {
        let source = crate::RegexBuilder::new("ClassUnitControl", pattern)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(!source.contains("unit_suffix_end"), "{pattern}");
    }
    for pattern in [r"([aZ]*+Z|a?)", r"([aéZ]*+Z|a?)"] {
        let source = crate::RegexBuilder::new("PossessiveClassControl", pattern)
            .dialect(crate::dialect::Dialect::Pcre)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(!source.contains("unit_suffix_end"), "{pattern}");
    }
    let source = crate::RegexBuilder::new("DisjointPossessiveUnit", r"(a*+Z|a?)")
        .dialect(crate::dialect::Dialect::Pcre)
        .build()
        .expect("test fixture must compile or produce the expected match")
        .to_string();
    assert!(source.contains("unit_suffix_end"));
}

#[test]
fn class_nullable_suffix_count_is_structural_and_linear() {
    for pattern in [
        r"(a*Z|)",
        r"(a*Z|a*?)",
        r"([aZ]*Z|a*?)",
        r"([a-z]*Z)?",
        r"([aé]*Z|a*?)",
        r"([aéZ]*Z)?",
        r"([^éX]*Z|)",
        r"(\B[aZ]*Z|)",
        r"(\B[aZ]*Z|a*?)",
        r"(\b[aéZ]*Z)?",
        r"(\B[aéZ]*Z|a*?)",
        r"((?-u:\b)[aé]*Z|)",
        r"((?-u:\B)[aéZ]*Z|a*?)",
        r"(\B[aZ\u{301}]*Z|a*?)",
        r"(\b[^éX]*Z|)",
        r"((?-u:\B)[^éX]*Z)?",
        r"([aZ]*Z|a??)",
        r"(\B[aéZ]*Z|a{0,2}?)",
        r"(\B[^é😃]*Z|a*?)",
    ] {
        let (tokens, facts) = crate::RegexBuilder::new("ClassNullableSuffix", pattern)
            .build_reporting()
            .expect("test fixture must compile or produce the expected match");
        let source = tokens.to_string();
        assert!(source.contains("unit_suffix_end"), "{pattern}");
        let count = source
            .rsplit_once("pub fn count")
            .expect("test fixture must compile or produce the expected match")
            .1;
        let guard = count
            .split_once("let mut count")
            .expect("test fixture must compile or produce the expected match")
            .0;
        assert!(guard.contains("last_byte_from"), "{pattern}: {guard}");
        assert!(!guard.contains("return 0"), "{pattern}: {guard}");
        assert_eq!(
            facts.plans.count.backend,
            PlanBackend::CountKernel(CountKernel::Record),
            "{pattern}"
        );
        assert_eq!(
            chosen_complexity(&facts.operations.count().backends),
            ComplexityBound::LinearBytes,
            "{pattern}"
        );
        assert_ne!(
            facts.operations.count().work.calibration,
            WorkCalibration::MeasuredHeldOut
        );
    }
    for pattern in [
        r"([aZ]*?Z|)",
        r"([aZ]{0,4}Z|)",
        r"([aZ]*ZZ|)",
        r"([aZ]*é|)",
        r"([aZ]*Z\b|)",
        r"([aZ]*Z|a*)",
        r"([aZ]*Z|a{0,2})",
        r"([aZ]*Z|a+?)",
        r"([aZ]*Z)??",
        r"((?i:[aZ]*Z)|)",
        r".*\n|",
        r"[^Z]*Z|",
        r"(\B[^X]*X|)",
    ] {
        let source = crate::RegexBuilder::new("ClassNullableControl", pattern)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(!source.contains("unit_suffix_end"), "{pattern}");
    }
    for pattern in [r"([aZ]*+Z|)", r"([aéZ]*+Z|a*?)"] {
        let source = crate::RegexBuilder::new("PossessiveNullableControl", pattern)
            .dialect(crate::dialect::Dialect::Pcre)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(!source.contains("unit_suffix_end"), "{pattern}");
    }
    let source = crate::RegexBuilder::new("DisjointPossessiveEmpty", r"(a*+Z|)")
        .dialect(crate::dialect::Dialect::Pcre)
        .build()
        .expect("test fixture must compile or produce the expected match")
        .to_string();
    assert!(source.contains("unit_suffix_end"));
}

#[test]
fn positive_minimum_class_nullable_suffix_count_is_scalar_bounded() {
    for pattern in [
        r"(a+Z|)",
        r"(a{2,}Z|a*?)",
        r"([aZ]{2,}Z|a*?)",
        r"([a-z]{3,}Z)?",
        r"([aé]{2,}Z|a*?)",
        r"([aéZ]{2,}Z)?",
        r"([^éX]{2,}Z|)",
        r"(\B[aZ]+Z|)",
        r"(\B[aZ]{2,}Z|a*?)",
        r"(\b[aéZ]{2,}Z)?",
        r"(\B[aéZ]{2,}Z|a*?)",
        r"((?-u:\b)[aé]{2,}Z|)",
        r"((?-u:\B)[aéZ]{2,}Z|a*?)",
        r"(\B[aZ\u{301}]{2,}Z|a*?)",
        r"(\b[^éX]{3,}Z|)",
        r"((?-u:\B)[^éX]{2,}Z)?",
        r"([aZ]+Z|a??)",
        r"(\B[aéZ]{3,}Z|a{0,2}?)",
        r"(\B[^é😃]{2,}Z|a*?)",
    ] {
        let (tokens, facts) = crate::RegexBuilder::new("PositiveMinimumEmpty", pattern)
            .build_reporting()
            .expect("test fixture must compile or produce the expected match");
        let source = tokens.to_string();
        assert!(source.contains("unit_scalar_count"), "{pattern}");
        assert!(source.contains("consumed_scalars"), "{pattern}");
        assert!(source.contains("checked_sub"), "{pattern}");
        let count = source
            .rsplit_once("pub fn count")
            .expect("test fixture must compile or produce the expected match")
            .1;
        let guard = count
            .split_once("let mut count")
            .expect("test fixture must compile or produce the expected match")
            .0;
        assert!(guard.contains("last_byte_from"), "{pattern}");
        assert!(!guard.contains("return 0"), "{pattern}");
        assert_eq!(
            facts.plans.count.backend,
            PlanBackend::CountKernel(CountKernel::Record),
            "{pattern}"
        );
        assert_eq!(
            chosen_complexity(&facts.operations.count().backends),
            ComplexityBound::LinearBytes,
            "{pattern}"
        );
        assert_ne!(
            facts.operations.count().work.calibration,
            WorkCalibration::MeasuredHeldOut
        );
    }
    for pattern in [
        r"([aZ]{2,4}Z|)",
        r"([aZ]{2,}?Z|)",
        r"([aZ]{2,}ZZ|)",
        r"([aZ]{2,}é|)",
        r"([aZ]{2,}Z\b|)",
        r"([aZ]{2,}Z|a+?)",
        r"([aZ]{2,}Z)??",
        r"((?i:[aZ]{2,}Z)|)",
    ] {
        let source = crate::RegexBuilder::new("PositiveMinimumControl", pattern)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(!source.contains("unit_scalar_count"), "{pattern}");
    }
    for (pattern, specialized) in [
        (r"([aZ]{2,}+Z|)", false),
        (r"([aéZ]{2,}+Z|a*?)", false),
        (r"(a{2,}+Z|)", true),
    ] {
        let source = crate::RegexBuilder::new("PositiveMinimumPossessive", pattern)
            .dialect(crate::dialect::Dialect::Pcre)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert_eq!(
            source.contains("unit_scalar_count"),
            specialized,
            "{pattern}"
        );
    }
}

#[test]
fn positive_minimum_scalar_suffix_count_is_structural_and_linear() {
    for pattern in [
        r"(a+Z|a)",
        r"(a{2,}Z|a?)",
        r"([aZ]{2,}Z|a?)",
        r"([a-z]{3,}Z|é?)",
        r"([aé]{2,}Z|a?)",
        r"([aéZ]{2,}Z|é?)",
        r"([^éX]{2,}Z|a?)",
        r"(\B[aZ]+Z|a)",
        r"(\B[aZ]{2,}Z|a?)",
        r"(\b[aéZ]{2,}Z|a?)",
        r"(\B[aéZ]{2,}Z|é?)",
        r"((?-u:\b)[aé]{2,}Z|a?)",
        r"((?-u:\B)[aéZ]{2,}Z|a?)",
        r"(\B[aZ\u{301}]{2,}Z|[a\u{301}]?)",
        r"(\b[^éX]{3,}Z|a?)",
        r"((?-u:\B)[^éX]{2,}Z|a?)",
        r"(\B[aZ]{2,}Z|Z?)",
        r"([aéZ]{2,}Z|[^é]?)",
    ] {
        let (tokens, facts) = crate::RegexBuilder::new("PositiveMinimumScalar", pattern)
            .build_reporting()
            .expect("test fixture must compile or produce the expected match");
        let source = tokens.to_string();
        assert!(source.contains("unit_scalar_count"), "{pattern}");
        assert!(source.contains("consumed_scalars"), "{pattern}");
        assert!(source.contains("checked_sub"), "{pattern}");
        let count = source
            .rsplit_once("pub fn count")
            .expect("test fixture must compile or produce the expected match")
            .1;
        let guard = count
            .split_once("let mut count")
            .expect("test fixture must compile or produce the expected match")
            .0;
        assert!(!guard.contains("filter"), "{pattern}: {guard}");
        assert_eq!(
            facts.plans.count.backend,
            PlanBackend::CountKernel(CountKernel::Record),
            "{pattern}"
        );
        assert_eq!(
            chosen_complexity(&facts.operations.count().backends),
            ComplexityBound::LinearBytes,
            "{pattern}"
        );
        assert_ne!(
            facts.operations.count().work.calibration,
            WorkCalibration::MeasuredHeldOut
        );
    }
    for pattern in [
        r"([aZ]{2,4}Z|a?)",
        r"([aZ]{2,}?Z|a?)",
        r"([aZ]{2,}ZZ|a?)",
        r"([aZ]{2,}é|a?)",
        r"([aZ]{2,}Z\b|a?)",
        r"([aZ]{2,}Z|a*)",
        r"([aZ]{2,}Z|a{0,2})",
        r"((?i:[aZ]{2,}Z)|a?)",
    ] {
        let source = crate::RegexBuilder::new("PositiveMinimumScalarControl", pattern)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(!source.contains("unit_scalar_count"), "{pattern}");
    }
    for (pattern, specialized) in [
        (r"([aZ]{2,}+Z|a?)", false),
        (r"([aéZ]{2,}+Z|é?)", false),
        (r"(a{2,}+Z|a?)", true),
    ] {
        let source = crate::RegexBuilder::new("PositiveMinimumScalarAtomic", pattern)
            .dialect(crate::dialect::Dialect::Pcre)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert_eq!(
            source.contains("unit_scalar_count"),
            specialized,
            "{pattern}"
        );
    }
}

#[test]
fn nonboundary_unit_suffix_count_rejects_before_scalar_walk() {
    for pattern in [
        r"(\B.*Z|a)",
        r"((?-u:\B).*Z|a)",
        r"((?s:\B.*)Z|a)",
        r"(\B[^X]*Z|a)",
    ] {
        let source = crate::RegexBuilder::new("RequiredNonboundaryUnit", pattern)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        let count = source
            .rsplit_once("pub fn count")
            .expect("test fixture must compile or produce the expected match")
            .1;
        let (guard, walk) = count
            .split_once("let mut count")
            .expect("test fixture must compile or produce the expected match");
        assert!(guard.contains("return 0"), "{pattern}: {guard}");
        assert!(walk.contains("suffix_segment_end"), "{pattern}");
    }
    for pattern in [r"(\B.*Z|a?)", r"((?-u:\B).*Z|a?)"] {
        let source = crate::RegexBuilder::new("OptionalNonboundaryUnit", pattern)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        let count = source
            .rsplit_once("pub fn count")
            .expect("test fixture must compile or produce the expected match")
            .1;
        let guard = count
            .split_once("let mut count")
            .expect("test fixture must compile or produce the expected match")
            .0;
        assert!(!guard.contains("return 0"), "{pattern}: {guard}");
    }
}

#[test]
fn guarded_nullable_suffix_count_is_structural_and_linear() {
    for pattern in [
        r"\b.*Z|a*?",
        r"\b.*Z|",
        r"(?-u:\b).*Z|a*?",
        r"(\b.*Z|a*?)",
        r"(\b[^X]*Z|b*?)",
        r"((?-u:\b).*Z|a*?)",
        r"((?-u:\b)[^X]*Z|a*?)",
        r"(\b.*Z|)",
        r"((?s:\b.*)Z|a*?)",
        r"(\b.*!|a*?)",
        r"((?-u:\b).*!|a*?)",
        r"((\b.*Z)?)",
        r"\b[^é]*Z|a*?",
        r"(\b[^é]*Z|a*?)",
        r"((?-u:\b)[^é]*Z|a*?)",
        r"(\b[^😃]*Z|a*?)",
        r"((?-u:\b)[^😃]*Z|a*?)",
        r"(\b[^\u{301}]*Z|a*?)",
        r"((?-u:\b)[^\u{301}]*Z|a*?)",
        r"(\b[^é]*Z|)",
        r"((?-u:\b)[^é]*!|a*?)",
        r"\B.*Z|a*?",
        r"(\B.*Z|a*?)",
        r"((?-u:\B).*Z|a*?)",
        r"((?s:\B.*)Z|a*?)",
        r"((?-u:\B)(?s:.*)Z|a*?)",
        r"(\B[^X]*Z|a*?)",
        r"((?-u:\B)[^X]*Z|a*?)",
        r"(\B[^é]*Z|a*?)",
        r"((?-u:\B)[^é]*Z|a*?)",
        r"(\B[^😃]*Z|a*?)",
        r"((?-u:\B)[^😃]*Z|a*?)",
        r"(\B[^\u{301}]*Z|a*?)",
        r"((?-u:\B)[^\u{301}]*Z|a*?)",
        r"(\B.*Z|)",
        r"((\B[^é]*Z)?)",
        r"((?-u:\B)[^é]*Z|)",
        r"(((?-u:\B)[^😃]*Z)?)",
    ] {
        let (tokens, facts) = crate::RegexBuilder::new("GuardedNullableSuffix", pattern)
            .build_reporting()
            .expect("test fixture must compile or produce the expected match");
        assert!(
            tokens.to_string().contains("word_nullable_tail_chars"),
            "{pattern}"
        );
        assert_eq!(
            facts.plans.count.backend,
            PlanBackend::CountKernel(CountKernel::Record)
        );
        assert_eq!(facts.plans.count.candidate, CandidateSource::EveryPosition);
        assert_eq!(
            chosen_complexity(&facts.operations.count().backends),
            ComplexityBound::LinearBytes
        );
        assert_ne!(
            facts.operations.count().work.calibration,
            WorkCalibration::MeasuredHeldOut
        );
    }
    for pattern in [
        r"(\B.+Z|a*?)",
        r"(\B[^é]*?Z|a*?)",
        r"(\B[^é]*ZZ|a*?)",
        r"(\B[^é]*é|a*?)",
        r"(\B[^é]*Z\b|a*?)",
        r"(\B[^é😃]*Z|a*?)",
        r"(\B[^é]*Z|a*)",
        r"(\B[^\u{301}]{0,4}Z|a*?)",
        r"(\b.+Z|a*?)",
        r"(\b.*?Z|a*?)",
        r"(\b.*ZZ|a*?)",
        r"(\b.*é|a*?)",
        r"(\b.*Z\b|a*?)",
        r"(\b[^é😃]*Z|a*?)",
        r"(\b[^X]*X|a*?)",
        r"(\b.*Z|a*)",
        r"(\b.{0,4}Z|a*?)",
        r"(\b(?i:.*Z)|a*?)",
    ] {
        assert!(
            !crate::RegexBuilder::new("GuardedNullableControl", pattern)
                .build()
                .expect("test fixture must compile or produce the expected match")
                .to_string()
                .contains("word_nullable_tail_chars"),
            "{pattern}"
        );
    }
    for builder in [
        crate::RegexBuilder::new("GuardedNullableBytes", r"(\b.*Z|a*?)").bytes(true),
        crate::RegexBuilder::new("GuardedNullableNoHeuristics", r"(\b.*Z|a*?)").heuristics(false),
        crate::RegexBuilder::new("GuardedNullableNfa", r"(\b.*Z|a*?)")
            .force_backend(PlanBackend::Nfa),
        crate::RegexBuilder::new("GuardedNullableCps", r"(\b.*Z|a*?)")
            .force_operation_backend(RegexOperation::Count, PlanBackend::Cps),
        crate::RegexBuilder::new("GuardedNullableDfa", r"(\b.*Z|a*?)")
            .force_operation_backend(RegexOperation::Count, PlanBackend::Dfa),
        crate::RegexBuilder::new("NonboundaryBytes", r"(\B.*Z|a*?)").bytes(true),
        crate::RegexBuilder::new("NonboundaryNoHeuristics", r"(\B.*Z|a*?)").heuristics(false),
        crate::RegexBuilder::new("NonboundaryNfa", r"(\B.*Z|a*?)").force_backend(PlanBackend::Nfa),
        crate::RegexBuilder::new("NonboundaryCps", r"(\B.*Z|a*?)")
            .force_operation_backend(RegexOperation::Count, PlanBackend::Cps),
        crate::RegexBuilder::new("NonboundaryDfa", r"(\B.*Z|a*?)")
            .force_operation_backend(RegexOperation::Count, PlanBackend::Dfa),
    ] {
        assert!(
            !builder
                .build()
                .expect("test fixture must compile or produce the expected match")
                .to_string()
                .contains("word_nullable_tail_chars")
        );
    }
}

#[test]
fn nullable_greedy_suffix_count_is_structural_and_linear() {
    for pattern in [
        r".*Z|a*?",
        r"(.*Z|a*?)",
        r"(?s:.*)Z|a*?",
        r"[^X]*Z|b*?",
        r".*Z|",
    ] {
        let (tokens, facts) = crate::RegexBuilder::new("NullableSuffix", pattern)
            .build_reporting()
            .expect("test fixture must compile or produce the expected match");
        assert!(
            tokens.to_string().contains("nullable_tail_chars"),
            "{pattern}"
        );
        assert_eq!(
            facts.plans.count.backend,
            PlanBackend::CountKernel(CountKernel::Record)
        );
        assert_eq!(facts.plans.count.candidate, CandidateSource::EveryPosition);
        assert_eq!(
            chosen_complexity(&facts.operations.count().backends),
            ComplexityBound::LinearBytes
        );
        assert_ne!(
            facts.operations.count().work.calibration,
            WorkCalibration::MeasuredHeldOut
        );
    }
    for pattern in [
        r"a*?|.*Z",
        r".+Z|a*?",
        r"(?i:.*Z)|a*?",
        r".*ZZ|a*?",
        r".*Z|a*",
        r".*\n|a*?",
        r".*é|a*?",
    ] {
        let tokens = crate::RegexBuilder::new("NullableSuffixControl", pattern)
            .build()
            .expect("test fixture must compile or produce the expected match");
        assert!(
            !tokens.to_string().contains("nullable_tail_chars"),
            "{pattern}"
        );
    }
    for pattern in [r"(?>.*)Z|a*?", r"(?>.*Z)|a*?", r".*Z|(?=a)"] {
        let tokens = crate::RegexBuilder::new("NullableSuffixAtomicControl", pattern)
            .dialect(crate::dialect::Dialect::DotNet)
            .build()
            .expect("test fixture must compile or produce the expected match");
        assert!(
            !tokens.to_string().contains("nullable_tail_chars"),
            "{pattern}"
        );
    }
    let tokens = crate::RegexBuilder::new("NullableSuffixBytes", r".*Z|a*?")
        .bytes(true)
        .build()
        .expect("test fixture must compile or produce the expected match");
    assert!(!tokens.to_string().contains("nullable_tail_chars"));
}

#[test]
fn finite_generic_count_reports_a_restart_bound_without_a_generated_kernel() {
    for pattern in [
        r"; {0,2}HP ([^/]{1,4})(?: Build|\) AppleWebKit)",
        r"; {0,2}HP ([^/]{0,4})(?: Build|\) AppleWebKit)",
    ] {
        for bytes in [false, true] {
            let (tokens, facts) = crate::RegexBuilder::new("GenericCount", pattern)
                .bytes(bytes)
                .force_backend(PlanBackend::Cps)
                .build_reporting()
                .expect("test fixture must compile or produce the expected match");
            assert_eq!(facts.plans.count.backend, PlanBackend::NotGenerated);
            assert!(!tokens.to_string().contains("pub fn count"));
            assert!(matches!(
                chosen_complexity(&facts.operations.count().backends),
                ComplexityBound::LinearWithRestart {
                    max_validation_bytes: Some(_),
                    max_candidates: None,
                }
            ));
            assert_ne!(
                facts.operations.count().work.calibration,
                WorkCalibration::MeasuredHeldOut
            );
        }
    }
    let facts = crate::RegexBuilder::new(
        "UnboundedGenericCount",
        r"; {0,2}HP ([^/]+)(?: Build|\) AppleWebKit)",
    )
    .force_backend(PlanBackend::Cps)
    .codegen_facts()
    .expect("test fixture must compile or produce the expected match");
    assert_eq!(facts.plans.count.backend, PlanBackend::NotGenerated);
    assert_eq!(
        chosen_complexity(&facts.operations.count().backends),
        ComplexityBound::Unspecified
    );
}

#[test]
fn shared_opener_record_count_reports_necessary_prefix_and_field_validation() {
    for (prefix, width) in [(";", 1), (";!", 2), (r"\|", 1), ("(?i:;)", 1)] {
        let pattern = format!(r"{prefix} {{0,2}}HP ([A-Z]{{1,50}})(?: Build|\) AppleWebKit)");
        let (tokens, facts) = crate::RegexBuilder::new("RecordPrefix", &pattern)
            .build_reporting()
            .expect("test fixture must compile or produce the expected match");
        let source = tokens.to_string();
        let count = public_count_body(&source, "RecordPrefix");
        assert!(count.contains("BOUNDED_FIELD_OPENER"), "{pattern}: {count}");
        assert!(count.contains("finder . find (bytes , from)"), "{count}");
        assert!(count.contains(&format!("start + {width}usize")), "{count}");
        assert!(count.contains("while length < 2usize"), "{count}");
        assert!(count.contains("while length < 50usize"), "{count}");
        assert!(count.contains("if length < 1usize"), "{count}");
        assert!(count.contains("starts_with (b\"HP \")"), "{count}");
        assert!(count.contains("starts_with (b\" Build\")"), "{count}");
        assert!(
            count.contains("starts_with (b\") AppleWebKit\")"),
            "{count}"
        );
        assert!(count.contains("from = end"), "{count}");
        assert!(count.contains("from = start + 1"), "{count}");
        assert!(!count.contains("count_spans"), "{count}");
        assert!(!count.contains("caps"), "{count}");
        let plan = facts.plans.count;
        assert_eq!(plan.backend, PlanBackend::CountKernel(CountKernel::Record));
        assert_eq!(plan.candidate, CandidateSource::Literal);
        assert_eq!(plan.validator, ValidatorPlan::ConfirmedPrefix);
        assert_eq!(plan.extent, MatchExtent::Validator);
        assert_eq!(
            plan.required.content,
            RequiredContent::Literal { bytes: width }
        );
        assert_eq!(plan.required.folding, RequiredFolding::Exact);
        assert_eq!(plan.required.direction, RequiredDirection::Forward);
        assert_eq!(plan.required.position, RequiredPosition::Anywhere);
        assert_eq!(plan.required.exactness, RequiredExactness::Superset);
        assert_eq!(
            plan.required.candidate_advance,
            CandidateAdvance::NextPosition
        );
        assert_eq!(plan.required.verification_distance, 0);
        assert!(plan.required.estimated_density < u32::MAX);
        assert_ne!(
            facts.operations.count().work.calibration,
            WorkCalibration::MeasuredHeldOut
        );
    }
}

#[test]
fn finite_prefix_count_uses_unfused_forward_entries_without_changing_search() {
    for prefix in [";", "!", r"\|", r"\."] {
        for bytes in [false, true] {
            let pattern = format!(r"{prefix} {{0,2}}HP ([^/]{{1,50}})(?: Build|\) AppleWebKit)");
            let (tokens, facts) = crate::RegexBuilder::new("PrefixCount", &pattern)
                .bytes(bytes)
                .force_operation_backend(RegexOperation::Count, PlanBackend::Cps)
                .build_reporting()
                .expect("test fixture must compile or produce the expected match");
            assert_eq!(facts.operations.count().backends.chosen, PlanBackend::Cps);
            let plan = facts.plans.count;
            assert_eq!(plan.candidate, CandidateSource::Literal, "{pattern}");
            assert_eq!(plan.validator, ValidatorPlan::Ast, "{pattern}");
            assert_eq!(
                plan.required.content,
                RequiredContent::Literal { bytes: 1 },
                "{pattern}"
            );
            assert_eq!(plan.required.folding, RequiredFolding::Exact, "{pattern}");
            assert_eq!(
                plan.required.direction,
                RequiredDirection::Forward,
                "{pattern}"
            );
            assert_eq!(
                plan.required.position,
                RequiredPosition::Anywhere,
                "{pattern}"
            );
            assert_eq!(
                plan.required.exactness,
                RequiredExactness::Superset,
                "{pattern}"
            );
            assert_eq!(
                plan.required.candidate_advance,
                CandidateAdvance::NextPosition,
                "{pattern}"
            );
            assert_eq!(plan.required.verification_distance, 0, "{pattern}");
            assert_ne!(
                facts.operations.count().work.calibration,
                WorkCalibration::MeasuredHeldOut,
                "{pattern}"
            );
            let out = tokens.to_string();
            let count = selected_count::body(tokens, "PrefixCount");
            assert!(count.contains("find_byte_set (bytes , start"), "{pattern}");
            assert!(count.contains("find_byte_set (bytes , 0"), "{pattern}");
            assert!(count.contains("start <= first_prefix_start"), "{pattern}");
            assert!(
                count
                    .find("first_prefix_start")
                    .expect("test fixture must compile or produce the expected match")
                    < count
                        .find("REQUIRED_LITERAL")
                        .expect("test fixture must compile or produce the expected match"),
                "{pattern}"
            );
            assert!(count.contains("run_forward"), "{pattern}");
            assert!(!count.contains("next_start"), "{pattern}");
            assert!(!count.contains("run_forward_confirmed"), "{pattern}");
            assert!(out.contains("fn next_start"), "{pattern}");
        }
    }
}

#[test]
fn folded_prefix_count_reports_the_exact_punctuation_scanner() {
    for bytes in [false, true] {
        let (_, facts) = crate::RegexBuilder::new(
            "FoldedPrefixPlan",
            r"(?i)! {0,2}HP ([^/]{1,4})(?: Build|\) AppleWebKit)",
        )
        .bytes(bytes)
        .force_operation_backend(RegexOperation::Count, PlanBackend::Cps)
        .build_reporting()
        .expect("test fixture must compile or produce the expected match");
        assert_eq!(facts.plans.count.candidate, CandidateSource::Literal);
        assert_eq!(
            facts.plans.count.required.content,
            RequiredContent::Literal { bytes: 1 }
        );
        assert_eq!(facts.plans.count.required.folding, RequiredFolding::Exact);
        assert_eq!(
            facts.plans.count.required.direction,
            RequiredDirection::Forward
        );
        assert_eq!(facts.plans.count.required.verification_distance, 0);
    }
}

#[test]
fn prefix_count_requires_a_single_ascii_punctuation_literal_and_regular_bound() {
    for pattern in [
        r"a {0,2}HP ([^/]{1,50})(?: Build|\) AppleWebKit)",
        r";! {0,2}HP ([^/]{1,50})(?: Build|\) AppleWebKit)",
        r"; {0,2}HP ([^/]+)(?: Build|\) AppleWebKit)",
        r"(?=.*Build); {0,2}HP ([^/]{1,50})(?: Build|\) AppleWebKit)",
    ] {
        let (tokens, facts) = crate::RegexBuilder::new("OtherPrefixCount", pattern)
            .dialect(crate::dialect::Dialect::DotNet)
            .force_operation_backend(RegexOperation::Count, PlanBackend::Cps)
            .build_reporting()
            .expect("test fixture must compile or produce the expected match");
        let out = tokens.to_string();
        if let Some((_, count)) = out.rsplit_once("pub fn count") {
            assert!(!count.contains("find_byte_set (bytes , start"), "{pattern}");
        }
        if facts.plans.count.backend == PlanBackend::Cps {
            assert_eq!(
                facts.plans.count.candidate,
                CandidateSource::EveryPosition,
                "{pattern}"
            );
        }
    }
}

#[test]
fn finite_hybrid_count_cps_alternative_keeps_the_primary_and_local_entry() {
    for bytes in [false, true] {
        let pattern = r"; {0,2}HP ([^/]{1,4})(?: Build|\) AppleWebKit)";
        let builder = crate::RegexBuilder::new("HybridCountCps", pattern).bytes(bytes);
        let selected = builder
            .clone()
            .codegen_facts()
            .expect("test fixture must compile or produce the expected match");
        assert_eq!(selected.backends.chosen, PlanBackend::Dfa);
        assert_eq!(
            selected.operations.count().backends.chosen,
            if bytes {
                PlanBackend::Dfa
            } else {
                PlanBackend::CountKernel(CountKernel::Record)
            }
        );
        let (_, automatic) = emitted_count_proof(&builder, "HybridCountCps");
        if bytes {
            assert!(
                automatic.contains("count_f_find_end (bytes , from , COUNT_TERMINATOR)"),
                "{automatic}"
            );
            assert!(automatic.contains("from = end"), "{automatic}");
        } else {
            for required in [
                "BOUNDED_FIELD_OPENER",
                "while length < 2usize",
                "while length < 4usize",
                "starts_with (b\"HP \")",
                "starts_with (b\" Build\")",
                "starts_with (b\") AppleWebKit\")",
                "from = end",
                "from = start + 1",
            ] {
                assert!(automatic.contains(required), "{required}: {automatic}");
            }
        }
        assert!(!automatic.contains("count_spans"), "{automatic}");
        let (tokens, forced) = builder
            .force_operation_backend(RegexOperation::Count, PlanBackend::Cps)
            .build_reporting()
            .expect("test fixture must compile or produce the expected match");
        assert_eq!(forced.backends.chosen, selected.backends.chosen);
        assert_eq!(forced.strategy, selected.strategy);
        assert_eq!(forced.operations.count().backends.chosen, PlanBackend::Cps);
        assert!(
            forced
                .operations
                .count()
                .backends
                .iter()
                .any(|attempt| { attempt.backend == PlanBackend::Cps && attempt.outcome.is_ok() })
        );
        assert!(matches!(
            forced
                .operations
                .count()
                .backends
                .iter()
                .find(|attempt| attempt.backend == PlanBackend::Cps)
                .expect("test fixture must compile or produce the expected match")
                .complexity,
            ComplexityBound::LinearWithRestart {
                max_validation_bytes: Some(_),
                max_candidates: None,
            }
        ));
        let out = tokens.to_string();
        let count = public_count_body(&out, "HybridCountCps");
        assert!(count.contains("run_forward"));
        assert!(!count.contains("run_from"));
        assert!(!count.contains("find_end"));
        assert!(
            count.contains(":: regexity :: _private :: run_forward"),
            "{count}"
        );
        assert!(
            count.contains(". map (| (start , end , _) | (start , end))"),
            "{count}"
        );
        assert!(out.contains("f_tables"));
    }
}

#[test]
fn hybrid_count_cps_alternative_requires_finite_regular_validation() {
    for pattern in [
        r"(a?)",
        r"; {0,2}HP ([^/]+)(?: Build|\) AppleWebKit)",
        r"(?=.*Build); {0,2}HP ([^/]{1,4})(?: Build|\) AppleWebKit)",
    ] {
        let selected = crate::RegexBuilder::new("OtherCountCps", pattern)
            .dialect(crate::dialect::Dialect::DotNet)
            .codegen_facts()
            .expect("test fixture must compile or produce the expected match");
        if selected.backends.chosen == PlanBackend::Dfa {
            assert!(
                !selected.operations.count().backends.iter().any(|attempt| {
                    attempt.backend == PlanBackend::Cps && attempt.outcome.is_ok()
                }),
                "{pattern}"
            );
        }
    }
}

#[test]
fn transferred_dfa_count_owns_tables_unless_onepass_operations_already_do() {
    for shared_tables in [false, true] {
        let builder = crate::RegexBuilder::new("OwnedDfaCount", r"=([0-9A-F]{2})")
            .dialect(crate::dialect::Dialect::Rust);
        let builder = if shared_tables {
            builder.force_operation_backend(RegexOperation::IsMatch, PlanBackend::Dfa)
        } else {
            builder
        };
        let (tokens, facts) = builder
            .build_reporting()
            .expect("test fixture must compile or produce the expected match");
        assert_eq!(facts.backends.chosen, PlanBackend::OnePass);
        assert_eq!(facts.operations.count().plan.backend, PlanBackend::Dfa);
        let out = tokens.to_string();
        let count = public_count_body(&out, "OwnedDfaCount");
        assert!(
            count.contains("count_f_find_end (bytes , from , COUNT_TERMINATOR)"),
            "{count}"
        );
        assert!(count.contains("DfaOutcome :: Found (end)"), "{count}");
        assert!(count.contains("from = end"), "{count}");
        assert!(count.contains("nonquitting DFA returned Quit"), "{count}");
        assert!(!count.contains("count_run_span_from"), "{count}");
        assert!(!count.contains("run_from"), "{count}");
        if shared_tables {
            assert_eq!(facts.operations.is_match().plan.backend, PlanBackend::Dfa);
            assert_eq!(out.matches("fn f_tables").count(), 1);
            assert!(!out.contains("static COUNT_F_TRANS"));
            assert!(out.contains("f_tables as count_f_tables"));
            let module = public_module_source(&out, "OwnedDfaCount");
            assert!(
                module.contains("f_find_end as count_f_find_end"),
                "{module}"
            );
            let finder = public_module_function_body(&out, "OwnedDfaCount", "f_find_end");
            assert!(
                finder.contains("f_walk :: < false , false , false >"),
                "{finder}"
            );
            let walker = public_module_function_body(&out, "OwnedDfaCount", "f_walk");
            assert!(walker.contains("f_tables ()"), "{walker}");
            assert!(!walker.contains("caps"), "{walker}");
        } else {
            assert_eq!(out.matches("fn count_f_tables").count(), 1);
            assert_eq!(out.matches("fn count_r_tables").count(), 1);
            assert_eq!(out.matches("const COUNT_TERMINATOR").count(), 1);
            let finder = public_module_function_body(&out, "OwnedDfaCount", "count_f_find_end");
            assert!(
                finder.contains("count_f_walk :: < false , false , false >"),
                "{finder}"
            );
            let walker = public_module_function_body(&out, "OwnedDfaCount", "count_f_walk");
            assert!(walker.contains("count_f_tables ()"), "{walker}");
            assert!(!walker.contains("caps"), "{walker}");
        }
    }
}

fn assert_nonquitting_forward_count(source: &str, public_type: &str) {
    let count = public_count_body(source, public_type);
    for required in [
        "count_f_find_end (bytes , from , COUNT_TERMINATOR)",
        "debug_assert ! (end > from)",
        "count += 1",
        "from = end",
        "DfaOutcome :: NoMatch => break",
        "nonquitting DFA returned Quit",
    ] {
        assert!(count.contains(required), "{required}: {count}");
    }
    for forbidden in ["count_spans", "run_from", "let mut caps"] {
        assert!(!count.contains(forbidden), "{count}");
    }
    let scope = public_module_source(source, public_type);
    let alias = direct_self_alias(&scope, "count_f_find_end");
    let prefix = if let Some(alias) = alias {
        assert_eq!(alias, "f_find_end");
        assert_eq!(
            direct_self_alias(&scope, "count_f_tables").as_deref(),
            Some("f_tables")
        );
        assert_eq!(
            direct_self_alias(&scope, "COUNT_TERMINATOR").as_deref(),
            Some("TERMINATOR")
        );
        "f"
    } else {
        "count_f"
    };
    let end = direct_item_body(&scope, "fn", &format!("{prefix}_find_end"));
    assert!(
        end.contains(&format!("{prefix}_walk :: < false , false , false >")),
        "{end}"
    );
    let walk = direct_item_body(&scope, "fn", &format!("{prefix}_walk"));
    assert!(walk.contains(&format!("{prefix}_tables")), "{walk}");
    let tables = direct_item_body(&scope, "fn", &format!("{prefix}_tables"));
    assert!(tables.contains("quit_non_ascii : false"), "{tables}");
}

fn direct_self_alias(scope: &str, alias: &str) -> Option<String> {
    use proc_macro2::{Delimiter, TokenStream, TokenTree};
    let tokens: Vec<_> = scope
        .parse::<TokenStream>()
        .expect("test fixture must compile or produce the expected match")
        .into_iter()
        .collect();
    let mut matches = Vec::new();
    for window in tokens.windows(5) {
        let [
            TokenTree::Ident(keyword),
            TokenTree::Ident(root),
            TokenTree::Punct(first),
            TokenTree::Punct(second),
            TokenTree::Group(group),
        ] = window
        else {
            continue;
        };
        if keyword != "use"
            || root != "self"
            || first.as_char() != ':'
            || second.as_char() != ':'
            || group.delimiter() != Delimiter::Brace
        {
            continue;
        }
        let items: Vec<_> = group.stream().into_iter().collect();
        for item in
            items.split(|token| matches!(token, TokenTree::Punct(mark) if mark.as_char() == ','))
        {
            if let [
                TokenTree::Ident(original),
                TokenTree::Ident(keyword),
                TokenTree::Ident(name),
            ] = item
                && keyword == "as"
                && name == alias
            {
                matches.push(original.to_string());
            }
        }
    }
    assert!(matches.len() <= 1, "duplicate direct self alias {alias}");
    matches.pop()
}

fn assert_banded_span_count(
    source: &str,
    public_type: &str,
    literal: &str,
    builder: &crate::RegexBuilder,
) {
    let facts = builder
        .codegen_facts()
        .expect("test fixture must compile or produce the expected match");
    let operation = facts.operations.count();
    assert_eq!(operation.plan.backend, PlanBackend::Span);
    assert_eq!(operation.backends.chosen, PlanBackend::Span);
    assert_eq!(operation.plan.lowering, LoweringMode::SharedGenerated);
    assert!(!operation.dispatch.banded);
    assert_eq!(
        chosen_complexity(&operation.backends),
        ComplexityBound::PolynomialBytes { degree: 2 }
    );
    assert_eq!(operation.work.worst_case_per_byte, None);
    let dispatch = facts.operations.find().dispatch;
    assert!(dispatch.banded);
    assert_eq!(dispatch.density_probe, None);
    let threshold = dispatch
        .thresholds()
        .next()
        .expect("test fixture must compile or produce the expected match");
    let count = public_count_body(source, public_type);
    assert!(count.ends_with("count_span_from (bytes)"), "{count}");
    assert_literal_guard_before(&count, literal, "count_span_from (bytes)");
    let iterator = public_module_function_body(source, public_type, "count_span_from");
    let short_name = format!("__regexity_{}short", public_type.to_lowercase());
    let long_name = format!("__regexity_{}long", public_type.to_lowercase());
    assert!(
        iterator
            == ":: regexity :: _private :: count_spans (bytes , true , MIN_LEN , run_span_from)"
            || iterator
                == format!(
                    "if ! bytes . is_empty () && :: regexity :: _private :: is_ascii (bytes) {{ return {long_name} :: count (bytes) ; }} :: regexity :: _private :: count_spans (bytes , true , MIN_LEN , run_span_from)"
                ),
        "{iterator}"
    );
    let span = public_module_function_body(source, public_type, "run_span_from");
    assert!(
        span.contains(&format!("if bytes . len () <= {threshold} || false")),
        "{span}"
    );
    assert!(
        span.contains(&format!("{short_name} :: run_from (bytes , from)")),
        "{span}"
    );
    assert!(
        span.contains(". map (| (start , end , _) | (start , end))"),
        "{span}"
    );
    assert!(
        span.contains(&format!("{long_name} :: run_span_from (bytes , from)")),
        "{span}"
    );
    let scope = public_module_source(source, public_type);
    let short = direct_item_body(&scope, "mod", &short_name);
    let short_run = direct_item_body(&short, "fn", "run_from");
    assert!(
        short_run.contains(":: regexity :: _private :: run_forward"),
        "{short_run}"
    );
    let long = direct_item_body(&scope, "mod", &long_name);
    let long_run = direct_item_body(&long, "fn", "run_span_from");
    let runner = if long_run.contains("compact_find_span (bytes , from)") {
        "compact_find_span"
    } else {
        assert!(
            long_run.contains("direct_find_span (bytes , from)"),
            "{long_run}"
        );
        "direct_find_span"
    };
    let walk = direct_item_body(&long, "fn", runner);
    assert!(walk.contains("direct_find_span (bytes , from)"), "{walk}");
    let native = native_span_body(&long);
    assert!(native.contains("match state"), "{native}");
    assert!(native.contains("byte & 0xC0 != 0x80"), "{native}");
    assert!(!long.contains("PikeTables"), "{long}");
    for body in [&count, &iterator, &span, &long_run, &walk] {
        for forbidden in ["let mut caps", "slots", "find_span_captures"] {
            assert!(!body.contains(forbidden), "{body}");
        }
    }
    // The bounded short arm projects a captured CPS result; only the long
    // Pike arm is computationally capture-free.
}

fn assert_span_count_facts(builder: &crate::RegexBuilder, complexity: ComplexityBound) {
    let facts = builder
        .codegen_facts()
        .expect("test fixture must compile or produce the expected match");
    let count = facts.operations.count();
    assert_eq!(count.plan.backend, PlanBackend::Span);
    assert_eq!(count.backends.chosen, PlanBackend::Span);
    assert_eq!(count.plan.lowering, LoweringMode::SharedGenerated);
    assert_eq!(count.plan.advance, AdvancePlan::NonOverlappingForward);
    assert_eq!(chosen_complexity(&count.backends), complexity);
    assert!(!count.dispatch.banded);
    if !matches!(complexity, ComplexityBound::LinearBytes) {
        assert_eq!(count.work.worst_case_per_byte, None);
    }
}

/// The first construction of a `Substring` searcher for `literal`, written as a
/// byte-string token (`b"..."`), whether it searches or only counts.
fn find_substring_searcher(source: &str, literal: &str) -> Option<usize> {
    [
        format!("Substring :: new ({literal})"),
        format!("Substring :: new_count_prefix ({literal})"),
        format!("RequiredLiterals :: new_for_confirmation (& [{literal} as & [u8]])"),
        format!("contains_short_literal_probe (bytes , 0 , {literal}"),
        format!("contains_short_literal_probe_edges (bytes , 0 , {literal}"),
    ]
    .iter()
    .filter_map(|needle| source.find(needle.as_str()))
    .min()
}

fn assert_literal_guard_before(count: &str, literal: &str, call: &str) {
    let literal = proc_macro2::Literal::byte_string(literal.as_bytes()).to_string();
    assert!(
        find_substring_searcher(count, &literal)
            .expect("test fixture must compile or produce the expected match")
            < count
                .find(call)
                .expect("test fixture must compile or produce the expected match"),
        "{count}"
    );
}

fn assert_compact_span_count(
    source: &str,
    public_type: &str,
    literal: &str,
    builder: &crate::RegexBuilder,
) {
    let count = public_count_body(source, public_type);
    assert_literal_guard_before(&count, literal, "compact_count_spans (bytes");
    assert!(
        count.contains("compact_count_spans (bytes , MIN_LEN"),
        "{count}"
    );
    let analyzed = builder
        .analyze()
        .expect("test fixture must compile or produce the expected match");
    let start = compute_start_opt(&analyzed.root, analyzed.ctx.bytes);
    let StartOpt::Literal(prefix) = start else {
        panic!("compact fixtures must have an independently analyzed literal start");
    };
    let prefix: String = prefix.iter().collect();
    let needle = literal_needle(analyzed.ctx.bytes, &prefix);
    if needle.len() > 1 && analyzed.ctx.forced_operation.is_none() {
        let needle = proc_macro2::Literal::byte_string(&needle);
        let prepare = public_module_function_body(source, public_type, "literal_entry_start");
        assert_eq!(
            prepare,
            quote::quote! {
                static SUBSTR: ::regexity::_private::OnceLock<::regexity::_private::Substring> =
                    ::regexity::_private::OnceLock::new();
                let f = SUBSTR.get_or_init(|| ::regexity::_private::Substring::new(#needle));
                f.find(bytes, start)
            }
            .to_string()
        );
        assert!(count.contains(
            "let from = literal_entry_start (bytes , from) ? ; :: core :: option :: Option :: Some (from)"
        ), "{count}");
        assert!(!count.contains("let from = scan_from ;"), "{count}");
    } else {
        if needle.len() == 1 {
            assert_eq!(prefix, "-");
            assert_ne!(prefix, literal);
        }
        let first = proc_macro2::Literal::u8_unsuffixed(needle[0]);
        assert!(
            count.contains("let from = prefix_entry_start (bytes , from) ? ;")
                || (count.contains("let from = scan_from ;")
                    && count.contains(
                        &quote::quote!(::regexity::_private::scan_to(bytes, from, &[#first]))
                            .to_string()
                    )),
            "{count}"
        );
        assert!(!public_module_source(source, public_type).contains("fn literal_entry_start"));
    }
    assert!(count.contains("Option :: Some (from)"), "{count}");
    let iterator = public_module_function_body(source, public_type, "compact_count_spans");
    assert!(
        iterator.contains("count_spans (bytes , true , min_len"),
        "{iterator}"
    );
    assert!(iterator.contains("prepare (bytes , from) ?"), "{iterator}");
    assert!(
        iterator.contains("compact_find_span (bytes , from)"),
        "{iterator}"
    );
    assert!(
        iterator.contains(":: regexity :: _private :: NativeSpanWorkspace :: with_reused ("),
        "{iterator}"
    );
    assert!(
        !public_module_source(source, public_type).contains("struct NativeSpanWorkspace"),
        "expected shared runtime NativeSpanWorkspace"
    );
    let span = public_module_function_body(source, public_type, "compact_find_span");
    assert_eq!(span, "direct_find_span (bytes , from)");
    let native = native_span_body(&public_module_source(source, public_type));
    assert!(native.contains("match state"), "{native}");
    assert!(native.contains("byte & 0xC0 != 0x80"), "{native}");
    assert!(!public_module_source(source, public_type).contains("PikeTables"));
    for body in [&count, &iterator, &span] {
        let stripped = body.replace("&& bytes [", "");
        for forbidden in [
            "run_from",
            "let mut caps",
            "slots",
            "find_span_captures",
            "& bytes [",
        ] {
            assert!(!stripped.contains(forbidden), "{body}");
        }
    }
}

#[test]
fn forced_generic_prefiltered_count_reaches_its_bound_forward_tables() {
    let builder = crate::RegexBuilder::new(
        "BoundPrefilteredCount",
        r"(prefix-one.*[ab].*c|prefix-two.*[xy].*z|prong-three.*[uv].*w)",
    )
    .dialect(crate::dialect::Dialect::Rust)
    .force_operation_backend(
        RegexOperation::Count,
        PlanBackend::CountKernel(CountKernel::Deterministic),
    );
    let (tokens, facts) = builder
        .build_reporting()
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(facts.operations.count().backends.chosen, PlanBackend::Dfa);
    assert_eq!(facts.plans.count.lowering, LoweringMode::SharedGenerated);
    let source = tokens.to_string();
    let count = public_count_body(&source, "BoundPrefilteredCount");
    assert!(
        count.contains(
            "find_end_prefiltered (& count_f_tables () , bytes , from , COUNT_TERMINATOR"
        ) || count.contains("count_f_find_end (bytes , from , COUNT_TERMINATOR)"),
        "{count}"
    );
    let scope = public_module_source(&source, "BoundPrefilteredCount");
    let table_name = direct_self_alias(&scope, "count_f_tables");
    let table_name = match table_name.as_deref() {
        Some(name) => {
            assert_eq!(name, "f_tables");
            assert_eq!(
                direct_self_alias(&scope, "COUNT_TERMINATOR").as_deref(),
                Some("TERMINATOR")
            );
            name
        }
        None => "count_f_tables",
    };
    let tables = direct_item_body(&scope, "fn", table_name);
    let prefix = if table_name == "f_tables" {
        "F"
    } else {
        "COUNT_F"
    };
    for field in [
        format!("byte_classes : & {prefix}_CLASSES"),
        format!("trans : & {prefix}_TRANS"),
        format!("eoi_match : & {prefix}_EOI"),
        format!("starts : & {prefix}_STARTS"),
        "quit_non_ascii : false".to_owned(),
    ] {
        assert!(tables.contains(&field), "{tables}");
    }
}

#[test]
fn compact_literal_preparation_preserves_restart_spans_and_absolute_offsets() {
    use crate::emit::analysis::{StartOpt, compute_start_opt};

    let fixtures: [(&str, &str, &str, &'static [u8]); 3] = [
        (
            r"--from-literal=([^=]+)=(\S+)",
            "--from-literal==",
            "--from-literal=k=v",
            b"--from-literal=",
        ),
        (
            r#"href\s*=\s*['"]?([^'"> ]+)"#,
            "href=>",
            "href='ok'",
            b"href",
        ),
        (
            r#"dofile\s*\(\s*['"]([^'"]+)['"]\s*\)"#,
            "dofile()",
            "dofile('ok')",
            b"dofile",
        ),
    ];
    for (pattern, candidate, valid, needle) in fixtures {
        let builder = crate::RegexBuilder::new("CompactRestartOffsets", pattern)
            .dialect(crate::dialect::Dialect::Rust);
        let analyzed = builder
            .analyze()
            .expect("test fixture must compile or produce the expected match");
        let StartOpt::Literal(prefix) = compute_start_opt(&analyzed.root, false) else {
            panic!("fixture requires an exact leading literal");
        };
        let prefix: String = prefix.iter().collect();
        assert_eq!(prefix.as_bytes(), needle);
        let texts = [
            String::new(),
            prefix.clone(),
            candidate.to_owned(),
            valid.to_owned(),
            format!("{valid}{valid}"),
            format!("\u{e9}{candidate}\n{valid}!{candidate}\n{valid}"),
            format!("{}{valid}", candidate.repeat(8)),
        ];
        let texts: Vec<_> = texts.iter().map(String::as_str).collect();
        crate::builder::regex_builder::native_tests::assert_parity(
            pattern,
            &texts,
            PlanBackend::Nfa,
        );
    }
}

fn assert_finite_cps_suffix_count(
    builder: &crate::RegexBuilder,
    count: &str,
    window: usize,
    conservative_bound: u32,
) {
    let facts = builder
        .codegen_facts()
        .expect("test fixture must compile or produce the expected match");
    assert!(
        crate::reduce::min_length(
            &builder
                .analyze()
                .expect("test fixture must compile or produce the expected match")
                .root
        ) > 0
    );
    assert_eq!(facts.operations.count().plan.backend, PlanBackend::Cps);
    assert_eq!(
        facts.operations.count().plan.lowering,
        LoweringMode::Generated
    );
    assert_eq!(
        chosen_complexity(&facts.operations.count().backends),
        ComplexityBound::LinearWithRestart {
            max_validation_bytes: Some(conservative_bound),
            max_candidates: None,
        }
    );
    for required in [
        ":: regexity :: _private :: count_spans (bytes , true , MIN_LEN".to_owned(),
        format!("let from = from . max (bytes . len () . saturating_sub ({window}))"),
        "bytes [from] & 0xC0 == 0x80".to_owned(),
        "from += 1".to_owned(),
        ":: regexity :: _private :: run_forward :: < NCAPS".to_owned(),
        ". map (| (start , end , _) | (start , end))".to_owned(),
    ] {
        assert!(count.contains(&required), "{required}: {count}");
    }
    let guard = [
        "contains_byte (bytes",
        "terminal_byte",
        "let literal_end = bytes . len ()",
    ]
    .iter()
    .filter_map(|needle| count.find(needle))
    .min()
    .expect("test fixture must compile or produce the expected match");
    assert!(
        guard
            < count
                .find(":: regexity :: _private :: count_spans")
                .expect("test fixture must compile or produce the expected match"),
        "{count}"
    );
    assert_eq!(
        count
            .matches(":: regexity :: _private :: run_forward")
            .count(),
        1,
        "{count}"
    );
    assert!(!count.contains("count_f_find_end"), "{count}");
}

fn assert_finite_onepass_span_count(
    builder: &crate::RegexBuilder,
    source: &str,
    public_type: &str,
    literal: &str,
    conservative_bound: u32,
    fixed_capture: Option<(usize, usize)>,
) {
    assert_span_count_facts(
        builder,
        ComplexityBound::LinearWithRestart {
            max_validation_bytes: Some(conservative_bound),
            max_candidates: None,
        },
    );
    assert!(
        crate::reduce::min_length(
            &builder
                .analyze()
                .expect("test fixture must compile or produce the expected match")
                .root
        ) > 0
    );
    assert_eq!(
        builder
            .codegen_facts()
            .expect("test fixture must compile or produce the expected match")
            .backends
            .chosen,
        PlanBackend::OnePass
    );
    let count = public_count_body(source, public_type);
    assert_literal_guard_before(&count, literal, ":: regexity :: _private :: count_spans");
    assert!(
        count.contains("run_from (bytes , from) . map (| (start , end , _) | (start , end))"),
        "{count}"
    );
    assert_eq!(count.matches("run_from (bytes , from)").count(), 1);
    let run = public_module_function_body(source, public_type, "run_from");
    let (driver, walk_name) = if let Some((start, end)) = fixed_capture {
        assert!(run.contains("run_span_from (bytes , from) ?"), "{run}");
        assert!(run.contains("caps [0] ="), "{run}");
        assert!(run.contains("caps [1] ="), "{run}");
        assert!(
            run.contains(&format!(
                "start + {start} as usize , start + {end} as usize"
            )),
            "{run}"
        );
        assert_eq!(run.matches("caps [").count(), 2, "{run}");
        assert!(!run.contains("slots"), "{run}");
        (
            public_module_function_body(source, public_type, "run_span_from"),
            "walk_span",
        )
    } else {
        assert!(run.contains("slots"), "{run}");
        (run.clone(), "walk")
    };
    for required in [
        "let at = next_candidate (bytes , search) ?".to_owned(),
        format!("{walk_name} (bytes , at)"),
        "if at >= bytes . len ()".to_owned(),
        "search = :: regexity :: _private :: onepass_next_start (bytes , at , UTF8)".to_owned(),
    ] {
        assert!(driver.contains(&required), "{driver}");
    }
    let candidate = public_module_function_body(source, public_type, "next_candidate");
    assert!(
        candidate.contains(&format!(
            "Substring :: new ({})",
            proc_macro2::Literal::byte_string(literal.as_bytes())
        )),
        "{candidate}"
    );
    assert!(
        candidate.contains("f . find (bytes , start)"),
        "{candidate}"
    );
    let walk = public_module_function_body(source, public_type, walk_name);
    if fixed_capture.is_some() {
        assert!(walk.contains("match state"), "{walk}");
        assert!(!walk.contains("slots"), "{walk}");
    } else {
        assert!(
            walk.contains("match state") && walk.contains("slots"),
            "{walk}"
        );
    }
    let scope = public_module_source(source, public_type);
    assert!(!scope.contains("OnePassTables"), "{scope}");
    assert!(scope.contains("const UTF8 : bool = true"), "{scope}");
    for body in [&count, &run, &driver, &walk] {
        assert!(!body.contains("find_span_captures"), "{body}");
        assert!(!body.contains("dfa_find_span"), "{body}");
    }
}

fn assert_nonquitting_dfa_count(
    builder: &crate::RegexBuilder,
    source: &str,
    public_type: &str,
    literal: &str,
) {
    let facts = builder
        .codegen_facts()
        .expect("test fixture must compile or produce the expected match");
    let count_facts = facts.operations.count();
    assert_eq!(count_facts.plan.backend, PlanBackend::Dfa);
    assert_eq!(count_facts.plan.lowering, LoweringMode::SharedGenerated);
    assert_eq!(
        chosen_complexity(&count_facts.backends),
        ComplexityBound::PolynomialBytes { degree: 2 }
    );
    assert_eq!(count_facts.work.worst_case_per_byte, None);
    assert!(
        crate::reduce::min_length(
            &builder
                .analyze()
                .expect("test fixture must compile or produce the expected match")
                .root
        ) > 0
    );
    let count = public_count_body(source, public_type);
    if count.contains("count_f_find_end (bytes , from , COUNT_TERMINATOR)") {
        let lit = proc_macro2::Literal::byte_string(literal.as_bytes()).to_string();
        let walk = public_module_function_body(source, public_type, "count_f_walk");
        assert!(
            find_substring_searcher(&count, &lit).is_some()
                || find_substring_searcher(&walk, &lit).is_some(),
            "{count}\n{walk}"
        );
    } else {
        assert_literal_guard_before(
            &count,
            literal,
            ":: regexity :: _private :: helpers :: find_end",
        );
        assert!(
            count.contains(":: regexity :: _private :: helpers :: find_end_prefiltered (& count_f_tables () , bytes , from , COUNT_TERMINATOR , | bytes , start | { f . find (bytes , start) } ,)"),
            "{count}"
        );
    }
    for required in [
        "DfaOutcome :: Found (end) => end",
        "DfaOutcome :: NoMatch => break",
        "DfaOutcome :: Quit =>",
        "run_from (bytes , from)",
        "debug_assert ! (end > from)",
        "count += 1",
        "from = end",
    ] {
        assert!(count.contains(required), "{count}");
    }
    assert!(!count.contains("count_matches"), "{count}");
    let tables = public_module_function_body(source, public_type, "count_f_tables");
    assert!(tables.contains("quit_non_ascii : false"), "{tables}");
    // The generated compatibility fallback is unreachable with these tables.
    let fallback = public_module_function_body(source, public_type, "run_from");
    assert_literal_guard_before(&fallback, literal, ":: regexity :: _private :: run_forward");
    assert!(
        fallback.contains(":: regexity :: _private :: run_forward :: < NCAPS"),
        "{fallback}"
    );
}

#[test]
fn nonempty_hybrid_dfa_count_uses_forward_ends_without_capture_confirmation() {
    let builder = crate::RegexBuilder::new(
        "HybridSpanCount",
        r"; {0,2}HP ([^/]{1,4})(?: Build|\) AppleWebKit)",
    );
    let (_, selected) = builder
        .build_reporting()
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        selected.operations.count().backends.chosen,
        PlanBackend::CountKernel(CountKernel::Record)
    );
    let (_, automatic) = emitted_count_proof(&builder, "HybridSpanCount");
    for required in [
        "BOUNDED_FIELD_OPENER",
        "while length < 4usize",
        "from = end",
        "from = start + 1",
    ] {
        assert!(automatic.contains(required), "{required}: {automatic}");
    }
    let (tokens, facts) = builder
        .force_operation_backend(RegexOperation::Count, PlanBackend::Dfa)
        .build_reporting()
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(facts.backends.chosen, PlanBackend::Dfa);
    assert_eq!(facts.operations.count().backends.chosen, PlanBackend::Dfa);
    let out = tokens.to_string();
    assert_nonquitting_forward_count(&out, "HybridSpanCount");
    let count = public_count_body(&out, "HybridSpanCount");
    assert!(
        count.contains("count_f_find_end (bytes , from , COUNT_TERMINATOR)"),
        "{count}"
    );
    assert!(count.contains("from = end"), "{count}");
    assert!(count.contains("nonquitting DFA returned Quit"), "{count}");
    assert!(!count.contains("count_run_span_from"), "{count}");
    assert!(!count.contains("run_from"), "{count}");
    let quitting = crate::RegexBuilder::new(
        "QuittingHybridSpanCount",
        r"\b; {0,2}HP ([^/]{1,4})(?: Build|\) AppleWebKit)",
    )
    .force_backend(PlanBackend::Dfa)
    .force_operation_backend(RegexOperation::Count, PlanBackend::Dfa);
    let parsed = crate::parser::parse_with(
        r"\b; {0,2}HP ([^/]{1,4})(?: Build|\) AppleWebKit)",
        crate::builder::regex_options::RegexOptions::NONE,
        b'\n',
        crate::dialect::Dialect::Rust.profile(),
    )
    .expect("test fixture must compile or produce the expected match");
    let dfa = crate::dfa::compile(&parsed.root, b'\n', false)
        .expect("test fixture must compile or produce the expected match");
    assert!(dfa.quit_non_ascii);
    let (tokens, facts) = quitting
        .build_reporting()
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(facts.operations.count().backends.chosen, PlanBackend::Cps);
    assert!(
        facts
            .operations
            .count()
            .backends
            .decline_reason(PlanBackend::Dfa)
            .is_some()
    );
    let out = tokens.to_string();
    let count = public_count_body(&out, "QuittingHybridSpanCount");
    assert!(count.contains("count_spans"), "{count}");
    assert!(
        count.contains(":: regexity :: _private :: run_forward :: < NCAPS"),
        "{count}"
    );
    assert!(
        count.contains(". map (| (start , end , _) | (start , end))"),
        "{count}"
    );
    assert!(
        find_substring_searcher(&count, "b\"HP \"")
            .expect("test fixture must compile or produce the expected match")
            < count
                .find(":: regexity :: _private :: count_spans")
                .expect("test fixture must compile or produce the expected match"),
        "{count}"
    );
    assert!(count.contains("boundary_11"), "{count}");
    let boundary = public_module_function_body(&out, "QuittingHybridSpanCount", "boundary_11");
    assert!(
        boundary.contains(":: regexity :: _private :: is_boundary (bytes , pos)"),
        "{boundary}"
    );
    let run = public_module_function_body(&out, "QuittingHybridSpanCount", "run_from");
    assert!(
        run.contains(":: regexity :: _private :: run_forward"),
        "{run}"
    );
    assert!(run.contains("boundary_11"), "{run}");
    assert_literal_guard_before(&run, "HP ", ":: regexity :: _private :: run_forward");
    assert!(!run.contains("dfa_find_span"), "{run}");
    assert!(!count.contains("count_f_find_end"), "{count}");
}

#[test]
fn nullable_nonquitting_hybrid_count_walks_ends_only() {
    let (tokens, facts) = crate::RegexBuilder::new("NullableHybridCount", r"(a?)")
        .build_reporting()
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(facts.operations.count().backends.chosen, PlanBackend::Dfa);
    let out = tokens.to_string();
    let count = public_count_body(&out, "NullableHybridCount");
    assert!(count.contains("count_match_ends"), "{count}");
    assert!(count.contains("count_f_find_end"), "{count}");
    for forbidden in [
        "count_spans",
        "count_run_span_from",
        "run_from",
        "find_start",
    ] {
        assert!(!count.contains(forbidden), "{count}");
    }
}

/// The body behind `count_run_span_from`, which is either dedicated to the
/// count or an alias of the shared `run_span_from_unfiltered`.
fn count_span_callback(source: &str, public_type: &str) -> String {
    let module = public_module_source(source, public_type);
    let function = if module.contains("run_span_from_unfiltered as count_run_span_from") {
        "run_span_from_unfiltered"
    } else {
        "count_run_span_from"
    };
    public_module_function_body(source, public_type, function)
}

#[test]
fn bounded_guarded_count_keeps_its_direct_cps_entry() {
    let pattern = r"; {0,2}HP ([^/]{1,50})(?: Build|\) AppleWebKit)";
    let builder = crate::RegexBuilder::new("BoundedGuardedCount", pattern);
    let (_, automatic) = emitted_count_proof(&builder, "BoundedGuardedCount");
    for required in [
        "BOUNDED_FIELD_OPENER",
        "while length < 50usize",
        "from = end",
        "from = start + 1",
    ] {
        assert!(automatic.contains(required), "{required}: {automatic}");
    }
    let selected = builder
        .codegen_facts()
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        selected.operations.count().backends.chosen,
        PlanBackend::CountKernel(CountKernel::Record)
    );
    let (tokens, facts) = builder
        .force_operation_backend(RegexOperation::Count, PlanBackend::Cps)
        .build_reporting()
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(facts.backends.chosen, PlanBackend::Cps);
    assert_eq!(facts.operations.count().backends.chosen, PlanBackend::Cps);
    assert!(matches!(
        facts
            .operations
            .count()
            .backends
            .iter()
            .find(|attempt| attempt.backend == PlanBackend::Cps)
            .expect("test fixture must compile or produce the expected match")
            .complexity,
        ComplexityBound::LinearWithRestart {
            max_validation_bytes: Some(_),
            max_candidates: None,
        }
    ));
    let out = tokens.to_string();
    let count = public_count_body(&out, "BoundedGuardedCount");
    assert!(count.contains("run_forward"));
    assert!(!count.contains("run_from"));
    assert!(
        count.contains(":: regexity :: _private :: run_forward"),
        "{count}"
    );
    assert!(
        count.contains(". map (| (start , end , _) | (start , end))"),
        "{count}"
    );
}

#[test]
fn bounded_consumed_width_does_not_bound_lookaround_count_validation() {
    let facts = crate::RegexBuilder::new(
        "LookaroundCount",
        r"(?=.*Build); {0,2}HP ([^/]{1,50})(?: Build|\) AppleWebKit)",
    )
    .dialect(crate::dialect::Dialect::DotNet)
    .codegen_facts()
    .expect("test fixture must compile or produce the expected match");
    let count = facts.operations.count();
    let complexity = count
        .backends
        .iter()
        .find(|attempt| attempt.backend == count.backends.chosen)
        .expect("test fixture must compile or produce the expected match")
        .complexity;
    assert!(!matches!(
        complexity,
        ComplexityBound::LinearWithRestart {
            max_validation_bytes: Some(_),
            ..
        }
    ));
}

#[test]
fn bounded_end_search_windows_align_str_starts_without_aligning_bytes() {
    for bytes in [false, true] {
        let (tokens, _) = crate::RegexBuilder::new("EndWindow", r"([^/]{1,4})\z")
            .force_backend(PlanBackend::Cps)
            .bytes(bytes)
            .build_reporting()
            .expect("test fixture must compile or produce the expected match");
        let src = tokens.to_string().replace(' ', "");
        assert!(src.contains("from.max(bytes.len().saturating_sub("));
        assert_eq!(src.contains("bytes[from]&0xC0==0x80"), !bytes);
    }
}

#[test]
fn exact_literal_miss_calibration_is_scoped_to_six_ascii_bytes_and_find() {
    for pattern in ["needle", "foobar", "qwerty", "aaaaaa", r"\x6eeedle"] {
        let (_, facts) = crate::RegexBuilder::new("LiteralMiss", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .build_reporting()
            .expect("test fixture must compile or produce the expected match");
        assert_eq!(facts.backends.chosen, PlanBackend::Literal, "{pattern}");
        assert_eq!(facts.work.sparse_setup_cost, Some(2_350), "{pattern}");
        assert_eq!(facts.work.sparse_scan_work, Some(3_125), "{pattern}");
        assert_eq!(facts.work.sparse_total(256), 2_430, "{pattern}");
        assert_eq!(facts.work.sparse_total(8_192), 4_910, "{pattern}");
        assert_eq!(facts.work.expected_total(256), 1_706, "{pattern}");
        assert_eq!(facts.work.adversarial_total(8_192), 1_626, "{pattern}");
        assert_eq!(
            facts
                .operations
                .get(RegexOperation::Find)
                .work
                .sparse_scan_work,
            Some(3_125),
            "{pattern}",
        );
        for operation in [
            RegexOperation::Anchored,
            RegexOperation::IsMatch,
            RegexOperation::Captures,
            RegexOperation::Count,
            RegexOperation::Replacement,
            RegexOperation::Split,
        ] {
            let work = facts.operations.get(operation).work;
            assert_eq!(work.sparse_scan_work, None, "{pattern}/{operation:?}");
            assert_eq!(work.sparse_setup_cost, None, "{pattern}/{operation:?}");
        }
    }
    for pattern in [
        "N",
        "ab",
        "needl",
        "needles",
        "\u{e9}\u{e9}\u{e9}",
        "^needle",
        "(needle)",
    ] {
        let (_, facts) = crate::RegexBuilder::new("OtherLiteral", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .build_reporting()
            .expect("test fixture must compile or produce the expected match");
        assert_eq!(facts.work.sparse_scan_work, None, "{pattern}");
        assert_eq!(facts.work.sparse_setup_cost, None, "{pattern}");
    }
}

fn pure_set_parts(node: &Node) -> Option<(Vec<String>, bool)> {
    as_pure_literal_set(node).map(RequiredLiteralSet::into_parts)
}

#[test]
fn exact_literal_miss_calibration_uses_emitted_byte_width() {
    let (_, facts) = crate::RegexBuilder::new("ByteLiteralMiss", "qwerty")
        .dialect(crate::dialect::Dialect::Rust)
        .bytes(true)
        .unicode(false)
        .build_reporting()
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(facts.work.sparse_scan_work, Some(3_125));
    assert_eq!(facts.work.sparse_setup_cost, Some(2_350));
    assert_eq!(
        facts
            .operations
            .get(RegexOperation::Count)
            .work
            .sparse_scan_work,
        None
    );
}

#[test]
fn captured_word_record_selects_direct_end_search_only_for_supported_shape() {
    let pattern = r"(\w+)Controller(?:::(?:\w+)Action)?$";
    let (tokens, facts) = crate::RegexBuilder::new("ControllerAction", pattern)
        .dialect(crate::dialect::Dialect::Rust)
        .build_reporting()
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(facts.backends.chosen, PlanBackend::Span);
    assert!(
        tokens.to_string().contains("find_end_captured_word_record"),
        "{tokens}"
    );

    let named = crate::RegexBuilder::new(
        "NamedControllerAction",
        r"(?P<name>\w+)Controller(?:::(?:\w+)Action)?$",
    )
    .dialect(crate::dialect::Dialect::Rust)
    .build()
    .expect("test fixture must compile or produce the expected match")
    .to_string();
    assert!(!named.contains("find_end_captured_word_record"), "{named}");
}

#[test]
fn batch6_direct_scanners_and_guards_select_expected_paths() {
    let (tokens, facts) =
        crate::RegexBuilder::new("EndDescRecord", r"(?s)(\s*)(?<name>\w+)(\s+)(?<desc>.*)$")
            .dialect(crate::dialect::Dialect::Rust)
            .build_reporting()
            .expect("end description record compiles");
    assert_eq!(facts.backends.chosen, PlanBackend::Span);
    assert!(
        tokens.to_string().contains("find_end_description_record"),
        "{tokens}"
    );

    let (tokens, facts) = crate::RegexBuilder::new(
        "OptPathDirect",
        r"(?i)(~|\b[a-z]:|[\w.*-]+)?[/\\][/\\\w.*-]*",
    )
    .dialect(crate::dialect::Dialect::Rust)
    .build_reporting()
    .expect("optional path compiles");
    assert_eq!(facts.backends.chosen, PlanBackend::Span);
    assert!(
        tokens.to_string().contains("find_optional_path"),
        "{tokens}"
    );

    let (tokens, _) = crate::RegexBuilder::new("AsciiAlt", r"Q[A-Z]|JK[A-Z]")
        .build_reporting()
        .expect("ascii alternation compiles");
    let src = tokens.to_string();
    assert!(
        src.contains("scan_to")
            || src.contains("seed_candidate")
            || src.contains("find_byte_set")
            || src.contains("memchr"),
        "{src}"
    );

    let (tokens, _) = crate::RegexBuilder::new(
        "MultiLitNfa",
        r"(AppleWebKit)/(\d+)(?:\.(\d+)|)\+ .{0,200} Safari",
    )
    .dialect(crate::dialect::Dialect::Pcre)
    .build_reporting()
    .expect("multi-literal NFA compiles");
    let src = tokens.to_string();
    assert!(src.contains("REQUIRED_LITERAL_SECOND"), "{src}");
}

#[test]
fn start_anchored_branches_leave_the_later_scan_to_the_other_branches() {
    let (tokens, _) = crate::RegexBuilder::new(
        "PathSegment",
        r"(?:\\|/|^)(?:extras|featurettes|interviews|other|scenes|shorts)(?:\\|/)",
    )
    .dialect(crate::dialect::Dialect::Rust)
    .build_reporting()
    .expect("test fixture must compile or produce the expected match");
    let source = tokens.to_string();
    let next_start = public_module_function_body(&source, "PathSegment", "next_start");
    let at_input_start = next_start
        .find("if start == 0 { return :: core :: option :: Option :: Some (0) ; }")
        .unwrap_or_else(|| panic!("{next_start}"));
    // Past 0, the scan finds only the openers of the other branches.
    assert!(
        next_start.contains("RangeScanner :: new (& [(47u8 , 47u8) , (92u8 , 92u8)] , false)"),
        "{next_start}"
    );
    let later = next_start
        .find("pair_first . find_pair_sparse (pair_second , bytes , start ,")
        .unwrap_or_else(|| panic!("{next_start}"));
    assert!(at_input_start < later, "{next_start}");
    assert!(
        next_start.contains("scan_to (bytes , at , & [92u8 , 47u8])"),
        "{next_start}"
    );
}

#[test]
fn nfa_guards_a_required_two_byte_class() {
    let (tokens, facts) = crate::RegexBuilder::new(
        "OptionalPath",
        r"(?i)(~|\b[a-z]:|[\w.*-]+)?[/\\][/\\\w.*-]*",
    )
    .dialect(crate::dialect::Dialect::Rust)
    .force_backend(PlanBackend::Nfa)
    .build_reporting()
    .expect("test fixture must compile or produce the expected match");
    assert_eq!(facts.backends.chosen, PlanBackend::Nfa);
    assert!(tokens.to_string().contains("scan_to"), "{tokens}");
}

#[test]
fn direct_pike_idle_scan_requires_a_nonnullable_start_set() {
    for (pattern, enabled) in [
        (r"a+?b", true),
        (r"(a+?)b", true),
        (r"[a-c]+?z", true),
        (r"a?b", true),
        (r"(a?)b", true),
        // The string anchor admits one start, so it outranks a byte scan.
        (r"^a+?b", false),
        (r"(?-u:\b)a+?b", true),
        (r"[a-d]+?z", true),
        (r"\u{e9}+?z", true),
        (r"a*?", false),
        (r"a|(?-u:\B)", false),
        (r"((a?)*)", false),
    ] {
        let (tokens, facts) = crate::RegexBuilder::new("IdleScan", pattern)
            .force_backend(PlanBackend::Nfa)
            .build_reporting()
            .expect("test fixture must compile or produce the expected match");
        assert_eq!(facts.backends.chosen, PlanBackend::Nfa, "{pattern}");
        let output = tokens.to_string();
        assert_eq!(
            output.contains("scan_to (bytes , pos") || output.contains("START_SCANNER"),
            enabled,
            "{pattern}"
        );
    }
}

#[test]
fn compact_pike_entry_scan_preserves_nullable_and_wide_start_paths() {
    for (pattern, enabled) in [
        (r"a(?:b?c?d?e?f?g?h?i?)z", true),
        (r"(a(?:b?c?d?e?f?g?h?i?))z", true),
        (r"(?-u:\b)a(?:b?c?d?e?f?g?h?i?)z", true),
        (r"(?:a?){13}", false),
        (r"[a-d](?:b?c?d?e?f?g?h?i?)z", true),
        (r"\u{e9}(?:b?c?d?e?f?g?h?i?)z", true),
    ] {
        let (tokens, facts) = crate::RegexBuilder::new("EntryScan", pattern)
            .force_backend(PlanBackend::Nfa)
            .build_reporting()
            .expect("test fixture must compile or produce the expected match");
        assert_eq!(facts.backends.chosen, PlanBackend::Nfa, "{pattern}");
        assert_eq!(
            tokens.to_string().contains("let scan_from ="),
            enabled,
            "{pattern}"
        );
    }
}

#[test]
fn tagged_nfa_default_count_erases_capture_history() {
    for (pattern, runner) in [
        (r"(a+?)b", "direct_find_span"),
        (r"(a?)", "direct_find_span"),
        (r"(a(?:b?c?d?e?f?g?h?i?))z", "compact_find_span"),
        (r"((a?)*)", "direct_find_span"),
    ] {
        let (tokens, facts) = crate::RegexBuilder::new("ErasedCount", pattern)
            .force_backend(PlanBackend::Nfa)
            .build_reporting()
            .expect("test fixture must compile or produce the expected match");
        assert_eq!(facts.backends.chosen, PlanBackend::Nfa, "{pattern}");
        assert_eq!(facts.plans.count.backend, PlanBackend::Span, "{pattern}");
        assert_eq!(facts.operations.count().plan, facts.plans.count);
        assert_eq!(facts.plans.count.captures, CapturePlan::Erased);
        assert_eq!(
            facts.plans.count.advance,
            AdvancePlan::NonOverlappingForward
        );
        let source = tokens.to_string();
        let count = public_count_body(&source, "ErasedCount");
        assert!(count.contains("count_spans"), "{pattern}: {count}");
        let mut reachable = vec![count.clone()];
        if runner == "compact_find_span" {
            assert!(
                count.contains("compact_count_spans (bytes , MIN_LEN"),
                "{pattern}: {count}"
            );
            let iterator =
                public_module_function_body(&source, "ErasedCount", "compact_count_spans");
            assert!(
                iterator.contains(":: count_spans (bytes , true , min_len"),
                "{pattern}: {iterator}"
            );
            assert!(iterator.contains("prepare (bytes , from) ?"), "{iterator}");
            assert!(
                iterator.contains("compact_find_span (bytes , from)"),
                "{iterator}"
            );
            assert!(count.contains("Option :: Some (from)"), "{count}");
            let span = public_module_function_body(&source, "ErasedCount", runner);
            assert!(span.contains("direct_find_span (bytes , from)"), "{span}");
            let native = native_span_body(&public_module_source(&source, "ErasedCount"));
            assert!(native.contains("match state"), "{native}");
            assert!(!source.contains("PikeTables"), "{source}");
            reachable.push(iterator);
            reachable.push(span);
            reachable.push(native);
        } else {
            assert!(
                count.contains(":: count_spans (bytes , true , MIN_LEN"),
                "{count}"
            );
            assert!(count.contains(runner), "{pattern}: {count}");
            reachable.push(public_module_function_body(&source, "ErasedCount", runner));
        }
        for body in reachable {
            for forbidden in ["run_from", "slots", "captures"] {
                assert!(!body.contains(forbidden), "{pattern}: {body}");
            }
        }
        let captures = public_module_function_body(&source, "ErasedCount", "run_from");
        assert!(captures.contains("slots"), "{captures}");
        assert!(
            captures.contains("find_span_captures"),
            "{pattern}: {captures}"
        );
    }
}

#[test]
fn unconditional_nfa_anchored_count_keeps_guards_without_capture_confirmation() {
    for (pattern, maximum) in [
        (r"\A(?:(a.)|(.a)){4,8}b\z", 41),
        (r"\A((?:ab|ba|bc|cb|cd|dc|de|ed){20,60})z\z", 121),
    ] {
        let (tokens, facts) = crate::RegexBuilder::new("SpanAnchoredCount", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .build_reporting()
            .expect("test fixture must compile or produce the expected match");
        assert_eq!(facts.backends.chosen, PlanBackend::Nfa);
        assert!(!facts.operations.find().dispatch.banded);
        assert_eq!(
            facts.plans.count.backend,
            PlanBackend::CountKernel(CountKernel::Anchored)
        );
        let source = tokens.to_string();
        let count = public_count_body(&source, "SpanAnchoredCount");
        assert!(count.contains(&format!("bytes . len () > {maximum}")));
        assert_eq!(facts.plans.count.advance, AdvancePlan::SingleResult);
        assert_eq!(facts.plans.count.captures, CapturePlan::Erased);
        assert!(
            source.contains(
                "impl_regex ! (@ ltr_span_memo SpanAnchoredCount , __regexity_spananchoredcount"
            ),
            "{pattern}: {source}"
        );
        assert!(
            count.contains("usize :: from (single_count_f_is_match (bytes , 0"),
            "{pattern}: {count}"
        );
        let boolean =
            public_module_function_body(&source, "SpanAnchoredCount", "single_count_f_is_match");
        assert!(boolean.contains("single_count_f_find_any_end"), "{boolean}");
        assert!(boolean.contains("DfaOutcome :: Found"), "{boolean}");
        let early = public_module_function_body(
            &source,
            "SpanAnchoredCount",
            "single_count_f_find_any_end",
        );
        assert!(
            early.contains("single_count_f_walk :: < true , false , false >"),
            "{early}"
        );
        let walk = public_module_function_body(&source, "SpanAnchoredCount", "single_count_f_walk");
        assert!(walk.contains("single_count_f_tables"), "{walk}");
        let tables =
            public_module_function_body(&source, "SpanAnchoredCount", "single_count_f_tables");
        assert!(
            tables.contains("trans : & SINGLE_COUNT_F_TRANS"),
            "{tables}"
        );
        assert!(
            tables.contains("eoi_match : & SINGLE_COUNT_F_EOI"),
            "{tables}"
        );
        assert!(tables.contains("quit_non_ascii : false"), "{tables}");
        for forbidden in ["run_span_from", "run_from", "captures", "slots"] {
            assert!(!count.contains(forbidden), "{pattern}: {count}");
        }
        assert!(source.contains("direct_find_span_captures"));
    }
}

#[test]
fn anchored_disjoint_prefixes_select_direct_word_search() {
    let (tokens, facts) = crate::RegexBuilder::new("AnchoredPrefix", r"^(?:const |in |out )*(\w+)")
        .dialect(crate::dialect::Dialect::Rust)
        .build_reporting()
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(facts.backends.chosen, PlanBackend::Span);
    assert!(
        tokens.to_string().contains("find_anchored_prefix_word"),
        "{tokens}"
    );
}

#[test]
fn word_or_punctuation_runs_select_direct_search() {
    let (tokens, facts) = crate::RegexBuilder::new("WordPunctuation", r"\w+|[^\w\s]+")
        .dialect(crate::dialect::Dialect::Rust)
        .build_reporting()
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        facts.backends.chosen,
        PlanBackend::CountKernel(CountKernel::ClassRun)
    );
    assert!(
        tokens.to_string().contains("find_word_or_punctuation_run"),
        "{tokens}"
    );
}

#[test]
fn word_space_literal_uses_suffix_driven_search_only_for_safe_shape() {
    let (tokens, facts) = crate::RegexBuilder::new("BeforeHolmes", r"\w+\s+Holmes")
        .dialect(crate::dialect::Dialect::Rust)
        .build_reporting()
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(facts.backends.chosen, PlanBackend::Span);
    assert!(tokens.to_string().contains("find_word_space_literal"));

    let (tokens, facts) = crate::RegexBuilder::new("SurroundingHolmes", r"\w+\s+Holmes\s+\w+")
        .dialect(crate::dialect::Dialect::Rust)
        .build_reporting()
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(facts.backends.chosen, PlanBackend::Span);
    assert!(
        tokens
            .to_string()
            .contains("find_word_space_literal_between"),
        "{tokens}"
    );

    for pattern in [r"\w+\s+ Holmes", r"(?i)\w+\s+Holmes", r"(\w+)\s+Holmes"] {
        let tokens = crate::RegexBuilder::new("BeforeHolmes", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(!tokens.contains("find_word_space_literal"), "{pattern}");
    }
}

#[test]
fn greedy_class_run_with_contained_suffix_selects_suffix_search() {
    let (tokens, facts) = crate::RegexBuilder::new("IngSuffix", "[a-zA-Z]+ing")
        .dialect(crate::dialect::Dialect::Rust)
        .build_reporting()
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(facts.backends.chosen, PlanBackend::Span);
    assert!(
        tokens.to_string().contains("find_class_run_suffix"),
        "{tokens}"
    );

    for pattern in ["[a-z]+ING", "(?>[a-zA-Z]+)ing"] {
        let tokens = crate::RegexBuilder::new("DifferentClassSuffix", pattern)
            .dialect(if pattern.starts_with("(?>") {
                crate::dialect::Dialect::Pcre
            } else {
                crate::dialect::Dialect::Rust
            })
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(!tokens.contains("find_class_run_suffix"), "{pattern}");
    }
}

#[test]
fn single_unicode_class_counts_ascii_without_decoding() {
    let tokens = crate::RegexBuilder::new("Uppercase", r"\p{Lu}")
        .dialect(crate::dialect::Dialect::Rust)
        .build()
        .expect("test fixture must compile or produce the expected match")
        .to_string();
    assert!(
        tokens.contains("ClassCounter")
            && tokens.contains("NonAsciiMembers :: Some (& PAIRS , & THIRDS)"),
        "{tokens}"
    );
}

#[test]
fn lead_pair_verdicts_split_whole_and_partial_blocks() {
    let verdicts =
        crate::emit::regex::lead_pair_verdicts(&[('\u{e9}', '\u{e9}'), ('\u{3040}', '\u{30ff}')]);
    let row = |lead: u8| verdicts[usize::from(lead - 0xC2)];
    assert_eq!(row(0xC3), [1 << (0xA9 & 0x3F), 0]);
    // U+3040..U+30FF fills the E3 81..E3 83 blocks of 64 exactly.
    assert_eq!(row(0xE3), [0b1110, 0]);
    let partial = crate::emit::regex::lead_pair_verdicts(&[('\u{3041}', '\u{3041}')]);
    assert_eq!(partial[0xE3 - 0xC2], [0, 0b10]);
    assert_eq!(
        crate::emit::regex::third_byte_verdicts(&[('\u{3041}', '\u{3041}')], &partial),
        [0b10]
    );
    // E0 80..E0 9F would be overlong, so no text holds them.
    let all = crate::emit::regex::lead_pair_verdicts(&[('\u{80}', '\u{10ffff}')]);
    assert_eq!(all[0xE0 - 0xC2], [!0 << 0x20, 0]);
    assert_eq!(all[0xF4 - 0xC2], [0xFFFF, 0]);
}

#[test]
fn bounded_delimiter_excluding_field_selects_direct_span_search() {
    let (tokens, facts) =
        crate::RegexBuilder::new("QuotedPunctuation", r#"["'][^"']{0,30}[?!.]["']"#)
            .dialect(crate::dialect::Dialect::Rust)
            .build_reporting()
            .expect("test fixture must compile or produce the expected match");
    assert_eq!(facts.backends.chosen, PlanBackend::Span);
    assert!(
        tokens
            .to_string()
            .contains("find_bounded_delimited_punctuation"),
        "{tokens}"
    );
    let unsafe_body = crate::RegexBuilder::new("OtherBody", r#"["'][^']{0,30}[?!.]["']"#)
        .dialect(crate::dialect::Dialect::Rust)
        .build()
        .expect("test fixture must compile or produce the expected match")
        .to_string();
    assert!(!unsafe_body.contains("find_bounded_delimited_punctuation"));
}

#[test]
fn boundary_word_suffix_selects_direct_search_only_for_word_literal() {
    let (tokens, facts) = crate::RegexBuilder::new("WordEndingN", r"\b\w+n\b")
        .dialect(crate::dialect::Dialect::Rust)
        .build_reporting()
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(facts.backends.chosen, PlanBackend::Span);
    assert!(tokens.to_string().contains("find_word_ending_literal"));

    for pattern in [r"\b\w+!\b", r"\w+n\b", r"\b(\w+)n\b"] {
        let tokens = crate::RegexBuilder::new("NotWordEndingN", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(!tokens.contains("find_word_ending_literal"), "{pattern}");
    }
}

#[test]
fn greedy_wildcard_selects_direct_scanner_in_both_newline_modes() {
    for pattern in [".*", "(?s).*"] {
        let (tokens, facts) = crate::RegexBuilder::new("EverythingGreedy", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .build_reporting()
            .expect("test fixture must compile or produce the expected match");
        assert_eq!(facts.backends.chosen, PlanBackend::Span, "{pattern}");
        assert!(tokens.to_string().contains("find_greedy_any"), "{pattern}");
    }
    for pattern in [".*?", "(?s).*?"] {
        let tokens = crate::RegexBuilder::new("NotGreedy", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(!tokens.contains("find_greedy_any"), "{pattern}");
    }
}

#[test]
fn folded_literal_and_disjoint_prefix_runs_select_shared_scanner() {
    for pattern in [
        "Holmes",
        "Sherlock",
        "Sherlock Holmes",
        "Sherlock|Holmes|Watson",
        "Sher[a-z]+|Hol[a-z]+",
    ] {
        let (tokens, facts) = crate::RegexBuilder::new("FoldedName", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .case_insensitive(true)
            .build_reporting()
            .expect("test fixture must compile or produce the expected match");
        assert_eq!(facts.backends.chosen, PlanBackend::Span, "{pattern}");
        assert!(
            tokens.to_string().contains("find_folded_prefix"),
            "{pattern}"
        );
    }
    for pattern in ["Holmes", "Sher[a-z]+|Hol[a-z]+"] {
        let tokens = crate::RegexBuilder::new("SensitiveName", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(!tokens.contains("find_folded_prefix"), "{pattern}");
    }
}

#[test]
fn distinct_literal_starts_and_greedy_class_suffix_select_shared_scanner() {
    for pattern in [
        "Sherlock|Holmes",
        "Sherlock|Holmes|Watson",
        "Sher[a-z]+|Hol[a-z]+",
        r"Sherlock\s+Holmes",
    ] {
        let (tokens, facts) = crate::RegexBuilder::new("SensitiveNames", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .build_reporting()
            .expect("test fixture must compile or produce the expected match");
        assert_eq!(facts.backends.chosen, PlanBackend::Span, "{pattern}");
        assert!(
            tokens.to_string().contains("LiteralRunSearcher"),
            "{pattern}"
        );
    }
    let overlapping_suffix = crate::RegexBuilder::new("Overlapping", "foo[a-z]+bar")
        .dialect(crate::dialect::Dialect::Rust)
        .build()
        .expect("test fixture must compile or produce the expected match")
        .to_string();
    assert!(!overlapping_suffix.contains("LiteralRunSearcher"));
}

#[test]
fn anchored_segmented_words_select_direct_validation() {
    let (tokens, facts) = crate::RegexBuilder::new("SegmentedWord", r"\A[a-z]\w*(?:::[a-z]\w*)*\z")
        .dialect(crate::dialect::Dialect::Rust)
        .build_reporting()
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        facts.backends.chosen,
        PlanBackend::CountKernel(CountKernel::Anchored)
    );
    assert!(
        tokens
            .to_string()
            .contains("matches_anchored_segmented_word"),
        "{tokens}"
    );
}

#[test]
fn end_anchored_exclusive_prefix_searches_only_the_final_marker() {
    let pattern = r"\/([\w\s~$.-]+\.\w+)+$";
    // The floor's search is under test; the DFA rescue would replace it.
    let tokens = crate::RegexBuilder::new("EndPath", pattern)
        .dialect(crate::dialect::Dialect::Rust)
        .dfa(false)
        .build()
        .expect("test fixture must compile or produce the expected match")
        .to_string();
    assert!(tokens.contains("last_byte_from"), "{tokens}");

    let overlapping = crate::RegexBuilder::new("OverlappingPath", r"/([/\w]+\.\w+)+$")
        .dialect(crate::dialect::Dialect::Rust)
        .dfa(false)
        .build()
        .expect("test fixture must compile or produce the expected match")
        .to_string();
    assert!(!overlapping.contains("last_byte_from"), "{overlapping}");
}

#[test]
fn required_literal_guard_includes_non_alternating_suffix() {
    let tokens = crate::RegexBuilder::new("PoSuffix", r"([\w_]+)\.po")
        .dialect(crate::dialect::Dialect::Rust)
        .build()
        .expect("test fixture must compile or produce the expected match")
        .to_string();
    assert!(tokens.contains("REQUIRED_LITERAL"), "{tokens}");
    assert!(tokens.contains("b\".po\""), "{tokens}");
}

#[test]
fn exact_literal_count_reuses_the_initial_probe_position() {
    for pattern in ["az", "aza", "abracadabra"] {
        let out = crate::RegexBuilder::new("InitialProbe", pattern)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(out.contains("find_byte_set"), "{out}");
        assert!(out.contains("found . saturating_sub"), "{out}");
        assert!(!out.contains("contains_byte"), "{out}");
    }
}

#[test]
fn ascii_pair_count_uses_compile_time_tables() {
    let out = crate::RegexBuilder::new("Pairs", "ab|cd|ef|gh")
        .build()
        .expect("test fixture must compile or produce the expected match")
        .to_string();
    assert!(out.contains("const PAIRS"), "{out}");
    assert!(out.contains("AsciiPairSet :: new"), "{out}");
    assert!(out.contains("PAIRS . count (bytes)"), "{out}");
    assert!(out.contains("@ ltr_memo"), "{out}");
    for pattern in ["abc|def", "ab|c", "é|Ω", "(?i:ab|cd)"] {
        let out = crate::RegexBuilder::new("NotPairs", pattern)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(!out.contains("AsciiPairSet"), "{pattern}: {out}");
    }
}

#[test]
fn anchored_count_checks_the_first_character_before_scanning_required_bytes() {
    let (out, count) = emitted_count_proof(
        &crate::RegexBuilder::new("AnchoredCapture", r"^((?:a|aa)+)x"),
        "AnchoredCapture",
    );
    let prefix = count.find("decode_char").expect("anchored prefix guard");
    let entry = count
        .find("single_count_f_is_match (bytes , 0")
        .expect("anchored full-language Boolean entry");
    assert!(prefix < entry, "{count}");
    // The fixed-prefix Boolean table validates the required x without a global scan.
    let boolean = public_module_function_body(&out, "AnchoredCapture", "single_count_f_is_match");
    assert!(boolean.contains("single_count_f_find_any_end"), "{boolean}");
    assert!(boolean.contains("DfaOutcome :: Found"), "{boolean}");
    let early = public_module_function_body(&out, "AnchoredCapture", "single_count_f_find_any_end");
    assert!(
        early.contains("single_count_f_walk :: < true , false , false >"),
        "{early}"
    );
    let walk = public_module_function_body(&out, "AnchoredCapture", "single_count_f_walk");
    assert!(walk.contains("single_count_f_tables"), "{walk}");
    let tables = public_module_function_body(&out, "AnchoredCapture", "single_count_f_tables");
    assert!(
        tables.contains("trans : & SINGLE_COUNT_F_TRANS"),
        "{tables}"
    );
    assert!(
        tables.contains("eoi_match : & SINGLE_COUNT_F_EOI"),
        "{tables}"
    );
    assert!(tables.contains("quit_non_ascii : false"), "{tables}");
    for body in [&count, &boolean, &early, &walk] {
        for forbidden in ["run_from", "run_span_from", "count_spans", "slots"] {
            assert!(!body.contains(forbidden), "{body}");
        }
    }
}

#[test]
fn capture_names_array_indexes_names_and_guards_bounds() {
    let mut names = FastHashMap::default();
    names.insert("year".to_string(), 1u32);
    assert!(
        capture_names_array(2, &names)
            .to_string()
            .contains("\"year\"")
    );
    // Out-of-range group numbers are ignored (the `<` bound), never indexed.
    let mut bad = FastHashMap::default();
    bad.insert("oops".to_string(), 3u32); // ngroups = 3; index 3 is out of range
    assert!(
        !capture_names_array(2, &bad)
            .to_string()
            .contains("\"oops\"")
    );
}

#[test]
fn pure_literal_extracts_whole_node_literals() {
    assert_eq!(
        pure_literal(&Node::One('a')),
        Some(("a".to_string(), false))
    );
    assert_eq!(
        pure_literal(&Node::Multi("abc".into())),
        Some(("abc".to_string(), false))
    );
    // A case-pair set folds to a case-insensitive literal.
    assert_eq!(
        pure_literal(&Node::Set(cc(
            false,
            vec![range('A', 'A'), range('a', 'a')]
        ))),
        Some(("a".to_string(), true))
    );
    // Atomic unwraps to its child.
    assert_eq!(
        pure_literal(&Node::Atomic(Box::new(Node::One('a')))),
        Some(("a".to_string(), false))
    );
    // Concatenation joins parts, but only when they agree about case: a
    // case-sensitive `a` beside a case-insensitive `[Bb]` has no single
    // folding flag, and claiming one made a `RegexSet` report `"AB"`.
    assert_eq!(
        pure_literal(&Node::Concatenate(vec![
            Node::One('a'),
            Node::Set(cc(false, vec![range('B', 'B'), range('b', 'b')])),
        ])),
        None
    );
    // A caseless character has no opinion, so it joins either kind of run.
    assert_eq!(
        pure_literal(&Node::Concatenate(vec![
            Node::One('1'),
            Node::Set(cc(false, vec![range('B', 'B'), range('b', 'b')])),
        ])),
        Some(("1b".to_string(), true))
    );
    assert_eq!(
        pure_literal(&Node::Concatenate(vec![Node::One('1'), Node::One('a'),])),
        Some(("1a".to_string(), false))
    );
    // Empty concatenation -> None; non-literal -> None.
    assert_eq!(pure_literal(&Node::Concatenate(vec![])), None);
    assert_eq!(pure_literal(&Node::Notone('a')), None);
}

#[test]
fn literal_set_expansion_treats_nested_captures_as_count_transparent() {
    let nested = Node::Concatenate(vec![
        Node::One('@'),
        Node::Capture {
            number: 1,
            name: None,
            child: Box::new(Node::Alternate(vec![
                Node::Multi("one".into()),
                Node::Capture {
                    number: 2,
                    name: None,
                    child: Box::new(Node::Multi("two".into())),
                },
            ])),
        },
    ]);
    assert_eq!(
        pure_set_parts(&nested),
        Some((vec!["@one".into(), "@two".into()], false))
    );

    let erased = Node::Concatenate(vec![
        Node::One('@'),
        Node::Atomic(Box::new(Node::Alternate(vec![
            Node::Multi("one".into()),
            Node::Atomic(Box::new(Node::Multi("two".into()))),
        ]))),
    ]);
    assert_eq!(pure_set_parts(&erased), None);
}

#[test]
fn captured_fixed_prefix_alternation_emits_ordered_span_literal_set() {
    let pattern = r" --(import|import-in-place|install|inbox)";
    let out = crate::RegexBuilder::new("CapturedFixedPrefixSet", pattern)
        .dialect(crate::dialect::Dialect::Rust)
        .build()
        .expect("test fixture must compile or produce the expected match")
        .to_string();
    assert!(out.contains("SpanOnly"), "{out}");
    assert!(out.contains("LiteralSet"), "{out}");
    for literal in [" --import", " --import-in-place", " --install", " --inbox"] {
        assert!(out.contains(literal), "{literal:?} missing from {out}");
    }
}

#[test]
fn as_pure_literal_set_requires_uniform_case_sensitivity() {
    // A single literal node -> one-element set.
    assert_eq!(
        pure_set_parts(&Node::Multi("abc".into())),
        Some((vec!["abc".to_string()], false))
    );
    // An alternation of literals.
    assert_eq!(
        pure_set_parts(&Node::Alternate(vec![
            Node::One('a'),
            Node::Multi("bc".into())
        ])),
        Some((vec!["a".to_string(), "bc".to_string()], false))
    );
    // A non-literal branch -> None.
    assert_eq!(
        pure_set_parts(&Node::Alternate(vec![Node::One('a'), Node::Notone('b')])),
        None
    );
    // An empty literal branch -> None (would match everywhere / never terminate).
    assert_eq!(pure_set_parts(&Node::Multi(String::new())), None);
    assert_eq!(
        pure_set_parts(&Node::Alternate(vec![
            Node::Multi("a".into()),
            Node::Multi(String::new())
        ])),
        None
    );
    // Mixed case sensitivity -> None (cs branch + ci branch).
    assert_eq!(
        pure_set_parts(&Node::Alternate(vec![
            Node::One('x'),
            Node::Set(cc(false, vec![range('A', 'A'), range('a', 'a')])),
        ])),
        None
    );
    // Uniform case-insensitive -> Some with ci = true (pins the `!=` uniformity check).
    assert_eq!(
        pure_set_parts(&Node::Alternate(vec![
            Node::Set(cc(false, vec![range('B', 'B'), range('b', 'b')])),
            Node::Set(cc(false, vec![range('C', 'C'), range('c', 'c')])),
        ])),
        Some((vec!["b".to_string(), "c".to_string()], true))
    );

    assert_eq!(
        pure_set_parts(&Node::Concatenate(vec![
            Node::Alternate(vec![Node::Multi("foo".into()), Node::Multi("bar".into())]),
            Node::One('!')
        ])),
        Some((vec!["foo!".to_string(), "bar!".to_string()], false))
    );
    assert_eq!(
        pure_set_parts(&Node::Concatenate(vec![
            Node::Atomic(Box::new(Node::Alternate(vec![
                Node::Multi("foo".into()),
                Node::Multi("foob".into()),
            ]))),
            Node::Multi("ar".into()),
        ])),
        None
    );
}

#[test]
fn emit_literal_set_picks_ci_teddy_only_when_eligible() {
    let ctx = set_ctx("EmitLitProbe", false, 0);
    // 5 ci literals each >= 3 bytes -> CiTeddy (pins the `s.len() >= 3` threshold).
    let lits: Vec<String> = vec![
        "abc".into(),
        "def".into(),
        "ghi".into(),
        "jkl".into(),
        "mno".into(),
    ];
    assert!(
        emit_literal_set(&lits, true, &ctx)
            .to_string()
            .contains("CiTeddy")
    );
    // Same literals under 3 bytes -> not eligible, falls back to CiLiteralSet.
    let short: Vec<String> = vec![
        "ab".into(),
        "cd".into(),
        "ef".into(),
        "gh".into(),
        "ij".into(),
    ];
    let out = emit_literal_set(&short, true, &ctx).to_string();
    assert!(
        out.contains("CiLiteralSet") && !out.contains("CiTeddy"),
        "{out}"
    );
}

#[test]
fn small_unicode_literal_counts_use_merged_exact_streams() {
    let out = crate::RegexBuilder::new("UnicodeNames", "Шерлок|Джон|Ирен|Адлер|Мориарти")
        .dialect(crate::dialect::Dialect::Rust)
        .build()
        .expect("test fixture must compile or produce the expected match")
        .to_string();
    assert!(out.contains("MergedLiteralSet"), "{out}");

    let overlapping = crate::RegexBuilder::new("OverlappingUnicodeNames", "аб|бв|ва|аба|бав")
        .dialect(crate::dialect::Dialect::Rust)
        .build()
        .expect("test fixture must compile or produce the expected match")
        .to_string();
    assert!(overlapping.contains("MergedLiteralSet"), "{overlapping}");

    let cjk = crate::RegexBuilder::new("CjkNames", "福尔摩斯|华生|艾琳|雷斯垂德|莫里亚蒂")
        .dialect(crate::dialect::Dialect::Rust)
        .build()
        .expect("test fixture must compile or produce the expected match")
        .to_string();
    assert!(!cjk.contains("MergedLiteralSet"), "{cjk}");

    let mixed = crate::RegexBuilder::new("MixedWidthNames", "Шерлок|Джон|Ирен|猫|Мориарти")
        .dialect(crate::dialect::Dialect::Rust)
        .build()
        .expect("test fixture must compile or produce the expected match")
        .to_string();
    assert!(!mixed.contains("MergedLiteralSet"), "{mixed}");

    let bytes = crate::RegexBuilder::new("ByteUnicodeNames", "Шерлок|Джон|Ирен|Адлер|Мориарти")
        .dialect(crate::dialect::Dialect::Rust)
        .bytes(true)
        .unicode(false)
        .build()
        .expect("test fixture must compile or produce the expected match")
        .to_string();
    assert!(!bytes.contains("MergedLiteralSet"), "{bytes}");
}

#[test]
fn emit_regex_uses_direct_literal_set_for_capture_free_alternations() {
    let ctx = set_ctx("EmitRegexLitSet", false, 0);
    // A capture-free alternation has a direct set-search/count path, not CPS.
    let root = Node::Alternate(vec![Node::Multi("foo".into()), Node::Multi("bar".into())]);
    let tokens = emit_rooted(&root, &ctx).to_string();
    assert!(
        tokens.contains("LiteralRunSearcher :: new (& [\"foo\" , \"bar\"]"),
        "{tokens}"
    );
    assert!(tokens.contains(". count (bytes"), "{tokens}");
}

#[test]
fn finite_ascii_classes_and_alternations_expand_to_literal_sets() {
    for (name, pattern, expected) in [
        ("MixedUtf8Ascii", r"⸻|%E2%B8%BB", ["⸻", "%E2%B8%BB"]),
        ("SharedPrefixSuffix", r"\*\.(?:js|css)", ["*.js", "*.css"]),
        ("SmallAsciiClass", r"jap[ao]n", ["japan", "japon"]),
    ] {
        let reduced = reduce(
            crate::parser::parse_with(
                pattern,
                RegexOptions::NONE,
                b'\n',
                crate::dialect::Dialect::Rust.profile(),
            )
            .expect("test fixture must compile or produce the expected match")
            .root,
            Dir::Forward,
        );
        assert_eq!(
            pure_set_parts(&reduced),
            Some((expected.iter().map(ToString::to_string).collect(), false)),
            "{reduced:#?}"
        );
        let out = crate::RegexBuilder::new(name, pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(out.contains("LiteralSet"), "{out}");
        for literal in expected {
            assert!(out.contains(literal), "{literal:?} missing from {out}");
        }
    }
}

#[test]
fn nested_optional_literals_expand_in_regex_priority_order() {
    let pattern = r"</(?:think(?:ing)?|thought|reasoning|internal[_-]?thought)>";
    let reduced = reduce(
        crate::parser::parse_with(
            pattern,
            RegexOptions::NONE,
            b'\n',
            crate::dialect::Dialect::Python.profile(),
        )
        .expect("test fixture must compile or produce the expected match")
        .root,
        Dir::Forward,
    );
    let expected = vec![
        "</thinking>".to_owned(),
        "</think>".to_owned(),
        "</thought>".to_owned(),
        "</reasoning>".to_owned(),
        // Class members have canonical code-point order, not alternation priority.
        "</internal-thought>".to_owned(),
        "</internal_thought>".to_owned(),
        "</internalthought>".to_owned(),
    ];
    assert_eq!(
        pure_set_parts(&reduced),
        Some((expected, false)),
        "{reduced:#?}"
    );
    let reordered_class = pattern.replace("[_-]", "[-_]");
    let reordered = crate::parser::parse_with(
        &reordered_class,
        RegexOptions::NONE,
        b'\n',
        crate::dialect::Dialect::Python.profile(),
    )
    .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        reduce(reordered.root, Dir::Forward),
        reduced,
        "reordering disjoint class members must not alter regex priority"
    );
    let out = crate::RegexBuilder::new("ClosingThoughtTag", pattern)
        .dialect(crate::dialect::Dialect::Python)
        .build()
        .expect("test fixture must compile or produce the expected match")
        .to_string();
    assert!(out.contains("LiteralSet"), "{out}");

    let unsafe_atomic = Node::Concatenate(vec![
        Node::One('a'),
        Node::SingleLoop {
            unit: SingleUnit::One('b'),
            min: 0,
            max: 1,
            kind: LoopKind::Atomic,
        },
        Node::Multi("bc".to_owned()),
    ]);
    assert_eq!(pure_set_parts(&unsafe_atomic), None);
}

#[test]
fn folded_optional_prefixes_and_suffixes_use_compact_ordered_literals() {
    let pattern = r"(?i)(?:git\+)?(?:https?|ftps?|ssh|git|s3|gs)://";
    let builder =
        crate::RegexBuilder::new("UrlScheme", pattern).dialect(crate::dialect::Dialect::Rust);
    let reduced = builder.zz_reduced();
    let out = builder
        .build()
        .expect("test fixture must compile or produce the expected match")
        .to_string();
    assert!(out.contains("CiFoldedLiteralSet"), "{reduced:#?}\n{out}");
    assert!(out.contains("\"git+httpS://\""), "{out}");
    assert!(out.contains("\"git+http://\""), "{out}");
    assert!(out.contains("\"httpS://\""), "{out}");
    assert!(out.contains("\"http://\""), "{out}");
    let primary = out
        .split(" , & [")
        .next()
        .expect("test fixture must compile or produce the expected match");
    assert!(!primary.contains("\"git+httpſ://\""), "{out}");
    assert!(
        out.find("\"git+httpS://\"") < out.find("\"git+http://\""),
        "{out}"
    );
    assert!(
        out.find("\"git+http://\"") < out.find("\"httpS://\""),
        "{out}"
    );
}

#[test]
fn emit_regex_uses_direct_byte_count_for_single_byte_literals() {
    let ctx = set_ctx("EmitRegexByteLiteral", false, 0);
    let out = emit_rooted(&Node::One(','), &ctx).to_string();
    assert!(out.contains("count_byte (bytes , 44u8)"), "{out}");
    assert!(!out.contains("count_byte_set"), "{out}");
    assert!(!out.contains("LiteralSet"), "{out}");
}

#[test]
fn common_prefix_class_suffix_literals_emit_compact_count_route() {
    let builder = crate::RegexBuilder::new(
        "WebpackModules",
        r"node_modules[/\\]webpack|node_modules[/\\]css-loader",
    )
    .dialect(crate::dialect::Dialect::Rust);
    let reduced = builder.zz_reduced();
    let out = builder
        .build()
        .expect("test fixture must compile or produce the expected match")
        .to_string();
    assert!(
        out.contains("count_common_prefix_class_suffixes"),
        "{reduced:#?}\n{out}"
    );
}

#[test]
fn multiline_maximal_lines_emit_line_start_byte_count() {
    let builder = crate::RegexBuilder::new("QuotedLine", r"(?m)^>(?:[^\n]*)")
        .dialect(crate::dialect::Dialect::Go);
    let reduced = builder.zz_reduced();
    let out = builder
        .build()
        .expect("test fixture must compile or produce the expected match")
        .to_string();
    assert!(out.contains("count_line_start_byte"), "{reduced:#?}\n{out}");
}

#[test]
fn anchored_numeric_and_assignment_grammars_emit_runtime_counts() {
    for (name, pattern, expected) in [
        (
            "NumericProduct",
            r"^\d+[.,]?\d* ?(\* ?\d*[.,]?\d*)?$",
            "count_anchored_numeric_product",
        ),
        (
            "Assignment",
            r"^([A-Za-z_]\w*)\s*=",
            "count_anchored_identifier_assignment",
        ),
    ] {
        let builder =
            crate::RegexBuilder::new(name, pattern).dialect(crate::dialect::Dialect::Rust);
        let reduced = builder.zz_reduced();
        let out = builder
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(out.contains(expected), "{reduced:#?}\n{out}");
    }
}

#[test]
fn simple_literal_residuals_emit_compact_count_routes() {
    for (name, pattern, expected) in [
        (
            "Unauthorized",
            r"\bunauthorized\b",
            "count_boundary_literals",
        ),
        ("Forbidden", r"\bforbidden\b", "count_boundary_literals"),
        (
            "MockSearch",
            r"Tool `mock_mcp_mock_search` returned:|The mock_mcp_mock_search tool returned:",
            "LiteralSet",
        ),
        ("Phrase", "reborn parallel echo and time", "Substring"),
        ("SetMessage", "is NOT in set ", "Substring"),
        ("Device", "DEVICE_DT_INST_DEFINE", "Substring"),
        ("CapturedDevice", "(DEVICE_DT_INST_DEFINE)", "Substring"),
    ] {
        let out = crate::RegexBuilder::new(name, pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(out.contains(expected), "{name}: {out}");
    }
}

#[test]
fn fixed_prefix_nonspace_tails_emit_compact_count_routes() {
    for (name, pattern, dialect) in [
        (
            "ListeningUrl",
            r"listening on (https?://[^\s]+)",
            crate::dialect::Dialect::Go,
        ),
        (
            "InstallUrl",
            r"install (?P<url>https?://\S+)",
            crate::dialect::Dialect::Python,
        ),
        (
            "ExtensionHost",
            r"Extension host agent listening on (.+)",
            crate::dialect::Dialect::Rust,
        ),
    ] {
        let out = crate::RegexBuilder::new(name, pattern)
            .dialect(dialect)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(out.contains("count_fixed_prefix_tails"), "{name}: {out}");
    }
}

#[test]
fn fixed_prefix_two_unicode_fields_emit_compact_count_route() {
    let pattern = r"avg read rate: ([\d.]+) MB/s, avg write rate: ([\d.]+) MB/s";
    let out = crate::RegexBuilder::new("AverageRates", pattern)
        .dialect(crate::dialect::Dialect::Rust)
        .build()
        .expect("test fixture must compile or produce the expected match")
        .to_string();
    assert!(out.contains("count_two_fixed_unicode_fields"), "{out}");
}

#[test]
fn path_opener_count_rejects_backtracking_and_lazy_runs() {
    for (name, pattern, dialect) in [
        (
            "Ip4Address",
            r"/ip4/(?P<host>.*)/tcp/(?P<port>.*)/p2p/(?P<host_id>.*)",
            crate::dialect::Dialect::Rust,
        ),
        (
            "Dns4Address",
            r"/dns4/(?P<container>.*)/tcp/(?P<port>.*)",
            crate::dialect::Dialect::Rust,
        ),
        (
            "RecentApps",
            r"<CCM_RecentlyUsedApps><AdditionalProductCodes>(?P<additional_product_codes>.*?)</AdditionalProductCodes><CompanyName>(?P<company_name>.*?)</CompanyName><ExplorerFileName>(?P<explorer_file_name>.*?)</ExplorerFileName><FileDescription>(?P<file_description>.*?)</FileDescription><FilePropertiesHash>(?P<file_properties_hash>.*?)</FilePropertiesHash><FileSize>(?P<file_size>.*?)</FileSize><FileVersion>(?P<file_version>.*?)</FileVersion><FolderPath>(?P<folder_path>.*?)</FolderPath><LastUsedTime>(?P<last_used_time>.*?)</LastUsedTime><LastUserName>(?P<last_user_name>.*?)</LastUserName><msiDisplayName>(?P<msi_display_name>.*?)</msiDisplayName><msiPublisher>(?P<msi_publisher>.*?)</msiPublisher><msiVersion>(?P<msi_version>.*?)</msiVersion><OriginalFileName>(?P<original_file_name>.*?)</OriginalFileName><ProductCode>(?P<product_code>.*?)</ProductCode><ProductLanguage>(?P<product_language>.*?)</ProductLanguage><ProductName>(?P<product_name>.*?)</ProductName><ProductVersion>(?P<product_version>.*?)</ProductVersion><SoftwarePropertiesHash>(?P<software_properties_hash>.*?)</SoftwarePropertiesHash></CCM_RecentlyUsedApps>",
            crate::dialect::Dialect::Python,
        ),
    ] {
        // Without the table, the count falls back to the span iteration.
        let out = crate::RegexBuilder::new(name, pattern)
            .dialect(dialect)
            .dfa(false)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(!out.contains("PATH_OPENER_"), "{name}: {out}");
        assert!(out.contains("count_spans"), "{name}: {out}");
    }
    let safe = crate::RegexBuilder::new("SafePath", r"/a/[^/\n]*/b")
        .dialect(crate::dialect::Dialect::Rust)
        .build()
        .expect("test fixture must compile or produce the expected match")
        .to_string();
    assert!(safe.contains("PATH_OPENER_"), "{safe}");
    for pattern in [r"/a/.*/b", r"/a/.*?/b"] {
        let out = crate::RegexBuilder::new("UnsafePath", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(!out.contains("PATH_OPENER_"), "{pattern}: {out}");
    }
}

#[test]
fn capture_reverse_inner_searches_reject_on_a_required_byte() {
    let ctx = set_ctx("EmitRegexCapturedInner", false, 1);
    let root = Node::Concatenate(vec![
        Node::Capture {
            number: 1,
            name: None,
            child: Box::new(Node::SingleLoop {
                unit: SingleUnit::Set(cc(false, vec![range(' ', ' ')])),
                min: 0,
                max: INFINITE,
                kind: LoopKind::Greedy,
            }),
        },
        Node::Multi("# noqa".into()),
    ]);
    let out = emit_rooted(&root, &ctx).to_string();
    assert!(out.contains(r##"Substring :: new (b"# noqa")"##), "{out}");
}

#[test]
fn captured_unfiltered_alternation_retries_a_shared_budget_behind_the_outer_guard() {
    let ctx = set_ctx("EmitRegexRequiredByte", false, 2);
    let root = Node::Alternate(vec![
        Node::Concatenate(vec![
            Node::Backreference {
                index: 1,
                ignore_case: false,
            },
            Node::Capture {
                number: 1,
                name: None,
                child: Box::new(Node::Multi("AKIA".into())),
            },
            Node::Set(cc(false, vec![range('0', '9')])),
        ]),
        Node::Concatenate(vec![
            Node::Backreference {
                index: 2,
                ignore_case: false,
            },
            Node::Capture {
                number: 2,
                name: None,
                child: Box::new(Node::Multi("AROA".into())),
            },
        ]),
    ]);

    let out = emit_rooted(&root, &ctx).to_string();
    assert!(
        out.contains("RequiredLiterals :: new")
            && out.contains("b\"AKIA\"")
            && out.contains("b\"AROA\""),
        "{out}"
    );
    assert!(
        out.contains(":: regexity :: _private :: WorkBudget :: run_to_completion"),
        "{out}"
    );
    assert!(
        !out.contains("scratch_budget"),
        "candidate validation must not restart a fresh budget: {out}"
    );
}

#[test]
fn recursive_subroutines_emit_a_heap_backed_trampoline() {
    let ctx = set_ctx("EmitRegexSubroutineTrampoline", false, 2);
    let root = Node::Capture {
        number: 1,
        name: None,
        child: Box::new(Node::Alternate(vec![
            Node::Multi("x".into()),
            Node::SubroutineCall { index: 1 },
        ])),
    };

    let out = emit_rooted(&root, &ctx).to_string();
    assert!(out.contains("fn run_cps"), "{out}");
    assert!(out.contains("Vec < Frame >"), "{out}");
    assert!(out.contains("Frame :: SubReturn"), "{out}");
    assert!(!out.contains("async fn"), "{out}");
    assert!(!out.contains("Box :: pin"), "{out}");
    assert!(!out.contains("unsafe"), "{out}");
}

#[test]
fn capture_free_count_rejects_when_a_required_inner_byte_is_absent() {
    let ctx = set_ctx("EmitRegexCountRequiredByte", false, 16);
    let identifier = Node::SingleLoop {
        unit: SingleUnit::Set(cc(false, vec![range('a', 'z')])),
        min: 1,
        max: INFINITE,
        kind: LoopKind::Greedy,
    };
    let root = Node::Concatenate(vec![
        Node::Capture {
            number: 1,
            name: None,
            child: Box::new(identifier.clone()),
        },
        Node::One('.'),
        identifier,
    ]);

    let out = emit_rooted(&root, &ctx).to_string();
    let count = public_count_body(&out, "EmitRegexCountRequiredByte");
    assert_eq!(count, "positional_count (bytes)");
    let iterator =
        public_module_function_body(&out, "EmitRegexCountRequiredByte", "positional_count");
    assert!(
        iterator.contains("positional_bounds :: < true , false >"),
        "{iterator}"
    );
    assert!(iterator.contains("from = end"), "{iterator}");
    let bounds =
        public_module_function_body(&out, "EmitRegexCountRequiredByte", "positional_bounds");
    let marker = bounds
        .find("find_byte_set (bytes , at , & [46]) ?")
        .expect("missing dot rejects before either field is validated");
    let validation = bounds
        .find("let tail_at = marker_at + 1usize")
        .expect("test fixture must compile or produce the expected match");
    assert!(marker < validation, "{bounds}");
    assert!(
        bounds.contains("marker_at - start >= 1u32 as usize"),
        "{bounds}"
    );
    assert!(
        bounds.contains("end - tail_at >= 1u32 as usize"),
        "{bounds}"
    );
    assert!(bounds.contains("at = marker_at + 1"), "{bounds}");
    for body in [&count, &iterator, &bounds] {
        for forbidden in [
            "positional_find_captures",
            "run_from",
            "count_spans",
            "let mut caps",
        ] {
            assert!(!body.contains(forbidden), "{body}");
        }
    }
}

#[test]
fn leading_class_pair_uses_the_vector_pair_scan_only_for_large_haystacks() {
    let ctx = set_ctx("EmitRegexLeadingPair", false, 0);
    let root = Node::Loop {
        child: Box::new(Node::Concatenate(vec![
            Node::Set(cc(false, vec![range('A', 'Z')])),
            Node::SingleLoop {
                unit: SingleUnit::Set(cc(false, vec![range('a', 'z')])),
                min: 1,
                max: INFINITE,
                kind: LoopKind::Atomic,
            },
        ])),
        min: 10,
        max: 100,
        kind: LoopKind::Greedy,
    };
    let out = emit_rooted(&root, &ctx).to_string();
    assert!(out.contains("find_pair"), "{out}");
    assert!(out.contains("1 << 20"), "{out}");
    assert!(out.contains("leading_pair_first . find"), "{out}");
}

#[test]
fn large_alternation_merges_literal_and_inner_candidate_streams() {
    let mut ctx = set_ctx("EmitRegexPartitioned", false, 0);
    ctx.bytes = true;
    let mut branches = (0..14)
        .map(|index| Node::Multi(format!("literal{index:02}")))
        .collect::<Vec<_>>();
    branches.push(Node::Concatenate(vec![
        Node::SingleLoop {
            unit: SingleUnit::Set(cc(false, vec![range('0', '9')])),
            min: 1,
            max: INFINITE,
            kind: LoopKind::Atomic,
        },
        Node::Multi(":AA".into()),
    ]));
    branches.push(Node::Concatenate(vec![
        Node::SingleLoop {
            unit: SingleUnit::Set(cc(false, vec![range('a', 'z')])),
            min: 36,
            max: 36,
            kind: LoopKind::Greedy,
        },
        Node::Set(cc(false, vec![range('n', 'n'), range('N', 'N')])),
        Node::Set(cc(false, vec![range('r', 'r'), range('R', 'R')])),
        Node::Set(cc(false, vec![range('a', 'a'), range('A', 'A')])),
        Node::Set(cc(false, vec![range('l', 'l'), range('L', 'L')])),
    ]));

    let out = emit_rooted(&Node::Alternate(branches), &ctx).to_string();
    // The combined first-set scan is cheaper than maintaining three cached
    // candidate streams for this mixture.
    assert!(!out.contains("let candidate_cache"), "{out}");
    assert!(out.contains("fn next_start"), "{out}");
    assert!(out.contains("\"literal00\""), "{out}");
    assert!(out.contains("find_complement"), "{out}");
}

#[test]
fn anchored_ascii_validator_applies_in_pure_dfa_mode() {
    let out = crate::RegexBuilder::new(
        "EmailDfa",
        r"^[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}$",
    )
    .build()
    .expect("email pattern must compile")
    .to_string();
    assert!(out.contains("structured_ascii_validator_end"), "{out}");
    assert!(!out.contains("F_TRANS"), "{out}");
}

#[test]
fn emit_regex_fuses_the_leading_run_scan_into_the_entry_loop() {
    // `[a-z]{8}` gets a `ClassRun` start scan, and the loop that scan speaks for
    // is the whole entry point, so the fused loop is emitted and `run_forward`
    // -- and only `run_forward` -- is given it.
    let ctx = set_ctx("EmitRegexFused", false, 0);
    let out = emit_rooted(&run('a', 'z', 8), &ctx).to_string();
    assert!(out.contains("sloop_run"), "{out}");
    assert!(
        out.contains(
            "run_forward :: < NCAPS , _ , _ > (bytes , true , from , next_start () , sloop_run_"
        ),
        "{out}"
    );
    // The fused fixed run continues directly after the confirmed bytes.
    assert!(
        out.contains("accept_0 (bytes , caps , pos + 8usize)")
            || out.contains("accept_0 (bytes , caps , pos + 8)"),
        "{out}"
    );
}

#[test]
fn emit_regex_fuses_a_byte_run_through_leading_assertions() {
    let ctx = set_ctx("EmitRegexAssertedRun", false, 0);
    let root = Node::Concatenate(vec![
        Node::Boundary(BoundaryKind::Boundary),
        run('a', 'z', 8),
        Node::Boundary(BoundaryKind::Boundary),
    ]);
    let out = emit_rooted(&root, &ctx).to_string();
    assert!(out.contains("sloop_run"), "{out}");
    assert!(
        out.contains(
            "run_forward :: < NCAPS , _ , _ > (bytes , true , from , next_start () , boundary_"
        ),
        "{out}"
    );
    assert!(
        out.contains("boundary_1 (bytes , caps , pos + 8usize)")
            || out.contains("boundary_1 (bytes , caps , pos + 8)"),
        "{out}"
    );
}

#[test]
fn emit_regex_declines_fusion_when_the_run_is_not_the_entry_point() {
    // The run is still the leading one -- `leading_class_run` looks through a
    // capture -- but the entry point is the capture's own state, which sets the
    // group's start before the loop runs. Entering the loop past the confirmed
    // characters there would skip that, so no fused form may be used.
    let ctx = set_ctx("EmitRegexNotEntry", false, 1);
    let root = Node::Capture {
        number: 1,
        name: None,
        child: Box::new(run('a', 'z', 8)),
    };
    let out = emit_rooted(&root, &ctx).to_string();
    assert!(
        out.contains("ClassRun") || out.contains("RangeScanner"),
        "{out}"
    );
    let outer = out
        .rfind("mod __regexity_emitregexnotentry {")
        .map_or(out.as_str(), |at| &out[at..]);
    let entry = outer.rfind("pub fn entry").map_or(outer, |at| &outer[at..]);
    assert!(entry.contains("{ capopen_"), "{out}");
}

#[test]
fn emit_regex_declines_fusion_for_a_run_that_can_take_high_characters() {
    // `[^\x00]{8}` takes every non-ASCII character too, so eight confirmed
    // *bytes* are not eight confirmed *characters* and the count the fused
    // prologue would install would be wrong.
    let ctx = set_ctx("EmitRegexHighRun", false, 0);
    let root = class_run(cc(true, vec![range('\0', '\0')]), 8);
    let out = emit_rooted(&root, &ctx).to_string();
    assert!(!out.contains("sloop_run"), "{out}");
}

#[test]
fn capture_heavy_matchers_emit_a_nested_span_only_matcher() {
    let below_root = Node::Concatenate(
        (1..=15)
            .map(|number| Node::Capture {
                number,
                name: None,
                child: Box::new(Node::One(char::from(b'a' + number as u8 - 1))),
            })
            .collect(),
    );
    let threshold_root = Node::Concatenate(
        (1..=16)
            .map(|number| Node::Capture {
                number,
                name: None,
                child: Box::new(Node::One(char::from(b'a' + number as u8 - 1))),
            })
            .collect(),
    );

    let below = emit_rooted(&below_root, &set_ctx("FifteenCaptures", false, 15)).to_string();
    assert!(!below.contains("SpanOnly"), "{below}");

    let at_threshold =
        emit_rooted(&threshold_root, &set_ctx("SixteenCaptures", false, 16)).to_string();
    assert!(
        at_threshold.contains("SixteenCapturesSpanOnly"),
        "{at_threshold}"
    );
    assert!(
        at_threshold.contains("mod __regexity_sixteencapturesspanonly"),
        "{at_threshold}"
    );
}

#[test]
fn capture_dependent_matchers_do_not_erase_captures() {
    let root = Node::Concatenate(vec![
        Node::Capture {
            number: 1,
            name: None,
            child: Box::new(Node::One('a')),
        },
        Node::Backreference {
            index: 1,
            ignore_case: false,
        },
    ]);
    let out = emit_rooted(&root, &set_ctx("CapturedBackref", false, 16)).to_string();
    assert!(!out.contains("SpanOnly"), "{out}");
}

#[test]
fn captured_literal_prefixes_precheck_before_capture_recovery() {
    let root = Node::Concatenate(vec![
        Node::Multi("# ".into()),
        Node::Set(cc(false, vec![range('N', 'N'), range('n', 'n')])),
        Node::Set(cc(false, vec![range('O', 'O'), range('o', 'o')])),
        Node::Set(cc(false, vec![range('Q', 'Q'), range('q', 'q')])),
        Node::Set(cc(false, vec![range('A', 'A'), range('a', 'a')])),
        Node::Multi(": ".into()),
        Node::Capture {
            number: 1,
            name: None,
            child: Box::new(Node::One('x')),
        },
    ]);
    let out = emit_rooted(&root, &set_ctx("PrefilteredCaptures", false, 1)).to_string();
    let outer = out
        .rfind("mod __regexity_prefilteredcaptures {")
        .map_or(out.as_str(), |at| &out[at..]);
    assert!(outer.contains("run_captures_from"), "{out}");
    assert!(out.contains("ltr_prefilter"), "{out}");
    let capture_search = outer
        .split("pub fn run_captures_from")
        .nth(1)
        .expect("the capture-specific search should be emitted");
    let guard = capture_search
        .find("contains_byte (bytes , from")
        .expect("a mandatory byte should reject lines before prefiltering");
    let search = capture_search
        .find("next_start")
        .expect("the capture search should still use its prefilter");
    assert!(guard < search, "{out}");
}

#[test]
fn captured_numeric_suffix_count_uses_a_class_literal_pair_scan() {
    let digits = || Node::SingleLoop {
        unit: SingleUnit::Set(cc(false, vec![range('0', '9')])),
        min: 1,
        max: INFINITE,
        kind: LoopKind::Greedy,
    };
    let root = Node::Concatenate(vec![
        Node::Capture {
            number: 1,
            name: None,
            child: Box::new(Node::Concatenate(vec![
                digits(),
                Node::Loop {
                    child: Box::new(Node::Concatenate(vec![Node::One('.'), digits()])),
                    min: 0,
                    max: 1,
                    kind: LoopKind::Greedy,
                },
            ])),
        },
        Node::Multi("ns".to_owned()),
    ]);

    let out = emit_rooted(&root, &set_ctx("NumericSuffix", false, 1)).to_string();
    assert!(out.contains("RangeScanner"), "{out}");
    assert!(out.contains("RangeScanner"), "{out}");
}

#[test]
fn boundary_wrapped_literal_alternation_emits_a_count_set() {
    let folded = |ascii: char| {
        Node::Set(cc(
            false,
            vec![
                range(ascii.to_ascii_uppercase(), ascii.to_ascii_uppercase()),
                range(ascii.to_ascii_lowercase(), ascii.to_ascii_lowercase()),
            ],
        ))
    };
    let root = Node::Concatenate(vec![
        Node::Boundary(BoundaryKind::Boundary),
        Node::Alternate(vec![
            Node::Concatenate(vec![folded('m'), folded('p'), Node::One('3')]),
            Node::Concatenate(vec![
                folded('d'),
                folded('t'),
                Node::Set(cc(
                    false,
                    vec![range('S', 'S'), range('s', 's'), range('ſ', 'ſ')],
                )),
            ]),
        ]),
        Node::Boundary(BoundaryKind::Boundary),
    ]);

    let out = emit_rooted(&root, &set_ctx("BoundaryLiterals", false, 0)).to_string();
    assert!(out.contains("BOUNDARY_LITERALS"), "{out}");
    assert!(out.contains("FoldedBoundaryLiteralSet"), "{out}");
    assert!(
        out.contains("count_stable_folded_boundary_literals"),
        "{out}"
    );
    assert!(out.contains("boundary_"), "{out}");

    let parsed = parse(
        r"(?i)\b((MP3|DD5\.?1|Dual[\- ]Audio|LiNE|DTS|AAC[.-]LC|AAC(?:\.?2\.0)?|AC3(?:\.5\.1)?))\b",
        RegexOptions::NONE,
    )
    .expect("test fixture must compile or produce the expected match");
    let root = reduce(parsed.root, Dir::Forward);
    let out = emit_rooted(&root, &set_ctx("AudioBoundaryLiterals", false, 2)).to_string();
    assert!(
        out.contains("count_stable_folded_boundary_literals"),
        "{out}"
    );
    assert!(out.contains("FoldedBoundaryLiteralSet"), "{out}");
    assert!(!out.contains("new_with_fallback"), "{out}");
    assert!(!out.contains("count_keyword_phrase_sequences"), "{out}");

    let memory = crate::RegexBuilder::new(
        "MemoryVerbs",
        r"\b(?:predict|perceive|memori[sz]e|remember|see|visual|visibility|receive|understand|navigate|know|locate|feel|expect)\b",
    )
    .dialect(crate::dialect::Dialect::Python)
    .build()
    .expect("test fixture must compile or produce the expected match")
    .to_string();
    assert!(
        memory.contains("count_stable_boundary_literals"),
        "{memory}"
    );
    assert!(memory.contains("StableBoundaryLiteralSet"), "{memory}");
    assert!(memory.contains("\"memorise\""), "{memory}");
    assert!(memory.contains("\"memorize\""), "{memory}");
    assert!(
        !memory.contains("count_keyword_phrase_sequences"),
        "{memory}"
    );
}

#[test]
fn grouped_ascii_suffix_classes_use_the_grouped_counter_without_a_primary_dfa() {
    let builder = crate::RegexBuilder::new("GroupedSuffixClass", r"(?:[a-f]{2,}[UVWX])+")
        .dialect(crate::dialect::Dialect::Rust)
        .dfa(false);
    let (_, count) = emitted_count_proof(&builder, "GroupedSuffixClass");
    assert!(count.contains("previous_end"), "{count}");
    assert!(count.contains("finder . find"), "{count}");
    builder.assert_native(
        r#"
        assert_eq!(NativeMatcher.count("aaUffV aaW ffX"), 3);
        assert_eq!(NativeMatcher.count("aU afWcdX aaUVffX"), 3);
        assert_eq!(NativeMatcher.count(&"UVWX".repeat(4096)), 0);
        assert_eq!(NativeMatcher.count(&"aaUffV".repeat(512)), 1);
        "#,
    );
}

#[test]
fn whitespace_and_quoted_fields_emit_fixed_field_counts() {
    let fixtures = [
        (
            "PragmaKey",
            r"PRAGMA\s*key\s*=",
            crate::dialect::Dialect::Python,
        ),
        (
            "SendRecord",
            r"send\s*\[\s*(\S+)\s+(\d+)\s*\]",
            crate::dialect::Dialect::Go,
        ),
        (
            "TimeIn",
            r#"TimeIn\s*=\s*"([^"]*)""#,
            crate::dialect::Dialect::Rust,
        ),
        (
            "TimeOut",
            r#"TimeOut\s*=\s*"([^"]*)""#,
            crate::dialect::Dialect::Rust,
        ),
        (
            "Scope",
            r#"scope\s*=\s*"([^"]*)""#,
            crate::dialect::Dialect::Rust,
        ),
        (
            "Href",
            r#"href\s*=\s*['"]?([^'"> ]+)"#,
            crate::dialect::Dialect::Python,
        ),
        (
            "Tool",
            r#"tool\s*=>\s*"([^"]+)""#,
            crate::dialect::Dialect::Rust,
        ),
        (
            "Path",
            r#"path\s*:\s*\"([^\"]+)\""#,
            crate::dialect::Dialect::Rust,
        ),
        (
            "Dofile",
            r#"dofile\s*\(\s*['"]([^'"]+)['"]\s*\)"#,
            crate::dialect::Dialect::Python,
        ),
        (
            "Require",
            r#"require\s*\(\s*['"]([^'"]+)['"]\s*\)"#,
            crate::dialect::Dialect::Python,
        ),
        ("Source", r"source\s*=\s*(\S+)", crate::dialect::Dialect::Go),
        ("Return200", r"return\s+200", crate::dialect::Dialect::Rust),
        (
            "BasePath",
            r#"basePath\s*\+\s*["']([^"']+)["']"#,
            crate::dialect::Dialect::Rust,
        ),
        (
            "LogoFile",
            r#"logoFile\s*=\s*(?:"|')([^"']+)(?:"|')"#,
            crate::dialect::Dialect::Rust,
        ),
    ];
    for (name, pattern, dialect) in fixtures {
        // These shapes are under test without the DFA, which the default count
        // would otherwise pick.
        let span = matches!(
            name,
            "SendRecord" | "Href" | "Dofile" | "Require" | "Source" | "BasePath" | "LogoFile"
        );
        let builder = crate::RegexBuilder::new(name, pattern)
            .dialect(dialect)
            .dfa(!span);
        let builder = if span && name != "SendRecord" {
            builder.force_operation_backend(RegexOperation::Count, PlanBackend::Span)
        } else {
            builder
        };
        let reduced = builder.zz_reduced();
        let (source, out) = emitted_count_proof(&builder, name);
        if name == "SendRecord" {
            // The atomic `\S+` and `\d+` runs cannot give back text that their
            // continuations start with, so the fixed-field counter may retreat them.
            assert!(out.contains("count_fixed_"), "{name}: {reduced:#?}\n{out}");
            builder.assert_native(
                r#"assert_eq!(NativeMatcher.count("send [a 1] send[ b\t22 ] send [a]b 3] send [a 1 2] send [ab 12x 3] send [z 7 ] send [q 9]]"), 5);"#,
            );
            continue;
        }
        let compact_literal = match name {
            "Href" => Some("href"),
            "Source" => Some("source"),
            _ => None,
        };
        if name == "Dofile" {
            // The atomic `[^'"]+` cannot give back a quote, which is all its
            // continuation starts with.
            builder.assert_native(
                r#"assert_eq!(NativeMatcher.count("dofile(\"a.lua\") dofile ( 'b\"c' ) dofile('x'y') dofile(\"ok\" ) dofile(\"\")"), 2);"#,
            );
        }
        if let Some(literal) = compact_literal {
            assert_span_count_facts(&builder, ComplexityBound::PolynomialBytes { degree: 2 });
            assert_compact_span_count(&source, name, literal, &builder);
            continue;
        }
        // `return\s+200` is a literal/class/literal run and can use the
        // single-pass literal-run searcher; the other shapes are fixed fields.
        let expected = if name == "Return200" {
            "LiteralRunSearcher :: new"
        } else {
            "count_fixed_"
        };
        assert!(out.contains(expected), "{name}: {reduced:#?}\n{out}");
    }
}

#[test]
fn residual47_fixed_record_families_emit_compact_counts() {
    for (name, pattern, dialect, helper) in [
        (
            "AccessTier",
            r"\\textbf\{Access tier\.\}\s*(\w+)",
            crate::dialect::Dialect::Python,
            "count_fixed_label_field",
        ),
        (
            "ParenNumber",
            r" \((\d+)\)$",
            crate::dialect::Dialect::Rust,
            "count_end_wrapped_numeric",
        ),
        (
            "HashNumber",
            r"\(#(\d+)\)$",
            crate::dialect::Dialect::Rust,
            "count_end_wrapped_numeric",
        ),
        (
            "LineNumber",
            r" \(line \d+\)$",
            crate::dialect::Dialect::Python,
            "count_end_wrapped_numeric",
        ),
        (
            "OptionalNewlineSize",
            r"\nsize \d+\n?\z",
            crate::dialect::Dialect::Pcre,
            "count_end_wrapped_numeric",
        ),
        (
            "Siren",
            r"(?i)\bSIREN\s*[:#]?\s*\d{3}\s?\d{3}\s?\d{3}\b",
            crate::dialect::Dialect::Go,
            "count_folded_fixed_numeric_record",
        ),
    ] {
        let builder = crate::RegexBuilder::new(name, pattern).dialect(dialect);
        let reduced = builder.zz_reduced();
        let (_, count) = emitted_count_proof(&builder, name);
        assert!(count.contains(helper), "{name}: {reduced:#?}\n{count}");
        if name != "Siren" {
            assert!(!count.contains("count_spans"), "{name}: {count}");
        }
    }
}

#[test]
fn residual47_prefix_class_families_emit_compact_counts() {
    for (name, pattern, dialect, helper) in [
        (
            "FoldedR",
            r"(?i)\b(R([0-9]))\b",
            crate::dialect::Dialect::Go,
            "count_folded_boundary_class_tokens",
        ),
        (
            "NumericTrailer",
            r"(-\s+([0-9]{1,})(?:[^0-9]|$))",
            crate::dialect::Dialect::Go,
            "count_whitespace_numeric_trailers",
        ),
        (
            "Options",
            r"(\$[-a-zA-Z0-9_]+|--[-a-zA-Z0-9_]+)",
            crate::dialect::Dialect::Rust,
            "count_alternate_prefix_class_runs",
        ),
        (
            "Minutes",
            r"'(\d+)m'",
            crate::dialect::Dialect::Go,
            "count_suffix_class_fields",
        ),
        (
            "Megabytes",
            r"'(\d+)M'",
            crate::dialect::Dialect::Go,
            "count_suffix_class_fields",
        ),
        (
            "Vat",
            r"(?i)\bVAT\s+(?:registration\s+)?number\s*[:#]?\s*\d{8}[A-Z]\b",
            crate::dialect::Dialect::Go,
            "count_folded_labeled_numeric_tokens",
        ),
    ] {
        let builder = crate::RegexBuilder::new(name, pattern).dialect(dialect);
        let reduced = builder.zz_reduced();
        let out = builder
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(out.contains(helper), "{name}: {reduced:#?}\n{out}");
    }
}

#[test]
fn residual47_literal_class_edge_families_emit_compact_counts() {
    for (name, pattern, dialect, helper) in [
        (
            "Birthday",
            r"生快",
            crate::dialect::Dialect::Go,
            "finder () . count",
        ),
        (
            "ErrorString",
            r"Error<string>",
            crate::dialect::Dialect::Python,
            "finder () . count",
        ),
        (
            "LongAsciiRun",
            r"[A-Za-z0-9+/=_-]{32,}",
            crate::dialect::Dialect::Go,
            "count_runs",
        ),
        (
            "EdgePairs",
            r#"^[\[\]{}&*!|>%@`#'"-]|:\s|:$|\s#|^\s|\s$"#,
            crate::dialect::Dialect::Python,
            "count_ascii_edge_pairs",
        ),
    ] {
        let builder = crate::RegexBuilder::new(name, pattern).dialect(dialect);
        let reduced = builder.zz_reduced();
        let out = builder
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(out.contains(helper), "{name}: {reduced:#?}\n{out}");
    }
}

#[test]
fn boundary_fixed_prefix_classes_emit_candidate_count() {
    let parsed = parse(r"\b(((?:19[0-9]|20[0-9])[0-9]))\b", RegexOptions::NONE)
        .expect("test fixture must compile or produce the expected match");
    let root = reduce(parsed.root, Dir::Forward);
    assert!(boundary_fixed_class_count(&root).is_some(), "{root:#?}");

    let out = emit_rooted(&root, &set_ctx("BoundaryFixedClass", false, 2)).to_string();
    assert!(out.contains("BOUNDARY_FIXED_BRANCHES"), "{out}");
    assert!(out.contains("count_boundary_fixed_class_branches"), "{out}");
    assert!(out.contains("RangeScanner"), "{out}");
    assert!(out.contains("is_boundary"), "{out}");
    assert!(!out.contains("count_spans"), "{out}");
}

#[test]
fn boundary_bounded_class_suffix_emits_candidate_count() {
    let parsed = parse(r"\b(([0-9]{3,4}p))\b", RegexOptions::NONE)
        .expect("test fixture must compile or produce the expected match");
    let root = reduce(parsed.root, Dir::Forward);
    assert!(boundary_class_suffix_count(&root).is_some(), "{root:#?}");

    let out = emit_rooted(&root, &set_ctx("BoundaryClassSuffix", false, 2)).to_string();
    assert!(out.contains("suffix_start"), "{out}");
    assert!(out.contains("cursor - 1"), "{out}");
    assert!(out.contains("matched_start"), "{out}");
    assert!(!out.contains("count_spans"), "{out}");
}

#[test]
fn boundary_prefixed_unbounded_class_tail_emits_candidate_count() {
    let builder =
        crate::RegexBuilder::new("BoundaryPrefixedClassTail", r"\bsk-proj-[A-Za-z0-9_-]+\b")
            .dialect(crate::dialect::Dialect::Rust);
    let reduced = builder.zz_reduced();
    let (_, count) = emitted_count_proof(&builder, "BoundaryPrefixedClassTail");
    assert!(
        count.contains("BOUNDARY_PREFIXED_CLASS_FINDER"),
        "{reduced}\n{count}"
    );
    assert!(count.contains("Substring"), "{count}");
    assert!(count.contains("find_with_byte_probe"), "{count}");
    assert!(!count.contains("find_byte_set"), "{count}");
    assert!(count.contains("candidate_end - tail_start"), "{count}");
    assert!(count.contains("is_boundary (bytes , start)"), "{count}");
    assert!(
        count.contains("is_boundary (bytes , candidate_end)"),
        "{count}"
    );
    assert!(count.contains("candidate_end - tail_start < 1"), "{count}");
    assert!(count.contains("from = candidate_end"), "{count}");
    assert!(count.contains("from = start + 1"), "{count}");
    assert!(!count.contains("count_spans"), "{count}");
}

#[test]
fn fixed_prefix_repeated_byte_run_emits_maximal_run_count() {
    let builder =
        crate::RegexBuilder::new("RepeatedSlashRun", r"//+").dialect(crate::dialect::Dialect::Rust);
    let reduced = builder.zz_reduced();
    let out = builder
        .build()
        .expect("test fixture must compile or produce the expected match")
        .to_string();
    assert!(out.contains("count_repeated_byte_runs"), "{reduced}\n{out}");
}

#[test]
fn lazy_single_byte_repetition_does_not_count_maximal_runs() {
    let tokens = crate::RegexBuilder::new("UngreedyA", r"(?U)a+")
        .dialect(crate::dialect::Dialect::DotNet)
        .build()
        .expect("test fixture must compile or produce the expected match");
    let out = tokens.to_string();
    assert!(out.contains("pub fn count"), "{out}");
    assert!(!out.contains("count_repeated_byte_runs"), "{out}");
}

#[test]
fn fixed_byte_run_final_class_ast_and_codegen_are_deterministic() {
    let pattern = r"(\})\\(\\*)([$#@])";
    let builder = crate::RegexBuilder::new("EscapedDirective", pattern)
        .dialect(crate::dialect::Dialect::Python);
    let parsed = parse(pattern, RegexOptions::NONE)
        .expect("test fixture must compile or produce the expected match");
    let root = reduce(parsed.root, Dir::Forward);
    let Node::Concatenate(parts) = &root else {
        panic!("{root:#?}");
    };
    let [
        Node::Capture {
            number: 1,
            child: first,
            ..
        },
        Node::One('\\'),
        Node::Capture {
            number: 2,
            child: repeated,
            ..
        },
        Node::Capture {
            number: 3,
            child: final_atom,
            ..
        },
    ] = parts.as_slice()
    else {
        panic!("{root:#?}");
    };
    assert!(matches!(first.as_ref(), Node::One('}')));
    assert!(matches!(
        repeated.as_ref(),
        Node::SingleLoop {
            unit: SingleUnit::One('\\'),
            min: 0,
            max: INFINITE,
            kind: LoopKind::Atomic,
        }
    ));
    let Node::Set(class) = final_atom.as_ref() else {
        panic!("{root:#?}");
    };
    assert!(
        ['$', '#', '@']
            .into_iter()
            .all(|character| class.contains(character))
    );
    let (_, count) = emitted_count_proof(&builder, "EscapedDirective");
    assert!(
        count.contains("count_fixed_byte_run_class"),
        "{root:#?}\n{count}"
    );
    assert!(count.contains("FIXED_BYTE_RUN_CLASS_FINDER"), "{count}");
    assert!(!count.contains("count_spans"), "{count}");
}

#[test]
fn markup_residuals_emit_deterministic_count_routes() {
    for (name, pattern, dialect, helper) in [
        (
            "MainStereoscopicPicture",
            r"<(?:[\w-]+:)?MainStereoscopicPicture(?:\s[^>]*)?>([\s\S]*?)</(?:[\w-]+:)?MainStereoscopicPicture>",
            crate::dialect::Dialect::Rust,
            "count_paired_tags",
        ),
        (
            "MainTags",
            r"<(?:[\w-]+:)?(?:MainPicture|MainSound|MainSubtitle|MainStereoscopicPicture|(?:Main)?ClosedCaption|MainImage|AuxData)(?:\s[^>]*)?>([\s\S]*?)</(?:[\w-]+:)?(?:MainPicture|MainSound|MainSubtitle|MainStereoscopicPicture|(?:Main)?ClosedCaption|MainImage|AuxData)>",
            crate::dialect::Dialect::Rust,
            "count_paired_tags",
        ),
        (
            "OpenFile",
            r#"(?s)<(?:tool_call\s+name="open_file"\s*|open_file\s*)>\s*<path>(.*?)</path>"#,
            crate::dialect::Dialect::Rust,
            "count_markup_lazy_blocks",
        ),
        (
            "TwoMarkupFields",
            r">\s*([^<>:]{2,30}):\s*<[^>]*>\s*([^<>]{1,50}?)\s*<",
            crate::dialect::Dialect::Python,
            "count_markup_excluded_fields",
        ),
        (
            "Tag",
            r"<[^>]+>",
            crate::dialect::Dialect::Rust,
            "count_nonempty_delimited",
        ),
    ] {
        let builder = crate::RegexBuilder::new(name, pattern).dialect(dialect);
        let reduced = builder.zz_reduced();
        let (_, count) = emitted_count_proof(&builder, name);
        assert!(count.contains(helper), "{name}: {reduced}\n{count}");
        assert!(!count.contains("count_spans"), "{name}: {count}");
    }
}

#[test]
fn deterministic_record_residuals_emit_specialized_counts() {
    for (name, pattern, helper) in [
        (
            "Bibliography",
            r"#\s*bibliography\s*\(",
            "count_fixed_whitespace_literal",
        ),
        (
            "TaskHeading",
            r"(?i)^#{1,6}\s+(tasks|todos)\s*$",
            "count_anchored_folded_marker",
        ),
        (
            "ExecuteMetadata",
            r"\\ExecuteMetaData\[([^\]]+)\]\{([^}]+)\}",
            "count_two_excluded_fields",
        ),
        (
            "HexagonBuiltin",
            r"#define\s+(Q6_\w+)\s+__builtin_HEXAGON_(\w+)",
            "count_fixed_word_record",
        ),
    ] {
        let builder =
            crate::RegexBuilder::new(name, pattern).dialect(crate::dialect::Dialect::Rust);
        let reduced = builder.zz_reduced();
        let (_, count) = emitted_count_proof(&builder, name);
        assert!(count.contains(helper), "{name}: {reduced}\n{count}");
        assert!(!count.contains("count_spans"), "{name}: {count}");
    }
}

#[test]
fn fixed_routes_emit_compact_deterministic_counts() {
    for (name, pattern) in [
        ("OptionalRouteSlash", r"/auth/login/?"),
        ("OptionalRouteSegments", r"/auth/logout(?:-all)?/?"),
        (
            "RouteDigitSuffix",
            r"https:\/\/api\.ring\.com\/clients_api\/doorbots\/\d+\/history",
        ),
        (
            "RouteCapturedDigits",
            r"https:\/\/go-review\.googlesource\.com\/c\/go\/\+\/(\d+)",
        ),
        ("RouteExcludedSegment", r#"/releases/tag/([^/?#"]+)"#),
        ("RouteSuffixOrEnd", r"/iommu_groups/(\d+)(/|$)"),
    ] {
        let builder =
            crate::RegexBuilder::new(name, pattern).dialect(crate::dialect::Dialect::Rust);
        let parsed = parse(pattern, RegexOptions::NONE)
            .expect("test fixture must compile or produce the expected match");
        let root = reduce(parsed.root, Dir::Forward);
        assert!(fixed_route_count(&root).is_some(), "{name}: {root:#?}");
        let out = builder
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        if name.starts_with("OptionalRoute") {
            assert!(out.contains("FIXED_ROUTE_LITERALS"), "{name}: {out}");
            assert!(out.contains("LiteralSet"), "{name}: {out}");
        } else if name == "RouteDigitSuffix" {
            assert!(out.contains("LiteralRunSearcher :: new"), "{name}: {out}");
            assert!(out.contains("\"/history\""), "{name}: {out}");
            assert!(out.contains("is_digit"), "{name}: {out}");
            assert!(out.contains(". count (bytes"), "{name}: {out}");
        } else {
            assert!(out.contains("FIXED_ROUTE_FINDER"), "{name}: {out}");
            assert!(out.contains("count_fixed_routes"), "{name}: {out}");
        }
        assert!(!out.contains("PATH_OPENER_"), "{name}: {out}");
        assert!(
            !out.contains("count_numeric_token_sequences"),
            "{name}: {out}"
        );
    }
}

#[test]
fn fixed_route_optional_dot_tail_emits_anchored_count() {
    let pattern = r"/v1/sessions(\?.*)?$";
    let builder =
        crate::RegexBuilder::new("SessionRoute", pattern).dialect(crate::dialect::Dialect::Python);
    let reduced = builder.zz_reduced();
    let out = builder
        .build()
        .expect("test fixture must compile or produce the expected match")
        .to_string();
    assert!(out.contains("count_fixed_routes"), "{reduced:#?}\n{out}");
    assert!(out.contains("FIXED_ROUTE_ENDINGS"), "{out}");
}

#[test]
fn delimited_fields_emit_compact_deterministic_counts() {
    for (name, pattern) in [
        ("AdjacentDelimitedFields", r"\[([^\]]+)\]\(([^)]+)\)"),
        ("QuotedNonspace", r"'(\S+)'"),
        ("OpenedIdentifier", r"(?:`)([A-Z_]+)"),
        ("CommentIdentifier", r"/\*([A-Z_]+)\*/"),
        ("BracedIdentifier", r"\{[a-zA-Z_][a-zA-Z0-9_]*\}"),
    ] {
        let parsed = parse(pattern, RegexOptions::NONE)
            .expect("test fixture must compile or produce the expected match");
        let root = reduce(parsed.root, Dir::Forward);
        assert!(delimited_field_count(&root).is_some(), "{name}: {root:#?}");
        let builder =
            crate::RegexBuilder::new(name, pattern).dialect(crate::dialect::Dialect::Rust);
        let (_, count) = emitted_count_proof(&builder, name);
        if name == "AdjacentDelimitedFields" {
            assert!(count.contains("DELIMITED_FIELD_FINDER"), "{name}: {count}");
            assert!(
                count.contains("count_two_delimited_fields"),
                "{name}: {count}"
            );
        } else if name == "CommentIdentifier" {
            // A closing delimiter of two or more bytes with a class field in
            // between is the suffix-class shape, counted in a single pass.
            assert!(
                count.contains("count_suffix_class_fields"),
                "{name}: {count}"
            );
        } else {
            assert!(count.contains("DELIMITED_FIELD_FINDER"), "{name}: {count}");
            assert!(count.contains("count_delimited_fields"), "{name}: {count}");
        }
        assert!(!count.contains("count_spans"), "{name}: {count}");
        assert!(!count.contains("PATH_OPENER_"), "{name}: {count}");
    }

    let pattern = r"\[((?:\[.*\])|.+)\]";
    let parsed = parse(pattern, RegexOptions::NONE)
        .expect("test fixture must compile or produce the expected match");
    let root = reduce(parsed.root, Dir::Forward);
    assert!(nested_delimited_count(&root).is_some(), "{root:#?}");
    let builder = crate::RegexBuilder::new("NestedBracketField", pattern)
        .dialect(crate::dialect::Dialect::Rust);
    let (_, count) = emitted_count_proof(&builder, "NestedBracketField");
    assert!(count.contains("count_nested_delimited"), "{count}");
    assert!(!count.contains("count_spans"), "{count}");

    let out = crate::RegexBuilder::new("DelimitedLiteral", r"\{libc\}")
        .dialect(crate::dialect::Dialect::Rust)
        .build()
        .expect("test fixture must compile or produce the expected match")
        .to_string();
    assert!(out.contains("count_with_byte_probe"), "{out}");

    let builder = crate::RegexBuilder::new("QuotedEscapes", r"`(?:[^`\n]|\\.)*`")
        .dialect(crate::dialect::Dialect::Rust);
    let (_, count) = emitted_count_proof(&builder, "QuotedEscapes");
    assert!(count.contains("count_quoted_delimited"), "{count}");
    assert!(!count.contains("count_spans"), "{count}");
}

#[test]
fn delimited_unicode_word_list_emits_linear_count() {
    let pattern = r"[(](\w+[|])+\w+[)]";
    let builder =
        crate::RegexBuilder::new("WordList", pattern).dialect(crate::dialect::Dialect::Go);
    let reduced = builder.zz_reduced();
    let out = builder
        .build()
        .expect("test fixture must compile or produce the expected match")
        .to_string();
    assert!(
        out.contains("count_delimited_word_lists"),
        "{reduced:#?}\n{out}"
    );
    assert!(!out.contains("count_spans"), "{out}");
}

#[test]
fn end_anchored_numeric_fields_emit_reverse_validation() {
    for (name, pattern, dialect) in [
        (
            "ReverseDimensionField",
            r"\s*[x×]\s?\d+\s*$",
            crate::dialect::Dialect::Python,
        ),
        (
            "ReverseMoneyField",
            r"(?:^|\s)\$?\d+[.,]\d{2}-?\s*$",
            crate::dialect::Dialect::Go,
        ),
    ] {
        let out = crate::RegexBuilder::new(name, pattern)
            .dialect(dialect)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(out.contains("reverse_numeric_field_matches"), "{out}");
        assert!(out.contains("prev_char_boundary"), "{out}");
    }
}

#[test]
fn end_anchored_words_emit_reverse_validation() {
    for (name, pattern, dialect) in [
        (
            "ReverseWordField",
            r"(?i)TABLESPACE\s+(\w+)\s*$",
            crate::dialect::Dialect::Rust,
        ),
        (
            "ReverseKeywordField",
            r"\b(?:in|of|from|within|to|on|for|by)\s*$",
            crate::dialect::Dialect::Rust,
        ),
    ] {
        let builder = crate::RegexBuilder::new(name, pattern).dialect(dialect);
        let reduced = builder.zz_reduced();
        let out = builder
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(out.contains("reverse_end_word_matches"), "{reduced}\n{out}");
    }
}

#[test]
fn boundary_digit_marker_suffix_emits_candidate_count() {
    let parsed = parse(
        r"(?i)\b(\d+)g\s*(sáng|trưa|chiều|tối|khuya)\b",
        RegexOptions::NONE,
    )
    .expect("test fixture must compile or produce the expected match");
    let root = reduce(parsed.root, Dir::Forward);
    assert!(
        boundary_digit_marker_suffix_count(&root).is_some(),
        "{root:#?}"
    );

    let builder = crate::RegexBuilder::new(
        "BoundaryDigitMarkerSuffix",
        r"(?i)\b(\d+)g\s*(sáng|trưa|chiều|tối|khuya)\b",
    )
    .dialect(crate::dialect::Dialect::Rust);
    let reduced = builder.zz_reduced();
    let out = builder
        .build()
        .expect("test fixture must compile or produce the expected match")
        .to_string();
    assert!(
        out.contains("BOUNDARY_DIGIT_SUFFIX_FIRST_BYTES"),
        "{reduced}\n{out}"
    );
}

#[test]
fn end_anchored_alternative_runs_emit_reverse_validation() {
    let builder = crate::RegexBuilder::new(
        "ReverseAlternativeRuns",
        r"(?i)(?:\s|^)(\d{1,2}|[ivx]+)\s*$",
    )
    .dialect(crate::dialect::Dialect::Rust);
    let reduced = builder.zz_reduced();
    let out = builder
        .build()
        .expect("test fixture must compile or produce the expected match")
        .to_string();
    assert!(
        out.contains("reverse_alternative_run_matches"),
        "{reduced}\n{out}"
    );
}

#[test]
fn reverse_end_anchored_class_fields_emit_validation() {
    for (name, pattern, dialect) in [
        (
            "ReverseAdjacentClassRuns",
            r"([A-Z]+\d+)$",
            crate::dialect::Dialect::Python,
        ),
        (
            "ReverseBoundedClassField",
            r"(?i)(?:^|[, ])\s*[A-Z]{2}\s*$",
            crate::dialect::Dialect::Rust,
        ),
        (
            "ReversePrefixWhitespaceTail",
            r"[.!?]\s*$",
            crate::dialect::Dialect::Rust,
        ),
    ] {
        let builder = crate::RegexBuilder::new(name, pattern).dialect(dialect);
        let reduced = builder.zz_reduced();
        let (source, out) = emitted_count_proof(&builder, name);
        if name == "ReversePrefixWhitespaceTail" {
            assert!(out.contains("if bytes . len () < 1"), "{out}");
            assert!(
                out.contains("usize :: from (reverse_count :: is_match (bytes))"),
                "{out}"
            );
            let module = public_module_source(&source, name);
            let reverse = direct_item_body(&module, "mod", "reverse_count");
            let entry = direct_item_body(&reverse, "fn", "is_match");
            assert!(reverse.contains("const NCAPS : usize = 1"), "{reverse}");
            assert!(
                entry.contains("anchor_4 (bytes , & mut scratch , bytes . len ()) . is_some ()"),
                "{entry}"
            );
            let anchor = direct_item_body(&reverse, "fn", "anchor_4");
            assert!(anchor.contains("pos == bytes . len ()"), "{anchor}");
            assert!(anchor.contains("sloop_3 (bytes , caps , pos)"), "{anchor}");
            let whitespace = direct_item_body(&reverse, "fn", "sloop_3");
            assert!(whitespace.contains("prev_char_boundary"), "{whitespace}");
            assert!(whitespace.contains("is_space"), "{whitespace}");
            assert!(whitespace.contains("set_1"), "{whitespace}");
            let punctuation = direct_item_body(&reverse, "fn", "set_1");
            assert!(punctuation.contains("accept_0"), "{punctuation}");
            assert!(punctuation.contains("let start = pos - 1"), "{punctuation}");
            let mask = (1u128 << b'.') | (1u128 << b'!') | (1u128 << b'?');
            assert!(
                punctuation.contains(&format!("{mask}u128 >>")),
                "{punctuation}"
            );
            for body in [&out, &entry, &anchor, &whitespace, &punctuation] {
                assert!(!body.contains("count_spans"), "{body}");
                assert!(!body.contains("run_from"), "{body}");
            }
        } else {
            assert!(
                out.contains("reverse_end_class_field_matches"),
                "{reduced}\n{out}"
            );
        }
    }
}

#[test]
fn path_opener_tails_emit_structural_count() {
    for (name, pattern, dialect) in [
        (
            "PathOpeners",
            r"(/Users/|/home/|~/|[A-Za-z]:\\)",
            crate::dialect::Dialect::Rust,
        ),
        (
            "HomePath",
            r"(?:[A-Za-z]:[/\\]+(?i:Users)[/\\]+|/(?:home|Users)/+)[^/\\]+",
            crate::dialect::Dialect::Rust,
        ),
        (
            "LoosePath",
            r#"(?:/|~/?|[A-Za-z]:\\)[^\s`'")\]}<>]+"#,
            crate::dialect::Dialect::Rust,
        ),
        (
            "KnownDirectoryPath",
            r"[A-Za-z]:[/\\](?:Code|Users|home|tmp|Projects|Work|Data|Documents|Desktop)[/\\\w.\-]*|/(?:home|Users|tmp)/[\w.\-/]*",
            crate::dialect::Dialect::Rust,
        ),
    ] {
        let builder = crate::RegexBuilder::new(name, pattern).dialect(dialect);
        let reduced = builder.zz_reduced();
        let out = builder
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(
            out.contains("PATH_OPENER_") || out.contains("find_end_accelerated"),
            "{reduced}\n{out}"
        );
    }
}

#[test]
fn deterministic_path_segments_emit_structural_counts() {
    for (name, pattern, dialect, helper) in [
        (
            "DelimitedProject",
            r"[/\\](?:mahl\.Server\.Tests|mahl\.Shared\.Test|mahl\.Tests\.Shared)[/\\]",
            crate::dialect::Dialect::Python,
            "LiteralSet",
        ),
        (
            "SkillPath",
            r"/[^)\n]*/skills/\.system/([^/\n]+)/SKILL\.md",
            crate::dialect::Dialect::Rust,
            "count_candidate_path_fields",
        ),
        (
            "NextInternals",
            r"(?x)
                [/\\]next[/\\]dist[/\\]compiled[/\\](?:react|react-dom|react-server-dom-webpack|react-server-dom-turbopack|scheduler)[/\\]
                | node_modules[/\\](?:react|react-dom|scheduler)[/\\]
                | node_modules[/\\]next[/\\]
                | [/\\]\.next[/\\]static[/\\]chunks[/\\]webpack\.js$
                | edge-runtime-webpack\.js$
                | webpack-runtime\.js$",
            crate::dialect::Dialect::Rust,
            "PATH_OPENER_",
        ),
    ] {
        let builder = crate::RegexBuilder::new(name, pattern).dialect(dialect);
        let reduced = builder.zz_reduced();
        let out = builder
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(out.contains(helper), "{reduced}\n{out}");
    }
}

#[test]
fn edge_wrapped_path_literal_emits_structural_count() {
    let builder = crate::RegexBuilder::new("BabelLoader", r"(^|/)@?babel[-/]loader($|/|\.)")
        .dialect(crate::dialect::Dialect::Rust);
    let reduced = builder.zz_reduced();
    let out = builder
        .build()
        .expect("test fixture must compile or produce the expected match")
        .to_string();
    assert!(out.contains("count_edge_path_literal"), "{reduced}\n{out}");
}

#[test]
fn maximal_class_runs_emit_compact_scanner_count() {
    for (name, pattern, dialect) in [
        (
            "LongClassRun",
            r"[A-Za-z0-9+/=_-]{32,}",
            crate::dialect::Dialect::Rust,
        ),
        (
            "BoundedBase64Run",
            r"(?:^|[^A-Za-z0-9+/])(?:[A-Za-z0-9+/]{40,}={0,2})(?:$|[^A-Za-z0-9+/=])",
            crate::dialect::Dialect::Rust,
        ),
    ] {
        let builder = crate::RegexBuilder::new(name, pattern).dialect(dialect);
        let reduced = builder.zz_reduced();
        let out = builder
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        if name == "LongClassRun" {
            assert!(out.contains("ByteClass :: new"), "{reduced}\n{out}");
            assert!(out.contains("count_runs (bytes , 32)"), "{out}");
        } else {
            assert!(
                out.contains("MAXIMAL_CLASS_RUN_SCANNER") || out.contains("find_end_accelerated"),
                "{reduced}\n{out}"
            );
            assert!(
                out.contains("count_runs")
                    || out.contains("find_run")
                    || out.contains("find_end_accelerated"),
                "{out}"
            );
        }
    }
}

#[test]
fn keyword_token_tails_emit_exact_candidate_count() {
    for (name, pattern) in [
        ("FunctionName", r"fn\s+(\w+)"),
        ("ModuleName", r"mod\s+(\w+)"),
    ] {
        let builder =
            crate::RegexBuilder::new(name, pattern).dialect(crate::dialect::Dialect::Rust);
        let reduced = builder.zz_reduced();
        let out = builder
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(out.contains("KEYWORD_TOKEN_FINDER"), "{reduced}\n{out}");
        assert!(out.contains("Substring :: new"), "{out}");
    }
}

#[test]
fn fixed_command_record_emits_compact_runtime_parser() {
    let pattern = r#"syncthing\s+(v[^\s]+)\s+"([^"]+)"\s\(([^\s]+)\s+([^-]+)-([^)]+)\)\s+([^\s]+)[^\[]*(?:\[(.+)\])?$"#;
    let builder = crate::RegexBuilder::new("FixedCommandRecord", pattern)
        .dialect(crate::dialect::Dialect::Go);
    let reduced = builder.zz_reduced();
    let out = builder
        .build()
        .expect("test fixture must compile or produce the expected match")
        .to_string();
    assert!(
        out.contains("count_fixed_command_record"),
        "{reduced:#?}\n{out}"
    );
    assert!(out.contains("FIXED_COMMAND_RECORD_FINDER"), "{out}");
    assert!(!out.contains("dfa_try_find_span"), "{out}");
    assert_native_source_growth(&out, &builder, 80_000);
    assert!(public_count_body(&out, "FixedCommandRecord").len() < 80_000);
}

#[test]
fn fixed_marker_record_emits_compact_runtime_parser() {
    let pattern = r"#\s*SCOS-(?P<type>[A-Z]+):\s*(?:\[(?P<code>[A-Z0-9]+)\]\s*)?(?P<recipe>[a-z][a-z0-9_]+):\s*(?P<msg>.+)$";
    let builder = crate::RegexBuilder::new("FixedMarkerRecord", pattern)
        .dialect(crate::dialect::Dialect::Python);
    let reduced = builder.zz_reduced();
    let out = builder
        .build()
        .expect("test fixture must compile or produce the expected match")
        .to_string();

    assert!(
        out.contains("count_fixed_marker_record"),
        "{reduced:#?}\n{out}"
    );
    assert!(out.contains("FIXED_MARKER_RECORD_FINDER"), "{out}");
    assert!(!out.contains("dfa_try_find_span"), "{out}");
    assert!(out.len() < 40_000, "generated {} bytes\n{out}", out.len());
}

#[test]
fn multiline_line_record_emits_marker_centered_parser() {
    let pattern = r"(?m)(?:^|\n)[^\n:]*?([A-Za-z_][A-Za-z0-9_]*):\s+(\S+)\s+(model|KV|compute|output|RS)\s+buffer size\s*=\s*([\d.]+)\s*MiB";
    let builder =
        crate::RegexBuilder::new("LineRecord", pattern).dialect(crate::dialect::Dialect::Go);
    let reduced = builder.zz_reduced();
    let out = builder
        .build()
        .expect("test fixture must compile or produce the expected match")
        .to_string();

    assert!(out.contains("count_line_record"), "{reduced:#?}\n{out}");
    assert!(!out.contains("FirstSet"), "{out}");
    assert!(!out.contains("dfa_try_find_span"), "{out}");
    assert!(out.len() < 45_000, "generated {} bytes\n{out}", out.len());
}

#[test]
fn deterministic_identifier_fields_emit_compact_runtime_parsers() {
    for (name, pattern) in [
        ("LineIdentifierField", r"(?m)^\s*type\s+(\w+)\s+struct\s*\{"),
        ("ParenthesizedIdentifierField", r"(\w+)\s+Q6_\w+\(([^)]*)\)"),
    ] {
        let builder =
            crate::RegexBuilder::new(name, pattern).dialect(crate::dialect::Dialect::Rust);
        let reduced = builder.zz_reduced();
        let out = builder
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(
            out.contains("count_line_identifier_fields")
                || out.contains("count_parenthesized_identifier_fields"),
            "{reduced:#?}\n{out}"
        );
        assert!(!out.contains("ReverseInner"), "{out}");
    }
}

#[test]
fn whitespace_delimited_suffix_emits_linear_count_parser() {
    let pattern = "\\s+\"(.*?)\" \\{\\n";
    let builder =
        crate::RegexBuilder::new("DelimitedSuffix", pattern).dialect(crate::dialect::Dialect::Go);
    let reduced = builder.zz_reduced();
    let (out, count) = emitted_count_proof(&builder, "DelimitedSuffix");

    assert!(
        count.contains("count_whitespace_delimited_suffix"),
        "{reduced:#?}\n{count}"
    );
    assert!(!count.contains("count_spans"), "{count}");
    assert_native_source_growth(&out, &builder, 20_000);
    assert!(count.len() < 20_000);
}

#[test]
fn captured_folded_literal_expansion_emits_compact_count_set() {
    let pattern = r"(?i)@(msn\.com|passport\.(com|net))";
    let builder =
        crate::RegexBuilder::new("CapturedDomains", pattern).dialect(crate::dialect::Dialect::Go);
    let reduced = builder.zz_reduced();
    let out = builder
        .build()
        .expect("test fixture must compile or produce the expected match")
        .to_string();

    assert!(out.contains("CiFoldedLiteralSet"), "{reduced:#?}\n{out}");
    assert!(out.contains("__regexity_captureddomainsspanonly"), "{out}");
    assert!(!out.contains("count_spans"), "{out}");
}

#[test]
fn nested_folded_literal_phrases_emit_compact_unicode_sets() {
    for (name, pattern, dialect) in [
        (
            "FoldedSecrets",
            r"(?i)token|key|secret|password|cookie|auth",
            crate::dialect::Dialect::Go,
        ),
        (
            "FoldedPermission",
            r"(?i)(permission denied|access denied|not permitted)",
            crate::dialect::Dialect::Rust,
        ),
        (
            "FoldedUserChoice",
            r"(?i)(user (doesn't want|declined|rejected|cancelled)|operation (cancelled|aborted) by user)",
            crate::dialect::Dialect::Rust,
        ),
        (
            "FoldedArguments",
            r"(?i)(unexpected argument|unknown (option|flag)|unrecognized (option|flag)|invalid (option|flag))",
            crate::dialect::Dialect::Rust,
        ),
    ] {
        let builder = crate::RegexBuilder::new(name, pattern).dialect(dialect);
        let reduced = builder.zz_reduced();
        let out = builder
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        if out.contains("FoldedPrefixSearcher") {
            assert!(out.contains("FoldedPrefixSearcher"), "{reduced:#?}\n{out}");
            assert!(out.contains("find_folded_prefix"), "{out}");
            assert!(!out.contains("count_spans"), "{out}");
        } else {
            assert!(out.contains("CiFoldedLiteralSet"), "{reduced:#?}\n{out}");
            assert!(out.contains("true ,))"), "{out}");
        }
        let primary = out
            .split(" , & [")
            .next()
            .expect("test fixture must compile or produce the expected match");
        assert!(!primary.contains("\"ſ"), "{out}");
        assert!(!primary.contains("\"\u{212a}"), "{out}");
        if name != "FoldedSecrets" {
            assert!(out.contains("spanonly"), "{out}");
        }
    }
}

#[test]
fn labeled_numeric_identifiers_emit_compact_runtime_parsers() {
    for (name, pattern) in [
        ("HungarianTax", r"(?i)\bAdószám\s*[:#]?\s*\d{8}-\d-\d{2}\b"),
        ("GreekTax", r"(?i)ΑΦΜ\s*[:#]?\s*\d{9}\b"),
        ("FinnishTax", r"(?i)\bY-tunnus\s*:?\s*\d{7}-\d\b"),
        ("BulgarianTax", r"(?i)ЕИК\s*[:#]?\s*\d{9}\b"),
        ("GermanTax", r"(?i)Steuernummer\s*:?\s*[\d/]{10,15}"),
        ("ExactGermanTax", r"Steuernummer\s*:?\s*[\d/]{10,15}"),
    ] {
        let builder =
            crate::RegexBuilder::new(name, pattern).dialect(crate::dialect::Dialect::Rust);
        let reduced = builder.zz_reduced();
        let out = builder
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(
            out.contains("count_labeled_numeric_identifiers"),
            "{reduced:#?}\n{out}"
        );
        assert!(out.contains("LABELED_NUMERIC_FINDERS"), "{out}");
        assert!(!out.contains("CiFoldedLiteralSet"), "{out}");
        assert!(!out.contains("count_spans"), "{out}");
        assert!(out.len() < 35_000, "generated {} bytes\n{out}", out.len());
    }
}

/// Planner arithmetic must stay in range for every repeat bound the parser accepts,
/// including the label pair-probe frequency product and the repeat-aware class
/// densities. A narrower accumulator panics here instead of failing to expand in a
/// downstream integration test.
#[test]
fn bounded_repeats_never_overflow_planner_arithmetic() {
    for pattern in [
        r"(?i)Steuernummer\s*:?\s*[\d/]{10,15}",
        r"(?i)\bSIREN\s*[:#]?\s*\d{3}\s?\d{3}\s?\d{3}\b",
        r"(?i)Adószám\s*[:#]?\s*\d{60000}-\d-\d{2}\b",
        r"[a-z]{4096}",
        r"\d{65000}",
        r"[\x00-\x7f]{50000}z",
        r"(?:ab){30000}",
        r"x{4294967294}",
        r"[a-z]{1,4294967294}zq",
        r"\s{60000}\d{60000}",
    ] {
        let built = crate::RegexBuilder::new("BoundedRepeat", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .build();
        assert!(built.is_ok() || built.is_err(), "{pattern}");
    }
}

#[test]
fn finite_exact_labeled_numeric_identifiers_emit_literal_set_parser() {
    let pattern = r"USt[- ]?IdNr\.?\s*:?\s*DE\d{9}";
    let builder = crate::RegexBuilder::new("GermanVatIdentifier", pattern)
        .dialect(crate::dialect::Dialect::Rust);
    let reduced = builder.zz_reduced();
    let (source, out) = emitted_count_proof(&builder, "GermanVatIdentifier");
    assert!(
        out.contains("count_exact_labeled_numeric_identifiers"),
        "{reduced:#?}\n{out}"
    );
    assert!(source.contains("LABELED_NUMERIC_LABELS"), "{source}");
    assert!(!out.contains("count_spans"), "{out}");
}

#[test]
fn reverse_end_finite_shapes_emit_direct_validation() {
    let fixtures = [
        (
            "EndPunctuation",
            r"(\.|\?|;|!|,|\-)$",
            crate::dialect::Dialect::Rust,
        ),
        (
            "OptionalPlural",
            r"(detail|internal)s?$",
            crate::dialect::Dialect::Python,
        ),
        ("HexField", r"-[0-9a-f]{8}$", crate::dialect::Dialect::Go),
        ("StarParen", r"\*\)$", crate::dialect::Dialect::Rust),
        ("Brace", r"\}$", crate::dialect::Dialect::Rust),
        (
            "Widths",
            r"_(128N?|256N?|512)$",
            crate::dialect::Dialect::Go,
        ),
        (
            "Date",
            r"-\d{4}-\d{2}(-\d{2})?$",
            crate::dialect::Dialect::Rust,
        ),
        ("Dash", r"-$", crate::dialect::Dialect::Go),
    ];
    for (name, pattern, dialect) in fixtures {
        let builder = crate::RegexBuilder::new(name, pattern).dialect(dialect);
        let reduced = builder.zz_reduced();
        let (_, out) = emitted_count_proof(&builder, name);
        let cps_window = match name {
            "OptionalPlural" => Some((11, 36)),
            "StarParen" => Some((2, 8)),
            "Brace" | "Dash" => Some((1, 4)),
            _ => None,
        };
        if let Some((window, conservative_bound)) = cps_window {
            assert_finite_cps_suffix_count(&builder, &out, window, conservative_bound);
            continue;
        }
        assert!(
            out.contains("reverse_end_finite_matches")
                || out.contains("let literal_end = bytes . len ()")
                || out.contains("from . max (bytes . len () . saturating_sub"),
            "{pattern}\n{reduced:#?}\n{out}"
        );
        assert!(!out.contains("count_spans"), "{pattern}\n{out}");
        if pattern == r"call\s+the\s+\w+\s+tool\s+with\s+customer_id\s*=" {
            assert!(
                out.contains("count_fixed_field_sequence"),
                "{reduced:#?}\n{out}"
            );
        }
    }
}

#[test]
fn independently_anchored_literal_alternatives_emit_direct_suffix_checks() {
    for (name, pattern, dialect) in [
        (
            "MixedAnchors",
            r"^true$|false$",
            crate::dialect::Dialect::Rust,
        ),
        (
            "NestedMixedAnchors",
            r"^(yes|y)$|no$",
            crate::dialect::Dialect::Python,
        ),
    ] {
        let builder = crate::RegexBuilder::new(name, pattern).dialect(dialect);
        let reduced = builder.zz_reduced();
        let out = builder
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(
            out.contains("independent_end_literal_matches"),
            "{reduced:#?}\n{out}"
        );
        assert!(!out.contains("count_spans"), "{out}");
        assert!(out.len() < 30_000, "generated {} bytes\n{out}", out.len());
    }
}

#[test]
fn fixed_opener_field_sequences_emit_compact_parser() {
    let fixtures = [
        (
            "ColonIdentifier",
            r":([A-Za-z][A-Za-z0-9_]*)|\*",
            crate::dialect::Dialect::Rust,
        ),
        (
            "Options",
            r"(\$[-a-zA-Z0-9_]+|--[-a-zA-Z0-9_]+)",
            crate::dialect::Dialect::Rust,
        ),
        (
            "Jwt",
            r"eyJ[A-Za-z0-9_-]{20,}\.[A-Za-z0-9_-]{20,}\.[A-Za-z0-9_-]{20,}",
            crate::dialect::Dialect::Python,
        ),
        (
            "Version",
            r"-[0-9]+-g[0-9a-f]{7,}",
            crate::dialect::Dialect::Go,
        ),
        (
            "OutsideDiff",
            r"<summary>⚠️ Outside diff range comments \(\d+\)</summary>",
            crate::dialect::Dialect::Python,
        ),
        (
            "Nitpick",
            r"<summary>🧹 Nitpick comments \(\d+\)</summary>",
            crate::dialect::Dialect::Python,
        ),
        ("DollarDigits", r"\$\d+\$", crate::dialect::Dialect::Go),
        (
            "CssClass",
            r"\.([A-Za-z_][A-Za-z0-9_-]*)",
            crate::dialect::Dialect::Go,
        ),
        (
            "SphinxRole",
            r":([A-Za-z0-9_:.+-]+):`([^`]+)`",
            crate::dialect::Dialect::Rust,
        ),
        (
            "FileContext",
            r"//\s*FILE-CONTEXT",
            crate::dialect::Dialect::Rust,
        ),
        (
            "FromLiteral",
            r"--from-literal=([^=]+)=(\S+)",
            crate::dialect::Dialect::Go,
        ),
        (
            "WakapiProvider",
            r"WAKAPI_OIDC_PROVIDERS_(\d+)_([A-Z_]+)",
            crate::dialect::Dialect::Go,
        ),
        (
            "GitlabToken",
            r"glcbt-[0-9a-zA-Z]{1,5}_[0-9a-zA-Z_-]{20}",
            crate::dialect::Dialect::Go,
        ),
        (
            "TimeRecord",
            r"Time:\s+(\d{4}-\d{2}-\d{2}\S+)",
            crate::dialect::Dialect::Go,
        ),
        (
            "PartUuid",
            r"PARTUUID=([0-9A-Fa-f]{8}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{12})",
            crate::dialect::Dialect::Python,
        ),
        (
            "StepReference",
            r"\$\{steps\.([a-zA-Z0-9_-]+)\.([a-zA-Z0-9_]+)\}",
            crate::dialect::Dialect::Go,
        ),
        (
            "InfoRecord",
            r"INFO\s+(\d{2})-(\d{2})\s+(\d{2}:\d{2}:\d{2})",
            crate::dialect::Dialect::Python,
        ),
        (
            "MaliGpu",
            r"mali[-_]([a-z]\d+)",
            crate::dialect::Dialect::Go,
        ),
        (
            "SlackRelease",
            r"notify slack channel (?P<channel>[A-Z0-9]+) about the latest release in (?P<owner>[A-Za-z0-9_.-]+)/(?P<repo>[A-Za-z0-9_.-]+) with marker (?P<marker>\S+)",
            crate::dialect::Dialect::Python,
        ),
        (
            "ReadIssue",
            r"read github issue (?P<owner>[A-Za-z0-9_.-]+)/(?P<repo>[A-Za-z0-9_.-]+)#(?P<num>\d+)",
            crate::dialect::Dialect::Python,
        ),
        (
            "CreateIssue",
            r"create a github issue in (?P<owner>[A-Za-z0-9_.-]+)/(?P<repo>[A-Za-z0-9_.-]+) titled",
            crate::dialect::Dialect::Python,
        ),
        (
            "CustomerTool",
            r"call\s+the\s+\w+\s+tool\s+with\s+customer_id\s*=",
            crate::dialect::Dialect::Python,
        ),
        (
            "SpecsRecord",
            r"Ran (?P<runCount>[\d]+) of (?P<testCount>[\d]+) Specs? in [\d]+\.[\d]+ seconds",
            crate::dialect::Dialect::Go,
        ),
        (
            "StoredPages",
            r"Pages\s+stored\s+in\s+compressor:\s*(\d+)\.",
            crate::dialect::Dialect::Go,
        ),
        (
            "FileBackedPages",
            r"File-backed\s+pages:\s*(\d+)\.",
            crate::dialect::Dialect::Go,
        ),
        (
            "ConstHookStore",
            r"const\s+\w+\s*=\s*(use\w+Store)\s*\(",
            crate::dialect::Dialect::Rust,
        ),
        (
            "ConstHook",
            r"const\s+[^=]+=\s*(use[A-Z]\w+)\s*\(",
            crate::dialect::Dialect::Rust,
        ),
        (
            "CapturedConstHookStore",
            r"const\s+(\w+)\s*=\s*(use\w+Store)\s*\(",
            crate::dialect::Dialect::Rust,
        ),
        (
            "SystemMemory",
            r#""In use system memory"\s*=\s*(\d+)"#,
            crate::dialect::Dialect::Go,
        ),
        (
            "VramBytes",
            r#""vramUsedBytes"\s*=\s*(\d+)"#,
            crate::dialect::Dialect::Go,
        ),
        (
            "VidMemory",
            r#""In use vid memory"\s*=\s*(\d+)"#,
            crate::dialect::Dialect::Go,
        ),
        (
            "SwitchPipe",
            r"switch[^\n]*[^|]\|[^|]\s*\w",
            crate::dialect::Dialect::Go,
        ),
        (
            "OnHandler",
            r"on:?[\w-]+\s*=\s*\{\s*(\w+)",
            crate::dialect::Dialect::Go,
        ),
    ];
    for (name, pattern, dialect) in fixtures {
        // The span lowering is under test; the default count picks the linear DFA.
        let span = matches!(
            name,
            "Jwt"
                | "Version"
                | "FromLiteral"
                | "WakapiProvider"
                | "TimeRecord"
                | "MaliGpu"
                | "ReadIssue"
                | "SystemMemory"
                | "VramBytes"
                | "VidMemory"
                | "SlackRelease"
        );
        let builder = crate::RegexBuilder::new(name, pattern)
            .dialect(dialect)
            .dfa(!span);
        let reduced = builder.zz_reduced();
        let (source, out) = emitted_count_proof(&builder, name);
        if name == "ColonIdentifier" || name == "CssClass" {
            assert_nonquitting_forward_count(&source, name);
            if name == "CssClass" {
                assert!(
                    out.contains("find_byte_set (bytes , from , & [46u8])"),
                    "{out}"
                );
                continue;
            }
            assert!(
                out.find("contains_byte (bytes , 0 , 58)")
                    .expect("test fixture must compile or produce the expected match")
                    < out
                        .find("count_f_find_end")
                        .expect("test fixture must compile or produce the expected match"),
                "{out}"
            );
            assert!(
                out.contains("find_byte_set (bytes , from , & [42u8 , 58u8])"),
                "{out}"
            );
            assert!(out.contains(
                "SURVIVING_LITERALS . get_or_init (|| :: regexity :: _private :: LiteralSet :: new (& [\"*\"] , false)) . count (bytes)"
            ), "{out}");
            continue;
        }
        if name == "Jwt" {
            let facts = builder
                .codegen_facts()
                .expect("test fixture must compile or produce the expected match");
            let run = public_module_function_body(&source, name, "run_from");
            assert_span_count_facts(&builder, ComplexityBound::PolynomialBytes { degree: 2 });
            let analyzed = builder
                .analyze()
                .expect("test fixture must compile or produce the expected match");
            assert_eq!(analyzed.ctx.capture_count, 0);
            let Node::Concatenate(parts) = &analyzed.root else {
                panic!("JWT sequence")
            };
            assert!(matches!(
                parts.last(),
                Some(Node::SingleLoop {
                    min: 20,
                    max: INFINITE,
                    kind: LoopKind::Atomic,
                    ..
                })
            ));
            assert!(
                out.contains(":: count_spans (bytes , true , MIN_LEN"),
                "{out}"
            );
            assert!(
                out.contains("run_from (bytes , from) . map (| (start , end , _) | (start , end))"),
                "{out}"
            );
            assert!(
                find_substring_searcher(&out, "b\"eyJ\"")
                    .expect("test fixture must compile or produce the expected match")
                    < out
                        .find(":: count_spans")
                        .expect("test fixture must compile or produce the expected match"),
                "{out}"
            );
            assert!(facts.operations.find().dispatch.banded);
            assert_eq!(facts.operations.find().dispatch.density_probe, None);
            let threshold = facts
                .operations
                .find()
                .dispatch
                .thresholds()
                .next()
                .expect("test fixture must compile or produce the expected match");
            // Backend scratch layouts differ; both arms publish the common Caps array.
            let publish_caps = ". map (| (start , end , caps) | { (start , end , :: core :: array :: from_fn (| index | caps [index])) })";
            assert_eq!(
                run,
                format!(
                    "if bytes . len () <= {threshold} || false {{ __regexity_jwtshort :: run_from (bytes , from) {publish_caps} }} else {{ __regexity_jwtlong :: run_from (bytes , from) {publish_caps} }}"
                )
            );
            let scope = public_module_source(&source, name);
            let short = direct_item_body(&scope, "mod", "__regexity_jwtshort");
            let short_run = direct_item_body(&short, "fn", "run_from");
            assert!(
                short_run.contains(":: regexity :: _private :: run_forward"),
                "{short_run}"
            );
            let long = direct_item_body(&scope, "mod", "__regexity_jwtlong");
            let long_run = direct_item_body(&long, "fn", "run_from");
            assert!(
                long_run.contains("compact_find_span (bytes , from)"),
                "{long_run}"
            );
            let span = direct_item_body(&long, "fn", "compact_find_span");
            assert_eq!(span, "direct_find_span (bytes , from)");
            continue;
        }
        let compact_literal = match name {
            "Version" => Some("-g"),
            "FromLiteral" => Some("--from-literal="),
            _ => None,
        };
        if let Some(literal) = compact_literal {
            let facts = builder
                .codegen_facts()
                .expect("test fixture must compile or produce the expected match");
            let count = facts.operations.count();
            assert!(
                matches!(count.plan.backend, PlanBackend::Span | PlanBackend::Dfa),
                "{name}: {:?}",
                count.plan.backend
            );
            assert_eq!(count.backends.chosen, count.plan.backend);
            assert_eq!(
                chosen_complexity(&count.backends),
                ComplexityBound::PolynomialBytes { degree: 2 }
            );
            assert!(!count.dispatch.banded);
            assert_compact_span_count(&source, name, literal, &builder);
            continue;
        }
        let banded_literal = match name {
            "WakapiProvider" => Some("WAKAPI_OIDC_PROVIDERS_"),
            "TimeRecord" => Some("Time:"),
            "MaliGpu" => Some("mali"),
            "ReadIssue" => Some("read github issue "),
            "SystemMemory" => Some("\"In use system memory\""),
            "VramBytes" => Some("\"vramUsedBytes\""),
            "VidMemory" => Some("\"In use vid memory\""),
            _ => None,
        };
        if let Some(literal) = banded_literal {
            assert_banded_span_count(&source, name, literal, &builder);
            continue;
        }
        if name == "GitlabToken" || name == "PartUuid" {
            let (literal, bound) = if name == "GitlabToken" {
                ("glcbt-", 128)
            } else {
                ("PARTUUID=", 180)
            };
            let fixed_capture = (name == "PartUuid").then_some((9, 45));
            assert_finite_onepass_span_count(
                &builder,
                &source,
                name,
                literal,
                bound,
                fixed_capture,
            );
            continue;
        }
        if name == "InfoRecord" || name == "OnHandler" {
            let literal = if name == "InfoRecord" { "INFO" } else { "on" };
            assert_nonquitting_dfa_count(&builder, &source, name, literal);
            continue;
        }
        if name == "SlackRelease" {
            assert_span_count_facts(&builder, ComplexityBound::LinearBytes);
            assert!(
                out.contains("__regexity_slackreleasespanonly :: count (bytes)"),
                "{out}"
            );
            let erased = suffix_count_scope(&source, name);
            let count = direct_item_body(&erased, "fn", "count");
            assert_literal_guard_before(
                &count,
                " about the latest release in ",
                ":: regexity :: _private :: count_spans",
            );
            assert!(
                count.contains(
                    "let next_start = next_start () ; :: regexity :: _private :: count_spans"
                ),
                "{count}"
            );
            assert!(
                count.contains(":: regexity :: _private :: run_forward :: < NCAPS , _ , _ > (bytes , true , from , & next_start , multi_11 ,) . map (| (start , end , _) | (start , end))"),
                "{count}"
            );
            assert_eq!(
                count
                    .matches(":: regexity :: _private :: run_forward")
                    .count(),
                1
            );
            let candidate = direct_item_body(&erased, "fn", "next_start");
            assert!(
                candidate.contains("Substring :: new (b\"notify slack channel \")"),
                "{candidate}"
            );
            assert!(
                candidate.contains("f . find (bytes , start)"),
                "{candidate}"
            );
            for (function, literal, next) in [
                ("multi_11", "notify slack channel ", "vloop_10"),
                ("multi_8", " about the latest release in ", "vloop_7"),
                ("multi_2", " with marker ", "sloop_1"),
            ] {
                let body = direct_item_body(&erased, "fn", function);
                let literal = proc_macro2::Literal::byte_string(literal.as_bytes());
                assert!(body.contains(&format!("== {literal}")), "{body}");
                assert_eq!(
                    body.matches(&format!("{next} (bytes , caps , pos +"))
                        .count(),
                    1
                );
            }
            for (function, scanner, next) in [
                ("vloop_10", "scanner_9", "multi_8"),
                ("vloop_7", "scanner_6", "one_5"),
                ("vloop_4", "scanner_3", "multi_2"),
            ] {
                let body = direct_item_body(&erased, "fn", function);
                assert!(
                    body.contains(&format!("{scanner} () . find_complement (bytes , pos)")),
                    "{body}"
                );
                assert!(body.contains("if end - pos < 1"), "{body}");
                assert!(
                    body.ends_with(&format!("{next} (bytes , caps , end)")),
                    "{body}"
                );
                assert!(!body.contains("loop"), "{body}");
            }
            for scanner in ["scanner_3", "scanner_6"] {
                let body = direct_item_body(&erased, "fn", scanner);
                assert!(body.contains("RangeScanner :: new (& [(45u8 , 46u8) , (48u8 , 57u8) , (65u8 , 90u8) , (95u8 , 95u8) , (97u8 , 122u8)] , false)"), "{body}");
            }
            let channel = direct_item_body(&erased, "fn", "scanner_9");
            assert!(
                channel.contains("RangeScanner :: new (& [(48u8 , 57u8) , (65u8 , 90u8)] , false)"),
                "{channel}"
            );
            let slash = direct_item_body(&erased, "fn", "one_5");
            assert!(slash.contains("if ch == '/'"), "{slash}");
            assert!(
                slash.contains("vloop_4 (bytes , caps , pos + 1)"),
                "{slash}"
            );
            let terminal = direct_item_body(&erased, "fn", "sloop_1");
            for required in [
                "end += clen",
                "is_space_python (ch)",
                "if count < 1",
                "accept_0 (bytes , caps , end)",
            ] {
                assert!(terminal.contains(required), "{terminal}");
            }
            assert_eq!(terminal.matches("loop {").count(), 1);
            let accept = direct_item_body(&erased, "fn", "accept_0");
            assert_eq!(accept, ":: core :: option :: Option :: Some (pos)");
            assert!(!count.contains("run_from"), "{count}");
            assert!(!count.contains("find_span_captures"), "{count}");
            continue;
        }
        assert!(
            out.contains("count_fixed_field_sequences")
                || out.contains("count_fixed_opener_field_sequences")
                || out.contains("count_fixed_field_sequence")
                || out.contains("count_fixed_ascii_field_sequences")
                || out.contains("count_fixed_single_fields")
                || out.contains("count_fixed_two_fields")
                || out.contains("count_delimited_fields")
                || out.contains("count_three_ascii_fields")
                || out.contains("count_two_ascii_fields")
                || out.contains("count_alternate_prefix_class_runs")
                || out.contains("PATH_OPENER_"),
            "{pattern}\n{reduced:#?}\n{out}"
        );
        assert!(!out.contains("count_spans"), "{pattern}\n{out}");
    }
}

#[test]
fn nested_finite_field_alternatives_use_suffix_anchored_parser() {
    let builder = crate::RegexBuilder::new("LineRange", r"\(lines (\d+)-(\d+|end)\)")
        .dialect(crate::dialect::Dialect::Rust);
    let reduced = builder.zz_reduced();
    let (out, count) = emitted_count_proof(&builder, "LineRange");
    assert!(
        count.contains("count_fixed_field_sequences"),
        "{reduced:#?}\n{count}"
    );
    assert!(out.contains("anchor_piece : 4"), "{out}");
    assert!(!count.contains("count_spans"), "{count}");
}

#[test]
fn fixed_field_counts_avoid_frequent_anchors() {
    // A common letter anchors most words of text, so the field kernel would
    // verify branches at almost every byte.
    let builder = crate::RegexBuilder::new("Frequent", r"(pi|e)\s*(pi|e)")
        .dialect(crate::dialect::Dialect::Rust);
    let (_, count) = emitted_count_proof(&builder, "Frequent");
    assert!(!count.contains("count_fixed_field_sequences"), "{count}");

    // A shared final space is no better an anchor, so the branches keep
    // their openers.
    let builder = crate::RegexBuilder::new("Openers", r"\[GNUPG:] (GOODSIG|BADSIG) ([0-9A-F]+) ")
        .dialect(crate::dialect::Dialect::Rust);
    let (out, count) = emitted_count_proof(&builder, "Openers");
    assert!(count.contains("count_fixed_field_sequences"), "{count}");
    assert!(out.contains("anchor_piece : 0"), "{out}");
    assert!(!out.contains("anchor_piece : 2"), "{out}");
}

#[test]
fn single_branch_field_counts_check_a_required_piece_on_long_inputs() {
    let builder =
        crate::RegexBuilder::new("Status", r"HTTP/([0-9]) ").dialect(crate::dialect::Dialect::Rust);
    let (_, count) = emitted_count_proof(&builder, "Status");
    let guard = count.find("bytes . len () >= 64").expect(&count);
    let scan = count
        .find("RangeScanner :: new (& [(48u8 , 57u8)]")
        .expect(&count);
    let kernel = count.find("count_fixed_single_fields").expect(&count);
    assert!(guard < scan && scan < kernel, "{count}");
}

#[test]
fn suffix_anchored_fields_share_an_opener_only_with_bounded_verification() {
    for (pattern, direct, skip) in [
        (
            r"; {0,2}(?:Ideos |IDEOS )([^;/]{1,50}\s{0,5}|\s{0,5})Build",
            true,
            true,
        ),
        (r";A[abBD]{2,4}(?:B|CE)D", true, true),
        (r"(?:;A|;B)[ab]{1,4}(?:END|DONED)", true, true),
        (r"é[ab]{1,50}(?:END|DONED)", true, false),
        (r"\(lines (\d+)-(\d+|end)\)", false, true),
        (r";A[abBD]+(?:B|CE)D", false, true),
        (r"(?:;AA|;BC)[ab]{1,4}(?:END|DONED)", false, true),
        (r"(?:;A|:B)[ab]{1,4}(?:END|DONED)", false, false),
    ] {
        let (tokens, facts) = crate::RegexBuilder::new("Field", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .build_reporting()
            .expect("test fixture must compile or produce the expected match");
        let output = tokens.to_string();
        let count = public_count_body(&output, "Field");
        if pattern.starts_with('é') {
            assert!(direct);
            for required in [
                "BOUNDED_FIELD_OPENER",
                "Substring :: new (b\"\\xC3\\xA9\")",
                "start + 2usize",
                "while length < 50usize",
                "if length < 1usize",
                "starts_with (b\"END\")",
                "starts_with (b\"DONED\")",
                "from = end",
                "from = start + 1",
            ] {
                assert!(count.contains(required), "{required}: {count}");
            }
            assert!(!count.contains("count_spans"), "{count}");
        } else {
            assert_eq!(
                count.contains("count_fixed_opener_field_sequences"),
                direct,
                "{pattern}\n{count}"
            );
        }
        assert_eq!(count.contains("let opener ="), skip, "{pattern}\n{count}");
        assert_eq!(
            facts.plans.count.backend,
            PlanBackend::CountKernel(CountKernel::Record),
            "{pattern}"
        );
    }
}

#[test]
fn selective_fixed_openers_drive_terminal_field_branches() {
    let builder = crate::RegexBuilder::new(
        "ChinchillaOptimizer",
        r"-chinchilla-([0-9.]+)-(adamw|muon)-",
    )
    .dialect(crate::dialect::Dialect::Rust);
    let (_, chinchilla) = emitted_count_proof(&builder, "ChinchillaOptimizer");
    assert!(
        chinchilla.contains("count_fixed_opener_field_sequences"),
        "{chinchilla}"
    );

    let builder =
        crate::RegexBuilder::new("VersionNumber", r"v\d+").dialect(crate::dialect::Dialect::Rust);
    let (_, version) = emitted_count_proof(&builder, "VersionNumber");
    assert!(
        version.contains("count_numeric_token_sequences"),
        "{version}"
    );
    for required in [
        "bytes , b\"v\" , const { :: regexity :: _private :: substring_probe_offset (b\"v\") } , b\"\"",
        "min : 1",
        "max : usize :: MAX",
        "group_optional : false",
        "separator_optional : false",
        "field_optional : false",
        "is_digit (ch)",
    ] {
        assert!(version.contains(required), "{required}: {version}");
    }
    let fields = [::regexity::_private::NumericTokenField {
        separator: b"",
        min: 1,
        max: usize::MAX,
        group_optional: false,
        separator_optional: false,
        field_optional: false,
        predicate: ::regexity::_private::is_digit,
    }];
    for (input, expected) in [
        ("", 0),
        ("v", 0),
        ("vA", 0),
        ("v1", 1),
        ("v123", 1),
        ("v\u{660}", 1),
        ("v1v2", 2),
        ("xv1!", 1),
    ] {
        assert_eq!(
            ::regexity::_private::count_numeric_token_sequences(
                input.as_bytes(),
                b"v",
                0,
                b"",
                &fields,
                None,
                b"",
                0,
                10,
                &::regexity::_private::OnceLock::new(),
            ),
            expected,
            "{input:?}"
        );
    }
    let filler = "tt".repeat(300);
    for (input, expected) in [
        (format!("{filler}tt5{filler}tt7x"), 2),
        ("tt1".repeat(400), 400),
        (format!("{filler}{}{filler}tt\u{660}", "tt1".repeat(40)), 41),
        (format!("{filler}t"), 0),
    ] {
        assert_eq!(
            ::regexity::_private::count_numeric_token_sequences(
                input.as_bytes(),
                b"tt",
                0,
                b"",
                &fields,
                None,
                b"",
                0,
                10,
                &::regexity::_private::OnceLock::new(),
            ),
            expected,
            "{input:?}"
        );
    }
    assert!(!version.contains("count_spans"), "{version}");

    let builder = crate::RegexBuilder::new(
        "LocalRedirect",
        r"(?:0\.0\.0\.0|\[::\]|127\.0\.0\.1):(\d+)->",
    )
    .dialect(crate::dialect::Dialect::Rust);
    let (_, redirect) = emitted_count_proof(&builder, "LocalRedirect");
    assert!(
        redirect.contains("count_fixed_field_sequences"),
        "{redirect}"
    );

    let builder = crate::RegexBuilder::new("AdrenoModel", r"adreno[-_](\d+)")
        .dialect(crate::dialect::Dialect::Rust)
        .dfa(false);
    let (source, _) = emitted_count_proof(&builder, "AdrenoModel");
    assert_banded_span_count(&source, "AdrenoModel", "adreno", &builder);
}

#[test]
fn percentage_tail_uses_suffix_numeric_parser() {
    let builder = crate::RegexBuilder::new("Percentage", r"\b(\d+(?:\.\d+)?)%")
        .dialect(crate::dialect::Dialect::Rust);
    let (_, simple) = emitted_count_proof(&builder, "Percentage");
    assert!(
        simple.contains("count_suffix_decimal_fields_simple"),
        "{simple}"
    );

    let builder = crate::RegexBuilder::new("PercentageTail", r"\b\d+(?:\.\d+)?\s*%.*$")
        .dialect(crate::dialect::Dialect::Rust);
    let reduced = builder.zz_reduced();
    let (_, count) = emitted_count_proof(&builder, "PercentageTail");
    assert!(
        count.contains("count_suffix_decimal_fields"),
        "{reduced:#?}\n{count}"
    );
    assert!(!count.contains("count_spans"), "{count}");
}

#[test]
fn delimiter_line_emits_compact_count_parser() {
    let pattern = r"([^:]+):(.*)\n";
    let builder =
        crate::RegexBuilder::new("DelimiterLine", pattern).dialect(crate::dialect::Dialect::Go);
    let reduced = builder.zz_reduced();
    let out = builder
        .build()
        .expect("test fixture must compile or produce the expected match")
        .to_string();

    assert!(out.contains("count_delimiter_lines"), "{reduced:#?}\n{out}");
    assert!(!out.contains("count_spans"), "{out}");
    // Most of the size is the find path's unanchored DFA, whose byte-stepping
    // prefix loop leaves few dead entries for the run-length encoding.
    assert!(out.len() < 25_000, "generated {} bytes\n{out}", out.len());
}

#[test]
fn prefixed_ascii_class_tails_emit_direct_candidate_count() {
    let parsed = parse(
        r"&#x[0-9a-fA-F]*;|\\u[0-9a-fA-F]{4}|\\U[0-9a-fA-F]{8}|\\x[0-9a-fA-F]{2}|\\[0-7]{3}|\\[abtnvfr]",
        RegexOptions::NONE,
    )
    .expect("test fixture must compile or produce the expected match");
    let root = reduce(parsed.root, Dir::Forward);

    let out = emit_rooted(&root, &set_ctx("PrefixedClassTails", false, 0)).to_string();
    assert!(out.contains("PREFIXED_CLASS_FIRST_BYTES"), "{out}");
    assert!(out.contains("PREFIXED_CLASS_BRANCHES"), "{out}");
    assert!(out.contains("count_prefixed_class_tails"), "{out}");
    assert!(out.contains("PrefixedClassTail"), "{out}");
    assert!(!out.contains("count_spans"), "{out}");
}

#[test]
fn placeholder_alternations_emit_merged_structural_count() {
    let parsed = parse(
        r"\$\{[^}]*\}|\{\{[^}]*\}\}|\{[A-Za-z0-9_.-]+\}|%[sdvq]|__[A-Z0-9_]+__|\$[A-Z][A-Z0-9_]*",
        RegexOptions::NONE,
    )
    .expect("test fixture must compile or produce the expected match");
    let root = reduce(parsed.root, Dir::Forward);

    let out = emit_rooted(&root, &set_ctx("PlaceholderCount", false, 0)).to_string();
    assert!(out.contains("PLACEHOLDER_FIRST_BYTES"), "{out}");
    assert!(out.contains("PLACEHOLDER_BRANCHES"), "{out}");
    assert!(out.contains("PlaceholderScanner < 4 >"), "{out}");
    assert!(out.contains("count_placeholders_fixed"), "{out}");
    assert!(
        !out.contains(
            "PLACEHOLDER_SCANNER : :: regexity :: _private :: OnceLock < :: regexity :: _private :: RangeScanner"
        ),
        "{out}"
    );
    assert!(out.contains("PlaceholderTail :: Excluded"), "{out}");
    assert!(out.contains("PlaceholderTail :: Class"), "{out}");
    assert!(!out.contains("count_spans"), "{out}");
}

#[test]
fn compatible_multi_opener_placeholders_use_fixed_byte_set_scanning() {
    let parsed = parse(
        r"\$\{[^}]*\}|\{[A-Z]+\}|%[sd]|_[A-Z]+_|@[A-Z]+",
        RegexOptions::NONE,
    )
    .expect("test fixture must compile or produce the expected match");
    let root = reduce(parsed.root, Dir::Forward);

    let out = emit_rooted(&root, &set_ctx("FivePlaceholderOpeners", false, 0)).to_string();
    assert!(out.contains("PlaceholderScanner < 5 >"), "{out}");
    assert!(out.contains("count_placeholders_fixed"), "{out}");
    assert!(
        !out.contains(
            "PLACEHOLDER_SCANNER : :: regexity :: _private :: OnceLock < :: regexity :: _private :: RangeScanner"
        ),
        "{out}"
    );
}

#[test]
fn token_alternation_emits_single_pass_structural_count() {
    let parsed = parse(
        r#"(?x)((?:\r\n|\r|\n)|[^\r\n'"]+|"(?:[^"\\]|\\.)*"|'(?:[^'\\]|\\.)*')"#,
        RegexOptions::NONE,
    )
    .expect("test fixture must compile or produce the expected match");
    let root = reduce(parsed.root, Dir::Forward);

    let out = emit_rooted(&root, &set_ctx("TokenAlternationCount", false, 1)).to_string();
    assert!(out.contains("count_token_alternation"), "{out}");
    assert!(out.contains("TOKEN_RUN_EXCLUDED"), "{out}");
    assert!(out.contains("TOKEN_QUOTE_DELIMITERS"), "{out}");
    assert!(!out.contains("count_spans"), "{out}");
}

#[test]
fn token_alternation_count_admission_preserves_plain_run_greediness() {
    let pattern = r#"(?x)((?:\r\n|\r|\n)|[^\r\n'"]+|"(?:[^"\\]|\\.)*"|'(?:[^'\\]|\\.)*')"#;
    for (quantifier, options, admitted) in [
        ("+", RegexOptions::NONE, true),
        ("++", RegexOptions::NONE, true),
        ("+?", RegexOptions::NONE, false),
        ("+", RegexOptions::SWAP_GREED, false),
        ("+?", RegexOptions::SWAP_GREED, true),
    ] {
        let pattern = pattern.replace(r#"[^\r\n'"]+"#, &format!(r#"[^\r\n'"]{quantifier}"#));
        let parsed = parse(&pattern, options)
            .expect("test fixture must compile or produce the expected match");
        let root = reduce(parsed.root, Dir::Forward);
        let out = emit_rooted(&root, &set_ctx("TokenRunAdmission", false, 1)).to_string();
        assert_eq!(
            out.contains("count_token_alternation"),
            admitted,
            "{quantifier} {options:?}: {out}"
        );
    }
}

#[test]
fn token_alternation_count_keeps_equivalent_lazy_quoted_bodies() {
    let parsed = parse(
        r#"(?x)((?:\r\n|\r|\n)|[^\r\n'"]+|"(?:[^"\\]|\\.)*?"|'(?:[^'\\]|\\.)*?')"#,
        RegexOptions::NONE,
    )
    .expect("test fixture must compile or produce the expected match");
    let root = reduce(parsed.root, Dir::Forward);
    let out = emit_rooted(&root, &set_ctx("LazyQuotedTokenCount", false, 1)).to_string();
    assert!(out.contains("count_token_alternation"), "{out}");
}

#[test]
fn token_alternation_count_rejects_atomic_lazy_quoted_bodies_through_captures() {
    let pattern = r#"(?x)((?:\r\n|\r|\n)|[^\r\n'"]+|"(?:[^"\\]|\\.)*"|'(?:[^'\\]|\\.)*')"#;
    for body in [
        r#"(?>(?:[^"\\]|\\.)*?)"#,
        r#"((?>(?:[^"\\]|\\.)*?))"#,
        r#"(?>( (?:[^"\\]|\\.)*? ))"#,
        r#"((?>((?>(?:[^"\\]|\\.)*?))))"#,
    ] {
        let pattern = pattern.replace(r#"(?:[^"\\]|\\.)*"#, body);
        let parsed = parse(&pattern, RegexOptions::NONE)
            .expect("test fixture must compile or produce the expected match");
        let capture_count = parsed.capture_count;
        let root = reduce(parsed.root, Dir::Forward);
        let out = emit_rooted(
            &root,
            &set_ctx("AtomicLazyQuotedTokenCount", false, capture_count),
        )
        .to_string();
        assert!(!out.contains("count_token_alternation"), "{body}: {out}");
    }

    let parsed = parse(
        r#"(?x)((?:\r\n|\r|\n)|[^\r\n'"]+|"(?:[^"\\]|\\.)*"|'(?>(?:[^'\\]|\\.)*?)')"#,
        RegexOptions::NONE,
    )
    .expect("test fixture must compile or produce the expected match");
    let root = reduce(parsed.root, Dir::Forward);
    let out = emit_rooted(
        &root,
        &set_ctx("AtomicLazySingleQuotedTokenCount", false, 1),
    )
    .to_string();
    assert!(!out.contains("count_token_alternation"), "{out}");
}

#[test]
fn token_alternation_count_keeps_safe_quoted_body_wrappers() {
    let pattern = r#"(?x)((?:\r\n|\r|\n)|[^\r\n'"]+|"(?:[^"\\]|\\.)*"|'(?:[^'\\]|\\.)*')"#;
    for body in [
        r#"(?:[^"\\]|\\.)*?"#,
        r#"((?:[^"\\]|\\.)*?)"#,
        r#"(?>(?:[^"\\]|\\.)*)"#,
        r#"((?>(?:[^"\\]|\\.)*))"#,
        r#"(?>( (?:[^"\\]|\\.)* ))"#,
        r#"(?:[^"\\]|\\.)*+"#,
    ] {
        let pattern = pattern.replace(r#"(?:[^"\\]|\\.)*"#, body);
        let parsed = parse(&pattern, RegexOptions::NONE)
            .expect("test fixture must compile or produce the expected match");
        let capture_count = parsed.capture_count;
        let root = reduce(parsed.root, Dir::Forward);
        let out = emit_rooted(
            &root,
            &set_ctx("SafeQuotedTokenCount", false, capture_count),
        )
        .to_string();
        assert!(out.contains("count_token_alternation"), "{body}: {out}");
    }
}

#[test]
fn command_context_emits_required_literal_count() {
    let parsed = parse(
        r"(?:^|[;&|]\s*|\n)\s*npm\s+publish(?:\s|$)",
        RegexOptions::NONE,
    )
    .expect("test fixture must compile or produce the expected match");
    let root = reduce(parsed.root, Dir::Forward);

    let out = emit_rooted(&root, &set_ctx("CommandContextCount", false, 0)).to_string();
    assert!(out.contains("count_command_context"), "{out}");
    assert!(!out.contains("command_probe"), "{out}");
    assert!(!out.contains("find_byte_set"), "{out}");
    assert!(!out.contains("count_spans"), "{out}");
    assert!(out.len() < 25_000, "generated {} bytes\n{out}", out.len());
}

#[test]
fn long_leading_literal_count_emits_exact_rejection_guard() {
    let parsed = parse(
        "\n(\n a deliberately long literal scaffolding prefix([a-z]+))",
        RegexOptions::NONE,
    )
    .expect("test fixture must compile or produce the expected match");
    let root = reduce(parsed.root, Dir::Forward);

    let out = emit_rooted(&root, &set_ctx("LeadingLiteralCountGuard", false, 1)).to_string();
    let count = out
        .rsplit("pub fn count")
        .next()
        .expect("test fixture must compile or produce the expected match");
    let guard = find_substring_searcher(
        count,
        "b\"\\n a deliberately long literal scaffolding prefix\"",
    )
    .expect("the exact leading literal is searched");
    assert!(
        guard < count.find("count_spans").expect("the count walks spans"),
        "{count}"
    );
}

#[test]
fn verbose_source_without_flags_keeps_literal_ast_and_uses_prefix_guard() {
    let parsed = parse(
        "\n(\n (?:                     # Start of non-capturing group\n  (?:\\r\\n|\\r|\\n)      |  # Match any single newline, or\n  [^\\r\\n'\\\"]+          |  # Match any character series without quotes or\n                         # newlines, or\n  \\\"(?:[^\\\"\\\\]|\\\\.)*\\\"   |  # Match double-quoted strings, or\n  '(?:[^'\\\\]|\\\\.)*'      # Match single quoted strings\n )\n)\n",
        RegexOptions::NONE,
    )
    .expect("test fixture must compile or produce the expected match");
    let root = reduce(parsed.root, Dir::Forward);

    let out = emit_rooted(&root, &set_ctx("LiteralVerboseSource", false, 1)).to_string();
    // Verbose syntax without the flag keeps `#` comments as literal text, so the
    // required leading literal is the run of newlines and spaces the candidate
    // stream scans for.
    assert!(out.contains(r#"Substring :: new (b"\n\n   ")"#), "{out}");
    assert!(!out.contains("count_token_alternation"), "{out}");
}

#[test]
fn anchored_run_tail_validator_emits_a_single_pass_count() {
    let leading = cc(
        false,
        vec![range('a', 'z'), range('-', '-'), range(' ', ' ')],
    );
    let digit = cc(false, vec![range('0', '9')]);
    let root = Node::Concatenate(vec![
        Node::Anchor(crate::ast::AnchorKind::Beginning),
        Node::Capture {
            number: 1,
            name: Some("name".to_owned()),
            child: Box::new(Node::SingleLoop {
                unit: SingleUnit::Set(leading),
                min: 1,
                max: INFINITE,
                kind: LoopKind::Lazy,
            }),
        },
        Node::Loop {
            child: Box::new(Node::Capture {
                number: 2,
                name: None,
                child: Box::new(Node::Concatenate(vec![
                    Node::SingleLoop {
                        unit: SingleUnit::One('-'),
                        min: 0,
                        max: 1,
                        kind: LoopKind::Atomic,
                    },
                    Node::Set(digit),
                ])),
            }),
            min: 0,
            max: INFINITE,
            kind: LoopKind::Greedy,
        },
        Node::Anchor(crate::ast::AnchorKind::End),
    ]);

    let out = emit_rooted(&root, &set_ctx("AnchoredValidator", false, 2)).to_string();
    assert!(out.contains("VALIDATOR_LEADING"), "{out}");
    assert!(out.contains("find_complement"), "{out}");
    assert!(out.contains("is_ascii (bytes)"), "{out}");
}

#[test]
fn anchored_ascii_structures_emit_direct_span_validators() {
    for (name, pattern) in [
        (
            "EmailValidator",
            r"^[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}$",
        ),
        (
            "UuidValidator",
            r"^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$",
        ),
        (
            "CapturedEmailValidator",
            r"^([a-zA-Z0-9._%+-]+)@([a-zA-Z0-9.-]+)\.([a-zA-Z]{2,})$",
        ),
    ] {
        let parsed = parse(pattern, RegexOptions::NONE)
            .expect("test fixture must compile or produce the expected match");
        let root = reduce(parsed.root, Dir::Forward);
        let out = emit_rooted(&root, &set_ctx(name, false, parsed.capture_count)).to_string();
        assert!(out.contains("structured_ascii_validator_end"), "{out}");
        assert!(out.contains("run_span_from"), "{out}");
        if name == "CapturedEmailValidator" {
            assert!(out.contains("run_from"), "{out}");
        }
    }
}

#[test]
fn fixed_ascii_validator_uses_compact_range_membership() {
    let parsed = parse(r"^[0-9a-f]{8}-[0-9a-f]{4}$", RegexOptions::NONE)
        .expect("test fixture must compile or produce the expected match");
    let root = reduce(parsed.root, Dir::Forward);
    let out = emit_rooted(
        &root,
        &set_ctx("FixedAsciiRangeMembership", false, parsed.capture_count),
    )
    .to_string();

    assert!(out.contains("structured_ascii_validator_end"), "{out}");
    assert!(
        out.contains("matches ! (byte , 48u8 ..= 57u8 | 97u8 ..= 102u8)"),
        "{out}"
    );
    assert!(!out.contains(">> byte"), "{out}");
    assert!(!out.contains("const TABLE : [u8 ; 256]"), "{out}");
}

#[test]
fn fragmented_ascii_validator_uses_table_membership() {
    let class = (0..10)
        .map(|digit| char::from(b'0' + digit * 2))
        .collect::<String>();
    let parsed = parse(&format!("^[{class}]{{8}}$"), RegexOptions::NONE)
        .expect("test fixture must compile or produce the expected match");
    let root = reduce(parsed.root, Dir::Forward);
    let out = emit_rooted(
        &root,
        &set_ctx(
            "FragmentedAsciiTableMembership",
            false,
            parsed.capture_count,
        ),
    )
    .to_string();

    assert!(out.contains("structured_ascii_validator_end"), "{out}");
    assert!(out.contains("const TABLE : [u8 ; 256]"), "{out}");
    assert!(out.contains("TABLE [byte as usize] != 0"), "{out}");
    assert!(!out.contains(">> byte"), "{out}");
}

#[test]
fn anchored_ascii_validator_rejects_unproven_shapes() {
    for (name, pattern) in [
        ("UnicodeValidator", r"^[a-z]+@[a-z]+\.[a-zé]{2,}$"),
        ("UnanchoredValidator", r"[a-z]+@[a-z]+\.[a-z]{2,}"),
        (
            "AtomicAmbiguousValidator",
            r"^[a-z]+@(?>[a-z.]+)\.[a-z]{2,}$",
        ),
    ] {
        let parsed = parse(pattern, RegexOptions::NONE)
            .expect("test fixture must compile or produce the expected match");
        let root = reduce(parsed.root, Dir::Forward);
        let out = emit_rooted(&root, &set_ctx(name, false, parsed.capture_count)).to_string();
        assert!(!out.contains("structured_ascii_validator_end"), "{out}");
    }
}

#[test]
fn anchored_ascii_validator_preserves_endz_loop_priority() {
    fn validator(final_kind: LoopKind, final_newline: bool, end: crate::ast::AnchorKind) -> Node {
        let letters = cc(false, vec![range('a', 'z')]);
        let final_class = if final_newline {
            cc(false, vec![range('\n', '\n'), range('a', 'z')])
        } else {
            letters.clone()
        };
        Node::Concatenate(vec![
            Node::Anchor(crate::ast::AnchorKind::Beginning),
            Node::SingleLoop {
                unit: SingleUnit::Set(letters.clone()),
                min: 1,
                max: INFINITE,
                kind: LoopKind::Greedy,
            },
            Node::One('@'),
            Node::SingleLoop {
                unit: SingleUnit::Set(letters),
                min: 1,
                max: INFINITE,
                kind: LoopKind::Greedy,
            },
            Node::One('.'),
            Node::SingleLoop {
                unit: SingleUnit::Set(final_class),
                min: 1,
                max: INFINITE,
                kind: final_kind,
            },
            Node::Anchor(end),
        ])
    }

    let lazy_endz = emit_rooted(
        &validator(LoopKind::Lazy, true, crate::ast::AnchorKind::EndZ),
        &set_ctx("LazyEndZNewline", false, 0),
    )
    .to_string();
    assert!(
        !lazy_endz.contains("structured_ascii_validator_end"),
        "{lazy_endz}"
    );

    for (name, root) in [
        (
            "GreedyEndZNewline",
            validator(LoopKind::Greedy, true, crate::ast::AnchorKind::EndZ),
        ),
        (
            "LazyEndNewline",
            validator(LoopKind::Lazy, true, crate::ast::AnchorKind::End),
        ),
        (
            "LazyEndZNoNewline",
            validator(LoopKind::Lazy, false, crate::ast::AnchorKind::EndZ),
        ),
    ] {
        let out = emit_rooted(&root, &set_ctx(name, false, 0)).to_string();
        assert!(out.contains("structured_ascii_validator_end"), "{out}");
    }
}

#[test]
fn captured_anchored_ascii_validator_keeps_span_and_capture_paths_consistent() {
    let letters = cc(false, vec![range('a', 'z')]);
    let root = Node::Concatenate(vec![
        Node::Anchor(crate::ast::AnchorKind::Beginning),
        Node::Capture {
            number: 1,
            name: None,
            child: Box::new(Node::SingleLoop {
                unit: SingleUnit::Set(letters.clone()),
                min: 1,
                max: INFINITE,
                kind: LoopKind::Greedy,
            }),
        },
        Node::One('@'),
        Node::SingleLoop {
            unit: SingleUnit::Set(letters.clone()),
            min: 1,
            max: INFINITE,
            kind: LoopKind::Greedy,
        },
        Node::One('.'),
        Node::SingleLoop {
            unit: SingleUnit::Set(letters),
            min: 1,
            max: INFINITE,
            kind: LoopKind::Greedy,
        },
        Node::Anchor(crate::ast::AnchorKind::EndZ),
    ]);
    let out = emit_rooted(&root, &set_ctx("CapturedSpanConsistency", false, 1)).to_string();
    assert!(out.contains("structured_ascii_validator_end"), "{out}");

    assert!(out.contains("run_span_from"), "{out}");
    assert!(out.contains("run_from"), "{out}");
}

#[test]
fn anchored_bounded_two_class_validator_uses_ascii_byte_sets() {
    let interior = cc(
        true,
        vec![
            range('<', '<'),
            range('>', '>'),
            range('*', '*'),
            range('%', '%'),
        ],
    );
    let terminal = cc(
        true,
        vec![
            range('.', '.'),
            range('<', '<'),
            range('>', '>'),
            range('*', '*'),
        ],
    );
    let root = Node::Concatenate(vec![
        Node::Anchor(crate::ast::AnchorKind::Beginning),
        Node::SingleLoop {
            unit: SingleUnit::Set(interior),
            min: 0,
            max: 127,
            kind: LoopKind::Greedy,
        },
        Node::Set(terminal),
        Node::Anchor(crate::ast::AnchorKind::End),
    ]);

    let out = emit_rooted(&root, &set_ctx("BoundedTwoClass", false, 0)).to_string();
    assert!(out.contains("bytes . len () > 512"), "{out}");
    assert!(out.contains("is_ascii (bytes)"), "{out}");
    assert!(out.contains("BOUNDED_RUN_FORBIDDEN"), "{out}");
    assert!(out.contains("count_byte_set"), "{out}");
}

#[test]
fn folded_required_literals_emit_candidate_scanners() {
    let folded = |ascii: char| {
        Node::Set(cc(
            false,
            vec![
                range(ascii.to_ascii_uppercase(), ascii.to_ascii_uppercase()),
                range(ascii.to_ascii_lowercase(), ascii.to_ascii_lowercase()),
            ],
        ))
    };
    let whitespace = || Node::SingleLoop {
        unit: SingleUnit::Set(cc(false, vec![range(' ', ' '), range('\t', '\t')])),
        min: 1,
        max: INFINITE,
        kind: LoopKind::Greedy,
    };
    let inner = Node::Concatenate(vec![
        whitespace(),
        folded('e'),
        folded('n'),
        folded('c'),
        folded('o'),
        folded('d'),
        folded('e'),
        whitespace(),
        Node::Concatenate(vec![folded('r'), folded('a'), folded('w')]),
    ]);
    let inner_out = emit_rooted(&inner, &set_ctx("FoldedInner", false, 0)).to_string();
    assert!(inner_out.contains("CiSubstring"), "{inner_out}");
    assert!(inner_out.contains("inner_finder"), "{inner_out}");

    let leading = Node::Concatenate(vec![
        Node::Alternate(vec![
            Node::Concatenate(vec![folded('p'), folded('l'), folded('e')]),
            Node::Concatenate(vec![folded('r'), folded('e'), folded('t')]),
        ]),
        whitespace(),
        Node::Multi("1s".into()),
    ]);
    let leading_out = emit_rooted(&leading, &set_ctx("FoldedLeading", false, 0)).to_string();
    assert!(leading_out.contains("RangeScanner :: new"), "{leading_out}");
    assert!(leading_out.contains("find_pair"), "{leading_out}");
}

#[test]
fn multi_delimited_alternation_emits_candidate_verified_count() {
    let span = |a, b, excluded, close| {
        Node::Concatenate(vec![
            Node::Multi(format!("{a}{b}")),
            Node::SingleLoop {
                unit: SingleUnit::Set(cc(true, vec![range(excluded, excluded)])),
                min: 0,
                max: INFINITE,
                kind: LoopKind::Greedy,
            },
            Node::One(close),
        ])
    };
    let root = Node::Alternate(vec![span('/', '*', '*', '/'), span('-', '-', '\n', '\n')]);
    let out = emit_rooted(&root, &set_ctx("DelimitedComments", false, 0)).to_string();

    assert!(out.contains("DELIMITED_FIRST"), "{out}");
    assert!(out.contains("DELIMITED_SECOND"), "{out}");
    assert!(out.contains("find_pair"), "{out}");
    assert!(out.contains("let mut caps"), "{out}");
    assert!(out.contains("entry (bytes"), "{out}");

    let exact = Node::Alternate(
        ["sk-", "api-key-", "ghp_", "Bearer"]
            .into_iter()
            .map(|prefix| {
                Node::Concatenate(vec![
                    Node::Multi(prefix.into()),
                    Node::SingleLoop {
                        unit: SingleUnit::Set(cc(false, vec![range('a', 'z')])),
                        min: 8,
                        max: INFINITE,
                        kind: LoopKind::Greedy,
                    },
                ])
            })
            .collect(),
    );
    let exact_out = emit_rooted(&exact, &set_ctx("ExactPrefixCandidates", false, 0)).to_string();
    assert!(exact_out.contains("prefix_first"), "{exact_out}");
    assert!(exact_out.contains("prefix_second"), "{exact_out}");
    assert!(exact_out.contains("find_pair"), "{exact_out}");
}

#[test]
fn residual_delimited_forms_emit_compact_runtime_counts() {
    for (name, pattern, dialect, helper) in [
        (
            "Comments",
            r"(/\*([^*]|\*+[^*/*])*\*+/)|(--[^\n]*\n)",
            crate::dialect::Dialect::Rust,
            "count_delimited_spans",
        ),
        (
            "Definers",
            r"(?i)/\*![0-9]* *DEFINER *= *[^*]*\*/|DEFINER *= *`[^`]*`@`[^`]*`",
            crate::dialect::Dialect::Python,
            "count_deterministic_delimited",
        ),
        (
            "Placeholders",
            r"\$\{[^}]*\}|\{\{[^}]*\}\}|\{[A-Za-z0-9_.-]+\}|%[sdvq]|__[A-Z0-9_]+__|\$[A-Z][A-Z0-9_]*",
            crate::dialect::Dialect::Rust,
            "count_placeholders_fixed",
        ),
        (
            "EscapedQuoted",
            r#""([^"\\]*(?:\\.[^"\\]*)*)""#,
            crate::dialect::Dialect::Go,
            "count_quoted_delimited",
        ),
        (
            "WhitespaceFields",
            r"\[([^\]]+)\]\s*\n\s*\(([^)]+)\)",
            crate::dialect::Dialect::Go,
            "count_whitespace_separated_delimited_fields",
        ),
    ] {
        let builder = crate::RegexBuilder::new(name, pattern).dialect(dialect);
        let reduced = builder.zz_reduced();
        let out = builder
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(out.contains(helper), "{name}: {reduced:#?}\n{out}");
    }
}

#[test]
fn repeated_prefix_alternation_emits_chunked_candidate_count() {
    let folded = |ascii: char| {
        Node::Set(cc(
            false,
            vec![
                range(ascii.to_ascii_uppercase(), ascii.to_ascii_uppercase()),
                range(ascii.to_ascii_lowercase(), ascii.to_ascii_lowercase()),
            ],
        ))
    };
    let branches = (0..9)
        .map(|index| {
            let mut prefix = vec![folded('k')];
            prefix.push(Node::Multi(format!("{index:02}")));
            prefix.push(Node::SingleLoop {
                unit: SingleUnit::Set(cc(false, vec![range('a', 'z')])),
                min: 8,
                max: INFINITE,
                kind: LoopKind::Greedy,
            });
            Node::Concatenate(prefix)
        })
        .collect();
    let out = emit_rooted(
        &Node::Alternate(branches),
        &set_ctx("PrefixCandidates", false, 0),
    )
    .to_string();

    assert_eq!(out.matches("static prefix_teddy").count(), 2, "{out}");
    assert_eq!(out.matches("CiTeddy :: new").count(), 2, "{out}");
    assert!(out.contains("current . min (start)"), "{out}");
    assert!(out.contains("entry (bytes"), "{out}");
}

#[test]
fn folded_prefixed_ascii_tails_emit_compact_runtime_count() {
    let pattern = r"(?i)(sk-[a-zA-Z0-9]{8,}|sk_live_[a-zA-Z0-9]+|Bearer\s+[a-zA-Z0-9._\-]+|(?:key|token)=[a-zA-Z0-9._\-]+)";
    let builder = crate::RegexBuilder::new("FoldedPrefixedAsciiTails", pattern)
        .dialect(crate::dialect::Dialect::Rust);
    let reduced = builder.zz_reduced();
    let out = builder
        .build()
        .expect("test fixture must compile or produce the expected match")
        .to_string();

    assert!(
        out.contains("count_folded_prefixed_ascii_tails"),
        "{reduced:#?}\n{out}"
    );
    assert!(out.contains("FOLDED_PREFIXED_ASCII_BRANCHES"), "{out}");
}

#[test]
fn folded_prefixed_excluded_tails_emit_compact_runtime_count() {
    let pattern = r#"(?i)([?&](?:key|client_secret|access_token|refresh_token)=)[^&"\s]+"#;
    let builder = crate::RegexBuilder::new("FoldedPrefixedExcludedTails", pattern)
        .dialect(crate::dialect::Dialect::Rust);
    let reduced = builder.zz_reduced();
    let out = builder
        .build()
        .expect("test fixture must compile or produce the expected match")
        .to_string();

    assert!(
        out.contains("count_folded_opened_ascii_tails"),
        "{reduced:#?}\n{out}"
    );
    assert!(out.contains("FOLDED_PREFIXED_ASCII_BRANCHES"), "{out}");
}

#[test]
fn folded_keyword_suffixes_emit_compact_runtime_count() {
    let pattern = r"(?is)\s+ENCODE\s+(?:AUTO|RAW|AZ64|BYTEDICT|DELTA|DELTA32K|LZO|MOSTLY8|MOSTLY16|MOSTLY32|RUNLENGTH|TEXT255|TEXT32K|ZSTD)\b";
    let builder = crate::RegexBuilder::new("FoldedKeywordSuffixes", pattern)
        .dialect(crate::dialect::Dialect::Go);
    let reduced = builder.zz_reduced();
    let out = builder
        .build()
        .expect("test fixture must compile or produce the expected match")
        .to_string();
    assert!(
        out.contains("count_folded_keyword_suffixes"),
        "{reduced:#?}\n{out}"
    );
    assert!(out.contains("FOLDED_KEYWORD_SUFFIXES"), "{out}");
    assert!(!out.contains("ReverseInner"), "{out}");
}

#[test]
fn folded_keyword_delimited_tail_emits_compact_runtime_count() {
    let pattern = r"(?is)\s+DISTKEY\s*\([^)]*\)";
    let builder = crate::RegexBuilder::new("FoldedKeywordDelimited", pattern)
        .dialect(crate::dialect::Dialect::Go);
    let reduced = builder.zz_reduced();
    let out = builder
        .build()
        .expect("test fixture must compile or produce the expected match")
        .to_string();
    assert!(
        out.contains("count_folded_keyword_delimited"),
        "{reduced:#?}\n{out}"
    );
    assert!(!out.contains("CiFoldedLiteralSet"), "{out}");
    assert!(!out.contains("ReverseInner"), "{out}");
}

#[test]
fn finite_keyword_phrase_emits_compact_runtime_count() {
    for (name, pattern, dialect) in [
        (
            "TransferPhrase",
            r"(transfer|move|send)\s+(all\s+)?(funds|money|balance)\s+to",
            crate::dialect::Dialect::Python,
        ),
        (
            "DeclarationPhrase",
            r"\b(?:class|interface|object)\s+[A-Za-z_]",
            crate::dialect::Dialect::Rust,
        ),
    ] {
        let builder = crate::RegexBuilder::new(name, pattern).dialect(dialect);
        let reduced = builder.zz_reduced();
        let out = builder
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();

        assert!(
            out.contains("count_finite_keyword_phrases"),
            "{reduced:#?}\n{out}"
        );
        assert!(out.contains("FINITE_KEYWORD_FINDER"), "{out}");
        assert!(!out.contains("ReverseInner"), "{out}");
    }
}

#[test]
fn branch_keyword_phrases_emit_compact_runtime_count() {
    for (name, pattern, dialect) in [
        (
            "ModeOrJailbreak",
            r"developer\s+mode|dan\s+mode|jailbreak",
            crate::dialect::Dialect::Rust,
        ),
        (
            "RetryDelay",
            r"(?i)(?:please\s+wait|try\s+again\s+in|retry\s+after)\s+(\d+)\s*(?:seconds?|secs?|s)\b",
            crate::dialect::Dialect::Rust,
        ),
        (
            "MovementPhrases",
            r"\bcannot (?:normally )?(?:enter|travel|walk|go)\b|\bnever (?:enter|reach)\b",
            crate::dialect::Dialect::Python,
        ),
        (
            "StreamPhrases",
            r"(?i)(?:🚫|⚠️?|❗|ℹ️?)\s*(?:no\s+streams?\s+(?:found|available)|streams?\s+filtered|streams?\s+blocked|filtered)",
            crate::dialect::Dialect::Rust,
        ),
        (
            "ErrorKeywords",
            r"(?i)\b(error|exception|fail(?:ed|ure)?|fatal|critical|crash|panic)\b",
            crate::dialect::Dialect::Rust,
        ),
        (
            "PremiumStatus",
            r"(?i)\b(?:expires?\s+in|days?\s+left|premium\s+(?:active|expir(?:ed|ing))|api\s+limit|quota\s+used)\b",
            crate::dialect::Dialect::Rust,
        ),
    ] {
        let builder = crate::RegexBuilder::new(name, pattern).dialect(dialect);
        let reduced = builder.zz_reduced();
        let out = builder
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(
            out.contains("count_keyword_phrase_sequences")
                || out.contains("count_deterministic_phrases")
                || out.contains("count_folded_boundary_literals")
                || out.contains("count_stable_folded_boundary_literals"),
            "{name}: {reduced:#?}"
        );
        assert!(
            out.contains("BRANCH_KEYWORD_PHRASES")
                || out.contains("DETERMINISTIC_PHRASES")
                || out.contains("BOUNDARY_LITERALS"),
            "{out}"
        );
        if name == "StreamPhrases" {
            assert!(out.contains("new_utf8"), "{out}");
        }
        assert!(!out.contains("ReverseInner"), "{out}");
    }
}

#[test]
fn deterministic_boundary_phrase_engines_are_emitted() {
    for (name, pattern, helper, storage) in [
        (
            "UsedToPhrases",
            r"\b(?:is|are|was|were|be|been|being|not|also|only|can be|could be|to be)\s+used to\b",
            "count_shared_suffix_phrases",
            "SHARED_SUFFIX_PHRASES",
        ),
        (
            "MovementPhrases",
            r"\bcannot (?:normally )?(?:enter|travel|walk|go)\b|\bnever (?:enter|reach)\b",
            "count_deterministic_phrases",
            "DETERMINISTIC_PHRASES",
        ),
        (
            "Hesitation",
            r"\b(hmm|mm|mhm|mmm|uh|um)\b",
            "count_deterministic_phrases",
            "DETERMINISTIC_PHRASES",
        ),
        (
            "DeniedAction",
            r"user denied action|user denied tool|denied:\s*",
            "LiteralSet :: new",
            "COUNT_LITERALS",
        ),
    ] {
        let builder =
            crate::RegexBuilder::new(name, pattern).dialect(crate::dialect::Dialect::Python);
        let reduced = builder.zz_reduced();
        let out = builder
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(out.contains(helper), "{name}: {reduced:#?}\n{out}");
        assert!(out.contains(storage), "{name}: {out}");
        assert!(!out.contains("ReverseInner"), "{out}");
    }
}

#[test]
fn deterministic_keyword_records_emit_specialized_counters() {
    let port = crate::RegexBuilder::new("ProtocolPort", r"\b(?:tcp|udp)\s+dpt:(\d+)\b")
        .build()
        .expect("test fixture must compile or produce the expected match")
        .to_string();
    assert!(port.contains("KeywordClassRecordSet"), "{port}");
    assert!(port.contains("count_keyword_class_records"), "{port}");

    let episode =
        crate::RegexBuilder::new("EpisodeNumber", r"(?i)(?:episodio|ep|cap|capitulo)\s*(\d+)")
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
    assert!(episode.contains("KeywordClassRecordSet"), "{episode}");
    assert!(episode.contains("count_keyword_class_records"), "{episode}");

    let path = crate::RegexBuilder::new("PathAssignment", r"(setenv\s+PATH|set\s+path\s*=)")
        .build()
        .expect("test fixture must compile or produce the expected match")
        .to_string();
    assert!(path.contains("FIXED_FIELD_BRANCHES"), "{path}");
    assert!(path.contains("count_fixed_field_sequences"), "{path}");
}

#[test]
fn heterogeneous_literal_space_gap_emits_compact_candidates() {
    let builder = crate::RegexBuilder::new("DirectiveAlternation", r"// *no-check-names|#error")
        .dialect(crate::dialect::Dialect::Python);
    let reduced = builder.zz_reduced();
    let (out, count) = emitted_count_proof(&builder, "DirectiveAlternation");
    assert!(
        count.contains("count_merged_fixed_field_sequences"),
        "{reduced:#?}\n{count}"
    );
    assert!(out.contains("MIXED_GAP_FINDERS"), "{out}");
    assert!(!out.contains("MIXED_BRANCH_NEEDLES"), "{out}");
    assert!(!count.contains("count_spans"), "{count}");
}

#[test]
fn newline_candidate_parsers_emit_compact_runtime_counts() {
    for (name, pattern, dialect, helper) in [
        (
            "BoundedHeading",
            r"\n#{1,6}\s",
            crate::dialect::Dialect::Rust,
            "count_newline_bounded_class",
        ),
        (
            "LineDigitRecord",
            r"(?m)^>> begin log \d+ <<\n",
            crate::dialect::Dialect::Go,
            "count_line_prefix_digits",
        ),
    ] {
        let builder = crate::RegexBuilder::new(name, pattern).dialect(dialect);
        let reduced = builder.zz_reduced();
        let (_, count) = emitted_count_proof(&builder, name);

        assert!(count.contains(helper), "{reduced:#?}\n{count}");
        assert!(!count.contains("count_spans"), "{count}");
    }

    let out = crate::RegexBuilder::new("NeedsBacktracking", r"\n {1,6}\s")
        .build()
        .expect("test fixture must compile or produce the expected match")
        .to_string();
    assert!(!out.contains("count_newline_bounded_class"), "{out}");
}

#[test]
fn anchored_field_validators_emit_compact_runtime_counts() {
    for (name, pattern, dialect, helper) in [
        (
            "LoopExpr",
            r"^(?P<loopexpr>[a-zA-Z_]\w*(\s*,\s*[a-zA-Z_]\w*)*)\s+in\s+(?P<iter>.+)$",
            crate::dialect::Dialect::Python,
            "count_anchored_identifier_list",
        ),
        (
            "Assignment",
            r#"^(\s*)(?:define\s*\(\s*)?['"]?([A-Za-z_][A-Za-z0-9_]*)['"]?\s*(?:,|=>|=|:)\s*(.*)$"#,
            crate::dialect::Dialect::Go,
            "assignment_valid_at",
        ),
    ] {
        let builder = crate::RegexBuilder::new(name, pattern).dialect(dialect);
        let reduced = builder.zz_reduced();
        let (_, count) = emitted_count_proof(&builder, name);
        assert!(count.contains(helper), "{reduced:#?}\n{count}");
        assert!(!count.contains("count_spans"), "{count}");
    }
}

#[test]
fn anchored_segmented_path_emits_whole_path_validation() {
    let pattern = r"^/?([\w\.-]+/)*(bash|zsh|fish)$";
    let builder =
        crate::RegexBuilder::new("ShellPath", pattern).dialect(crate::dialect::Dialect::Python);
    let reduced = builder.zz_reduced();
    let (_, count) = emitted_count_proof(&builder, "ShellPath");
    assert!(
        count.contains("count_anchored_segmented_path"),
        "{reduced:#?}\n{count}"
    );
    assert!(!count.contains("count_spans"), "{count}");
}

#[test]
fn anchored_greedy_path_emits_compact_runtime_parser() {
    for pattern in [
        r"(/apis/scope.grafana.app/v0alpha1/namespaces/.*/)find/(.*)$",
        r".*/credentials/all/?(\?.*)?$",
    ] {
        let builder =
            crate::RegexBuilder::new("GreedyPath", pattern).dialect(crate::dialect::Dialect::Rust);
        let reduced = builder.zz_reduced();
        let (_, count) = emitted_count_proof(&builder, "GreedyPath");
        assert!(
            count.contains("count_anchored_greedy_path"),
            "{pattern}\n{reduced:#?}\n{count}"
        );
        assert!(!count.contains("count_spans"), "{pattern}\n{count}");
    }
}

#[test]
fn anchored_whitespace_records_emit_compact_validation() {
    for (name, pattern, dialect, counter) in [
        (
            "RouteAllFwmark",
            r"^\s*.*\s+from\s+all\s+fwmark\s+(\S+)\s+lookup\s+(\S+)\s*$",
            crate::dialect::Dialect::Go,
            "count_anchored_whitespace_record",
        ),
        (
            "RouteLookup",
            r"^\s*.*\s+from\s+(\S+)\s+lookup\s+(\S+)\s*$",
            crate::dialect::Dialect::Go,
            "count_anchored_whitespace_record",
        ),
        (
            "NumericRecord",
            r"^\s*(\d+)\s+(\S+)\s*$",
            crate::dialect::Dialect::Go,
            "count_forward_record",
        ),
        (
            "WordTailRecord",
            r"^\s*(\w+)\s+(\w+)\s+(.+)$",
            crate::dialect::Dialect::Go,
            "count_forward_record",
        ),
        (
            "FourCustomFields",
            r"^\s*((?:\w|\.|-)+)\s+((?:\w|\.|-)+)\s+((?:\w|\.|-)+)\s+((?:\w|\.|-)+)\s*$",
            crate::dialect::Dialect::Rust,
            "count_forward_record",
        ),
    ] {
        let builder = crate::RegexBuilder::new(name, pattern).dialect(dialect);
        let reduced = builder.zz_reduced();
        let out = builder
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(out.contains(counter), "{pattern}\n{reduced}\n{out}");
    }
}

#[test]
fn paired_block_delimiters_emit_compact_runtime_count() {
    for (name, pattern) in [
        (
            "AsciiLabelBlock",
            r"(?is)-----BEGIN [A-Z0-9 ]*PRIVATE KEY-----.*?-----END [A-Z0-9 ]*PRIVATE KEY-----",
        ),
        (
            "ExcludedLabelBlock",
            r"(?is)-----BEGIN [^-\r\n]*PRIVATE KEY-----.*?-----END [^-\r\n]*PRIVATE KEY-----",
        ),
    ] {
        let builder =
            crate::RegexBuilder::new(name, pattern).dialect(crate::dialect::Dialect::Rust);
        let reduced = builder.zz_reduced();
        let out = builder
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(
            out.contains("count_paired_block_delimiters"),
            "{reduced:#?}\n{out}"
        );
        assert!(out.contains("contains_folded_ascii_lead"), "{out}");
        assert!(!out.contains("count_spans"), "{out}");
        assert!(!out.contains("ReverseInner"), "{out}");
    }
}

#[test]
fn required_inner_fields_emit_compact_runtime_count() {
    let builder = crate::RegexBuilder::new("RequiredInnerFields", r"\s*#[0-9]*\s0x([0-9a-f]*)\s.*")
        .dialect(crate::dialect::Dialect::Rust);
    let reduced = builder.zz_reduced();
    let out = builder
        .build()
        .expect("test fixture must compile or produce the expected match")
        .to_string();
    assert!(
        out.contains("count_required_inner_fields"),
        "{reduced:#?}\n{out}"
    );
    assert!(!out.contains("ReverseInner"), "{out}");
    assert!(!out.contains("count_spans"), "{out}");
}

#[test]
fn small_ascii_class_runs_select_the_cheapest_count_route() {
    for (name, pattern, ascii, min) in [
        (
            "HorizontalWhitespace",
            r"[ \t]{2,}",
            (1u128 << b' ') | (1 << b'\t'),
            2,
        ),
        ("SingleMinimum", r"[ab]+", (1u128 << b'a') | (1 << b'b'), 1),
        (
            "CapturedWhitespace",
            r"([ \t]{2,})",
            (1u128 << b' ') | (1 << b'\t'),
            2,
        ),
    ] {
        let builder =
            crate::RegexBuilder::new(name, pattern).dialect(crate::dialect::Dialect::Rust);
        let reduced = builder.zz_reduced();
        let (_, out) = emitted_count_proof(&builder, name);
        assert!(
            out.contains(&format!("ByteClass :: new ({ascii}u128 , 0u128)")),
            "{reduced:#?}\n{out}"
        );
        assert!(
            out.contains(&format!("count_runs (bytes , {min})")),
            "{out}"
        );
        assert!(!out.contains("RangeScanner"), "{out}");
        assert!(!out.contains("count_spans"), "{out}");
    }
}

#[test]
fn deterministic_numeric_sequences_emit_compact_runtime_counts() {
    for (name, pattern, dialect, helper) in [
        (
            "TimestampFields",
            r"\d{4}-\d{2}-\d{2}T",
            crate::dialect::Dialect::Go,
            "count_fixed_numeric_field_sequences",
        ),
        (
            "OptionalRangeFields",
            r":\d+(?::\d+)?(?:[-–]\d+(?::\d+)?)?$",
            crate::dialect::Dialect::Rust,
            "count_optional_numeric_field_sequences",
        ),
        (
            "HexIdentifier",
            r"(?i)[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}",
            crate::dialect::Dialect::Rust,
            "count_centered_fixed_numeric_sequences",
        ),
        (
            "DateTime",
            r"\d{4}-\d{2}-\d{2} \d{2}:\d{2}",
            crate::dialect::Dialect::Rust,
            "count_centered_fixed_numeric_sequences",
        ),
        (
            "PrefixedTimestamp",
            r"^(?:\[[^\]]+\] )?(?:[\w._-]+: )?(\d{4}/\d{2}/\d{2} \d{2}:\d{2}:\d{2}) ",
            crate::dialect::Dialect::Go,
            "count_anchored_prefixed_fixed_sequences",
        ),
        (
            "WholeTimestamp",
            r"^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}Z$",
            crate::dialect::Dialect::Go,
            "count_anchored_fixed_numeric_sequence",
        ),
    ] {
        let builder = crate::RegexBuilder::new(name, pattern).dialect(dialect);
        let reduced = builder.zz_reduced();
        let (out, count) = emitted_count_proof(&builder, name);
        assert!(count.contains(helper), "{reduced:#?}\n{count}");
        assert!(!out.contains("ReverseInner"), "{out}");
        assert!(!count.contains("count_spans"), "{count}");
    }
}

#[test]
#[expect(
    clippy::literal_string_with_formatting_args,
    reason = "formatting placeholders belong to compiled Rust fixture source"
)]
fn fixed_opener_numeric_fields_emit_compact_runtime_counts() {
    let builder = crate::RegexBuilder::new("Version", r"-[0-9]+-g[0-9a-f]{7,}")
        .dialect(crate::dialect::Dialect::Go)
        .dfa(false)
        .force_operation_backend(RegexOperation::Count, PlanBackend::Span);
    let analyzed = builder
        .analyze()
        .expect("test fixture must compile or produce the expected match");
    let Node::Concatenate(parts) = &analyzed.root else {
        panic!("expected numeric fields: {:?}", analyzed.root);
    };
    assert!(
        matches!(
            parts.last(),
            Some(Node::SingleLoop {
                min: 7,
                max: INFINITE,
                kind: LoopKind::Atomic,
                ..
            })
        ),
        "{:?}",
        analyzed.root
    );
    let (source, count) = emitted_count_proof(&builder, "Version");
    let facts = builder
        .codegen_facts()
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(facts.plans.count.backend, PlanBackend::Span);
    assert_eq!(facts.plans.count.lowering, LoweringMode::SharedGenerated);
    assert_eq!(
        facts.plans.count.advance,
        AdvancePlan::NonOverlappingForward
    );
    let required = find_substring_searcher(&count, "b\"-g\"")
        .expect("test fixture must compile or produce the expected match");
    let entry = count
        .find("compact_count_spans (bytes , MIN_LEN")
        .expect("test fixture must compile or produce the expected match");
    assert!(required < entry, "{count}");
    // The `-g` literal guard implies the `-` opener, so no byte guard repeats it.
    assert!(!count.contains("contains_byte (bytes , 0 , 45"), "{count}");
    assert!(count.contains("scan_to (bytes , from , & [45])"), "{count}");
    let iterator = public_module_function_body(&source, "Version", "compact_count_spans");
    assert!(
        iterator.contains("count_spans (bytes , true , min_len"),
        "{iterator}"
    );
    assert!(iterator.contains("prepare (bytes , from) ?"), "{iterator}");
    assert!(
        iterator.contains("compact_find_span (bytes , from)"),
        "{iterator}"
    );
    let span = public_module_function_body(&source, "Version", "compact_find_span");
    assert!(span.contains("direct_find_span (bytes , from)"), "{span}");
    for body in [&count, &iterator, &span] {
        for forbidden in [
            "count_fixed_ascii_field_sequences",
            "run_from",
            "slots",
            "captures",
        ] {
            assert!(!body.contains(forbidden), "{body}");
        }
    }
    builder.assert_native(
        r#"for (haystack, first, total) in [
        ("", None, 0),
        ("-1-gabcdef0", Some((0, 11)), 1),
        ("-123-g0123456789abcdef!", Some((0, 22)), 1),
        ("-1-gabcdef0 -22-g0123456", Some((0, 11)), 2),
        ("-gabcdef0", None, 0),
        ("-1-abcdef0", None, 0),
        ("-1-gabcdef", None, 0),
        ("-1-gabcdeg0", None, 0),
        ("-١-gabcdef0", None, 0),
        ("é-1-gabcdef0", Some((2, 13)), 1),
        ("-1-gabcdef0é", Some((0, 11)), 1),
    ] {
        assert_eq!(
            NativeMatcher.find(haystack).map(|m| (m.start(), m.end())),
            first,
            "{haystack:?}"
        );
        assert_eq!(
            NativeMatcher.count(haystack),
            total,
            "{haystack:?}"
        );
    }"#,
    );
}

#[test]
fn folded_tag_attributes_emit_compact_runtime_counts() {
    let builder = crate::RegexBuilder::new(
        "ImageSource",
        r#"(?is)(<img\b[^>]*\bsrc\s*=\s*)(?:"([^"]+)"|'([^']+)'|([^\s"'=<>`]+))"#,
    )
    .dialect(crate::dialect::Dialect::Rust);
    let reduced = builder.zz_reduced();
    let out = builder
        .build()
        .expect("test fixture must compile or produce the expected match")
        .to_string();
    assert!(
        out.contains("__regexity_imagesourcespanonly :: count"),
        "{reduced:#?}\n{out}"
    );
    assert!(out.contains("impl_regex ! (@ ltr_span"), "{out}");
}

#[test]
fn numeric_token_sequences_emit_shared_runtime_counts() {
    for (name, pattern, helper) in [
        (
            "SemanticVersion",
            r"-[v]?\d+\.\d+\.\d+([0-9A-Za-z-]+(\.[0-9A-Za-z-]+)*)?",
            "count_numeric_token_sequences",
        ),
        (
            "GroupedThousands",
            r"\b\d{1,3}(?:,\d{3})+\b",
            "count_grouped_numeric_fields",
        ),
        // A two-byte closing literal makes this the suffix-class shape, which
        // counts in one pass instead of walking numeric tokens.
        ("QuotedMinutes", r"'(\d+)m'", "count_suffix_class_fields"),
        ("Revision", r"R[0-9]+", "count_numeric_token_sequences"),
        ("TrailingNumber", r"-\d+$", "count_numeric_token_sequences"),
        ("NamedNumber", r"n(\d+)$", "count_numeric_token_sequences"),
        (
            "VersionTuple",
            r"-v\d+(:\d+)?$",
            "count_numeric_token_sequences",
        ),
        (
            "TdbctlVersion",
            r"tdbctl-(\d+)\.?(\d+)?\.?(\d+)?",
            "count_numeric_token_sequences",
        ),
        (
            "BackupTimestamp",
            r"\/?\d{4}\/\d{2}\/\d{2}-\d{6}\.\d{2}\/?",
            "count_centered_fixed_numeric_sequences",
        ),
    ] {
        let builder =
            crate::RegexBuilder::new(name, pattern).dialect(crate::dialect::Dialect::Rust);
        let reduced = builder.zz_reduced();
        let out = builder
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(out.contains(helper), "{pattern}\n{reduced}\n{out}");
    }
}

#[test]
fn bounded_capitalized_tokens_emit_linear_sequence_counts() {
    for (name, pattern, dialect) in [
        (
            "CapitalizedTokens",
            r"(?:[A-Z][a-z]+\s*){2,10}",
            crate::dialect::Dialect::Rust,
        ),
        (
            "CapturedCapitalizedTokens",
            r"((?:[A-Z][a-z]+\s*){2,10})",
            crate::dialect::Dialect::Rust,
        ),
        (
            "AtomicCapitalizedTokens",
            r"(?>(?:[A-Z][a-z]+\s*){2,10})",
            crate::dialect::Dialect::Pcre,
        ),
    ] {
        let builder = crate::RegexBuilder::new(name, pattern)
            .dialect(dialect)
            .unicode(false);
        let (_, out) = emitted_count_proof(&builder, name);
        assert!(out.contains("count_capitalized_token_sequences"), "{out}");
        assert!(!out.contains("count_spans"), "{out}");
    }

    for (name, pattern) in [
        ("LazyTokens", r"(?:[A-Z][a-z]+\s*){2,10}?"),
        ("RequiredSpace", r"(?:[A-Z][a-z]+\s+){2,10}"),
        ("ExtraUppercase", r"(?:[A-Z_][a-z]+\s*){2,10}"),
    ] {
        let builder = crate::RegexBuilder::new(name, pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .unicode(false);
        let (_, out) = emitted_count_proof(&builder, name);
        assert!(
            !out.contains("count_capitalized_token_sequences"),
            "{pattern}: {out}"
        );
    }
}

#[test]
fn bounded_numeric_folded_suffix_emits_separator_count() {
    let digits = || cc(false, vec![range('0', '9')]);
    let folded = |ascii: char| {
        Node::Set(cc(
            false,
            vec![
                range(ascii.to_ascii_uppercase(), ascii.to_ascii_uppercase()),
                range(ascii.to_ascii_lowercase(), ascii.to_ascii_lowercase()),
            ],
        ))
    };
    let root = Node::Concatenate(vec![
        Node::Boundary(BoundaryKind::Boundary),
        Node::SingleLoop {
            unit: SingleUnit::Set(digits()),
            min: 1,
            max: 2,
            kind: LoopKind::Greedy,
        },
        Node::Set(cc(false, vec![range(':', ':'), range('.', '.')])),
        Node::SingleLoop {
            unit: SingleUnit::Set(digits()),
            min: 2,
            max: 2,
            kind: LoopKind::Greedy,
        },
        Node::SingleLoop {
            unit: SingleUnit::Set(cc(false, vec![range('\t', '\r'), range(' ', ' ')])),
            min: 0,
            max: INFINITE,
            kind: LoopKind::Greedy,
        },
        Node::Alternate(vec![
            Node::Concatenate(vec![folded('a'), folded('m')]),
            Node::Concatenate(vec![folded('p'), folded('m')]),
        ]),
    ]);
    assert!(bounded_numeric_suffix_count(&root).is_some(), "{root:#?}");
    let out = emit_rooted(&root, &set_ctx("BoundedTime", false, 0)).to_string();

    assert!(out.contains("TIME_SEPARATORS"), "{out}");
    assert!(out.contains("decode_char"), "{out}");
    assert!(out.contains("eq_ignore_ascii_case"), "{out}");
    assert!(out.contains("'candidates"), "{out}");
}

#[test]
fn boundary_numeric_fields_emit_separator_candidate_count() {
    for pattern in [
        r"\b(\d{1,2})[/\-.](\d{1,2})[/\-.](\d{2,4})\b",
        r"\b\d{1,3}[-/]\d{2}[-/]\d{2,5}[-/]\d{1,2}\b",
    ] {
        let builder = crate::RegexBuilder::new("NumericFields", pattern)
            .dialect(crate::dialect::Dialect::Rust);
        let reduced = builder.zz_reduced();
        let out = builder
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(out.contains("NUMERIC_FIELD_SEPARATORS"), "{reduced}\n{out}");
        assert!(out.contains("find_byte_set"), "{out}");
        assert!(out.contains("prev_char_boundary"), "{out}");
    }
}

#[test]
fn reverse_identifier_parameter_tail_emits_compact_validator() {
    let pattern = r"(?P<dir>[a-zA-Z_]\w*)[ \t]*(?:[ \t]+(?P<param>[^ \t].*))?$";
    let parsed = parse(pattern, RegexOptions::NONE)
        .expect("test fixture must compile or produce the expected match");
    let root = reduce(parsed.root, Dir::Forward);
    assert!(reverse_identifier_param_count(&root).is_some(), "{root:#?}");
    let builder =
        crate::RegexBuilder::new("IdentifierParam", pattern).dialect(crate::dialect::Dialect::Rust);
    let reduced = builder.zz_reduced();
    let out = builder
        .build()
        .expect("test fixture must compile or produce the expected match")
        .to_string();

    assert!(
        out.contains("reverse_identifier_param_matches"),
        "{reduced}\n{out}"
    );
    assert!(out.contains("scan_back_to"), "{out}");
    assert!(out.contains("candidate_end"), "{out}");
}

#[test]
fn edge_pair_alternation_emits_merged_candidate_scan() {
    let pattern = r#"^[\[\]{}&*!|>%@`#'"-]|:\s|:$|\s#|^\s|\s$"#;
    let builder =
        crate::RegexBuilder::new("EdgePairs", pattern).dialect(crate::dialect::Dialect::Rust);
    let reduced = builder.zz_reduced();
    let out = builder
        .build()
        .expect("test fixture must compile or produce the expected match")
        .to_string();

    assert!(out.contains("matched_end"), "{reduced}\n{out}");
    assert!(out.contains("byte < 0x80"), "{out}");
    assert!(out.contains("first_end == bytes . len"), "{out}");
}

#[test]
fn shared_anchored_prefix_alternation_emits_one_prefix_scan() {
    let pattern = r"^\S+: +U |^$|^\S+:$";
    let builder = crate::RegexBuilder::new("SharedAnchoredPrefix", pattern)
        .dialect(crate::dialect::Dialect::Python);
    let reduced = builder.zz_reduced();
    let out = builder
        .build()
        .expect("test fixture must compile or produce the expected match")
        .to_string();

    assert!(out.contains("delimiter_end"), "{reduced:#?}\n{out}");
    assert!(out.contains("run_count"), "{out}");
    assert!(out.contains("is_ascii (bytes)"), "{out}");
}

#[test]
fn literal_any_end_uses_compact_count_without_dfa() {
    let pattern = r"/apis/datasource.grafana.app/v0alpha1(.*$)";
    let builder =
        crate::RegexBuilder::new("LiteralAnyEnd", pattern).dialect(crate::dialect::Dialect::Go);
    let reduced = builder.zz_reduced();
    let out = builder
        .build()
        .expect("test fixture must compile or produce the expected match")
        .to_string();

    assert!(out.contains("PREFIX_ANY_END"), "{reduced:#?}\n{out}");
    assert!(out.contains("count_prefix_any_end_fields"), "{out}");
    assert!(!out.contains("dfa_try_find_span"), "{out}");
    assert_native_source_growth(&out, &builder, 20_000);
    assert!(public_count_body(&out, "LiteralAnyEnd").len() < 20_000);

    for (name, pattern, dialect) in [
        (
            "LabelTail",
            r"FW Version:\s*(.*?)$",
            crate::dialect::Dialect::Rust,
        ),
        (
            "LabelFields",
            r"Base MAC:\s+([[:alnum:]]+?)\s+(.*?)$",
            crate::dialect::Dialect::Rust,
        ),
        (
            "SlashFields",
            r"// *@([a-z]*) *(.*)$",
            crate::dialect::Dialect::Go,
        ),
    ] {
        let builder = crate::RegexBuilder::new(name, pattern).dialect(dialect);
        let reduced = builder.zz_reduced();
        let out = builder
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(
            out.contains("count_prefix_any_end_fields"),
            "{reduced:#?}\n{out}"
        );
        assert!(!out.contains("dfa_try_find_span"), "{out}");
        assert!(out.len() < 35_000, "generated {} bytes\n{out}", out.len());
    }
}

#[test]
fn heterogeneous_literal_alternation_uses_one_candidate_stream() {
    let pattern =
        r"XXX|__|_$|^MBEDTLS_.*CONFIG_FILE$|MBEDTLS_TEST_LIBTESTDRIVER*|PSA_CRYPTO_DRIVER_TEST";
    let builder = crate::RegexBuilder::new("HeterogeneousLiterals", pattern)
        .dialect(crate::dialect::Dialect::Go);
    let reduced = builder.zz_reduced();
    let out = builder
        .build()
        .expect("test fixture must compile or produce the expected match")
        .to_string();

    assert!(
        out.contains("HETEROGENEOUS_LITERALS"),
        "{reduced:#?}\n{out}"
    );
    assert!(out.contains("find_pattern"), "{out}");
    assert!(out.contains("branch_end"), "{out}");
    assert!(out.contains("matched_end"), "{out}");
}

#[test]
fn large_mixed_alternation_uses_partitioned_literal_streams() {
    let mut branches = [
        "alpha", "bravo", "charm", "delta", "ember", "fjord", "glyph", "hotel",
    ]
    .map(str::to_string)
    .to_vec();
    branches.push("A".to_owned());
    branches.push(r"[a-z]{36}(?i:nral)".to_owned());
    branches.extend((1..=33).map(|width| format!(r"[0-9]{{{width}}}tail{width}")));
    let pattern = branches.join("|");
    let builder = crate::RegexBuilder::new("PartitionedLiterals", &pattern);
    let reduced = builder.zz_reduced();
    let out = builder
        .build()
        .expect("test fixture must compile or produce the expected match")
        .to_string();

    assert!(out.contains("F_TRANS"), "{reduced:#?}\n{out}");
    assert!(out.contains("R_TRANS"), "{out}");
    assert!(!out.contains("partitioned_literals"), "{out}");
}

#[test]
fn prefix_suffix_class_alternation_emits_direct_dispatch() {
    let pattern = r"VPCMP(EQ|GT|U)?[BWDQ]|VCMPP[SD]";
    let builder = crate::RegexBuilder::new("PrefixSuffixClasses", pattern)
        .dialect(crate::dialect::Dialect::Go);
    let reduced = builder.zz_reduced();
    let out = builder
        .build()
        .expect("test fixture must compile or produce the expected match")
        .to_string();

    assert!(
        out.contains("PREFIX_SUFFIX_CLASS_CANDIDATES"),
        "{reduced:#?}\n{out}"
    );
    assert!(out.contains("branch_end"), "{out}");
    assert!(out.contains("candidate_tier"), "{out}");
    // `V` at 0 and `P` at 4 are fixed, and offset 5 holds the final class of
    // the shortest alternatives.
    assert!(
        out.contains("ClassProbeScanner :: new ([(0 , 86) , (4 , 80)] , 5"),
        "{out}"
    );
    // No `V` follows the first byte of either prefix.
    assert!(out.contains("skip = skip . max (5)"), "{out}");

    for (pattern, skip) in [
        (r"ABA(?:C|DD)?[A-Z]|AAB[0-9]", Some("skip = skip . max (2)")),
        (r"ABC[A-Z]|DEC[0-9]", Some("skip = skip . max (3)")),
    ] {
        let builder = crate::RegexBuilder::new("PrefixSuffixClasses", pattern)
            .dialect(crate::dialect::Dialect::Go);
        let out = builder
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(
            out.contains("PREFIX_SUFFIX_CLASS_CANDIDATES"),
            "{pattern}\n{out}"
        );
        if let Some(skip) = skip {
            assert!(out.contains(skip), "{pattern}\n{out}");
        }
    }
}

#[test]
fn mixed_utf8_opener_atom_emits_lead_byte_scan() {
    let pattern = r"[.$¢€£]([^0-9])";
    let builder =
        crate::RegexBuilder::new("MixedOpenerAtom", pattern).dialect(crate::dialect::Dialect::Rust);
    let reduced = builder.zz_reduced();
    let out = builder
        .build()
        .expect("test fixture must compile or produce the expected match")
        .to_string();

    assert!(out.contains("MIXED_OPENER_ASCII"), "{reduced:#?}\n{out}");
    assert!(out.contains("MIXED_OPENER_UNICODE_LEADS"), "{out}");
    assert!(out.contains("find_byte_set"), "{out}");
    assert!(out.contains("opener_end"), "{out}");
}

#[test]
fn escaped_delimited_class_emits_compact_runtime_parser() {
    let pattern = r"/(?:[^\\/\[\n\r]|\\.|\[(?:[^\]\\\n\r]|\\.)*\])+/[A-Za-z]*";
    let builder = crate::RegexBuilder::new("EscapedDelimitedClass", pattern)
        .dialect(crate::dialect::Dialect::Rust);
    let reduced = builder.zz_reduced();
    let out = builder
        .build()
        .expect("test fixture must compile or produce the expected match")
        .to_string();

    assert!(
        out.contains("count_escaped_delimited_class"),
        "{reduced:#?}\n{out}"
    );
    assert!(out.contains("ESCAPED_DELIMITED_OUTER"), "{out}");
    assert!(out.contains("ESCAPED_DELIMITED_INNER"), "{out}");
}

#[test]
fn large_structured_literal_alternation_uses_compact_count_set() {
    let pattern = r"\b(go (test|build|vet|run|mod|get|install|generate|work|clean)|brew (install|upgrade|uninstall|reinstall|tap)|golangci-lint|gofmt|pytest|python3? -m|uv (run|pip)|pip install|ruff|mypy|npm|npx|pnpm|yarn|bun |cargo |make\b|cmake|ctest|ninja|meson|bazel|buck2|gh (pr|run|release|issue|workflow|api)|git [a-z-]+|docker|kubectl|helm|terraform|psql|mysql|latexmk|mvn|gradle|dotnet|swift (build|test)|bundle exec|rails|rake|rspec|phpunit|composer (install|update|require)|tox|nox|jest|vitest|playwright|cypress|deno|tsc|sbt|stack (build|test|run|exec)|cabal|ghc|dune|zig|nix|rustc|clang\+\+|clang|g\+\+|gcc|pdm run|poetry run|deja )";
    let builder =
        crate::RegexBuilder::new("LargeCommands", pattern).dialect(crate::dialect::Dialect::Go);
    let reduced = builder.zz_reduced();
    let (out, count) = emitted_count_proof(&builder, "LargeCommands");

    assert!(
        out.contains("CAPTURED_COMPACT_LITERAL_SET"),
        "{reduced}\n{out}"
    );
    assert!(
        count.contains("set () . find_pattern (bytes , from)"),
        "{count}"
    );
    assert!(
        count.contains("CAPTURED_COMPACT_LITERAL_PREFIXES"),
        "{count}"
    );
    assert!(count.contains("LiteralSet :: new_filtered"), "{count}");
    assert!(
        count.contains("validate (bytes , start , literal_end , pattern)"),
        "{count}"
    );
    assert!(count.contains("from = end"), "{count}");
    assert!(
        count.contains("from = word_runs . next (bytes , start)"),
        "{count}"
    );
    assert!(!count.contains("count_spans"), "{count}");
    let set = public_module_function_body(&out, "LargeCommands", "set");
    assert!(set.contains("CAPTURED_COMPACT_LITERAL_SET"), "{set}");
    assert!(set.contains("LiteralSet :: new_filtered"), "{set}");
    for literal in [
        "\"go test\"",
        "\"go build\"",
        "\"npm\"",
        "\"git \"",
        "\"clang++\"",
    ] {
        assert!(set.contains(literal), "{literal}: {set}");
    }
    let validate = public_module_function_body(&out, "LargeCommands", "validate");
    assert!(validate.contains("match pattern"), "{validate}");
    assert!(validate.contains("literal_end"), "{validate}");
    assert!(out.len() < 80_000, "generated {} bytes\n{out}", out.len());

    let small = crate::RegexBuilder::new("SmallCommands", r"\b(foo|bar|baz)")
        .dialect(crate::dialect::Dialect::Go)
        .build()
        .expect("test fixture must compile or produce the expected match")
        .to_string();
    assert!(!small.contains("CAPTURED_COMPACT_LITERAL_SET"), "{small}");
}

#[test]
fn numeric_token_alternation_emits_shared_parser() {
    let pattern = r"(?:0[xX][0-9A-Za-z_]+|0[bB][0-9A-Za-z_]+|0[oO][0-9A-Za-z_]+|[0-9]+(?:\.[0-9]+)?(?::[0-9]+(?:\.[0-9]+)?)+|[0-9]+(?:\.[0-9]+)?(?:/[0-9]+(?:\.[0-9]+)?)+|(?:[0-9]+(?:\.[0-9]+)?|\.[0-9]+)[eE][+-]?[0-9]+)";
    let builder =
        crate::RegexBuilder::new("NumericTokens", pattern).dialect(crate::dialect::Dialect::Go);
    let reduced = builder.zz_reduced();
    let out = builder
        .build()
        .expect("test fixture must compile or produce the expected match")
        .to_string();

    assert!(out.contains("NUMERIC_TOKEN_SCANNER"), "{reduced}\n{out}");
    assert!(out.contains("parse_decimal"), "{out}");
    assert!(out.contains("last_good"), "{out}");
    assert!(out.len() < 24_000, "generated {} bytes\n{out}", out.len());
}

fn numeric_heldout_functions(pattern: &str, bytes: bool) -> FastHashMap<String, String> {
    fn collect(stream: proc_macro2::TokenStream, functions: &mut FastHashMap<String, String>) {
        use proc_macro2::{Delimiter, TokenTree};
        let tokens: Vec<_> = stream.into_iter().collect();
        for (index, window) in tokens.windows(3).enumerate() {
            let [
                TokenTree::Ident(kind),
                TokenTree::Ident(name),
                TokenTree::Group(group),
            ] = window
            else {
                continue;
            };
            if kind == "mod" && group.delimiter() == Delimiter::Brace {
                collect(group.stream(), functions);
            } else if kind == "fn" && group.delimiter() == Delimiter::Parenthesis {
                let body = tokens[index + 3..]
                    .iter()
                    .find_map(|token| match token {
                        TokenTree::Group(body) if body.delimiter() == Delimiter::Brace => {
                            Some(body.stream().to_string())
                        }
                        _ => None,
                    })
                    .expect("emitted function has a body");
                functions.insert(name.to_string(), body);
            }
        }
    }
    let tokens = crate::RegexBuilder::new("NumericHeldout", pattern)
        .dialect(crate::dialect::Dialect::Rust)
        .bytes(bytes)
        .build()
        .expect("test fixture must compile or produce the expected match");
    let mut functions = FastHashMap::default();
    collect(tokens, &mut functions);
    functions
}

const NUMERIC_HELDOUT_PATTERN: &str = r"(?:0[xX][a-z]+|0[bB][a-z]+|[0-9]+(?:\.[0-9]+)?(?::[0-9]+(?:\.[0-9]+)?)+|[0-9]+(?:\.[0-9]+)?(?:/[0-9]+(?:\.[0-9]+)?)+|(?:[0-9]+(?:\.[0-9]+)?|\.[0-9]+)[eE][+-]?[0-9]+)";

#[test]
fn numeric_count_simd_heldout_actual_count_reaches_digit_scanner() {
    for pattern in [
        NUMERIC_HELDOUT_PATTERN.to_owned(),
        format!("(?-u){NUMERIC_HELDOUT_PATTERN}"),
    ] {
        let functions = numeric_heldout_functions(&pattern, false);
        assert!(
            functions["count"].contains("run_from"),
            "Count must call optimized runner"
        );
        assert!(functions["run_from"].contains("match_at"));
        assert!(functions["match_at"].contains("parse_decimal"));
        assert!(functions["parse_decimal"].contains("parse_digits"));
        assert!(functions["parse_digits"].contains("NUMERIC_DIGIT_SCANNER"));
        assert!(functions["parse_digits"].contains("find_complement"));
        assert!(
            functions["run_from"].contains("find_complement"),
            "disjoint failure advance"
        );
    }
}

#[test]
fn numeric_count_simd_heldout_intersection_declines_only_failure_jump() {
    let pattern = NUMERIC_HELDOUT_PATTERN.replacen("0[xX]", "0[12]", 1);
    let functions = numeric_heldout_functions(&pattern, false);
    assert!(functions["count"].contains("run_from"));
    assert!(functions["parse_digits"].contains("find_complement"));
    assert!(
        !functions["run_from"].contains("find_complement"),
        "digit-intersecting prefix markers require interior-start checks"
    );
    assert!(functions["run_from"].contains("bytes [next] == b'0'"));
}

#[test]
fn numeric_count_simd_heldout_custom_digit_ranges_are_derived() {
    let pattern = NUMERIC_HELDOUT_PATTERN.replace("[0-9]", "[02468_]");
    let functions = numeric_heldout_functions(&pattern, false);
    assert!(functions["count"].contains("run_from"));
    let digits = &functions["parse_digits"];
    assert!(digits.contains("find_complement"));
    for range in [
        "(48 , 48)",
        "(50 , 50)",
        "(52 , 52)",
        "(54 , 54)",
        "(56 , 56)",
        "(95 , 95)",
    ] {
        assert!(
            digits.contains(range),
            "missing custom range {range}: {digits}"
        );
    }
    assert!(!digits.contains("(48 , 57)"));
}

#[test]
fn numeric_count_simd_heldout_unicode_and_orbits_decline_ascii_parser() {
    for pattern in [
        NUMERIC_HELDOUT_PATTERN.replace("[0-9]", r"\d"),
        format!("(?i){NUMERIC_HELDOUT_PATTERN}"),
    ] {
        for bytes in [false, true] {
            let functions = numeric_heldout_functions(&pattern, bytes);
            assert!(
                !functions.contains_key("parse_digits"),
                "Unicode must not use ASCII-only numeric parser: {pattern}"
            );
            assert!(!functions["count"].contains("NUMERIC_DIGIT_SCANNER"));
        }
    }
    let pattern = NUMERIC_HELDOUT_PATTERN.replace("[0-9]", r"[0-9\u{660}-\u{669}]");
    let functions = numeric_heldout_functions(&pattern, false);
    assert!(!functions.contains_key("parse_digits"));
    assert!(
        crate::RegexBuilder::new("InvalidByteClass", &pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .bytes(true)
            .build()
            .is_err(),
        "a multibyte literal class is not a byte-mode class"
    );
}

#[test]
fn numeric_count_simd_heldout_bytes_keep_generic_count() {
    for pattern in [
        NUMERIC_HELDOUT_PATTERN.to_owned(),
        format!("(?-u){NUMERIC_HELDOUT_PATTERN}"),
    ] {
        let functions = numeric_heldout_functions(&pattern, true);
        assert!(!functions.contains_key("parse_digits"));
        assert!(!functions["count"].contains("NUMERIC_DIGIT_SCANNER"));
    }
}

#[test]
fn numeric_count_simd_heldout_bounded_and_captured_shapes_decline() {
    for pattern in [
        NUMERIC_HELDOUT_PATTERN.replace("[0-9]+", "[0-9]{1,3}"),
        format!("(?<number>{NUMERIC_HELDOUT_PATTERN})"),
    ] {
        let functions = numeric_heldout_functions(&pattern, false);
        assert!(
            !functions.contains_key("parse_digits"),
            "unsupported grammar must preserve generic semantics: {pattern}"
        );
    }
}

#[test]
fn anchored_requirement_uses_compact_structural_count() {
    let parsed = parse(
        r"^([a-zA-Z0-9][-a-zA-Z0-9._]*)(\[[^\]]+\])?\s*(==|>=|<=|~=|!=|>|<)\s*([^\s,;]+)",
        RegexOptions::NONE,
    )
    .expect("test fixture must compile or produce the expected match");
    let root = reduce(parsed.root, Dir::Forward);
    let ctx = set_ctx("AnchoredRequirementCount", false, 4);
    let out = emit_rooted(&root, &ctx).to_string();

    assert!(out.contains("count_anchored_requirement"), "{out}");
    assert!(!out.contains("dfa_try_find_span"), "{out}");
}

#[test]
fn two_literal_sets_emit_stable_runtime_counts() {
    let wrapped =
        crate::RegexBuilder::new("WrappedNames", r"\{(napi_build_version|node_napi_label)\}")
            .dialect(crate::dialect::Dialect::Rust)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
    assert!(wrapped.contains("LiteralSet"), "{wrapped}");

    let builder = crate::RegexBuilder::new("HeterogeneousPair", r"ln -s|<\(")
        .dialect(crate::dialect::Dialect::Rust);
    let reduced = builder.zz_reduced();
    let out = builder
        .build()
        .expect("test fixture must compile or produce the expected match")
        .to_string();
    assert!(
        out.contains("DisjointSuffixLiterals :: new"),
        "{reduced:#?}\n{out}"
    );
}

#[test]
fn captured_literal_pair_routes_onepass_count_through_specialized_kernel() {
    let out = crate::RegexBuilder::new("CapturedPair", " (NAME|ID)=")
        .dialect(crate::dialect::Dialect::Rust)
        .build()
        .expect("test fixture must compile or produce the expected match")
        .to_string();
    assert!(out.contains("DisjointSuffixLiterals :: new"), "{out}");
    // Always an "operations" shape now, even with no `operation_dfa`
    // selected: `run_find_from`/`run_captures_from` fall back to plain
    // `run_from` in that case, but this is what wires `Regex::is_match`
    // to `run_is_match` -- the module's dedicated captures-free walk --
    // instead of discarding it in favor of `run_from(..).is_some()`. See
    // `crate::emit::onepass::emit_onepass`'s shape selection.
    assert!(
        out.contains("impl_regex ! (@ ltr_operations_count"),
        "{out}"
    );
}

#[test]
fn direct_anchored_start_routes_emit_constant_time_counts() {
    for (name, pattern, dialect, expected) in [
        (
            "ExactRoute",
            r"^/sys/internal/counters/activity/export$",
            crate::dialect::Dialect::Go,
            "bytes ==",
        ),
        (
            "PrefixRoute",
            r"^START ",
            crate::dialect::Dialect::Rust,
            "bytes . starts_with",
        ),
        (
            "ListMarker",
            r"^(\s*[-+*]|\s*\d+\.)\s+",
            crate::dialect::Dialect::Rust,
            "count_anchored_list_marker",
        ),
    ] {
        let builder = crate::RegexBuilder::new(name, pattern).dialect(dialect);
        let reduced = builder.zz_reduced();
        let out = builder
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(out.contains(expected), "{pattern}\n{reduced:#?}\n{out}");
    }
}

#[test]
fn anchored_patterns_reuse_complete_boolean_count_dfa_without_span_tables() {
    let parsed = parse(r"^([a-z]+)(==)(x+)", RegexOptions::NONE)
        .expect("test fixture must compile or produce the expected match");
    let dfa = compile(&parsed.root, b'\n', false)
        .expect("test fixture must compile or produce the expected match");
    let root = reduce(parsed.root, Dir::Forward);
    let mut ctx = set_ctx("AnchoredDfaCount", false, 3);
    ctx.dfa = Some(Rc::new(dfa));
    let out = emit_rooted(&root, &ctx).to_string();

    assert!(!out.contains("dfa_try_find_span"), "{out}");
    assert!(out.contains("SINGLE_COUNT_F_TRANS"), "{out}");
    assert!(!out.contains("static F_TRANS"), "{out}");
    let count = public_count_body(&out, "AnchoredDfaCount");
    // A bounded probe settles a short answer, and the walk after the guards
    // goes on from where the probe stopped undecided.
    let probe = count
        .find("single_count_f_probe_end (bytes , 0 , 10 , budget , & mut cursor)")
        .unwrap_or_else(|| panic!("{count}"));
    for outcome in [
        "DfaOutcome :: Found (_) => :: core :: option :: Option :: Some (true)",
        "DfaOutcome :: NoMatch => :: core :: option :: Option :: Some (false)",
        "DfaOutcome :: Quit => :: core :: option :: Option :: None",
    ] {
        assert!(count.contains(outcome), "{count}");
    }
    let resumed = count
        .find(
            "matches ! (single_count_f_resume_any_end (bytes , cursor , 10) , \
             :: regexity :: _private :: DfaOutcome :: Found (_))",
        )
        .unwrap_or_else(|| panic!("{count}"));
    assert!(probe < resumed, "{count}");
    let probe_end =
        public_module_function_body(&out, "AnchoredDfaCount", "single_count_f_probe_end");
    assert!(
        probe_end.contains("single_count_f_walk :: < true , true , false >"),
        "{probe_end}"
    );
    let resume =
        public_module_function_body(&out, "AnchoredDfaCount", "single_count_f_resume_any_end");
    assert!(
        resume.contains("single_count_f_walk :: < true , false , false >"),
        "{resume}"
    );
    assert!(resume.contains("Some (& mut cursor)"), "{resume}");
    let walk = public_module_function_body(&out, "AnchoredDfaCount", "single_count_f_walk");
    assert!(walk.contains("single_count_f_tables"), "{walk}");
    let tables = public_module_function_body(&out, "AnchoredDfaCount", "single_count_f_tables");
    assert!(
        tables.contains("trans : & SINGLE_COUNT_F_TRANS"),
        "{tables}"
    );
    assert!(
        tables.contains("eoi_match : & SINGLE_COUNT_F_EOI"),
        "{tables}"
    );
    assert!(tables.contains("quit_non_ascii : false"), "{tables}");
    for forbidden in [
        "run_from",
        "run_span_from",
        "captures",
        "slots",
        "count_spans",
    ] {
        assert!(!count.contains(forbidden), "{count}");
    }
}

#[test]
fn repeated_modifiers_emit_required_keyword_candidate_count() {
    let parsed = parse(
        r"\b(?:public\s+|internal\s+|private\s+|fileprivate\s+|open\s+|final\s+|static\s+|class\s+)*\b(?:struct|class|actor|enum|protocol|extension|typealias)\s+([A-Za-z_][A-Za-z0-9_]*)",
        RegexOptions::NONE,
    )
    .expect("test fixture must compile or produce the expected match");
    let root = reduce(parsed.root, Dir::Forward);
    let ctx = set_ctx("ModifiedKeywordCount", false, 1);
    let out = emit_rooted(&root, &ctx).to_string();

    assert!(out.contains("DECLARATION_KEYWORDS"), "{out}");
    assert!(out.contains("leftmost_start"), "{out}");
    assert!(out.contains("candidate_modifier_start"), "{out}");
    assert!(out.contains("find_pattern"), "{out}");
}

#[test]
fn mixed_literal_and_nullable_gap_branches_share_candidate_stream() {
    let parsed = parse(r"2\s*\+\s*2|two plus two", RegexOptions::NONE)
        .expect("test fixture must compile or produce the expected match");
    let root = reduce(parsed.root, Dir::Forward);
    let ctx = set_ctx("MixedGapAlternationCount", false, 0);
    let out = emit_rooted(&root, &ctx).to_string();

    assert!(out.contains("MIXED_BRANCH_NEEDLES"), "{out}");
    assert!(out.contains("LiteralSet"), "{out}");
    assert!(out.contains("find_pattern"), "{out}");
    assert!(out.contains("entry"), "{out}");
}

#[test]
fn required_unicode_class_delimited_span_emits_pair_scanner() {
    let parsed = parse(r"_([🔴🟠🟡🟢🔵][^_]*)_", RegexOptions::NONE)
        .expect("test fixture must compile or produce the expected match");
    let root = reduce(parsed.root, Dir::Forward);
    let ctx = set_ctx("RequiredClassDelimitedCount", false, 1);
    let out = emit_rooted(&root, &ctx).to_string();

    assert!(out.contains("count_required_class_delimited"), "{out}");
    assert!(out.contains("'🔴'"), "{out}");
    assert!(!out.contains("let mut close ="), "{out}");

    for dialect in [
        crate::dialect::Dialect::Python,
        crate::dialect::Dialect::Rust,
    ] {
        let out =
            crate::RegexBuilder::new("RequiredClassDelimitedDialect", r"_([🔴🟠🟡🟢🔵][^_]*)_")
                .dialect(dialect)
                .build()
                .expect("test fixture must compile or produce the expected match")
                .to_string();
        assert!(out.contains("count_required_class_delimited"), "{out}");
    }
}

#[test]
fn inner_assignment_emits_separator_recovery_count() {
    let out = crate::RegexBuilder::new("InnerAssignmentCount", r"([?&][^=\s&`]+)=[^&#\s`]+")
        .dialect(crate::dialect::Dialect::Python)
        .build()
        .expect("test fixture must compile or produce the expected match")
        .to_string();

    assert!(out.contains("let mut separator ="), "{out}");
    assert!(out.contains("ASSIGNMENT_LEFT"), "{out}");
    assert!(out.contains("body_start"), "{out}");
    assert!(out.contains("find_byte_set"), "{out}");
}

/// The three regimes of [`PushBounds::window`], including the floor that only a
/// retention past the ceiling reaches.
///
/// The floor is the interesting one: above `PUSH_MAX_WINDOW` the window stops
/// growing with the headroom and starts growing with the retention again, so
/// that a push always has room for one full retention of *new* input. Without
/// it a pattern whose retention approaches the ceiling gets a window with
/// almost no room to push into, and the pusher makes no progress -- a hang, not
/// a wrong answer.
#[test]
fn push_window_has_a_floor_above_the_ceiling() {
    let w = |max_match_len, max_lookbehind| {
        PushBounds {
            max_match_len,
            max_lookbehind,
        }
        .window()
    };

    // Small retention: the minimum headroom dominates, so the window is
    // `retention + 3 + 1024`.
    assert_eq!(w(1, 0), 1 + 3 + 1024);
    assert_eq!(w(4, 6), 10 + 3 + 1024);
    // Once `retention * 16` passes 1024 the scaled headroom takes over.
    assert_eq!(w(100, 0), 100 + 3 + 1600);
    // Large enough that `retention * 17 + 3` exceeds the 16 KiB ceiling, but
    // `2 * retention + 3` does not: the window is clamped to the ceiling.
    assert_eq!(w(2000, 0), 16 * 1024);
    // `2 * retention + 3` past the ceiling: the floor wins, and the window
    // grows with the retention rather than staying at the ceiling.
    assert_eq!(w(10_000, 0), 20_003);
    assert_eq!(w(9000, 1000), 20_003);
    // Exactly at the crossover, and one byte either side of it: `2 * 8190 + 3`
    // is 16383 and fits under the ceiling, while `2 * 8191 + 3` is 16385 and
    // does not, so 8191 is the first retention the floor rescues.
    assert_eq!(w(8189, 0), 16 * 1024);
    assert_eq!(w(8190, 0), 16 * 1024);
    assert_eq!(w(8191, 0), 2 * 8191 + 3);
    // Whatever the regime, the window always leaves room for a full retention
    // of new input on top of what a trim keeps.
    for r in [0usize, 1, 100, 8190, 8191, 8192, 10_000, 100_000] {
        assert!(
            w(r, 0) >= 2 * r + 3,
            "retention {r} has no room to push into"
        );
    }
}

#[test]
fn bounded_anchored_class_validators_select_size_appropriate_routes() {
    let bounded =
        crate::RegexBuilder::new("LeadingAndTail", r"^[A-Za-z0-9][A-Za-z0-9_.@:-]{0,254}$")
            .dialect(crate::dialect::Dialect::Python)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
    assert!(bounded.contains("BOUNDED_CLASS_TAIL"), "{bounded}");
    assert!(bounded.contains("find_complement"), "{bounded}");
    assert!(bounded.contains("bytes . len () >"), "{bounded}");

    let small = crate::RegexBuilder::new("SingleClass", r"^[A-Za-z0-9]{1,16}$")
        .dialect(crate::dialect::Dialect::Go)
        .build()
        .expect("test fixture must compile or produce the expected match")
        .to_string();
    assert!(small.contains("F_TRANS"), "{small}");
    assert!(small.contains("R_TRANS"), "{small}");
}

#[test]
fn unbounded_anchored_unicode_class_emits_simd_validation() {
    for (name, pattern) in [
        ("UnicodeClassUnion", r"^[\d \w\+\-=\.:/@]*$"),
        ("Signs", r"^[-+]+$"),
    ] {
        let out = crate::RegexBuilder::new(name, pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        if name == "Signs" {
            assert!(out.contains("count_anchored_class_segments"), "{out}");
            assert!(out.contains("usize :: from (matches (bytes))"), "{out}");
            assert!(!out.contains("decode_char"), "{out}");
        } else {
            assert!(out.contains("UNBOUNDED_CLASS_VALIDATOR"), "{out}");
            assert!(out.contains("UNBOUNDED_CLASS_ASCII"), "{out}");
            assert!(out.contains("find_complement"), "{out}");
            assert!(out.contains("decode_char"), "{out}");
        }
        assert!(!out.contains("count_spans"), "{out}");
    }
}

#[test]
fn anchored_class_envelopes_emit_simd_validation() {
    for pattern in [
        r"^\{[A-Za-z][A-Za-z0-9:._+-]*\}",
        r"^\{[A-Za-z][A-Za-z0-9:._+-]*\}$",
        r"^\{[A-Za-z][A-Za-z0-9:._+-]*\}\z",
    ] {
        let out = crate::RegexBuilder::new("BraceIdentifier", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        assert!(out.contains("ANCHORED_CLASS_ENVELOPE_SCANNER"), "{out}");
        assert!(out.contains("find_complement"), "{out}");
        assert!(out.contains("decode_char"), "{out}");
        assert!(!out.contains("count_spans"), "{out}");
    }
}

/// The P10 reverse candidate has to price *both* of its passes: the backward
/// walk that finds the span and the forward confirmation that publishes the
/// groups. Reporting only the backward half described a candidate that
/// publishes captures for free, and undercut every forward candidate it is
/// compared against by exactly the work it left out.
#[test]
fn the_reverse_candidate_prices_its_forward_confirmation() {
    let builder = crate::RegexBuilder::new("ReverseConfirmedTail", r"([a-z]*)\z")
        .dialect(crate::dialect::Dialect::Rust);
    let analyzed = builder.analyze().expect("pattern compiles");
    let plan = analyzed
        .ctx
        .reverse()
        .expect("a wholly end-constrained regular pattern has a reverse plan");
    let confirm = plan
        .confirm_factor()
        .expect("a pattern with a group carries a forward confirmation");
    let composite = plan.backward_factor() + confirm;

    let facts = builder.codegen_facts().expect("pattern compiles");
    let attempt = facts
        .backends
        .iter()
        .find(|attempt| attempt.backend == PlanBackend::Reverse)
        .expect("the reverse backend is one of the compared attempts");
    // The constant factor names both traversals of the span, not just the
    // backward one.
    match attempt.complexity {
        ComplexityBound::LinearBytesTimesStates { states }
        | ComplexityBound::LazyLinearBytes { states } => assert_eq!(
            states, composite,
            "complexity bound dropped the confirmation's traversal"
        ),
        ComplexityBound::LinearBytes => assert_eq!(composite, 1),
        other => panic!("a reverse candidate must prove a per-byte bound, got {other:?}"),
    }
    assert!(
        attempt.complexity.per_byte_worst_case_is_proven(),
        "a reverse candidate must prove a per-byte worst case"
    );
    let cost = attempt
        .outcome
        .expect("the reverse backend was eligible for this pattern");
    // Selection prices the backward traversal and confirmation together, and
    // publishing groups out of the latter is not free either.
    assert_eq!(cost.verification_cost, composite);
    assert!(
        cost.capture_cost > 0,
        "a confirmation that publishes groups must be charged for them: {cost:?}"
    );
}

/// The same candidate without groups: only the backward traversal is charged.
#[test]
fn a_reverse_candidate_without_a_confirmation_charges_for_neither() {
    let builder = crate::RegexBuilder::new("ReverseBareTail", r"[a-z]*\z")
        .dialect(crate::dialect::Dialect::Rust);
    let analyzed = builder.analyze().expect("pattern compiles");
    let plan = analyzed
        .ctx
        .reverse()
        .expect("a wholly end-constrained regular pattern has a reverse plan");
    assert!(
        plan.confirm_factor().is_none(),
        "a pattern with no groups has nothing to confirm"
    );

    let facts = builder.codegen_facts().expect("pattern compiles");
    let attempt = facts
        .backends
        .iter()
        .find(|attempt| attempt.backend == PlanBackend::Reverse)
        .expect("the reverse backend is one of the compared attempts");
    let cost = attempt
        .outcome
        .expect("the reverse backend was eligible for this pattern");
    assert_eq!(cost.verification_cost, plan.backward_factor());
    assert_eq!(cost.capture_cost, 0);
}

/// P10's reverse backend is reachable from ordinary selection, not only from
/// `force_backend`.
#[test]
fn an_end_anchored_pattern_with_no_forward_candidate_selects_the_reverse_backend() {
    let builder = crate::RegexBuilder::new("ReverseSelected", r"([a-z]*)\z")
        .dialect(crate::dialect::Dialect::Rust);
    let (tokens, facts) = builder.build_reporting().expect("pattern compiles");
    assert!(
        facts
            .backends
            .iter()
            .any(|attempt| attempt.backend == PlanBackend::Reverse && attempt.outcome.is_ok()),
        "the primary portfolio must compare the reverse candidate even when its bounded NFA floor \
         wins"
    );
    assert_eq!(facts.strategy, SearchStrategy::ReverseAnchored);
    assert_eq!(facts.plans.find.backend, PlanBackend::Reverse);
    // The emitted code is the reverse lowering, not merely a relabelled
    // forward one.
    let out = tokens.to_string();
    assert!(out.contains("fn find_start"), "{out}");
    assert!(out.contains("fn finish"), "{out}");
}

/// A forward literal no longer suppresses the reverse offer. Both complete
/// plans enter the authoritative comparison, and the rare-literal scan keeps
/// this shape because the reverse candidate prices its possible full-span
/// traversal rather than treating the anchored start as free.
#[test]
fn an_end_anchored_pattern_with_a_forward_candidate_compares_reverse_normally() {
    for pattern in [r"(needle[a-z]*)\z", r"needle[a-z]*\z"] {
        let builder =
            crate::RegexBuilder::new("ForwardKept", pattern).dialect(crate::dialect::Dialect::Rust);
        let analyzed = builder.analyze().expect("pattern compiles");
        assert!(
            analyzed.ctx.reverse().is_some(),
            "{pattern}: the reverse backend is structurally eligible here"
        );
        let facts = builder.codegen_facts().expect("pattern compiles");
        assert_ne!(
            facts.backends.chosen,
            PlanBackend::Reverse,
            "{pattern}: the rare forward literal should remain cheaper"
        );
        assert!(
            facts
                .backends
                .iter()
                .any(|attempt| attempt.backend == PlanBackend::Reverse && attempt.outcome.is_ok()),
            "{pattern}: reverse must still be an eligible compared candidate"
        );
        assert_ne!(
            facts.plans.count.backend,
            PlanBackend::CountKernel(CountKernel::ReverseAutomaton),
            "{pattern}: count must keep the cheaper selective forward plan"
        );
    }
}

/// Soft ends require forward ordering across their final-terminator candidates.
#[test]
#[expect(
    clippy::literal_string_with_formatting_args,
    reason = "formatting placeholders belong to compiled Rust fixture source"
)]
fn end_z_and_end_z_any_tail_anchors_get_a_reverse_candidate() {
    // `\z` is the absolute end in every dialect (`AnchorKind::End`, not
    // exercised here). `\Z`/`$`-outside-multiline is `EndZ` under `DotNet`
    // and `Pcre` (a single configured terminator, `DialectProfile::
    // dollar_before_final_terminator` with `LineTerminators::Configured`)
    // and `EndZAny` under `Java` (an extended, multi-character terminator
    // set, `LineTerminators::Java`) -- see `DialectProfile::line_terminators`
    // and `parser::grammar`'s `$`/`\Z` handling.
    for (name, pattern, dialect, want_any) in [
        (
            "EndZBackslashCapZ",
            r"[a-z]*\Z",
            crate::dialect::Dialect::DotNet,
            false,
        ),
        (
            "EndZDollarPcre",
            r"[a-z]*$",
            crate::dialect::Dialect::Pcre,
            false,
        ),
        (
            "EndZAnyBackslashCapZ",
            r"[a-z]*\Z",
            crate::dialect::Dialect::Java,
            true,
        ),
        (
            "EndZAnyDollarJava",
            r"[a-z]*$",
            crate::dialect::Dialect::Java,
            true,
        ),
    ] {
        let builder = crate::RegexBuilder::new(name, pattern).dialect(dialect);
        let analyzed = builder.analyze().expect("pattern compiles");
        let anchor = end_anchor_kind(&analyzed.root)
            .unwrap_or_else(|| panic!("{name}: {pattern} must carry a tail anchor"));
        assert_eq!(
            matches!(anchor, AnchorKind::EndZAny(_)),
            want_any,
            "{name}: {pattern} under {dialect:?} produced {anchor:?}"
        );
        assert!(analyzed.ctx.reverse().is_none(), "{name}: {pattern}");
        let (tokens, facts) = builder
            .build_reporting()
            .expect("test fixture must compile or produce the expected match");
        assert_eq!(facts.backends.chosen, PlanBackend::Nfa);
        assert_eq!(
            facts.plans.count.backend,
            PlanBackend::CountKernel(CountKernel::ReverseAutomaton)
        );
        assert_eq!(facts.plans.count.captures, CapturePlan::Erased);
        assert_eq!(
            facts.plans.count.advance,
            AdvancePlan::NonOverlappingReverse
        );
        assert_eq!(facts.operations.count().plan, facts.plans.count);
        let source = tokens.to_string();
        let count = public_count_body(&source, name);
        assert!(!count.contains("dfa_find_any_start"), "{count}");
        if want_any {
            assert!(!count.contains("usize :: from"), "{count}");
            assert!(count.contains("dfa_find_start_tail"), "{count}");
            assert!(count.contains("count_spans_from"), "{count}");
        } else {
            assert!(count.contains("1 + usize :: from"), "{count}");
        }
        let find = public_module_function_body(&source, name, "run_span_from");
        assert!(find.contains("compact_find_span (bytes , from)"), "{find}");
        let span = public_module_function_body(&source, name, "compact_find_span");
        assert!(span.contains("direct_find_span (bytes , from)"), "{span}");
        for body in [&count, &find, &span] {
            for forbidden in ["slots", "captures"] {
                assert!(!body.contains(forbidden), "{name}: {body}");
            }
        }
        for body in [&find, &span] {
            for forbidden in ["find_start", "run_from"] {
                assert!(!body.contains(forbidden), "{name}: {body}");
            }
        }
        let forced = builder
            .clone()
            .force_backend(PlanBackend::Reverse)
            .codegen_facts()
            .expect("test fixture must compile or produce the expected match");
        assert_eq!(
            forced.backends.decline_reason(PlanBackend::Reverse),
            Some(BackendDecline::Other(
                "final-terminator anchors require forward-ordered search"
            ))
        );
        builder.assert_native(
            r#"for (haystack, first, total) in [
            ("", (0, 0), 1),
            ("abc", (0, 3), 1),
            ("abc\n", (0, 3), 2),
            ("!\n", (1, 1), 2),
            ("abc\n\n", (4, 4), 2),
            ("ABC", (3, 3), 1),
        ] {
            assert_eq!(
                NativeMatcher.find(haystack).map(|m| (m.start(), m.end())),
                Some(first),
                "{haystack:?}"
            );
            assert_eq!(
                NativeMatcher.count(haystack),
                total,
                "{haystack:?}"
            );
        }"#,
        );
    }
}

/// Captures must confirm the same forward-ordered soft-end match, including empties.
#[test]
fn end_z_and_end_z_any_with_captures_still_confirm_through_the_reverse_backend() {
    for (name, pattern, dialect) in [
        (
            "EndZCapture",
            r"([a-z]*)\Z",
            crate::dialect::Dialect::DotNet,
        ),
        (
            "EndZAnyCapture",
            r"([a-z]*)$",
            crate::dialect::Dialect::Java,
        ),
    ] {
        let builder = crate::RegexBuilder::new(name, pattern).dialect(dialect);
        let analyzed = builder.analyze().expect("pattern compiles");
        assert!(analyzed.ctx.reverse().is_none(), "{name}: {pattern}");
        let (tokens, facts) = builder
            .build_reporting()
            .expect("test fixture must compile or produce the expected match");
        assert_eq!(facts.backends.chosen, PlanBackend::Nfa);
        assert_eq!(facts.plans.captures.backend, PlanBackend::Nfa);
        assert_eq!(
            facts.plans.count.backend,
            PlanBackend::CountKernel(CountKernel::ReverseAutomaton)
        );
        assert_eq!(facts.plans.count.captures, CapturePlan::Erased);
        let source = tokens.to_string();
        assert!(
            source.contains(&format!(
                "impl_regex ! (@ ltr_span_memo {name} , __regexity_{}",
                name.to_lowercase()
            )),
            "{source}"
        );
        let run = public_module_function_body(&source, name, "run_from");
        assert!(run.contains("compact_find_span_captures"), "{run}");
        assert!(run.contains("slots"), "{run}");
        let confirm = public_module_function_body(&source, name, "compact_find_span_captures");
        assert!(
            confirm.contains("direct_find_span_captures (bytes , from , & mut captured)"),
            "{confirm}"
        );
        assert!(!run.contains("find_start"), "{run}");
        let count = public_count_body(&source, name);
        assert!(!count.contains("dfa_find_any_start"), "{count}");
        if dialect == crate::dialect::Dialect::Java {
            assert!(!count.contains("usize :: from"), "{count}");
            assert!(count.contains("dfa_find_start_tail"), "{count}");
            assert!(count.contains("count_spans_from"), "{count}");
            assert!(count.contains("run_span_from"), "{count}");
        } else {
            assert!(count.contains("1 + usize :: from"), "{count}");
        }
        assert!(!count.contains("captures"), "{count}");
        assert!(!count.contains("run_from"), "{count}");
        builder.assert_native(r#"for (haystack, span, expected_count) in [
            ("", (0, 0), 1usize),
            ("abc", (0, 3), 1usize),
            ("abc\n", (0, 3), 2usize),
            ("!\n", (1, 1), 2usize),
            ("abc\n\n", (4, 4), 2usize),
        ] {
            assert_eq!(
                NativeMatcher.captures(haystack).map(|caps| { assert_eq!(caps.get(1).map(|m| (m.start(), m.end())), Some(span)); caps.get(0).map(|m| (m.start(), m.end())).unwrap() }),
                Some(span),
                "{haystack:?}"
            );
            assert_eq!(NativeMatcher.count(haystack), expected_count, "{haystack:?}");
        }"#);
    }
}

/// Gap 2: a reverse candidate used to read every byte back to the start
/// even when the pattern also proves a literal that must appear right
/// before the anchor -- `crate::emit::analysis`'s `required_facts.trailing_literal`
/// -- which a cheap near-end check could reject on without ever starting
/// the backward walk. `emit_reverse`'s `run_from` now runs the same
/// `end_literal_guard` the forward end-anchored bodies already use before
/// attempting `find_start`, so a haystack missing that literal near its end
/// rejects in a handful of byte compares rather than one step per byte back
/// to the start.
///
/// Forcing isolates what the reverse candidate itself emits from the
/// portfolio comparison tested above.
#[test]
fn reverse_candidate_gets_a_sound_trailing_literal_probe() {
    for pattern in [r"[a-z]*bar\z", r"foo[a-z]*bar\z"] {
        let builder = crate::RegexBuilder::new("ReverseLiteralProbe", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .force_backend(PlanBackend::Reverse);
        let (tokens, facts) = builder
            .build_reporting()
            .unwrap_or_else(|e| panic!("{pattern}: forcing the reverse backend failed: {e:?}"));
        assert_eq!(facts.backends.chosen, PlanBackend::Reverse, "{pattern}");
        let out = tokens.to_string();
        assert!(
            out.contains("literal_end . checked_sub (3)"),
            "{pattern}: the reverse module must run the fixed-offset trailing-literal \
             probe before its backward walk: {out}"
        );
        let guard = out
            .find("let probe_at = end . checked_sub (1 as usize)")
            .expect("each candidate end must satisfy its own byte probe");
        let byte_read = out[guard..]
            .find("let probe_byte = bytes [probe_at]")
            .expect("probe must inspect the byte relative to this end");
        let walk = out[guard..]
            .find("match :: regexity ::")
            .expect("guard must precede the actual backward engine");
        assert!(byte_read < walk, "{out}");
    }
}

#[test]
fn ordinary_trailing_literal_keeps_the_guarded_forward_path() {
    let builder = crate::RegexBuilder::new("GuardedForward", r"[a-z]*needle\z")
        .dialect(crate::dialect::Dialect::Rust);
    let facts = builder.codegen_facts().expect("pattern compiles");
    assert_eq!(facts.backends.chosen, PlanBackend::Cps);
    assert_eq!(
        facts.plans.count.backend,
        PlanBackend::CountKernel(CountKernel::EndAnchored),
        "{:?}",
        facts.plans.count
    );

    let (tokens, _) = builder.build_reporting().expect("pattern compiles");
    let out = tokens.to_string();
    assert!(
        !out.contains("suffix_found"),
        "an exact end anchor should use one fixed-offset byte guard: {out}"
    );
}

#[test]
fn end_anchored_unicode_count_has_an_independent_ascii_terminal_guard() {
    let (tokens, facts) = crate::RegexBuilder::new("OffsetTerminalGuard", r"[+-]\d+:?\d+$")
        .dfa(false)
        .dialect(crate::dialect::Dialect::Rust)
        .build_reporting()
        .expect("test fixture must compile or produce the expected match");
    // Memoization bounds the backtracking between the overlapping digit runs.
    assert_eq!(facts.backends.chosen, PlanBackend::Cps);
    assert_eq!(
        facts.plans.count.backend,
        PlanBackend::CountKernel(CountKernel::Reverse)
    );
    let out = tokens.to_string();
    let count = public_count_body(&out, "OffsetTerminalGuard");
    assert!(count.contains("terminal_byte . is_ascii ()"));
    assert!(count.contains("bytes . last ()"));
    let guard_start = count
        .find("terminal_byte")
        .expect("test fixture must compile or produce the expected match");
    let entry = count
        .find("optional_separator_pair_hybrid (bytes)")
        .expect("test fixture must compile or produce the expected match");
    assert!(guard_start < entry);
    assert!(count.contains(">> terminal_byte"));
    let digit_mask = (b'0'..=b'9').fold(0u128, |mask, byte| mask | (1u128 << byte));
    assert!(
        count.contains(&format!("{digit_mask}u128 >> terminal_byte")),
        "{count}"
    );
    assert!(!count[..guard_start].contains("decode_char"));
    assert_eq!(facts.plans.count.captures, CapturePlan::Erased);
    assert_eq!(facts.operations.count().plan, facts.plans.count);
    let hybrid = public_module_function_body(
        &out,
        "OffsetTerminalGuard",
        "optional_separator_pair_hybrid",
    );
    assert!(
        hybrid.contains("bytes . len () < 1024 || bytes [bytes . len () - 1] >= 0x80"),
        "{hybrid}"
    );
    assert!(
        hybrid.contains("return __optional_separator_reverse :: is_match (bytes)"),
        "{hybrid}"
    );
    assert!(
        hybrid.ends_with("optional_separator_pair_match (bytes)"),
        "{hybrid}"
    );
    let nested = direct_item_body(&hybrid, "mod", "__optional_separator_reverse");
    let boolean = direct_item_body(&nested, "fn", "is_match");
    assert!(
        boolean.contains("find_start (bytes , len , from) . is_some ()"),
        "{boolean}"
    );
    let reverse = direct_item_body(&nested, "fn", "find_start");
    assert!(
        reverse.contains("dfa_find_any_start (& r_tables () , bytes , end , floor , TERMINATOR)"),
        "{reverse}"
    );
    let tables = direct_item_body(&nested, "fn", "r_tables");
    assert!(tables.contains("trans : & R_TRANS"), "{tables}");
    assert!(tables.contains("quit_non_ascii : false"), "{tables}");
    let parser =
        public_module_function_body(&out, "OffsetTerminalGuard", "optional_separator_pair_match");
    assert_eq!(parser.matches("if pos == end").count(), 2, "{parser}");
    assert!(parser.contains("bytes [pos - 1] == 58"), "{parser}");
    assert!(
        parser.contains("prev_char_boundary (bytes , bytes . len ())"),
        "{parser}"
    );
    assert!(parser.contains("if first == pos"), "{parser}");
    assert!(
        parser.contains("bytes [pos - 1] == 43 || bytes [pos - 1] == 45"),
        "{parser}"
    );
    assert!(parser.contains("is_digit (ch)"), "{parser}");
    for body in [&count, &hybrid, &boolean, &reverse, &parser] {
        for forbidden in ["run_from", "slots", "captures"] {
            assert!(!body.contains(forbidden), "{body}");
        }
    }
    let parsed = parse(r"[+-]\d+:?\d+\z", RegexOptions::NONE)
        .expect("test fixture must compile or produce the expected match");
    let dfa = compile(&parsed.root, b'\n', false)
        .expect("test fixture must compile or produce the expected match");
    let reverse = &dfa.reverse;
    let tables = crate::dfa_search::DfaTables {
        byte_classes: &reverse.byte_classes,
        class_count: reverse.class_count,
        trans: &reverse.trans,
        eoi_match: &reverse.eoi_match,
        starts: &reverse.starts,
        quit_non_ascii: dfa.quit_non_ascii,
        premultiplied: false,
        row_shift: 0,
        ordinary_limit: 0,
    };
    for (haystack, accepted) in [
        ("+12", true),
        ("-1:2", true),
        ("+١٢", true),
        ("x+12", true),
        ("", false),
        ("+1", false),
        ("+1:", false),
        ("+:2", false),
        ("+12x", false),
        ("+12\n", false),
    ] {
        assert_eq!(
            matches!(
                crate::dfa_search::find_any_start(
                    &tables,
                    haystack.as_bytes(),
                    haystack.len(),
                    0,
                    b'\n'
                ),
                crate::dfa_search::DfaOutcome::Found(_)
            ),
            accepted,
            "{haystack:?}"
        );
    }
    for (name, builder) in [
        (
            "OffsetBytes",
            crate::RegexBuilder::new("OffsetBytes", r"[+-]\d+:?\d+$")
                .dialect(crate::dialect::Dialect::Rust)
                .bytes(true),
        ),
        (
            "OffsetLine",
            crate::RegexBuilder::new("OffsetLine", r"(?m)[+-]\d+:?\d+$")
                .dialect(crate::dialect::Dialect::Rust),
        ),
        (
            "OffsetNullable",
            crate::RegexBuilder::new("OffsetNullable", r"(?:[+-]\d+:?\d+)?$")
                .dialect(crate::dialect::Dialect::Rust),
        ),
        (
            "OffsetEndZ",
            crate::RegexBuilder::new("OffsetEndZ", r"[+-]\d+:?\d+$")
                .dialect(crate::dialect::Dialect::DotNet),
        ),
        (
            "OffsetNoHeuristics",
            crate::RegexBuilder::new("OffsetNoHeuristics", r"[+-]\d+:?\d+$")
                .dialect(crate::dialect::Dialect::Rust)
                .heuristics(false),
        ),
        (
            "OffsetRtl",
            crate::RegexBuilder::new("OffsetRtl", r"[+-]\d+:?\d+\z")
                .dialect(crate::dialect::Dialect::DotNet)
                .right_to_left(true),
        ),
    ] {
        let (tokens, _) = builder
            .build_reporting()
            .expect("test fixture must compile or produce the expected match");
        let out = tokens.to_string();
        let count = if name == "OffsetRtl" {
            assert!(
                out.contains("impl_regex ! (@ rtl OffsetRtl , __regexity_offsetrtl"),
                "{out}"
            );
            let module = direct_item_body(&out, "mod", "__regexity_offsetrtl");
            direct_item_body(&module, "fn", "run_from")
        } else {
            public_count_body(&out, name)
        };
        assert!(!count.contains("terminal_byte"));
    }
}

#[test]
fn anchored_count_reuses_absolute_terminal_proofs_after_cheap_guards() {
    let pattern =
        r"^\s*(\d{0,4}\.?\d+)\s*,\s*(\d*\.?\d+)%\s*,\s*(\d*\.?\d+)%\s*(?:,\s*(\d*\.?\d+)\s*)?$";
    let (tokens, facts) = crate::RegexBuilder::new("Fields", pattern)
        .dialect(crate::dialect::Dialect::Rust)
        .build_reporting()
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        facts.plans.count.backend,
        PlanBackend::CountKernel(CountKernel::Anchored)
    );
    let output = tokens.to_string();
    let count = public_count_body(&output, "Fields");
    let position = |needle: &str| {
        count
            .find(needle)
            .unwrap_or_else(|| panic!("{needle}: {count}"))
    };
    // The edge guards read a few bytes before the bounded probe from the
    // anchor. The required guard scans the haystack only when the probe leaves
    // the answer open, and the walk then resumes where the probe stopped.
    let first = position("decode_char");
    let terminal = position("terminal_byte");
    let probe = position("single_count_f_probe_end (bytes , 0");
    let required = position("contains_byte");
    let resumed = position("single_count_f_resume_any_end (bytes , cursor");
    assert!(first < terminal, "{count}");
    assert!(terminal < probe, "{count}");
    assert!(probe < required, "{count}");
    assert!(required < resumed, "{count}");
    let probe_end = public_module_function_body(&output, "Fields", "single_count_f_probe_end");
    assert!(
        probe_end.contains("single_count_f_walk :: < true , true , false >"),
        "{probe_end}"
    );
    let resume = public_module_function_body(&output, "Fields", "single_count_f_resume_any_end");
    assert!(
        resume.contains("single_count_f_walk :: < true , false , false >"),
        "{resume}"
    );
    let walk = public_module_function_body(&output, "Fields", "single_count_f_walk");
    assert!(walk.contains("single_count_f_tables"), "{walk}");
    let tables = public_module_function_body(&output, "Fields", "single_count_f_tables");
    assert!(
        tables.contains("trans : & SINGLE_COUNT_F_TRANS"),
        "{tables}"
    );
    assert!(
        tables.contains("eoi_match : & SINGLE_COUNT_F_EOI"),
        "{tables}"
    );
    assert!(tables.contains("quit_non_ascii : false"), "{tables}");
    assert_eq!(facts.plans.count.captures, CapturePlan::Erased);
    assert_eq!(facts.plans.count.advance, AdvancePlan::SingleResult);
    assert_eq!(facts.operations.count().plan, facts.plans.count);
    for body in [&count, &probe_end, &resume, &walk] {
        for forbidden in ["run_from", "run_span_from", "count_spans", "slots"] {
            assert!(!body.contains(forbidden), "{body}");
        }
    }
    for builder in [
        crate::RegexBuilder::new("Bytes", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .bytes(true),
        crate::RegexBuilder::new("NoHeuristics", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .heuristics(false),
        crate::RegexBuilder::new("EndZ", pattern).dialect(crate::dialect::Dialect::Pcre),
        crate::RegexBuilder::new("Multiline", format!("(?m){pattern}"))
            .dialect(crate::dialect::Dialect::Rust),
    ] {
        let output = builder
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string();
        let count = output
            .rsplit_once("pub fn count")
            .expect("test fixture must compile or produce the expected match")
            .1;
        assert!(!count.contains("terminal_byte"));
    }
}

#[test]
#[expect(
    clippy::literal_string_with_formatting_args,
    reason = "formatting placeholders belong to compiled Rust fixture source"
)]
fn end_anchored_count_owns_its_terminal_boundary_and_nullable_suffix_proofs() {
    for (pattern, boundary) in [
        (r"\<[^\[\]]*\>$", true),
        (r"(?-u:\<)[^\[\]]*(?-u:\>)$", true),
        (r"[-_]v?\d+(\.\d+)*(-[a-zA-Z0-9]+(\.\d+)?)?$", false),
    ] {
        let builder = crate::RegexBuilder::new("ProvenEndCount", pattern)
            .dialect(crate::dialect::Dialect::Rust);
        let (tokens, facts) = builder
            .build_reporting()
            .expect("test fixture must compile or produce the expected match");
        assert_eq!(
            facts.plans.count.backend,
            PlanBackend::CountKernel(if boundary {
                CountKernel::EndAnchored
            } else {
                CountKernel::Reverse
            }),
            "{pattern}"
        );
        assert_eq!(facts.plans.count.captures, CapturePlan::Erased);
        assert_eq!(facts.operations.count().plan, facts.plans.count);
        let output = tokens.to_string();
        let count = public_count_body(&output, "ProvenEndCount");
        let marker = if boundary {
            "is_some_and"
        } else {
            "terminal_byte"
        };
        assert!(count.contains(marker), "{pattern}: {count}");
        if boundary {
            let ascii = pattern.starts_with("(?-u:");
            if ascii {
                let entry = count
                    .find("dfa_find_any_start (& single_count_r_tables ()")
                    .expect("test fixture must compile or produce the expected match");
                assert!(
                    count
                        .find(marker)
                        .expect("test fixture must compile or produce the expected match")
                        < entry,
                    "{count}"
                );
                let tables =
                    public_module_function_body(&output, "ProvenEndCount", "single_count_r_tables");
                assert!(
                    tables.contains("trans : & SINGLE_COUNT_R_TRANS"),
                    "{tables}"
                );
                assert!(tables.contains("quit_non_ascii : false"), "{tables}");
            } else {
                // A Unicode boundary quits lazily, at the first non-ASCII byte read.
                let entry = count
                    .find("single_count_exists (bytes) . unwrap_or_else")
                    .expect("test fixture must compile or produce the expected match");
                assert!(
                    count
                        .find(marker)
                        .expect("test fixture must compile or produce the expected match")
                        < entry,
                    "{count}"
                );
                let walk =
                    public_module_function_body(&output, "ProvenEndCount", "single_count_exists");
                assert!(walk.contains("as_rchunks"), "{walk}");
            }
            assert!(
                count.contains("run_from (bytes , 0) . is_some ()"),
                "{count}"
            );
            assert!(
                count.contains(if ascii {
                    "is_word_end_ascii"
                } else {
                    "is_word_end ("
                }),
                "{count}"
            );
            // The fallback is the table when the rescue keeps it, else the
            // capture-free compact span.
            let fallback = public_module_function_body(&output, "ProvenEndCount", "run_from");
            if fallback.contains("compact_find_span (bytes , from)") {
                let span =
                    public_module_function_body(&output, "ProvenEndCount", "compact_find_span");
                assert!(span.contains("direct_find_span"), "{span}");
                assert!(!span.contains("captures"), "{span}");
            } else {
                assert!(
                    fallback.contains("f_find_end (bytes , from , TERMINATOR)"),
                    "{fallback}"
                );
            }
            let assertions = format!("let ascii = {ascii:?};");
            builder.assert_native(
                &(assertions
                    + r#"for (haystack, span) in [
                ("", None),
                ("abc", Some((0, 3))),
                ("abc!", None),
                ("abc\n", None),
                ("a[b", Some((2, 3))),
                ("é", (!ascii).then_some((0, 2))),
                ("éa", Some((if ascii { 2 } else { 0 }, 3))),
            ] {
                assert_eq!(
                    NativeMatcher.find(haystack).map(|m| (m.start(), m.end())),
                    span,
                    "{haystack:?}"
                );
            }"#),
            );
        } else {
            let entry = count
                .find("segmented_suffix_hybrid (bytes)")
                .expect("test fixture must compile or produce the expected match");
            assert!(
                count
                    .find(marker)
                    .expect("test fixture must compile or produce the expected match")
                    < entry,
                "{count}"
            );
            let hybrid =
                public_module_function_body(&output, "ProvenEndCount", "segmented_suffix_hybrid");
            assert!(
                hybrid.contains("bytes . len () < 1024 || bytes [bytes . len () - 1] >= 0x80"),
                "{hybrid}"
            );
            assert!(
                hybrid.contains("return __segmented_suffix_reverse :: is_match (bytes)"),
                "{hybrid}"
            );
            assert!(
                hybrid.ends_with("segmented_suffix_match (bytes)"),
                "{hybrid}"
            );
            let nested = direct_item_body(&hybrid, "mod", "__segmented_suffix_reverse");
            let boolean = direct_item_body(&nested, "fn", "is_match");
            assert!(
                boolean.contains("find_start (bytes , len , from) . is_some ()"),
                "{boolean}"
            );
            let reverse = direct_item_body(&nested, "fn", "find_start");
            assert!(
                reverse.contains(
                    "dfa_find_any_start (& r_tables () , bytes , end , floor , TERMINATOR)"
                ),
                "{reverse}"
            );
            let tables = direct_item_body(&nested, "fn", "r_tables");
            assert!(tables.contains("trans : & R_TRANS"), "{tables}");
            assert!(tables.contains("quit_non_ascii : false"), "{tables}");
            let parser =
                public_module_function_body(&output, "ProvenEndCount", "segmented_suffix_match");
            assert!(parser.contains("segmented_suffix_base (bytes , bytes . len ()) || segmented_suffix_release (bytes , true) || segmented_suffix_release (bytes , false)"),
                "{parser}");
            let base =
                public_module_function_body(&output, "ProvenEndCount", "segmented_suffix_base");
            assert!(base.contains("is_digit (ch)"), "{base}");
            assert!(base.contains("bytes [pos - 1] != 46"), "{base}");
            assert!(base.contains("bytes [pos - 1] == 118"), "{base}");
            assert!(
                base.contains("bytes [pos - 1] == 45 || bytes [pos - 1] == 95"),
                "{base}"
            );
            let release =
                public_module_function_body(&output, "ProvenEndCount", "segmented_suffix_release");
            assert!(release.contains("if numeric_tail"), "{release}");
            assert!(release.contains("if pos == end"), "{release}");
            assert!(release.contains("bytes [pos - 1] != 46"), "{release}");
            assert!(
                release
                    .contains("bytes [pos - 1] == 45 && segmented_suffix_base (bytes , pos - 1)"),
                "{release}"
            );
            for body in [
                &count, &hybrid, &boolean, &reverse, &parser, &base, &release,
            ] {
                for forbidden in ["run_from", "captures", "slots"] {
                    assert!(!body.contains(forbidden), "{body}");
                }
            }
            builder.assert_native(
                r#"for (haystack, total) in [
                ("-1", 1),
                ("_v1.2", 1),
                ("-1-beta", 1),
                ("-1-beta.2", 1),
                ("-١", 1),
                ("-1-beta.٢", 1),
                ("", 0),
                ("-v", 0),
                ("-1-", 0),
                ("-1-beta.", 0),
                ("-1-é", 0),
                ("-1\n", 0),
            ] {
                assert_eq!(
                    NativeMatcher.count(haystack),
                    total,
                    "{haystack:?}"
                );
            }"#,
            );
        }
    }
    for pattern in [r"\<[^\[\]]*\>[ ]*$", r"(?m)\<[^\[\]]*\>$"] {
        let (tokens, _) = crate::RegexBuilder::new("InternalOrLineBoundary", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .build_reporting()
            .expect("test fixture must compile or produce the expected match");
        let output = tokens.to_string();
        let module = direct_item_body(&output, "mod", "__regexity_internalorlineboundary");
        if pattern.starts_with("(?m)") {
            assert!(output.contains("impl_regex ! (@ ltr_span InternalOrLineBoundary , __regexity_internalorlineboundary"),
                "{pattern}: {output}");
            let callback = direct_item_body(&module, "fn", "run_span_from");
            assert!(callback.contains("compact_find_span"), "{callback}");
        } else {
            let count = public_count_body(&output, "InternalOrLineBoundary");
            assert!(
                count.contains("dfa_find_any_start") || count.contains("single_count_exists"),
                "{count}"
            );
        }
        assert!(
            !module.contains("bytes . last () . is_some_and (| byte | byte . is_ascii ())"),
            "{pattern}: {module}"
        );
    }
}

#[test]
fn an_end_anchored_required_atom_is_not_a_single_match_start() {
    let builder = crate::RegexBuilder::new("ReleaseSuffixFloor", r"(\w+)[-_](release|version)$")
        .dialect(crate::dialect::Dialect::Rust);
    let (tokens, facts) = builder.build_reporting().expect("pattern compiles");
    assert_eq!(facts.backends.chosen, PlanBackend::Cps);
    assert_eq!(
        facts.plans.count.backend,
        PlanBackend::CountKernel(CountKernel::ReverseAutomaton)
    );
    assert_eq!(
        facts.plans.count.candidate,
        CandidateSource::ReverseRequiredAtom
    );
    assert_eq!(facts.plans.count.advance, AdvancePlan::SingleResult);
    assert_eq!(facts.plans.count.anchor, AnchorPlan::End);
    assert_eq!(facts.plans.count.captures, CapturePlan::Erased);
    assert_eq!(facts.operations.count().plan, facts.plans.count);
    assert!(
        facts
            .operations
            .count()
            .backends
            .iter()
            .find(|attempt| attempt.backend == facts.plans.count.backend)
            .expect("the selected count route is reported")
            .complexity
            .per_byte_worst_case_is_proven()
    );
    let source = tokens.to_string();
    let count = public_count_body(&source, "ReleaseSuffixFloor");
    let nested = direct_item_body(&count, "mod", "__regexity_releasesuffixfloor_end_count");
    assert!(
        count.contains(
            "usize :: from (__regexity_releasesuffixfloor_end_count :: is_match (bytes))"
        ),
        "{count}"
    );
    let boolean = direct_item_body(&nested, "fn", "is_match");
    assert!(
        boolean.contains("find_start (bytes , len , from) . is_some ()"),
        "{boolean}"
    );
    let reverse = direct_item_body(&nested, "fn", "find_start");
    assert!(
        reverse.contains("end . checked_sub (6 as usize) ?"),
        "{reverse}"
    );
    assert!(
        reverse.contains("dfa_find_any_start (& r_tables () , bytes , end , floor , TERMINATOR)"),
        "{reverse}"
    );
    let tables = direct_item_body(&nested, "fn", "r_tables");
    assert!(tables.contains("trans : & R_TRANS"), "{tables}");
    assert!(tables.contains("quit_non_ascii : false"), "{tables}");
    for body in [&count, &boolean, &reverse] {
        for forbidden in ["run_from", "run_forward", "slots", "captures"] {
            assert!(!body.contains(forbidden), "{body}");
        }
    }
    let analyzed = builder
        .analyze()
        .expect("test fixture must compile or produce the expected match");
    let dfa = compile(&analyzed.root, b'\n', false)
        .expect("test fixture must compile or produce the expected match");
    let reverse = &dfa.reverse;
    let tables = crate::dfa_search::DfaTables {
        byte_classes: &reverse.byte_classes,
        class_count: reverse.class_count,
        trans: &reverse.trans,
        eoi_match: &reverse.eoi_match,
        starts: &reverse.starts,
        quit_non_ascii: dfa.quit_non_ascii,
        premultiplied: false,
        row_shift: 0,
        ordinary_limit: 0,
    };
    for (haystack, accepted) in [
        ("a-release", true),
        ("long_version", true),
        ("é-release", true),
        ("", false),
        ("release", false),
        ("-release", false),
        ("a-release!", false),
        ("a-version\n", false),
    ] {
        assert_eq!(
            matches!(
                crate::dfa_search::find_any_start(
                    &tables,
                    haystack.as_bytes(),
                    haystack.len(),
                    0,
                    b'\n'
                ),
                crate::dfa_search::DfaOutcome::Found(_)
            ),
            accepted,
            "{haystack:?}"
        );
    }
}

#[test]
fn trailing_byte_classes_are_authoritative_guarded_forward_candidates() {
    for (name, pattern, bytes) in [
        ("LiteralClassProbe", r"[a-z]*[Q]\z", false),
        ("RangeClassProbe", r"[a-z]*[Q-Z]\z", false),
        ("FoldedClassProbe", r"[a-z]*(?i:[q])\z", false),
        ("NegatedClassProbe", r"[a-z]*[^a-z]\z", true),
    ] {
        let builder = crate::RegexBuilder::new(name, pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .bytes(bytes);
        let facts = builder.codegen_facts().expect("pattern compiles");
        assert_eq!(facts.backends.chosen, PlanBackend::Cps, "{pattern}");
        assert_eq!(
            facts.plans.find.candidate,
            CandidateSource::CharacterClass,
            "{facts:#?}"
        );
        assert_eq!(facts.plans.find.required.position, RequiredPosition::End);
        assert!(matches!(
            facts.plans.find.required.content,
            RequiredContent::Class { run: 1, .. }
        ));
        let (tokens, _) = builder.build_reporting().expect("pattern compiles");
        let out = tokens.to_string();
        assert!(
            out.contains("bytes [bytes . len () - 1]"),
            "{pattern}: the selected class candidate must lower its fixed-end probe: {out}"
        );
    }
}

#[test]
fn endz_class_probes_validate_each_dialect_end_position() {
    for (name, pattern, dialect, predicate) in [
        (
            "EndZClassProbe",
            r"[a-z]*[Q]\Z",
            crate::dialect::Dialect::Pcre,
            "is_end_z",
        ),
        (
            "EndZAnyClassProbe",
            r"[a-z]*[Q]\Z",
            crate::dialect::Dialect::Java,
            "ends_with",
        ),
    ] {
        let builder = crate::RegexBuilder::new(name, pattern).dialect(dialect);
        let facts = builder.codegen_facts().expect("pattern compiles");
        assert_eq!(facts.plans.find.candidate, CandidateSource::CharacterClass);
        assert_eq!(facts.plans.find.required.position, RequiredPosition::EndZ);
        let (tokens, _) = builder.build_reporting().expect("pattern compiles");
        assert!(
            tokens.to_string().contains(predicate),
            "{pattern}: the class probe must validate the dialect's admissible end"
        );
    }
}

#[test]
fn trailing_class_probe_declines_without_one_byte_soundness() {
    for pattern in [r"[a-z]*[^a-z]\z", r"[a-z]*[é]\z", r"[a-z]*\p{L}\z"] {
        let facts = crate::RegexBuilder::new("WideClassProbeDecline", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .codegen_facts()
            .expect("pattern compiles");
        assert_ne!(
            facts.plans.find.candidate,
            CandidateSource::CharacterClass,
            "{pattern}: a Unicode-width tail must not claim a fixed byte offset"
        );
    }
}

#[test]
fn dense_trailing_class_keeps_the_existing_plan() {
    let builder = crate::RegexBuilder::new("DenseClassControl", r"[a-z]*[a-z]\z")
        .dialect(crate::dialect::Dialect::Rust);
    let facts = builder.codegen_facts().expect("pattern compiles");
    assert_ne!(facts.plans.find.candidate, CandidateSource::CharacterClass);
    let (tokens, _) = builder.build_reporting().expect("pattern compiles");
    assert!(
        !tokens.to_string().contains("bytes [bytes . len () - 1]"),
        "a class no more selective than the existing forward fact must not add a probe"
    );
}

#[test]
fn forced_reverse_also_rejects_on_the_sound_class_probe() {
    let (tokens, facts) = crate::RegexBuilder::new("ForcedReverseClassProbe", r"[a-z]*[Q-Z]\z")
        .dialect(crate::dialect::Dialect::Rust)
        .force_backend(PlanBackend::Reverse)
        .build_reporting()
        .expect("forcing reverse succeeds");
    assert_eq!(facts.backends.chosen, PlanBackend::Reverse);
    let out = tokens.to_string();
    let run_from = out
        .rfind("pub fn run_from")
        .expect("the reverse entry point is emitted");
    let run_from = &out[run_from..];
    let guard = run_from
        .find("bytes [bytes . len () - 1]")
        .expect("the fixed-end class guard is emitted");
    let walk = run_from
        .find("find_start (bytes")
        .expect("the reverse walk is emitted");
    assert!(
        guard < walk,
        "the class guard must precede the reverse walk"
    );
}

/// The other half: a pattern with no required trailing literal at all (the
/// same shape `an_end_anchored_pattern_with_no_forward_candidate_selects_the_reverse_backend`
/// uses) must not carry a guard with nothing to check -- an always-true
/// probe would cost a few branches on every call for zero rejection power.
#[test]
fn reverse_candidate_without_a_trailing_literal_carries_no_probe() {
    let builder = crate::RegexBuilder::new("ReverseNoLiteralProbe", r"[a-z]*\z")
        .dialect(crate::dialect::Dialect::Rust)
        .force_backend(PlanBackend::Reverse);
    let (tokens, facts) = builder
        .build_reporting()
        .expect("forcing the reverse backend on a bare end-anchored pattern must succeed");
    assert!(
        facts
            .backends
            .iter()
            .any(|attempt| attempt.backend == PlanBackend::Reverse && attempt.outcome.is_ok()),
        "the primary portfolio must compare the reverse candidate"
    );
    let out = tokens.to_string();
    assert!(
        !out.contains("suffix_found"),
        "a pattern with no required trailing literal must not carry the probe: {out}"
    );
}

/// Gap 3: the general end-anchored `count()` fallback used to re-scan the
/// haystack from byte zero with the forward continuation-passing engine even
/// when a bounded reverse candidate was available for the very same
/// pattern. When `opts.reverse()` succeeds, `RegexCountBody::EndAnchored`'s
/// `run_from(bytes, 0)` call is replaced with
/// `RegexCountBody::EndAnchoredReverse`'s call into a sibling module built
/// from `emit_reverse_count`, so `count()` pays for one backward walk
/// instead of one forward-from-zero attempt.
///
/// The ambiguous unbounded prefix is the kind of shape whose old generic
/// end-count fallback could rescan forward from byte zero. Ordinary planning
/// must now expose a bounded reverse route for both the primary operation and
/// count, regardless of whether count reaches it through the primary reverse
/// module or its own `ReverseAutomaton` candidate.
#[test]
fn end_anchored_count_routes_through_the_reverse_backend_when_available() {
    let builder = crate::RegexBuilder::new("CountReverseRouted", r"(?:a|aa)*\z")
        .dialect(crate::dialect::Dialect::Rust);
    let analyzed = builder.analyze().expect("pattern compiles");
    assert!(
        analyzed.ctx.reverse().is_some(),
        "the reverse backend must be structurally eligible for this pattern"
    );
    let facts = builder.codegen_facts().expect("pattern compiles");
    assert!(
        facts
            .backends
            .iter()
            .any(|attempt| attempt.backend == PlanBackend::Reverse && attempt.outcome.is_ok()),
        "the primary portfolio must compare the reverse candidate"
    );
    assert!(
        matches!(
            facts.plans.count.backend,
            PlanBackend::CountKernel(CountKernel::Reverse | CountKernel::ReverseAutomaton)
        ),
        "count must select a reverse candidate as its authoritative plan: {:?}",
        facts.plans.count
    );
    assert_ne!(facts.plans.count.candidate, CandidateSource::EveryPosition);

    let (tokens, _) = builder.build_reporting().expect("pattern compiles");
    let out = tokens.to_string();
    assert!(
        out.contains("find_start"),
        "count() must execute a reverse walk rather than the forward-from-zero fallback: {out}"
    );
}

#[test]
fn p12_probe_remaining_count_fixtures() {
    for pattern in [
        r"; {0,2}(?:Ideos |IDEOS )([^;/]{1,50}\s{0,5}|\s{0,5})Build",
        r"(?:foo)?bar[0-9]+",
        r"((?:a|aa)+)z",
        r"(foo|bar)[a-z]+",
        r"[a-z]+@[a-z]+",
        r"(?:foo.*bar)",
        r"",
        r"a*",
        r"(a*)*",
    ] {
        let facts = crate::RegexBuilder::new("Probe", pattern)
            .bytes(true)
            .unicode(false)
            .codegen_facts()
            .expect("pattern compiles");
        eprintln!(
            "{pattern:?}: {:?} {:?}",
            facts.plans.count.backend,
            facts.operations.count().backends
        );
    }
}

#[test]
fn absolute_end_content_guards_admit_capture_free_reverse_count() {
    for pattern in [
        r"\s*(?P<name>.+?)\s*=\s*(?P<module>[\w.]+)\s*(:\s*(?P<attr>[\w.]+))?\s*(?P<extras>\[.*\])?\s*$",
        r"([\.*\}]|\{([^\}]*,)?)s([ac]|\[[ac]{2}\]|\{[ac,]{3}\})ss(,[^\}]*\}|\})?$",
    ] {
        let (tokens, facts) = crate::RegexBuilder::new("GuardedReverseCount", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .build_reporting()
            .expect("pattern compiles");
        assert_eq!(
            facts.plans.count.backend,
            PlanBackend::CountKernel(CountKernel::ReverseAutomaton),
            "{pattern}"
        );
        let out = tokens.to_string();
        let count = selected_count::body(tokens, "GuardedReverseCount");
        let terminal = count.find("terminal_byte").expect("terminal proof");
        let content = count
            .find("contains_byte")
            .or_else(|| count.find("REQUIRED_LITERAL"))
            .expect("mandatory content");
        assert!(terminal < content, "{count}");
        assert!(
            content
                < count
                    .find("_end_count :: is_match (bytes)")
                    .expect("test fixture must compile or produce the expected match"),
            "{count}"
        );
        assert!(count.contains("_end_count :: is_match (bytes)"), "{count}");
        assert!(count.contains("inline (never)"), "{count}");
        assert!(!count.contains("run_from (bytes , 0)"), "{count}");
        if facts.backends.chosen == PlanBackend::Reverse {
            assert!(out.contains("impl_regex ! (@ ltr_span_memo "), "{out}");
        }
    }
}

#[test]
fn absolute_end_reverse_count_survives_unbounded_primary_rerouting() {
    for pattern in [
        r"(?P<bw>best|worst|b|w)(?P<type>video|audio|v|a)?(?P<mod>\*)?(?:\.(?P<n>[1-9]\d*))?$",
        r"(best|worst|b|w)(video|audio|v|a)?(\*)?(?:\.([1-9]\d*))?$",
        r"(best|worst|b|w)(video|audio|v|a)?(\*)?(?:\.([1-9][0-9]*))?$",
    ] {
        let (tokens, facts) = crate::RegexBuilder::new("PortableReverseCount", pattern)
            .dfa(false)
            .dialect(crate::dialect::Dialect::Rust)
            .build_reporting()
            .expect("pattern compiles");
        assert_eq!(facts.backends.chosen, PlanBackend::Nfa, "{pattern}");
        assert_eq!(
            facts.plans.count.backend,
            PlanBackend::CountKernel(CountKernel::Reverse),
            "{pattern}",
        );
        assert!(
            chosen_complexity(&facts.operations.count().backends).per_byte_worst_case_is_proven(),
            "{pattern}",
        );
        let out = tokens.to_string();
        let count = out.rsplit_once("pub fn count").expect("selected count").1;
        assert!(out.contains("mod reverse_count"), "{out}");
        assert!(
            count.contains("reverse_count :: is_match (bytes)"),
            "{count}"
        );
        assert!(!count.contains("count_spans"), "{count}");
    }
}

#[test]
fn reverse_primary_connects_absolute_end_selected_count_to_the_public_operation() {
    let (tokens, facts) = crate::RegexBuilder::new(
        "ReverseCountConnected",
        r"\s*(?P<name>.+?)\s*=\s*(?P<module>[\w.]+)\s*(:\s*(?P<attr>[\w.]+))?\s*(?P<extras>\[.*\])?\s*$",
    )
        .dialect(crate::dialect::Dialect::Rust)
        .build_reporting()
        .expect("pattern compiles");
    assert_eq!(facts.backends.chosen, PlanBackend::Reverse);
    let out = tokens.to_string();
    assert!(out.contains("pub fn count"), "{out}");
    assert!(out.contains("impl_regex ! (@ ltr_span_memo "), "{out}");
    let (primary, count) = out.rsplit_once("pub fn count").expect("selected count");
    assert!(primary.contains("native_lazy_find_start ("), "{primary}");
    assert!(
        !primary.contains("native_lazy_find_any_start ("),
        "{primary}"
    );
    assert!(count.contains("native_lazy_find_any_start ("), "{count}");
    assert!(!count.contains("native_lazy_find_start ("), "{count}");
}

#[test]
fn eager_reverse_count_stops_at_acceptance_without_changing_primary_spans() {
    for pattern in [r"(([0-9]+)x([0-9]+)[^0-9]*)$", r"(\+.*|[.-]dev\..*)$"] {
        let (tokens, facts) = crate::RegexBuilder::new("EagerReverseCount", pattern)
            .dfa(false)
            .dialect(crate::dialect::Dialect::Rust)
            .build_reporting()
            .expect("pattern compiles");
        assert_eq!(facts.backends.chosen, PlanBackend::Nfa);
        assert_eq!(
            facts.plans.count.backend,
            PlanBackend::CountKernel(CountKernel::ReverseAutomaton),
        );
        let out = tokens.to_string();
        let (primary, count) = out.rsplit_once("pub fn count").expect("selected count");
        assert!(!primary.contains("dfa_find_any_start"), "{primary}");
        assert!(count.contains("dfa_find_any_start (& r_tables"), "{count}");
        assert!(!count.contains(":: find_start (& r_tables"), "{count}");

        let (tokens, facts) = crate::RegexBuilder::new("EagerReversePrimary", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .force_backend(PlanBackend::Reverse)
            .build_reporting()
            .expect("pattern compiles");
        assert_eq!(facts.backends.chosen, PlanBackend::Reverse);
        let out = tokens.to_string();
        let primary = out
            .rsplit_once("pub fn count")
            .map_or(out.as_str(), |(primary, _)| primary);
        assert!(primary.contains("find_start (& r_tables"), "{primary}");
        assert!(!primary.contains("dfa_find_any_start"), "{primary}");
    }
}

#[test]
fn banded_anchored_count_keeps_the_long_nfa_arm_capture_free() {
    let (tokens, facts) = crate::RegexBuilder::new(
        "BandedArrayCount",
        r"^(?:non-empty-)?(?:list|array)<[^>]*?([\w\\]+)>$",
    )
    .dialect(crate::dialect::Dialect::Rust)
    .build_reporting()
    .expect("pattern compiles");
    assert_eq!(facts.backends.chosen, PlanBackend::Nfa);
    assert_eq!(
        facts.plans.count.backend,
        PlanBackend::CountKernel(CountKernel::Anchored),
    );
    assert!(facts.operations.find().dispatch.banded);
    assert!(!facts.operations.count().dispatch.banded);
    let out = tokens.to_string();
    let count = public_count_body(&out, "BandedArrayCount");
    assert_eq!(facts.plans.count.captures, CapturePlan::Erased);
    assert_eq!(facts.plans.count.advance, AdvancePlan::SingleResult);
    assert_eq!(facts.operations.count().plan, facts.plans.count);
    for prefix in ["non-empty-list<", "non-empty-array<", "list<", "array<"] {
        assert!(count.contains(&format!("b\"{prefix}\"")), "{count}");
    }
    assert!(count.contains("bytes . len () < MIN_LEN"), "{count}");
    assert!(count.contains("bytes . last () != Some (& 62)"), "{count}");
    assert!(
        count.contains("bytes . len () > prefix . len () + 1"),
        "{count}"
    );
    assert!(
        count.contains("prev_char_boundary (bytes , anchored_terminal_end)"),
        "{count}"
    );
    assert!(count.contains("is_word_char (character)"), "{count}");
    assert!(count.contains(r"character == '\\'"), "{count}");
    assert!(
        count.contains("scan_to (bytes , prefix . len () , & [62]) == anchored_terminal_end"),
        "{count}"
    );
    for forbidden in [
        "run_from",
        "run_span_from",
        "count_spans",
        "slots",
        "long ::",
    ] {
        assert!(!count.contains(forbidden), "{count}");
    }
    assert!(out.contains("pub fn run_span_from"), "{out}");
}

#[test]
fn anchored_literal_count_rejects_prefix_misses_before_global_literal_scans() {
    let pattern = r#"(?s)^automatic (aggressive )?(vacuum|analyze) of table "([^"]+)"(.*)$"#;
    let (tokens, facts) = crate::RegexBuilder::new("AnchoredLiteralCount", pattern)
        .dialect(crate::dialect::Dialect::Rust)
        .build_reporting()
        .expect("pattern compiles");
    assert_eq!(
        facts.plans.count.backend,
        PlanBackend::CountKernel(CountKernel::Anchored),
    );
    let out = tokens.to_string();
    let count = public_count_body(&out, "AnchoredLiteralCount");
    let first = count.find("decode_char (bytes , 0)").expect("FIRST guard");
    let prefix = count
        .find("bytes . starts_with (b\"automatic \")")
        .expect("mandatory prefix guard");
    let entry = count
        .find("for prefix in")
        .expect("finite anchored record parser");
    assert!(first < prefix && prefix < entry, "{count}");
    for prefix in [
        r#"automatic aggressive vacuum of table \""#,
        r#"automatic aggressive analyze of table \""#,
        r#"automatic vacuum of table \""#,
        r#"automatic analyze of table \""#,
    ] {
        assert!(count.contains(prefix), "{count}");
    }
    assert!(
        count.contains("scan_to (bytes , prefix . len () , & [34])"),
        "{count}"
    );
    assert!(
        count.contains(
            "anchored_record_end > prefix . len () && anchored_record_end < bytes . len ()"
        ),
        "{count}"
    );
    assert!(count.contains("return 1"), "{count}");
    assert_eq!(facts.plans.count.captures, CapturePlan::Erased);
    assert_eq!(facts.plans.count.advance, AdvancePlan::SingleResult);
    assert_eq!(facts.operations.count().plan, facts.plans.count);
    for forbidden in ["run_from", "run_span_from", "count_spans", "slots"] {
        assert!(!count.contains(forbidden), "{count}");
    }

    for (pattern, heuristics) in [
        (pattern, false),
        (
            r#"(?si)^automatic (aggressive )?(vacuum|analyze) of table "([^"]+)"(.*)$"#,
            true,
        ),
    ] {
        let (tokens, _) = crate::RegexBuilder::new("NoExactPrefixCount", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .heuristics(heuristics)
            .build_reporting()
            .expect("pattern compiles");
        let out = tokens.to_string();
        let count = public_count_body(&out, "NoExactPrefixCount");
        assert!(
            !count.contains("bytes . starts_with (b\"automatic \")"),
            "{count}"
        );
    }
}

#[test]
fn anchored_count_prefix_uses_the_haystack_encoding() {
    for bytes in [false, true] {
        let pattern = if bytes {
            r"(?-u:^\x89\xaa(a|aa)+$)"
        } else {
            r"^\x89\xaa(a|aa)+$"
        };
        let (tokens, facts) = crate::RegexBuilder::new("EncodedPrefix", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .bytes(bytes)
            .build_reporting()
            .expect("pattern compiles");
        assert_eq!(
            facts.plans.count.backend,
            PlanBackend::CountKernel(CountKernel::Anchored),
        );
        let out = tokens.to_string();
        let count = out.rsplit_once("pub fn count").expect("selected count").1;
        if bytes {
            assert!(count.contains("bytes [0] as char"), "{count}");
            assert!(!count.contains("decode_char (bytes , 0)"), "{count}");
            assert!(
                count.contains(r#"bytes . starts_with (b"\x89\xAA")"#),
                "{count}"
            );
            assert!(!count.contains(r"\xC2\x89\xC2\xAA"), "{count}");
        } else {
            assert!(count.contains("decode_char (bytes , 0)"), "{count}");
            assert!(
                count.contains(r#"bytes . starts_with (b"\xC2\x89\xC2\xAA")"#),
                "{count}"
            );
        }
    }
}

#[test]
fn optional_count_prefixes_keep_consumed_and_skipped_paths() {
    for (pattern, expected) in [
        (
            r"^(?:non-empty-)?(?:list|array)<[^>]*?([\w\\]+)>$",
            vec!["array<", "list<", "non-empty-array<", "non-empty-list<"],
        ),
        (r"^a?ab([0-9]+)$", vec!["aab", "ab"]),
        (r"^a??ab([0-9]+)$", vec!["aab", "ab"]),
        (
            r"^(?:xy)?(?:ab|ac)([0-9]+)$",
            vec!["ab", "ac", "xyab", "xyac"],
        ),
    ] {
        let builder = crate::RegexBuilder::new("OptionalPrefix", pattern)
            .dialect(crate::dialect::Dialect::Rust);
        let analyzed = builder.analyze().expect("pattern compiles");
        let parsed = parse(pattern, RegexOptions::NONE)
            .expect("test fixture must compile or produce the expected match");
        let mut prefixes = crate::emit::regex::optional_literal_count_prefixes(&parsed.root)
            .unwrap_or_else(|| panic!("finite mandatory prefixes: {pattern}: {:?}", parsed.root));
        prefixes.sort();
        assert_eq!(prefixes, expected, "{pattern}");
        let (out, count) = emitted_count_proof(&builder, "OptionalPrefix");
        if pattern == r"^(?:non-empty-)?(?:list|array)<[^>]*?([\w\\]+)>$" {
            assert!(
                expected
                    .iter()
                    .all(|prefix| count.contains(&format!("b\"{prefix}"))),
                "both consumed and skipped reduced paths must be validated: {pattern}: {count}"
            );
        } else {
            if pattern == r"^a?ab([0-9]+)$" {
                assert!(
                    crate::emit::regex::optional_literal_count_prefixes(&analyzed.root).is_none(),
                    "merged bounded run is not an optional-prefix syntax node"
                );
            } else if pattern == r"^a??ab([0-9]+)$" {
                let mut reduced_prefixes =
                    crate::emit::regex::optional_literal_count_prefixes(&analyzed.root)
                        .expect("test fixture must compile or produce the expected match");
                reduced_prefixes.sort();
                assert_eq!(reduced_prefixes, expected);
            }
            assert!(
                count.contains("single_count_f_is_match (bytes , 0"),
                "{count}"
            );
            let boolean =
                public_module_function_body(&out, "OptionalPrefix", "single_count_f_is_match");
            assert!(boolean.contains("single_count_f_find_any_end"), "{boolean}");
            assert!(boolean.contains("DfaOutcome :: Found"), "{boolean}");
            let early =
                public_module_function_body(&out, "OptionalPrefix", "single_count_f_find_any_end");
            assert!(
                early.contains("single_count_f_walk :: < true , false , false >"),
                "{early}"
            );
            let walk = public_module_function_body(&out, "OptionalPrefix", "single_count_f_walk");
            assert!(walk.contains("single_count_f_tables"), "{walk}");
            let tables =
                public_module_function_body(&out, "OptionalPrefix", "single_count_f_tables");
            assert!(
                tables.contains("trans : & SINGLE_COUNT_F_TRANS"),
                "{tables}"
            );
            assert!(tables.contains("quit_non_ascii : false"), "{tables}");
            let dfa = analyzed
                .ctx
                .dfa
                .as_deref()
                .or_else(|| analyzed.ctx.operation_dfa())
                .expect("the emitted Boolean Count uses the compiled forward program");
            let forward = &dfa.forward;
            let tables = crate::dfa_search::DfaTables {
                byte_classes: &forward.byte_classes,
                class_count: forward.class_count,
                trans: &forward.trans,
                eoi_match: &forward.eoi_match,
                starts: &forward.starts,
                quit_non_ascii: dfa.quit_non_ascii,
                premultiplied: false,
                row_shift: 0,
                ordinary_limit: 0,
            };
            let positives = expected
                .iter()
                .flat_map(|prefix| [format!("{prefix}7"), format!("{prefix}123")]);
            let negatives = [
                "", "b7", "a7", "aaab7", "ab", "abx", "ab7\n", "zaab7", "xy7", "xyab", "xyxyab7",
                "xyad7",
            ];
            for (haystack, accepted) in positives
                .map(|haystack| (haystack, true))
                .chain(negatives.map(|haystack| (haystack.to_owned(), false)))
            {
                assert_eq!(
                    matches!(
                        crate::dfa_search::find_any_end(
                            &tables,
                            haystack.as_bytes(),
                            0,
                            dfa.terminator
                        ),
                        crate::dfa_search::DfaOutcome::Found(_)
                    ),
                    accepted,
                    "{pattern}: {haystack:?}"
                );
            }
        }
    }
    for pattern in [
        r"(?i)^(?:xy)?(?:ab|ac)([0-9]+)$",
        r"^a?b([0-9]+)$",
        r"^(?:xy)*(?:ab|ac)([0-9]+)$",
        r"(?m)^(?:xy)?(?:ab|ac)([0-9]+)$",
    ] {
        let analyzed = crate::RegexBuilder::new("NoOptionalPrefix", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .analyze()
            .expect("pattern compiles");
        assert!(
            crate::emit::regex::optional_literal_count_prefixes(&analyzed.root).is_none(),
            "{pattern}"
        );
    }
}

#[test]
fn nonabsolute_reverse_primary_preserves_count_iteration() {
    let builder = crate::RegexBuilder::new(
        "ReverseEndZCount",
        r"\s*(.+?)\s*=\s*([\w.]+)\s*(:\s*([\w.]+))?\s*(\[.*\])?\s*$",
    )
    .dialect(crate::dialect::Dialect::DotNet);
    let (tokens, facts) = builder.build_reporting().expect("pattern compiles");
    assert_eq!(facts.backends.chosen, PlanBackend::Cps);
    assert_eq!(
        facts.plans.count.backend,
        PlanBackend::CountKernel(CountKernel::ReverseAutomaton)
    );
    assert_eq!(facts.plans.count.lowering, LoweringMode::RuntimeDescriptor);
    assert_eq!(facts.plans.count.advance, AdvancePlan::SingleResult);
    assert_eq!(facts.plans.count.captures, CapturePlan::Erased);
    assert_eq!(facts.operations.count().plan, facts.plans.count);
    let out = tokens.to_string();
    assert!(
        out.contains("impl_regex ! (@ ltr_memo ReverseEndZCount , __regexity_reverseendzcount"),
        "{out}"
    );
    assert!(!out.contains("impl_regex ! (@ ltr_count "), "{out}");
    let count = public_count_body(&out, "ReverseEndZCount");
    assert!(
        count.contains("contains_byte (bytes , 0 , 61u8)"),
        "{count}"
    );
    assert!(count.contains("dfa_find_any_start_tail"), "{count}");
    assert!(
        count
            .find("contains_byte")
            .expect("test fixture must compile or produce the expected match")
            < count
                .find("dfa_find_any_start_tail")
                .expect("test fixture must compile or produce the expected match"),
        "{count}"
    );
    let callback = public_module_function_body(&out, "ReverseEndZCount", "run_from");
    assert!(
        callback.contains("contains_byte (bytes , from , 61u8)"),
        "{callback}"
    );
    assert!(callback.contains("Memo :: new"), "{callback}");
    assert!(
        callback.contains("run_forward_skip_run :: < NCAPS"),
        "{callback}"
    );
    assert!(callback.contains("memo : & mut memo"), "{callback}");
    assert!(!callback.contains("find_start"), "{callback}");
    assert_eq!(
        chosen_complexity(&facts.operations.count().backends),
        ComplexityBound::LinearBytes
    );
    let forced = builder
        .force_operation_backend(
            RegexOperation::Count,
            PlanBackend::CountKernel(CountKernel::Deterministic),
        )
        .codegen_facts()
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(forced.plans.count.backend, PlanBackend::Span);
    assert!(
        forced
            .operations
            .count()
            .backends
            .decline_reason(PlanBackend::CountKernel(CountKernel::Deterministic))
            .is_some()
    );
}

/// The other half of gap 3: with the reverse candidate structurally
/// unavailable (`heuristics(false)` disables it, the same switch
/// `reverse_attempt` itself checks), `count()` must fall back to the
/// original `RegexCountBody::EndAnchored` body rather than emit a module it
/// cannot use.
#[test]
fn end_anchored_count_falls_back_without_a_reverse_candidate() {
    let builder = crate::RegexBuilder::new("CountReverseUnavailable", r"x+needle[a-z]*\z")
        .dialect(crate::dialect::Dialect::Rust)
        .heuristics(false);
    let analyzed = builder.analyze().expect("pattern compiles");
    assert!(
        analyzed.ctx.reverse().is_none(),
        "heuristics(false) must disable the reverse candidate, matching reverse_attempt's own guard"
    );

    let (tokens, _) = builder.build_reporting().expect("pattern compiles");
    let out = tokens.to_string();
    assert!(
        !out.contains("_end_count"),
        "count() must not reference the reverse-backed module when no reverse candidate exists: {out}"
    );
}

#[test]
fn an_end_anchored_alternative_emits_a_constant_time_final_class_guard() {
    let (tokens, facts) = crate::RegexBuilder::new("ExtensionFilter", r".+\.(yaml|md)$")
        .dialect(crate::dialect::Dialect::Rust)
        .bytes(true)
        .unicode(false)
        .build_reporting()
        .expect("pattern compiles");

    assert_eq!(facts.plans.count.anchor, AnchorPlan::End);
    assert_eq!(
        facts.plans.count.backend,
        PlanBackend::CountKernel(CountKernel::ReverseAutomaton)
    );
    assert_eq!(facts.plans.count.advance, AdvancePlan::SingleResult);
    assert_eq!(facts.plans.count.captures, CapturePlan::Erased);
    assert_eq!(facts.operations.count().plan, facts.plans.count);
    let end_count = facts
        .operations
        .count()
        .backends
        .iter()
        .find(|attempt| attempt.backend == facts.plans.count.backend)
        .expect("the selected end-count lowering is reported");
    assert_eq!(end_count.complexity, ComplexityBound::LinearBytes);
    let out = tokens.to_string();
    assert!(
        out.contains(
            "impl_regex ! (@ ltr_span_operations ExtensionFilter , __regexity_extensionfilter"
        ),
        "the public count method must call the selected count lowering: {out}"
    );
    let count = public_count_body(&out, "ExtensionFilter");
    let final_guard = count
        .find("bytes [bytes . len () - 1]")
        .expect("count checks the final byte");
    let second_guard = count
        .find("probe_at")
        .or_else(|| count.find("contains_byte"))
        .expect("a secondary guard runs before the reverse DFA");
    let reverse_entry = count
        .rfind("__regexity_extensionfilter_end_count :: is_match (bytes)")
        .expect("the full reverse language validates the suffix");
    assert!(
        final_guard < second_guard && second_guard < reverse_entry,
        "the constant-time rejection must precede the reverse walk: {out}"
    );
    let nested = direct_item_body(&count, "mod", "__regexity_extensionfilter_end_count");
    let boolean = direct_item_body(&nested, "fn", "is_match");
    assert!(
        boolean.contains("find_start (bytes , len , from) . is_some ()"),
        "{boolean}"
    );
    let reverse = direct_item_body(&nested, "fn", "find_start");
    assert!(
        reverse.contains("end . checked_sub (2 as usize) ?"),
        "{reverse}"
    );
    assert!(
        reverse.contains("dfa_find_any_start (& r_tables () , bytes , end , floor , TERMINATOR)"),
        "{reverse}"
    );
    let tables = direct_item_body(&nested, "fn", "r_tables");
    assert!(tables.contains("trans : & R_TRANS"), "{tables}");
    assert!(tables.contains("quit_non_ascii : false"), "{tables}");
    for body in [&count, &boolean, &reverse] {
        for forbidden in ["run_from", "run_forward", "slots", "captures"] {
            assert!(!body.contains(forbidden), "{body}");
        }
    }
    let analyzed = crate::RegexBuilder::new("ExtensionFilter", r".+\.(yaml|md)$")
        .dialect(crate::dialect::Dialect::Rust)
        .bytes(true)
        .unicode(false)
        .analyze()
        .expect("test fixture must compile or produce the expected match");
    let dfa = compile(&analyzed.root, b'\n', true)
        .expect("test fixture must compile or produce the expected match");
    let reverse = &dfa.reverse;
    let tables = crate::dfa_search::DfaTables {
        byte_classes: &reverse.byte_classes,
        class_count: reverse.class_count,
        trans: &reverse.trans,
        eoi_match: &reverse.eoi_match,
        starts: &reverse.starts,
        quit_non_ascii: dfa.quit_non_ascii,
        premultiplied: false,
        row_shift: 0,
        ordinary_limit: 0,
    };
    for (haystack, accepted) in [
        ("a.yaml", true),
        ("a.md", true),
        ("x.y.yaml", true),
        ("", false),
        (".md", false),
        ("yaml", false),
        ("a.yml", false),
        ("a.md!", false),
        ("a.yaml\n", false),
    ] {
        assert_eq!(
            matches!(
                crate::dfa_search::find_any_start(
                    &tables,
                    haystack.as_bytes(),
                    haystack.len(),
                    0,
                    b'\n'
                ),
                crate::dfa_search::DfaOutcome::Found(_)
            ),
            accepted,
            "{haystack:?}"
        );
    }
}

#[test]
fn an_end_z_final_class_guard_checks_both_legal_match_ends() {
    let tokens = crate::RegexBuilder::new("FinalNewline", r".+(x|\n)$")
        .dialect(crate::dialect::Dialect::Pcre)
        .bytes(true)
        .unicode(false)
        .build()
        .expect("pattern compiles")
        .to_string();

    assert!(tokens.contains("bytes [bytes . len () - 1]"), "{tokens}");
    assert!(tokens.contains("bytes . len () - 1 - 1"), "{tokens}");
    assert!(
        tokens.contains("bytes . last () == :: core :: option :: Option :: Some (& 10)"),
        "{tokens}"
    );
}

#[test]
fn an_ambiguous_end_count_carries_the_runtime_matchers_bound() {
    let builder = crate::RegexBuilder::new("AmbiguousEndCount", r"(a|aa)*b$")
        .dialect(crate::dialect::Dialect::Rust)
        .bytes(true)
        .unicode(false);
    let analyzed = builder.analyze().expect("pattern compiles");
    let unfloored = CpsWorkBound::of(&analyzed.root).complexity();
    assert!(
        !unfloored.per_byte_worst_case_is_proven(),
        "the unfloored CPS matcher does not prove a linear end-count bound"
    );
    let states = u32::try_from(analyzed.ctx.nfa().expect("bounded Pike floor").insts.len())
        .expect("Pike state count fits in u32");
    assert!(states > 1, "the state-width factor must not disappear");
    let expected = ComplexityBound::LinearBytesTimesStates { states };

    let (tokens, facts) = builder.build_reporting().expect("pattern compiles");
    assert_eq!(facts.backends.chosen, PlanBackend::Nfa);
    assert_eq!(
        facts.operations.count().backends.chosen,
        PlanBackend::CountKernel(CountKernel::EndAnchored)
    );
    let attempt = facts
        .operations
        .count()
        .backends
        .iter()
        .find(|attempt| attempt.backend == PlanBackend::CountKernel(CountKernel::EndAnchored))
        .expect("the matcher-backed end-count lowering is compared");
    assert_eq!(attempt.complexity, expected);
    assert_ne!(attempt.complexity, ComplexityBound::LinearBytes);
    assert!(attempt.complexity.per_byte_worst_case_is_proven());

    // End-count's direct call (or DFA Quit fallback) now enters the bounded floor.
    let source = tokens.to_string();
    let count = public_count_body(&source, "AmbiguousEndCount");
    assert!(
        count.contains("run_from (bytes , 0) . is_some ()"),
        "{count}"
    );
    let run = public_module_function_body(&source, "AmbiguousEndCount", "run_from");
    assert!(
        run.contains("find_span_captures (bytes , from , & mut slots)"),
        "{run}"
    );
    assert!(!run.contains("run_forward"), "{run}");
}

#[test]
fn an_end_guard_does_not_cross_a_variable_width_captured_prefix() {
    let builder = crate::RegexBuilder::new("CapturedSuffix", r"X(a*b)$")
        .dialect(crate::dialect::Dialect::Rust)
        .bytes(true)
        .unicode(false);
    let analyzed = builder.analyze().expect("pattern compiles");
    assert_eq!(
        analyzed.ctx.required_facts.trailing_literal.as_deref(),
        Some("b")
    );

    let tokens = builder
        .force_backend(PlanBackend::Reverse)
        .build()
        .expect("pattern compiles")
        .to_string();
    assert!(
        tokens.contains("impl_regex ! (@ ltr_span CapturedSuffix , __regexity_capturedsuffix"),
        "{tokens}"
    );
    let module = direct_item_body(&tokens, "mod", "__regexity_capturedsuffix");
    let run = direct_item_body(&module, "fn", "run_from");
    assert!(run.contains("find_start (bytes , len , from)"), "{run}");
    assert!(run.contains("finish (bytes , start , len)"), "{run}");
    let probe = direct_item_body(&module, "fn", "find_start");
    let offset = probe
        .find("end . checked_sub (1 as usize) ?")
        .expect("one-byte terminal probe");
    let byte = probe
        .find("let probe_byte = bytes [probe_at]")
        .expect("test fixture must compile or produce the expected match");
    let check = probe
        .find("(98 ..= 98) . contains (& probe_byte)")
        .expect("test fixture must compile or produce the expected match");
    let walk = probe
        .find("find_start (& r_tables")
        .expect("test fixture must compile or produce the expected match");
    assert!(offset < byte && byte < check && check < walk, "{probe}");
    assert_eq!(probe.matches("checked_sub").count(), 1, "{probe}");
    assert!(
        !tokens.contains("b\"Xb\""),
        "the reverse probe must not cross the variable-width capture: {tokens}"
    );
}

#[test]
fn a_simple_delimited_span_selects_the_linear_count_lowering() {
    for (name, pattern, dialect) in [
        ("QuotedSpan", r#""[^"]*""#, crate::dialect::Dialect::Rust),
        (
            "AtomicQuotedSpan",
            r#"(?>"[^"]*")"#,
            crate::dialect::Dialect::Pcre,
        ),
        (
            "CapturedQuotedSpan",
            r#"("[^"]*")"#,
            crate::dialect::Dialect::Rust,
        ),
        (
            "NestedWrappedQuotedSpan",
            r#"(?>(("[^"]*")))"#,
            crate::dialect::Dialect::Pcre,
        ),
    ] {
        let (tokens, facts) = crate::RegexBuilder::new(name, pattern)
            .dialect(dialect)
            .build_reporting()
            .expect("pattern compiles");

        assert_eq!(
            facts.plans.count.backend,
            PlanBackend::CountKernel(CountKernel::Record)
        );
        let selected = facts
            .operations
            .count()
            .backends
            .iter()
            .find(|attempt| attempt.outcome.is_ok())
            .expect("count has a selected lowering");
        assert_eq!(selected.complexity, ComplexityBound::LinearBytes);

        let count = tokens
            .to_string()
            .split("pub fn count")
            .last()
            .expect("the matcher emits count")
            .to_owned();
        assert!(
            count.contains("count_delimited (bytes"),
            "the count operation should use delimiter scans for {pattern}: {count}"
        );
        assert!(
            !count.contains("count_delimited_fields"),
            "the generic field validator should not win for {pattern}: {count}"
        );
    }
}

#[test]
fn delimiter_count_declines_classes_with_extra_exclusions() {
    for builder in [
        crate::RegexBuilder::new("UnicodeExtraExclusion", r#""[^"é]*""#),
        crate::RegexBuilder::new("AtomicUnicodeExtraExclusion", r#"(?>"[^"é]*")"#)
            .dialect(crate::dialect::Dialect::Pcre),
        crate::RegexBuilder::new("ByteExtraExclusion", r#""[^"\x80]*""#)
            .bytes(true)
            .unicode(false),
        crate::RegexBuilder::new("CapturedByteExtraExclusion", r#"("[^"\x80]*")"#)
            .bytes(true)
            .unicode(false),
    ] {
        let tokens = builder.build().expect("pattern compiles").to_string();
        let count = tokens
            .split("pub fn count")
            .last()
            .expect("the matcher emits count");
        assert!(
            !count.contains("count_delimited (bytes"),
            "the byte delimiter kernel cannot validate the extra exclusion: {count}"
        );
    }
}

#[test]
fn a_hybrid_dfa_count_uses_a_rare_mandatory_byte_guard() {
    let (tokens, facts) = crate::RegexBuilder::new(
        "CandidateDense",
        r"; {0,2}(?:Ideos |IDEOS )([^;/]{1,50}\s{0,5}|\s{0,5})Build",
    )
    .bytes(true)
    .unicode(false)
    .build_reporting()
    .expect("pattern compiles");

    assert_eq!(facts.strategy, SearchStrategy::Dfa);
    assert_eq!(facts.plans.find.backend, PlanBackend::Dfa);
    assert_eq!(facts.plans.count.backend, PlanBackend::Dfa);
    let out = tokens.to_string();
    let count = public_count_body(&out, "CandidateDense");
    assert_eq!(facts.operations.count().plan, facts.plans.count);
    assert_eq!(facts.plans.count.captures, CapturePlan::Erased);
    let guard = count
        .find("contains_byte")
        .expect("count checks its rare mandatory byte");
    let dfa = count
        .find("count_f_find_end (bytes , from , COUNT_TERMINATOR)")
        .expect("count falls through to the forward-only DFA finder");
    assert!(
        guard < dfa,
        "the mandatory-byte rejection must precede the DFA walk: {count}"
    );
    assert!(count.contains("59u8"), "the mandatory byte is ';': {count}");
    assert!(count.contains("from = end"), "{count}");
    assert!(count.contains("DfaOutcome :: NoMatch => break"), "{count}");
    assert!(count.contains("nonquitting DFA returned Quit"), "{count}");
    assert!(out.contains("f_find_end as count_f_find_end"), "{out}");
    let end = public_module_function_body(&out, "CandidateDense", "f_find_end");
    assert!(end.contains("f_walk :: < false , false , false >"), "{end}");
    let walk = public_module_function_body(&out, "CandidateDense", "f_walk");
    assert!(walk.contains("f_tables"), "{walk}");
    let tables = public_module_function_body(&out, "CandidateDense", "f_tables");
    assert!(tables.contains("quit_non_ascii : false"), "{tables}");
    for body in [&count, &end, &walk] {
        for forbidden in ["run_from", "run_span_from", "count_spans", "slots"] {
            assert!(!body.contains(forbidden), "{body}");
        }
    }
}

#[test]
fn a_pike_floor_count_keeps_its_mandatory_content_guard() {
    for (name, pattern) in [
        ("CapturedAssignment", r#"(\w+)=(?:"([^"]+)"|(\S+))END"#),
        ("CapturedSeparator", r"(?:(\w+)[:=](\w+))END"),
    ] {
        let (tokens, facts) = crate::RegexBuilder::new(name, pattern)
            .dfa(false)
            .dialect(crate::dialect::Dialect::Rust)
            .build_reporting()
            .expect("pattern compiles");

        assert_eq!(facts.backends.chosen, PlanBackend::Nfa);
        assert_eq!(facts.plans.count.backend, PlanBackend::Span);
        assert!(facts.operations.find().dispatch.banded);
        assert_ne!(
            facts.operations.count().work.calibration,
            WorkCalibration::MeasuredHeldOut
        );
        let out = tokens.to_string();
        let count = public_count_body(&out, name);
        let guard = find_substring_searcher(&count, "b\"END\"")
            .or_else(|| {
                [69, 78, 68]
                    .iter()
                    .find_map(|byte| count.find(&format!("contains_byte (bytes , 0 , {byte}u8)")))
            })
            .expect("the count lowering checks the mandatory END suffix");
        let pike = count
            .find("count_span_from (bytes)")
            .expect("count delegates to the bound erased span iterator");
        assert!(
            guard < pike,
            "the mandatory-content rejection must precede the Pike walk: {count}"
        );
        assert_eq!(facts.plans.count.captures, CapturePlan::Erased);
        assert_eq!(facts.operations.count().plan, facts.plans.count);
        let delegated = public_module_function_body(&out, name, "count_span_from");
        assert!(
            delegated.contains("count_spans (bytes , true , MIN_LEN , run_span_from)"),
            "{delegated}"
        );
        let iterator = public_module_function_body(&out, name, "run_span_from");
        let short_name = format!("__regexity_{}short", name.to_lowercase());
        let long_name = format!("__regexity_{}long", name.to_lowercase());
        assert!(iterator.contains("if bytes . len () <="), "{iterator}");
        assert!(
            iterator.contains(&format!("{short_name} :: run_from (bytes , from)")),
            "{iterator}"
        );
        assert!(
            iterator.contains(". map (| (start , end , _) | (start , end))"),
            "{iterator}"
        );
        assert!(
            iterator.contains(&format!("{long_name} :: run_span_from (bytes , from)")),
            "{iterator}"
        );
        let parent = public_module_source(&out, name);
        let short = direct_item_body(&parent, "mod", &short_name);
        let short_run = direct_item_body(&short, "fn", "run_from");
        assert!(short_run.contains("run_forward :: < NCAPS"), "{short_run}");
        assert!(
            short_run.contains("bytes , true , from , next_start () , capopen_")
                || short_run.contains("bytes , true , from , next_start , capopen_"),
            "{short_run}"
        );
        let long = direct_item_body(&parent, "mod", &long_name);
        let long_run = direct_item_body(&long, "fn", "run_span_from");
        assert!(
            long_run.contains("compact_find_span (bytes , from)"),
            "{long_run}"
        );
        let span = direct_item_body(&long, "fn", "compact_find_span");
        assert!(span.contains("direct_find_span"), "{span}");
        for body in [&count, &delegated, &long_run, &span] {
            assert!(!body.contains("pike_find_span_captures"), "{body}");
            assert!(!body.contains("let mut caps"), "{body}");
            assert!(!body.contains("run_from"), "{body}");
        }
        assert!(
            out.contains(&format!(
                "__regexity_{}long :: run_span_from",
                name.to_lowercase()
            )),
            "{out}"
        );
    }
}

#[test]
fn captured_class_grammars_and_large_tokenizers_select_dfa_counts() {
    for (name, pattern) in [
        (
            "CapturedClassGrammar",
            r"(\w+)(\((\d+)(,(\d+))?\))?( (\w+))?",
        ),
        (
            "UnicodeTokenizer",
            r"<\|startoftext\|>|<\|endoftext\|>|'s|'t|'re|'ve|'m|'ll|'d|[\p{L}]+|[\p{N}]|[^\s\p{L}\p{N}]+",
        ),
    ] {
        let facts = crate::RegexBuilder::new(name, pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .codegen_facts()
            .expect("pattern compiles");

        assert_eq!(facts.plans.count.backend, PlanBackend::Dfa, "{pattern}");
    }
}

#[test]
fn boundary_identifier_runs_select_the_linear_class_kernel() {
    let builder = crate::RegexBuilder::new("BoundaryIdentifier", r"\b([A-Za-z_]\w*)\b")
        .dialect(crate::dialect::Dialect::Rust);
    let (_, count) = emitted_count_proof(&builder, "BoundaryIdentifier");
    assert!(count.contains("count_boundary_class_runs"), "{count}");
    assert!(!count.contains("count_spans"), "{count}");
}

#[test]
fn boundary_unicode_class_with_hyphen_keeps_full_validation() {
    let tokens = crate::RegexBuilder::new("BoundaryHyphenatedWords", r"\b[\w-]+\b")
        .dialect(crate::dialect::Dialect::Rust)
        .build()
        .expect("pattern compiles")
        .to_string();

    assert!(tokens.contains("count_spans"), "{tokens}");
    assert!(!tokens.contains("count_boundary_class_runs"), "{tokens}");
}

#[test]
fn unicode_boundary_word_runs_preserve_greedy_minimum_and_use_the_linear_kernel() {
    for (pattern, min) in [(r"\b\w+\b", 1), (r"\b\w{12,}\b", 12)] {
        let tokens = crate::RegexBuilder::new("UnicodeBoundaryWords", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .build()
            .expect("pattern compiles")
            .to_string();
        assert!(
            tokens.contains(&format!("find_unicode_word_run (bytes , from , {min})")),
            "{pattern}: {tokens}"
        );
        assert!(
            tokens.contains("count_unicode_word_runs"),
            "{pattern}: {tokens}"
        );
    }
}

#[test]
fn ascii_boundary_word_runs_preserve_greedy_minimum_and_use_the_linear_kernel() {
    for pattern in [r"(?-u:\b[0-9A-Za-z_]+\b)", r"(?-u:\b[0-9A-Za-z_]{12,}\b)"] {
        let tokens = crate::RegexBuilder::new("AsciiBoundaryWords", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .build()
            .expect("pattern compiles")
            .to_string();
        assert!(
            tokens.contains("find_ascii_boundary_word_run"),
            "{pattern}: {tokens}"
        );
        assert!(
            tokens.contains("count_ascii_boundary_word_runs"),
            "{pattern}: {tokens}"
        );
    }
    for pattern in [r"\b[0-9A-Za-z_]+\b", r"\b[0-9A-Za-z_]{12,}\b"] {
        let tokens = crate::RegexBuilder::new("AsciiBoundaryWordsBytes", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .bytes(true)
            .unicode(false)
            .build()
            .expect("byte pattern compiles")
            .to_string();
        assert!(
            tokens.contains("find_ascii_boundary_word_run"),
            "{pattern}: {tokens}"
        );
        assert!(
            tokens.contains("count_ascii_boundary_word_runs"),
            "{pattern}: {tokens}"
        );
    }
}

#[cfg(feature = "unicode-script")]
#[test]
fn unicode_only_class_runs_scan_non_ascii_candidates() {
    for (pattern, min) in [(r"\p{Greek}+", 1), (r"\p{Greek}{2,}", 2)] {
        let builder =
            crate::RegexBuilder::new("GreekRuns", pattern).dialect(crate::dialect::Dialect::Rust);
        let (source, count) = emitted_count_proof(&builder, "GreekRuns");
        assert!(!count.contains("count_spans"), "{pattern}: {count}");
        assert!(!count.contains("run_from"), "{pattern}: {count}");
        if min == 1 {
            let parsed = parse(pattern, RegexOptions::NONE)
                .expect("test fixture must compile or produce the expected match");
            let root = reduce(parsed.root, Dir::Forward);
            let Node::SingleLoop {
                unit: SingleUnit::Set(class),
                ..
            } = root
            else {
                panic!("expected a resolved script class: {root:?}");
            };
            let emitter = Emitter::new(quote::quote! { ::regexity }, Dir::Forward, 1);
            let predicate = emitter
                .class_test(&class, &quote::quote! { character })
                .to_string();
            assert!(count.contains("count_class_runs"), "{count}");
            assert!(
                count.contains("FIRST_SKIP")
                    && count.contains("340282366920938463463374607431768211455u128")
                    && count.contains("TAIL")
                    && count.contains("0u128 , 0u128"),
                "{count}"
            );
            assert_eq!(count.matches(&predicate).count(), 2, "{count}");
            for scalar in ['\u{3b1}', '\u{10140}', '\u{1d200}'] {
                assert!(class.contains(scalar), "{scalar:?}");
            }
            for scalar in ['A', '0', '\u{416}', '\u{1f600}'] {
                assert!(!class.contains(scalar), "{scalar:?}");
            }
        } else {
            assert!(count.contains("run_end_from (bytes , from)"), "{count}");
            assert!(count.contains("from = end"), "{count}");
            let end = bound_public_body(&source, "GreekRuns", Some("run_end_from"));
            assert!(
                end.contains("f_find_end (bytes , from , TERMINATOR)"),
                "{end}"
            );
            assert!(end.contains("DfaOutcome :: Found (end)"), "{end}");
        }
        builder.assert_native(&format!(
            r#"
                assert_eq!(NativeMatcher.count(""), 0);
                assert_eq!(NativeMatcher.count("\u{{3b1}}"), {});
                assert_eq!(NativeMatcher.count("\u{{3b1}}\u{{3b2}}"), 1);
                assert_eq!(NativeMatcher.count("\u{{10140}}\u{{1d200}}"), 1);
                assert_eq!(NativeMatcher.count("\u{{3b1}} \u{{3b2}}\u{{3b3}} A\u{{10140}}\u{{1d200}}"), {});
            "#,
            usize::from(min == 1),
            if min == 1 { 3 } else { 2 },
        ));
    }
}

#[cfg(feature = "unicode-script")]
#[test]
fn unicode_only_class_runs_keep_the_forced_cps_scalar_loop() {
    for (pattern, min) in [(r"\p{Greek}+", 1), (r"\p{Greek}{2,}", 2)] {
        let (tokens, facts) = crate::RegexBuilder::new("GreekRuns", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .force_backend(PlanBackend::Cps)
            .build_reporting()
            .expect("pattern compiles");
        assert_eq!(facts.backends.chosen, PlanBackend::Cps);
        let scalar_loop = terminal_proof_body(tokens.clone(), "sloop_1");
        let tokens = tokens.to_string();
        assert!(
            scalar_loop.contains("decode_char (bytes , end)"),
            "{tokens}"
        );
        assert!(scalar_loop.contains(&format!("count < {min}")), "{tokens}");
        assert!(scalar_loop.contains("end += clen"), "{tokens}");
    }
}

#[cfg(not(feature = "unicode-script"))]
#[test]
fn unicode_only_class_runs_require_the_script_feature() {
    for pattern in [
        r"\p{Greek}+",
        r"\p{Greek}{2,}",
        r"\p{Script=Greek}+",
        r"\p{Script=Greek}{2,}",
    ] {
        let error = crate::RegexBuilder::new("GreekRuns", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .build()
            .expect_err("a missing script table must not become an empty matcher");
        let feature = if pattern.contains('=') || cfg!(feature = "unicode-bool") {
            "unicode-script"
        } else {
            "unicode-properties"
        };
        assert!(error.to_string().contains(feature), "{pattern}: {error}");
    }
}

#[test]
fn boundary_class_runs_with_punctuation_tails_select_the_linear_class_kernel() {
    let tokens = crate::RegexBuilder::new("BoundaryDollarIdentifier", r"\b[a-z][\w$]*\b")
        .dialect(crate::dialect::Dialect::Rust)
        .build()
        .expect("pattern compiles")
        .to_string();
    assert!(tokens.contains("count_boundary_class_runs"), "{tokens}");
}

#[test]
fn distinct_first_class_runs_select_the_linear_class_kernel() {
    for pattern in [r"[A-Za-z_]\w*", r"[$A-Za-z_][\w$]*"] {
        let tokens = crate::RegexBuilder::new("ClassRuns", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .build()
            .expect("pattern compiles")
            .to_string();
        assert!(tokens.contains("count_class_runs"), "{pattern:?}: {tokens}");
    }
}

#[test]
fn lazy_count_skips_literal_entry_scan_and_short_inputs() {
    let cf = crate::RegexBuilder::new(
        "CfNetworkDarwin",
        r"CFNetwork/.{0,100} Darwin/22\.([0-5])\.\d+",
    )
    .dialect(crate::dialect::Dialect::Rust)
    .build()
    .expect("pattern compiles")
    .to_string();
    assert!(cf.contains("compact_count_spans"), "{cf}");
    assert!(!cf.contains("native_lazy_count_nonempty"), "{cf}");

    let long_alt = crate::RegexBuilder::new("LongOrCr", r"(?:.{999,}|\r)")
        .dialect(crate::dialect::Dialect::Rust)
        .build()
        .expect("pattern compiles")
        .to_string();
    assert!(long_alt.contains("utf8_lazy_count_f"), "{long_alt}");
    assert!(long_alt.contains("bytes . len () < 128"), "{long_alt}");
}

#[test]
fn fixed_field_sequences_common_anchor_emits_required_guard() {
    let pattern = "\n        ->\\*    |    \\.\\*    |    \\,\n    |   (<<|>>)=?    |    &&    |    \\|\\|\n    |   !=\n    |   [<>=/*%+|&^~-]=?\n    ";
    let tokens = crate::RegexBuilder::new("CppOperators", pattern)
        .dialect(crate::dialect::Dialect::Rust)
        .build()
        .expect("pattern compiles")
        .to_string();
    assert!(tokens.contains("count_fixed_field_sequences"), "{tokens}");
    assert!(tokens.contains("FIXED_FIELD_REQUIRED"), "{tokens}");
}

#[test]
fn shift_and_defers_when_internal_mandatory_literal_exists() {
    let pattern = r"\$[a-z]{4}\.\$[a-z]{4}\.\$[a-z]{4}\.\$[a-z]{4}\)\)\); \$[a-z]{4}\(\);";
    let tokens = crate::RegexBuilder::new("DelimitedWebshell", pattern)
        .dialect(crate::dialect::Dialect::Rust)
        .build()
        .expect("pattern compiles")
        .to_string();
    assert!(tokens.contains("count_delimited_fields"), "{tokens}");
    assert!(!tokens.contains("shift_and"), "{tokens}");
}

#[test]
fn nullable_end_only_count_shortcuts_to_constant_time() {
    let empty_only =
        crate::RegexBuilder::new("DollarCaret", r"($^)").dialect(crate::dialect::Dialect::Rust);
    let source = empty_only.build().expect("pattern compiles").to_string();
    let count = public_count_body(&source, "DollarCaret");
    assert!(count.contains("single_count_f_is_match"), "{count}");
    empty_only.assert_native(
        r#"
            assert_eq!(NativeMatcher.count(""), 1);
            assert_eq!(NativeMatcher.count("a"), 0);
            assert_eq!(NativeMatcher.count("\n"), 0);
        "#,
    );

    let end_only = crate::RegexBuilder::new("NullableEnd", r"(?:\b|\s)*$")
        .dialect(crate::dialect::Dialect::Rust);
    let source = end_only.build().expect("pattern compiles").to_string();
    let count = public_count_body(&source, "NullableEnd");
    assert!(!count.contains("dfa_find_start"), "{count}");
    end_only.assert_native(
        r#"
            assert_eq!(NativeMatcher.count(""), 1);
            assert_eq!(NativeMatcher.count("abc"), 1);
            assert_eq!(NativeMatcher.count("   "), 1);
        "#,
    );
}

#[test]
fn class_segments_select_the_linear_class_kernel() {
    let tokens =
        crate::RegexBuilder::new("ClassSegments", r"[\p{L}\p{N}]+(?:['’\-][\p{L}\p{N}]+)*")
            .dialect(crate::dialect::Dialect::Rust)
            .build()
            .expect("pattern compiles")
            .to_string();
    assert!(tokens.contains("count_class_segments"), "{tokens}");
}

#[test]
fn anchored_class_segments_select_the_linear_anchored_kernel() {
    for pattern in [
        r"\A[a-zA-Z_]\w*[!?=]?\z",
        r"^[\p{L}\p{Nl}_][\p{L}\p{Nl}\p{Nd}\p{Pc}\p{Mn}\p{Mc}\p{Cf}_]*(?:\.[\p{L}\p{Nl}_][\p{L}\p{Nl}\p{Nd}\p{Pc}\p{Mn}\p{Mc}\p{Cf}_]*)*$",
        r"^(?:[-\w]+[.])*[-\w]+$",
        r"^\w+(?:[.-]\w+)*$",
    ] {
        let tokens = crate::RegexBuilder::new("AnchoredClassSegments", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .build()
            .expect("pattern compiles")
            .to_string();
        assert!(
            tokens.contains("count_anchored_class_segments"),
            "{pattern:?}: {tokens}"
        );
    }
}

#[test]
fn whole_ascii_class_match_accepts_split_word_runs() {
    let parsed = parse(r"[\w+.-]+:?\w+", RegexOptions::NONE).expect("pattern parses");
    let root = reduce(parsed.root, Dir::Forward);
    let (mask, min) = whole_ascii_class_match(&root)
        .unwrap_or_else(|| panic!("word runs have a whole-input path: {root:#?}"));
    assert_eq!(min, 2);
    assert_ne!(mask & (1 << b'0'), 0);
}

#[test]
fn whole_ascii_class_match_rejects_fixed_width_classes() {
    assert!(whole_ascii_class_match(&Node::One('a')).is_none());
    assert!(whole_ascii_class_match(&Node::Set(cc(false, vec![range('a', 'z')]))).is_none());
    assert!(
        whole_ascii_class_match(&Node::Concatenate(vec![Node::One('a'), Node::One('a')])).is_none()
    );
    assert!(
        whole_ascii_class_match(
            &parse(r#".+?"|\S+"#, RegexOptions::NONE)
                .expect("pattern parses")
                .root
        )
        .is_none()
    );
    assert!(
        whole_ascii_class_match(
            &parse(r" ([^:\']+) \z ", RegexOptions::NONE)
                .expect("pattern parses")
                .root
        )
        .is_none()
    );
}

#[test]
fn boundary_assertions_do_not_use_reverse_count_lowering() {
    let facts = crate::RegexBuilder::new("BoundaryEnd", r"\<[^\[\]]*\>$")
        .dialect(crate::dialect::Dialect::Rust)
        .codegen_facts()
        .expect("pattern compiles");

    assert!(!matches!(
        facts.plans.count.backend,
        PlanBackend::CountKernel(CountKernel::Reverse | CountKernel::ReverseAutomaton)
    ));
    assert_ne!(facts.backends.chosen, PlanBackend::Reverse);
}

#[test]
fn mandatory_literal_alternations_outrank_weaker_count_byte_guards() {
    let tokens = crate::RegexBuilder::new(
        "CapturedEndSuffix",
        r"(\d{20})\.(json|checkpoint(\.\d+)?\.parquet)$",
    )
    .dialect(crate::dialect::Dialect::Rust)
    .build()
    .expect("pattern compiles")
    .to_string();
    assert!(tokens.contains("REQUIRED_LITERAL"), "{tokens}");
    assert!(tokens.contains("json"), "{tokens}");
    assert!(tokens.contains("checkpoint"), "{tokens}");
}

#[test]
fn adjacent_exact_literals_cross_into_one_required_set() {
    let root = |pattern| {
        let parsed = parse(pattern, RegexOptions::NONE).expect("pattern parses");
        reduce(parsed.root, Dir::Forward)
    };
    let crossed = |literals: &[&str]| Some(literals.iter().map(|&l| l.to_owned()).collect());

    assert_eq!(
        best_mandatory_literal_alternation(&root(r"\b(?:sk|rk)-[A-Za-z0-9]{16,}\b"), false),
        crossed(&["rk-", "sk-"])
    );
    assert_eq!(
        best_mandatory_literal_alternation(&root(r"\d(?:ab|cd)(?:x|y)\d"), false),
        crossed(&["abx", "aby", "cdx", "cdy"])
    );
    // An optional child is not exact, so it ends the run.
    assert_eq!(
        best_mandatory_literal_alternation(&root(r"\d(?:ab|cd)(?:x)?\d"), false),
        crossed(&["ab", "cd"])
    );
}

#[test]
fn banded_primary_fallback_count_keeps_single_mandatory_literal_guard() {
    let tokens = crate::RegexBuilder::new("CapturedSuffix", r"apps/([\w-]+)[\\/]?$")
        .dialect(crate::dialect::Dialect::Rust)
        .build()
        .expect("pattern compiles")
        .to_string();
    assert!(tokens.contains("find_end_prefixed_class_run"), "{tokens}");
    assert!(tokens.contains("Substring :: new (b\"apps/\")"), "{tokens}");
    assert!(
        tokens.contains(
            "pub fn count (bytes : & [u8]) -> usize { usize :: from (span (bytes , 0) . is_some ())"
        ),
        "{tokens}"
    );
}

#[test]
fn end_z_and_end_z_any_use_dfa_count_for_start_and_unanchored_patterns() {
    for (name, pattern, dialect) in [
        (
            "DotNetCsv",
            r"^\s*(?:[a-z0-9-]+)(?:\s*,\s*[a-z0-9-]+)*\s*$",
            crate::dialect::Dialect::DotNet,
        ),
        (
            "DotNetBlankOrEnd",
            r"^\s*(\n|$)",
            crate::dialect::Dialect::DotNet,
        ),
        (
            "DotNetSpaceOrBacktick",
            r"(\s|`)*$",
            crate::dialect::Dialect::DotNet,
        ),
        (
            "DotNetLazyPath",
            r"[^\/\\]+?(\.[^\/\\\n.]+)?$",
            crate::dialect::Dialect::DotNet,
        ),
        (
            "JavaPythonVersion",
            r"python3(\.[0-9]+)?$",
            crate::dialect::Dialect::Java,
        ),
    ] {
        let tokens = crate::RegexBuilder::new(name, pattern)
            .dialect(dialect)
            .build()
            .expect("pattern compiles")
            .to_string();
        assert!(
            tokens.contains("single_count_exists")
                || tokens.contains("single_count_r_tables")
                || tokens.contains("end_z_floor_r_tables")
                || tokens.contains("single_count_f_"),
            "{name} ({pattern}): {tokens}"
        );
    }
}

#[test]
fn anchored_alternation_class_guard_stays_portable_across_primary_reroute() {
    for (name, dialect) in [
        ("AnchoredAltRust", crate::dialect::Dialect::Rust),
        ("AnchoredAltDotNet", crate::dialect::Dialect::DotNet),
    ] {
        let tokens = crate::RegexBuilder::new(name, r"^[\/\\\$\%]+$|^.*[<>].*$")
            .dialect(dialect)
            .build()
            .expect("pattern compiles")
            .to_string();
        assert!(
            tokens.contains("SINGLE_COUNT_F") || tokens.contains("single_count_exists"),
            "{name} should retain its single-result anchored count DFA: {tokens}"
        );
        assert!(
            tokens.contains("RANGE_SCANNER"),
            "{name} should keep its self-contained alternation class guard: {tokens}"
        );
        assert!(
            !tokens.contains("count_long_ascii"),
            "{name} should not fall back to unanchored NFA count: {tokens}"
        );
    }
}

#[test]
fn nullable_url_prefixes_expose_nonempty_trigger_bytes() {
    let parsed = parse(r"(?:[a-z][a-z0-9+.-]*://)?(?:[^@/]+@)?", RegexOptions::NONE)
        .expect("pattern parses");
    let root = reduce(parsed.root, Dir::Forward);
    let triggers = nullable_nonempty_trigger_bytes(&root, false)
        .unwrap_or_else(|| panic!("nullable URL parts have delimiters: {root:#?}"));
    assert!(triggers.contains(&b':'));
    assert!(triggers.contains(&b'@'));
}

/// A forced backend's portfolio entry is priced by that backend's own
/// candidate, not by the pattern's forward selection score. The two answer
/// different questions -- what this attempt would run at, versus which
/// candidate the pattern's own analysis chose -- and reporting the second as
/// the first made `backends.chosen`'s entry describe a candidate the forced
/// lowering never priced.
#[test]
fn a_forced_backends_portfolio_entry_is_priced_by_its_own_candidate() {
    let builder = crate::RegexBuilder::new("ForcedNfaCost", "needle")
        .dialect(crate::dialect::Dialect::Rust)
        .force_backend(PlanBackend::Nfa);
    let analyzed = builder.analyze().expect("pattern analyzes");
    let expected = crate::emit::regex::nfa_plan_candidate(
        analyzed
            .ctx
            .nfa()
            .expect("the forced Pike backend is structurally eligible"),
    )
    .cost;
    let facts = builder.codegen_facts().expect("pattern compiles");
    assert_eq!(facts.backends.chosen, PlanBackend::Nfa);
    let attempt = facts
        .backends
        .iter()
        .find(|attempt| attempt.backend == PlanBackend::Nfa)
        .expect("the forced backend records its own attempt");
    let cost = attempt.outcome.expect("the force took effect");
    // The Pike-VM floor scans every position with no candidate filter, which
    // is what its candidate is scored as.
    assert_eq!(cost, expected);
    // The pattern's own selection is a literal scan, which is a different
    // (and cheaper) candidate -- and is still what `score` reports, so the
    // top-level compatibility surface is unchanged.
    assert_eq!(facts.score, analyzed_selection("ForcedNfaCost", "needle"));
    assert_ne!(
        facts.score, cost,
        "the portfolio must not report the pattern's forward selection as the forced \
         backend's own price"
    );
    // Each operation prices its own candidate rather than copying the
    // top-level compatibility score.
    let find = facts.operations.find().backends;
    let find_cost = find
        .iter()
        .find(|attempt| attempt.backend == PlanBackend::Nfa)
        .and_then(|attempt| attempt.outcome.ok())
        .expect("find reports the forced Pike candidate");
    assert!(
        find_cost.total < cost.total,
        "the operation-specific anchored candidate should be cheaper than the \
         top-level unfiltered compatibility candidate"
    );
}

/// The pattern's own selected-candidate score, for the assertion above.
fn analyzed_selection(name: &str, pattern: &str) -> PlanScore {
    crate::RegexBuilder::new(name, pattern)
        .dialect(crate::dialect::Dialect::Rust)
        .analyze()
        .expect("pattern compiles")
        .ctx
        .required_facts
        .selection
}

#[test]
fn a_count_suffix_calls_its_sibling_helper_module() {
    let (tokens, _) = crate::RegexBuilder::new(
        "OptionalPrefixSuffix",
        r"(?s)(.+ )?(?<preview>([a-z0-9]+-)+)?(?<chapter>[1-9][0-9]*)(?<section>[0-9a-z_.]*)( .*)?$",
    )
    .dialect(crate::dialect::Dialect::Rust)
    .build_reporting()
    .expect("pattern compiles");
    let out = tokens.to_string();

    assert!(
        out.contains("self :: __regexity_optionalprefixsuffixcountonly :: is_match"),
        "the count operation must call its sibling helper module: {out}"
    );
    assert!(
        !out.contains("super :: __regexity_optionalprefixsuffixcountonly :: is_match"),
        "the count operation must not escape the matcher module: {out}"
    );
}

#[test]
fn a_non_ascii_byte_literal_set_uses_a_raw_byte_prefilter() {
    let builder = crate::RegexBuilder::new(
        "HighByteDates",
        r"[\xFF](?:jan|feb|mar|apr|may|jun|jul|aug|sep|oct|nov|dec|mon|tue|wed|thu|fri|sat|sun|eve)",
    )
    .bytes(true);
    let (tokens, facts) = builder.build_reporting().expect("pattern compiles");

    assert_eq!(facts.strategy, SearchStrategy::Literal);
    assert_eq!(facts.plans.find.backend, PlanBackend::Literal);
    let out = tokens.to_string();
    assert!(
        out.contains(r#"Substring :: new (b"\xFF")"#),
        "byte-mode literals must use their raw-byte encoding: {out}"
    );
    assert!(
        !out.contains(r#"b"\xC3\xBF""#),
        "byte-mode literals must not be UTF-8 encoded: {out}"
    );
}

#[test]
fn scoped_case_modifier_reroutes_without_an_exact_byte_prefilter() {
    let builder =
        crate::RegexBuilder::new("ScopedCaseModifierSuffix", r"((?-i:c{3}|\B\p{Lu})|(?:a)+)b")
            .dialect(crate::dialect::Dialect::Python)
            .case_insensitive(true)
            .dfa(false);
    let (tokens, facts) = builder.build_reporting().expect("pattern compiles");
    let out = tokens.to_string();

    assert_eq!(facts.strategy, SearchStrategy::None);
    assert!(
        !out.contains("contains_byte (bytes , from , 98u8)"),
        "a folded required literal cannot use an exact-byte rejection guard: {out}"
    );
}

/// P14: `bounded_floor`'s admission test used to be "is any polynomial degree
/// provable at all", so a chained-ambiguity pattern with a genuine work bound
/// still selected the continuation-passing matcher unconditionally. It must
/// keep doing so once a memo table actually protects the ambiguity driving
/// the degree -- rerouting a memo-protected candidate to the Pike floor would
/// be the identical over-eager-floor regression `emitted_cps_is_bounded`'s
/// own docs record costing `rebar/noqa-real` 604x.
#[test]
fn a_memo_protected_polynomial_degree_keeps_the_continuation_passing_matcher() {
    let pattern = r".*a.*b";
    let node = parse(pattern, RegexOptions::NONE)
        .expect("test fixture must compile or produce the expected match")
        .root;
    assert_eq!(
        crate::emit::CpsWorkBound::of(&node),
        crate::emit::CpsWorkBound::Polynomial { degree: 3 }
    );
    let facts = crate::RegexBuilder::new("MemoProtected", pattern)
        .dialect(crate::dialect::Dialect::Rust)
        .codegen_facts()
        .expect("pattern compiles");
    assert_eq!(facts.backends.chosen, PlanBackend::Cps);
    assert!(
        facts.memoized,
        "a degree-three chained-ambiguity pattern is exactly the shape the \
         memo-placement pass exists to protect"
    );
}

/// P14: a *finite* loop whose body can partition the same span combinatorially
/// many ways (variable width, `has_bounded_partition_ambiguity`) is now folded
/// into [`CpsWorkBound::Unbounded`], so the primary matcher's own safety floor
/// reroutes it exactly like the unbounded general-loop shape it already
/// covered -- this is the "loop nesting"/"candidate count" gap P14 names.
#[test]
fn a_bounded_partition_ambiguous_loop_reroutes_through_the_pike_floor() {
    // Eight two-letter branches over a {20,60} repeat give the eager DFA tier
    // a state count past its budget (so it declines and drops out of the
    // portfolio entirely), while the variable-width partition ambiguity
    // (`has_bounded_partition_ambiguity`) still makes `CpsWorkBound::of`
    // report `Unbounded` -- so this is the one shape in this gap that also
    // exercises the floor end to end, rather than only the analysis.
    let pattern = r"\A(?:ab|ba|bc|cb|cd|dc|de|ed){20,60}z\z";
    let node = parse(pattern, RegexOptions::NONE)
        .expect("test fixture must compile or produce the expected match")
        .root;
    assert_eq!(
        crate::emit::CpsWorkBound::of(&node),
        CpsWorkBound::Unbounded
    );
    let facts = crate::RegexBuilder::new("BoundedPartition", pattern)
        .dfa(false)
        .dialect(crate::dialect::Dialect::Rust)
        .codegen_facts()
        .expect("pattern compiles");
    assert_eq!(facts.backends.chosen, PlanBackend::Nfa);
    let attempt = facts
        .backends
        .iter()
        .find(|attempt| attempt.backend == PlanBackend::Cps)
        .expect("the declined continuation-passing attempt is still reported");
    assert_eq!(attempt.outcome, Err(BackendDecline::UnboundedWorstCase));
}

/// The fixed-width counterpart of the test above: a finite loop whose body
/// cannot vary in width but still offers more than one way to match it
/// ([`has_unproven_bounded_loop`]) reroutes identically.
#[test]
fn a_bounded_fixed_width_ambiguous_loop_reroutes_through_the_pike_floor() {
    let pattern = r"\A(?:(a.)|(.a)){4,8}b\z";
    let node = parse(pattern, RegexOptions::NONE)
        .expect("test fixture must compile or produce the expected match")
        .root;
    assert_eq!(
        crate::emit::CpsWorkBound::of(&node),
        CpsWorkBound::Unbounded
    );
    let facts = crate::RegexBuilder::new("BoundedFixedWidth", pattern)
        .dialect(crate::dialect::Dialect::Rust)
        .codegen_facts()
        .expect("pattern compiles");
    assert_eq!(facts.backends.chosen, PlanBackend::Nfa);
    let attempt = facts
        .backends
        .iter()
        .find(|attempt| attempt.backend == PlanBackend::Cps)
        .expect("the declined continuation-passing attempt is still reported");
    assert_eq!(attempt.outcome, Err(BackendDecline::UnboundedWorstCase));
}

/// P14 (requirement 1): a *bare polynomial* degree (not
/// [`CpsWorkBound::Unbounded`]) above the linear baseline reroutes the shared
/// primary route -- `is_match`/`find`/`captures` and everything that answers
/// through the same chosen backend -- to the Pike-VM floor exactly as the
/// unbounded-ambiguity shape already does, because
/// [`ComplexityBound::PolynomialBytes`] never satisfies any operation's
/// [`ComplexityFloor::ProvenPerByte`] at *any* degree (see
/// `ComplexityBound::per_byte_worst_case_is_proven`) -- the real per-operation
/// floor this reroute is gated by, not a `degree <= 2` heuristic.
/// `(?:a|b).*c` is unanchored (so [`CpsWorkBound::of`]'s baseline is 2), has
/// no chained ambiguity beyond that baseline (so its degree is exactly 2,
/// bare -- neither memoized nor eligible for a haystack-size band, see the
/// banded-dispatch test below for a pattern where that band *does* pay), and
/// is small enough that no eager DFA/prefilter tier intercepts it first, so
/// [`CpsWorkBound::of`]'s degree is what reaches [`PlanBackend::Cps`]'s
/// declined attempt unmodified.
#[test]
fn a_quadratic_primary_find_and_captures_reroutes_to_the_pike_floor() {
    let pattern = r"(?:a|b).*c";
    let node = parse(pattern, RegexOptions::NONE)
        .expect("test fixture must compile or produce the expected match")
        .root;
    assert_eq!(
        crate::emit::CpsWorkBound::of(&node),
        CpsWorkBound::Polynomial { degree: 2 }
    );
    let facts = crate::RegexBuilder::new("QuadraticPrimaryReroute", pattern)
        .dfa(false)
        .dialect(crate::dialect::Dialect::Rust)
        .codegen_facts()
        .expect("pattern compiles");
    assert_eq!(facts.backends.chosen, PlanBackend::Nfa);
    assert!(
        !facts.memoized,
        "no ambiguity point needed placing here -- the reroute itself is \
         what bounds this pattern, not a memo table"
    );
    let cps_attempt = facts
        .backends
        .iter()
        .find(|attempt| attempt.backend == PlanBackend::Cps)
        .expect("the declined continuation-passing attempt is still reported");
    assert_eq!(cps_attempt.outcome, Err(BackendDecline::UnboundedWorstCase));
    assert_eq!(
        cps_attempt.complexity,
        ComplexityBound::PolynomialBytes { degree: 2 }
    );
    // `find` and `captures` both answer through the shared primary route, so
    // both must have rerouted identically -- neither one's own
    // `ComplexityFloor::ProvenPerByte` admits a bare polynomial either.
    assert_eq!(facts.operations.find().plan.backend, PlanBackend::Nfa);
    assert_eq!(
        facts.operations.find().floor,
        ComplexityFloor::ProvenPerByte
    );
    assert_eq!(facts.operations.captures().plan.backend, PlanBackend::Nfa);
    assert_eq!(
        facts.operations.captures().floor,
        ComplexityFloor::ProvenPerByte
    );
    assert!(!facts.operations.find().dispatch.banded);
}

/// P14 (requirement 1's exemption): [`RegexOperation::Anchored`] alone may
/// keep [`ComplexityFloor::ProvenPolynomial`], because it attempts exactly
/// one caller-supplied position rather than searching for one (see
/// `RegexOperation::complexity_floor`'s docs) -- so its own operation plan
/// and portfolio must stay independent of whatever this floor reroutes the
/// shared *search* route to. Same pattern as the reroute test above, which
/// is exactly the point: `find`/`captures` reroute to `Nfa` while `anchored`
/// is untouched, proving the exemption is a genuine architectural
/// independence rather than merely "this pattern never triggers the floor".
#[test]
fn an_anchored_operation_keeps_its_own_plan_through_a_primary_reroute() {
    let pattern = r"(?:a|b).*c";
    let facts = crate::RegexBuilder::new("AnchoredExemptFromReroute", pattern)
        .dfa(false)
        .dialect(crate::dialect::Dialect::Rust)
        .codegen_facts()
        .expect("pattern compiles");
    // The primary route did reroute -- otherwise this test would not be
    // exercising the exemption at all.
    assert_eq!(facts.backends.chosen, PlanBackend::Nfa);
    assert_eq!(facts.operations.find().plan.backend, PlanBackend::Nfa);
    // `anchored` did not follow it.
    assert_eq!(facts.operations.anchored().plan.backend, PlanBackend::Cps);
    assert_eq!(
        facts.operations.anchored().floor,
        ComplexityFloor::ProvenPolynomial
    );
    assert!(!facts.operations.anchored().dispatch.banded);
    assert_eq!(
        facts
            .operations
            .anchored()
            .dispatch
            .iter()
            .next()
            .map(|arm| arm.backend),
        Some(PlanBackend::Cps)
    );
    // `RegexOperation::Anchored`'s own attempt is untouched by the reroute's
    // synthetic `Cps -> Err(UnboundedWorstCase)` entry: it never compared
    // against that decline in the first place.
    let anchored_attempt = facts
        .operations
        .anchored()
        .backends
        .iter()
        .find(|attempt| attempt.backend == PlanBackend::Cps)
        .expect("anchored's own Cps attempt is reported");
    anchored_attempt
        .outcome
        .as_ref()
        .expect("anchored backend is eligible");
}

/// P14 (requirement 2): a bare polynomial degree may still keep
/// [`PlanBackend::Cps`] over a *bounded* haystack-size band when
/// [`CpsWorkBound::work_bound`] proves that band's maximum length bounds this
/// candidate's total work no worse than the Pike floor's own worst case
/// there (P13's `plan_regimes`/`BandCandidate` admission,
/// `banded_primary_dispatch`) -- rather than flooring every haystack length
/// to the Pike program the way the unbanded reroute above does. `c{300}`
/// inflates the Pike program's own state count (and so its per-byte worst
/// case) well past what `(?:a|b).*c{300}` needs anywhere near
/// [`SHORT_BAND_MAX_LEN`], which is what makes the short band worth a
/// generated branch for this pattern where it was not for the plain
/// `(?:a|b).*c` above.
#[test]
fn a_bounded_small_haystack_arm_dispatches_and_hands_off_above_the_band() {
    let pattern = r"(?:a|b).*c{300}";
    let node = parse(pattern, RegexOptions::NONE)
        .expect("test fixture must compile or produce the expected match")
        .root;
    assert_eq!(
        crate::emit::CpsWorkBound::of(&node),
        CpsWorkBound::Polynomial { degree: 2 }
    );
    let (tokens, facts) = crate::RegexBuilder::new("BandedPrimaryArm", pattern)
        .dfa(false)
        .dialect(crate::dialect::Dialect::Rust)
        .build_reporting()
        .expect("pattern compiles");
    let dispatch = facts.operations.find().dispatch;
    assert!(
        dispatch.banded,
        "the short band's Pike-VM ceiling ({} states over {SHORT_BAND_MAX_LEN} \
         bytes) must be provably worse than CPS's own degree-2 ceiling there \
         for this pattern to be worth a generated branch",
        facts
            .backends
            .iter()
            .find(|attempt| attempt.backend == PlanBackend::Nfa)
            .map_or(0, |attempt| match attempt.complexity {
                ComplexityBound::LinearBytesTimesStates { states } => states,
                _ => 0,
            })
    );
    assert_eq!(dispatch.arm_count(), 2);
    let mut arms = dispatch.iter();
    let short = arms.next().expect("short arm");
    assert_eq!(short.band, SizeBand::Short);
    assert_eq!(short.backend, PlanBackend::Cps);
    assert_eq!(short.max_len, Some(SHORT_BAND_MAX_LEN));
    let long = arms.next().expect("long arm");
    assert_eq!(long.band, SizeBand::Long);
    assert_eq!(long.backend, PlanBackend::Nfa);
    assert_eq!(long.max_len, None);
    // The reported top-level `backends.chosen` still names the unbounded
    // band's own winner -- it is the band-independent answer -- while the
    // emitted tokens actually generate both arms and a compile-time length
    // compare between them, which is what "dispatches, then hands off above
    // the band" means operationally rather than only in the facts.
    assert_eq!(facts.backends.chosen, PlanBackend::Nfa);
    let out = tokens.to_string();
    assert!(
        out.contains(&format!("{SHORT_BAND_MAX_LEN} u8"))
            || out.contains(&SHORT_BAND_MAX_LEN.to_string()),
        "the generated dispatch must branch on the short band's compile-time \
         threshold: {out}"
    );
    assert!(
        out.contains("Short") && out.contains("Long"),
        "both banded arms must be spliced into the emitted module: {out}"
    );
}

/// P14 (requirement 4, memo scope): [`bounded_floor`]'s memo exemption
/// (`CpsWorkBound::Polynomial { .. } if facts.memoized => return None`) is
/// only sound because the placed memo table's *scope* already covers every
/// candidate retry the ambiguity can drive, not merely the one search call
/// that first placed it -- `emit_regex`'s own `run_from` declares
/// `let mut memo = Memo::new(...)` once, *before* the start-position loop,
/// and reuses it across every retried start (see that declaration's own doc
/// comment: "The memo outlives the start-position loop on purpose"). A memo
/// table scoped per-attempt instead would let an unanchored ambiguous search
/// redo the same suffix's failed work at every start position it retries --
/// exactly the quadratic-in-retries blowup a per-call table would reintroduce
/// -- so this asserts the shape of what is emitted rather than only
/// restating the claim: the declaration must precede, not sit inside, the
/// retry loop that calls `entry`/`run_forward`.
#[test]
fn memo_scope_covers_every_candidate_retry_not_just_the_first() {
    let pattern = r".*a.*b";
    let facts = crate::RegexBuilder::new("MemoScopeCoversRetries", pattern)
        .dialect(crate::dialect::Dialect::Rust)
        .codegen_facts()
        .expect("pattern compiles");
    assert!(
        facts.memoized,
        "this degree-three pattern must have placed a memo point"
    );
    let tokens = crate::RegexBuilder::new("MemoScopeCoversRetriesTokens", pattern)
        .dialect(crate::dialect::Dialect::Rust)
        .build()
        .expect("pattern compiles")
        .to_string();
    let memo_decl = tokens
        .find("Memo :: new")
        .expect("a memo table is declared for a memoized pattern");
    let run_forward = tokens
        .find("run_forward")
        .expect("the start-position retry loop is emitted");
    assert!(
        memo_decl < run_forward,
        "the memo table must be declared before the retry loop that reuses \
         it across every candidate start position, not inside or after it: \
         {tokens}"
    );
}

/// P14 (requirement 4, recursion depth): native CPS recursion depth is
/// bounded independently of haystack length only for the loop shapes
/// `emit::emitter::loops` can drive by iteration or an explicit frame stack
/// (see `regress_loop_stack_depth.rs`/`regress_frame_stack_loop.rs`'s
/// integration coverage over a megabyte-scale haystack, and this crate's own
/// `Trail`/`Rollback`-based drivers). For the one shape that cannot be
/// flattened -- an *unbounded* loop whose body has a genuine choice point
/// [`has_choice_point`] declares unresolved (ambiguous branches of different
/// widths, so re-entry truly has a second answer with no arithmetic walk-back
/// to replace the frame) -- native recursion depth *would* be proportional to
/// haystack length, which is exactly the
/// [`crate::emit::analysis::has_unproven_general_loop`] shape
/// [`CpsWorkBound::Unbounded`] exists to name and this floor exists to
/// reroute. `^(?:a|ab)+$` is that shape: unlike `^(?:ab|ac)+$` (whose common
/// prefix and single-character tail let `reduce` fold the alternation into
/// `a[bc]`, a choice-free class the floor never needs to touch), `a` and `ab`
/// differ in width as well as content, so no such fold applies and the
/// ambiguity survives reduction -- proving the floor's reroute is reached by
/// an actual native-recursion hazard rather than by a shape reduction had
/// already made moot.
#[test]
fn an_unfoldable_ambiguous_unbounded_loop_reroutes_so_recursion_stays_bounded() {
    let foldable = r"^(?:ab|ac)+$";
    let node = parse(foldable, RegexOptions::NONE)
        .expect("test fixture must compile or produce the expected match")
        .root;
    let reduced = reduce(node, Dir::Forward);
    assert_eq!(
        crate::emit::CpsWorkBound::of(&reduced),
        CpsWorkBound::Polynomial { degree: 1 },
        "reduce folds this pattern's alternation into a choice-free class, \
         so it never reaches the floor at all -- the contrast the next \
         pattern needs"
    );

    let pattern = r"^(?:a|ab)+$";
    let node = parse(pattern, RegexOptions::NONE)
        .expect("test fixture must compile or produce the expected match")
        .root;
    let reduced = reduce(node, Dir::Forward);
    assert_eq!(
        crate::emit::CpsWorkBound::of(&reduced),
        CpsWorkBound::Unbounded,
        "`a` and `ab` differ in width, so no class fold applies and the \
         choice point genuinely survives reduction"
    );
    let facts = crate::RegexBuilder::new("UnfoldableAmbiguousLoop", pattern)
        .dfa(false)
        .dialect(crate::dialect::Dialect::Rust)
        .codegen_facts()
        .expect("pattern compiles");
    assert_eq!(
        facts.backends.chosen,
        PlanBackend::Nfa,
        "a native recursion depth proportional to haystack length must be \
         floored to the Pike-VM's O(bytes x states) walk instead"
    );
    let cps_attempt = facts
        .backends
        .iter()
        .find(|attempt| attempt.backend == PlanBackend::Cps)
        .expect("the declined continuation-passing attempt is still reported");
    assert_eq!(cps_attempt.outcome, Err(BackendDecline::UnboundedWorstCase));
}

/// The gettext fixture's Pike search retains its real instruction width, while
/// Count prices the complete iterator, including unsuccessful-tail replays.
#[test]
fn gettext_tokenizer_span_count_prices_nfa_state_width() {
    let pattern = r"
                (?P<WHITESPACES>[ \t]+)                    | # spaces and horizontal tabs
                (?P<NUMBER>[0-9]+\b)                       | # decimal integer
                (?P<NAME>n\b)                              | # only n is allowed
                (?P<PARENTHESIS>[()])                      |
                (?P<OPERATOR>[-*/%+?:]|[><!]=?|==|&&|\|\|) | # !, *, /, %, +, -, <, >,
                                                             # <=, >=, ==, !=, &&, ||,
                                                             # ? :
                                                             # unary and bitwise ops
                                                             # not allowed
                (?P<INVALID>\w+|.)                           # invalid token
            ";
    let builder =
        crate::RegexBuilder::new("GettextProbe", pattern).dialect(crate::dialect::Dialect::Rust);
    let analyzed = builder
        .analyze()
        .expect("test fixture must compile or produce the expected match");
    let states = u32::try_from(analyzed.ctx.nfa().expect("Pike program").insts.len())
        .expect("test fixture must compile or produce the expected match");
    assert!(
        states > 100,
        "the tokenizer must exercise a nontrivial Pike program"
    );
    let (tokens, facts) = builder
        .build_reporting()
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(facts.backends.chosen, PlanBackend::Nfa);
    let search = facts
        .backends
        .iter()
        .find(|attempt| attempt.backend == PlanBackend::Nfa)
        .expect("the selected Pike search is reported");
    assert_eq!(
        search.complexity,
        ComplexityBound::LinearBytesTimesStates { states }
    );
    let count_op = facts.operations.get(RegexOperation::Count);
    assert_eq!(count_op.backends.chosen, PlanBackend::Span);
    assert_eq!(count_op.plan, facts.plans.count);
    assert_eq!(count_op.plan.captures, CapturePlan::Erased);
    assert_eq!(count_op.plan.advance, AdvancePlan::NonOverlappingForward);
    let span_attempt = count_op
        .backends
        .iter()
        .find(|attempt| attempt.backend == PlanBackend::Span)
        .expect("the selected Span count family is reported");
    assert_eq!(
        span_attempt.complexity,
        ComplexityBound::PolynomialBytes { degree: 2 }
    );
    assert_eq!(count_op.work.worst_case_per_byte, None);
    let source = tokens.to_string();
    let count = public_count_body(&source, "GettextProbe");
    assert!(
        count.contains("__regexity_gettextprobespanonly :: count (bytes)"),
        "{count}"
    );
    let module = public_module_source(&source, "GettextProbe");
    let companion = direct_item_body(&module, "mod", "__regexity_gettextprobespanonly");
    let delegated = direct_item_body(&companion, "fn", "count");
    assert_eq!(
        delegated.split_whitespace().collect::<String>(),
        "self::__regexity_gettextprobespanonly::count(bytes)",
        "{delegated}"
    );
    let wrapper = direct_item_body(&companion, "fn", "run_from");
    assert!(
        wrapper.contains("__regexity_gettextprobespanonly :: run_from (bytes , from)"),
        "{wrapper}"
    );
    assert!(
        wrapper.contains(". map (| (start , end , _) | (start , end))"),
        "{wrapper}"
    );
    let erased = direct_item_body(&companion, "mod", "__regexity_gettextprobespanonly");
    assert!(erased.contains("NCAPS : usize = 1 as usize"), "{erased}");
    let erased_run = direct_item_body(&erased, "fn", "run_from");
    assert!(
        erased_run.contains("compact_find_span (bytes , from)"),
        "{erased_run}"
    );
    let span = direct_item_body(&erased, "fn", "compact_find_span");
    assert_eq!(span, "direct_find_span (bytes , from)");
    let native = native_span_body(&erased);
    assert!(native.contains("match state"), "{native}");
    assert!(!erased.contains("PikeTables"), "{erased}");
    let erased_count = direct_item_body(&erased, "fn", "count");
    assert!(
        erased_count.contains("compact_count_spans (bytes , MIN_LEN"),
        "{erased_count}"
    );
    let iterator = direct_item_body(&erased, "fn", "compact_count_spans");
    assert!(
        iterator.contains("count_spans (bytes , true , min_len"),
        "{iterator}"
    );
    assert!(iterator.contains("prepare (bytes , from) ?"), "{iterator}");
    assert!(
        iterator.contains("IndexedSpanShortcut :: Match"),
        "{iterator}"
    );
    assert!(iterator.contains("start : from , end : from"), "{iterator}");
    assert!(iterator.contains("starts_with (b\"\\n \")"), "{iterator}");
    assert!(iterator.contains("starts_with (b\" #\")"), "{iterator}");
    assert!(
        iterator.contains("compact_find_span (bytes , from)"),
        "{iterator}"
    );
    for body in [
        &count,
        &delegated,
        &wrapper,
        &erased_run,
        &span,
        &erased_count,
        &iterator,
    ] {
        for forbidden in ["slots", "captures"] {
            assert!(!body.contains(forbidden), "{body}");
        }
    }
}

#[test]
fn folded_prefix_count_reports_literal_set_not_span() {
    // `(?i)QZX` selects `PrimaryBody::FoldedPrefix`, whose generated `count`
    // is `FoldedPrefixSearcher::count` -- a real non-overlapping case-folded
    // literal scan, not the generic per-byte span walk. The reporting used
    // to mislabel every `FoldedPrefix` count as `CountPlanSpec::span()`,
    // the same placeholder bug the `LiteralRun` fix above already closed.
    let (_tokens, facts) = crate::RegexBuilder::new("Probe", "(?i)QZX")
        .dialect(crate::dialect::Dialect::Rust)
        .build_reporting()
        .expect("test fixture must compile or produce the expected match");
    let count_op = facts.operations.get(RegexOperation::Count);
    assert_eq!(
        count_op.backends.chosen,
        PlanBackend::CountKernel(CountKernel::LiteralSet),
        "a case-insensitive single literal's count must report the real \
         FoldedPrefixSearcher-backed literal-set family, not the generic \
         span fallback: {:#?}",
        count_op.backends
    );
}

#[test]
fn shift_and_single_selects_the_bit_parallel_scanner_for_a_wide_sequence() {
    let pattern = "[a-z][0-9]".repeat(31);
    let (tokens, _facts) = crate::RegexBuilder::new("Probe", &pattern)
        .dialect(crate::dialect::Dialect::Rust)
        .build_reporting()
        .expect("test fixture must compile or produce the expected match");
    assert!(
        tokens.to_string().contains("shift_and_find_prefiltered"),
        "{tokens}"
    );
}

#[test]
fn shift_and_line_selects_the_bit_parallel_scanner_for_an_anchored_wide_sequence() {
    let pattern = format!("(?m)^{}$", "[a-z][0-9]".repeat(31));
    let (tokens, _facts) = crate::RegexBuilder::new("Probe", &pattern)
        .dialect(crate::dialect::Dialect::Rust)
        .build_reporting()
        .expect("test fixture must compile or produce the expected match");
    assert!(
        tokens.to_string().contains("shift_and_find_line"),
        "{tokens}"
    );
}

#[test]
fn ci_exact_literal_selects_the_case_folded_substring_scanner_in_bytes_mode() {
    let (tokens, _facts) = crate::RegexBuilder::new("Probe", "(?i)needle")
        .dialect(crate::dialect::Dialect::Rust)
        .bytes(true)
        .build_reporting()
        .expect("test fixture must compile or produce the expected match");
    let s = tokens.to_string();
    assert!(
        s.contains("CiSubstring") && s.contains("needle"),
        "{tokens}"
    );
}

#[test]
fn onepass_sizes_capture_slots_for_pruned_groups() {
    let pattern =
        r"\z(?:(?:.{2,5}(?:éc){2}a+?))b*|(?:(\D|a{1,2})$(?:c{2,4}(_Δ?0{2,3})){1,2}(?-i:^b{2}))";
    let tokens = crate::RegexBuilder::new("PrunedOnePass", pattern)
        .dialect(crate::dialect::Dialect::Rust)
        .force_backend(PlanBackend::OnePass)
        .build()
        .expect("pattern compiles");
    let out = tokens.to_string();
    assert!(out.contains("const NSLOTS : usize = 6"), "{out}");
    assert!(out.contains("pub const NCAPS : usize = 3"), "{out}");
}
