//! Attribution of actual callable Count entries, not unused generated helpers.

use proc_macro2::{Delimiter, TokenStream, TokenTree};
use regexity_macros_impl::dialect::Dialect;
use regexity_macros_impl::{CountKernel, PlanBackend, RegexBuilder, RegexOperation};

#[path = "../support/selected_count.rs"]
mod selected_count;

fn functions(tokens: TokenStream, name: &str) -> Vec<String> {
    let trees: Vec<_> = tokens.into_iter().collect();
    let mut bodies = Vec::new();
    for (i, tree) in trees.iter().enumerate() {
        if matches!(tree, TokenTree::Ident(ident) if ident == "fn")
            && matches!(trees.get(i + 1), Some(TokenTree::Ident(ident)) if ident == name)
        {
            let body = trees[i + 2..]
                .iter()
                .find_map(|tree| match tree {
                    TokenTree::Group(group) if group.delimiter() == Delimiter::Brace => {
                        Some(group.stream().to_string())
                    }
                    _ => None,
                })
                .expect("generated function has a body");
            bodies.push(body);
        }
        if let TokenTree::Group(group) = tree {
            bodies.extend(functions(group.stream(), name));
        }
    }
    bodies
}

fn fallback(pattern: &str, forced: bool) {
    let builder = RegexBuilder::new("HeldoutSpanCount", pattern).dialect(Dialect::Rust);
    let builder = if forced {
        builder.force_backend(PlanBackend::OnePass)
    } else {
        builder
    };
    let (tokens, facts) = builder.build_reporting().expect("heldout pattern compiles");
    assert_eq!(facts.backends.chosen, PlanBackend::OnePass, "{pattern}");
    assert_eq!(facts.plans.count.backend, PlanBackend::Span, "{pattern}");
    assert_eq!(
        facts.operations.count().backends.chosen,
        PlanBackend::Span,
        "{pattern}"
    );
    let counts = functions(tokens.clone(), "count");
    assert!(
        counts
            .iter()
            .any(|body| body.contains("count_spans") && body.contains("run_span_from")),
        "{pattern}: {counts:?}"
    );
    let walks = functions(tokens.clone(), "walk_span");
    assert_eq!(walks.len(), 1, "{pattern}: {walks:?}");
    assert!(walks[0].contains("match state"), "{pattern}: {walks:?}");
    assert!(
        !walks[0].contains("onepass_find_span"),
        "{pattern}: {walks:?}"
    );
    assert!(!walks[0].contains("Caps"), "{pattern}");
    assert!(!walks[0].contains("slots"), "{pattern}");
    assert!(!walks[0].contains("caps ["), "{pattern}");
    let spans = functions(tokens.clone(), "run_span_from");
    assert!(
        spans.iter().any(|body| body.contains("walk_span")),
        "{pattern}"
    );
    assert!(
        tokens
            .to_string()
            .contains("impl_regex ! (@ ltr_operations_count"),
        "{pattern}"
    );
}

#[test]
fn automatic_onepass_captures_do_not_override_independent_count_entries() {
    for (pattern, backend) in [
        (r"(?m)^", PlanBackend::CountKernel(CountKernel::Literal)),
        (
            r#"[^ -~]|[&"]"#,
            PlanBackend::CountKernel(CountKernel::ClassRun),
        ),
        (r"^[0-9]|[^a-zA-Z0-9$_]", PlanBackend::Span),
        (
            r"(?:^|, )",
            PlanBackend::CountKernel(CountKernel::LiteralSet),
        ),
    ] {
        let (tokens, facts) = RegexBuilder::new("AutomaticOnepassCount", pattern)
            .dialect(Dialect::Rust)
            .build_reporting()
            .expect("automatic fixture compiles");
        assert_eq!(facts.backends.chosen, PlanBackend::OnePass, "{pattern}");
        assert_eq!(
            facts.plans.captures.backend,
            PlanBackend::OnePass,
            "{pattern}"
        );
        assert_eq!(facts.plans.count.backend, backend, "{pattern}");
        assert_eq!(
            facts.operations.count().backends.chosen,
            backend,
            "{pattern}"
        );
        let body = selected_count::body(tokens, "AutomaticOnepassCount");
        match pattern {
            r"(?m)^" => assert_eq!(body, ":: regexity :: count_byte (bytes , 10u8) + 1"),
            r#"[^ -~]|[&"]"# => {
                // The class counter decodes only what its tables leave open.
                assert!(
                    body.contains("COUNTER . count (bytes")
                        || (body.contains("byte . is_ascii ()")
                            && body.contains("decode_char (bytes , at)")
                            && body.contains("at += width")),
                    "{body}"
                );
                assert!(
                    !body.contains("run_from") && !body.contains("count_spans"),
                    "{body}"
                );
            }
            r"^[0-9]|[^a-zA-Z0-9$_]" => {
                assert!(
                    body.contains("count_spans (bytes , true , MIN_LEN"),
                    "{body}"
                );
                assert!(body.contains("run_from (bytes , from) . map"), "{body}");
            }
            r"(?:^|, )" => {
                assert!(
                    body.contains("if bytes . is_empty () { return 1 ; }"),
                    "{body}"
                );
                assert!(
                    body.contains("onepass_next_start (bytes , 0 , true)"),
                    "{body}"
                );
                assert!(
                    body.contains(r#"LiteralSet :: new (& [", "] , false)"#),
                    "{body}"
                );
                assert!(body.contains("1 + LITERALS"), "{body}");
            }
            _ => unreachable!("fixture matrix is exhaustive"),
        }
    }
}

#[test]
fn forced_direct_fallback_entries_are_actually_callable() {
    for pattern in [
        r"(?m)^",
        r#"[^ -~]|[&"]"#,
        r"(?:^|, )",
        r"(?P<whole>a(?P<b>b)?c?z)",
    ] {
        fallback(pattern, true);
    }
}

#[test]
fn wide_generated_count_uses_capture_free_native_walk() {
    fallback(
        r"(a(b)?(c)?(d)?(e)?(f)?(g)?(h)?(i)?(j)?(k)?(l)?(m)?z)",
        true,
    );
}

#[test]
fn specialized_nonempty_count_is_not_replaced_by_fallback() {
    let (tokens, facts) = RegexBuilder::new("PreservedSpecialized", r" (NAME|ID)=")
        .dialect(Dialect::Rust)
        .build_reporting()
        .expect("captured pair compiles");
    assert_eq!(facts.backends.chosen, PlanBackend::OnePass);
    assert!(
        matches!(facts.plans.count.backend, PlanBackend::CountKernel(_)),
        "{facts:?}"
    );
    let counts = functions(tokens.clone(), "count");
    assert!(
        counts
            .iter()
            .any(|body| body.contains("DisjointSuffixLiterals :: new")),
        "{counts:?}"
    );
    assert!(functions(tokens, "walk_span").is_empty());
}

#[test]
fn operation_specific_dfa_request_is_not_misreported_as_onepass_span() {
    let (tokens, facts) = RegexBuilder::new("ForcedCountOperation", r"(a(b)*c?z)")
        .dialect(Dialect::Rust)
        .force_operation_backend(RegexOperation::Count, PlanBackend::Dfa)
        .build_reporting()
        .expect("operation request compiles");
    assert_eq!(facts.plans.count.backend, PlanBackend::Dfa);
    assert_eq!(facts.operations.count().backends.chosen, PlanBackend::Dfa);
    let source = tokens.to_string();
    let body = selected_count::body(tokens, "ForcedCountOperation");
    assert!(
        body.contains("count_f_find_end (bytes , from , COUNT_TERMINATOR)"),
        "{body}"
    );
    assert!(body.contains("DfaOutcome :: Found (end)"), "{body}");
    assert!(body.contains("from = end"), "{body}");
    assert!(body.contains("DfaOutcome :: NoMatch => break"), "{body}");
    assert!(
        body.contains(r#"unreachable ! ("nonquitting DFA returned Quit")"#),
        "{body}"
    );
    assert!(
        !body.contains("find_start") && !body.contains("count_matches"),
        "{body}"
    );
    assert!(
        source.contains("f_find_end as count_f_find_end"),
        "{source}"
    );
    assert!(source.contains("fn f_tables"), "{source}");
    assert!(source.contains("DfaTables"), "{source}");
}

#[test]
fn selected_dfa_boolean_does_not_emit_an_unused_onepass_boolean_walk() {
    let (tokens, facts) = RegexBuilder::new("BooleanDemand", r"(a(b)?c?z)")
        .dialect(Dialect::Rust)
        .force_operation_backend(RegexOperation::IsMatch, PlanBackend::Dfa)
        .build_reporting()
        .expect("boolean operation request compiles");
    assert_eq!(facts.backends.chosen, PlanBackend::OnePass);
    assert_eq!(
        facts.operations.is_match().backends.chosen,
        PlanBackend::Dfa
    );
    assert_eq!(
        facts.operations.captures().backends.chosen,
        PlanBackend::OnePass
    );
    assert!(functions(tokens.clone(), "walk_is_match").is_empty());
    assert_eq!(functions(tokens.clone(), "walk").len(), 1);
    assert!(functions(tokens, "run_is_match")[0].contains("run_dfa_is_match"),);
}

#[test]
fn fixed_capture_offsets_do_not_emit_an_unused_tagged_walk() {
    let (tokens, facts) = RegexBuilder::new("FixedDemand", r"(a)([bc])(d)")
        .dialect(Dialect::Rust)
        .force_backend(PlanBackend::OnePass)
        .build_reporting()
        .expect("fixed-width one-pass compiles");
    assert_eq!(facts.backends.chosen, PlanBackend::OnePass);
    assert!(functions(tokens.clone(), "walk").is_empty());
    assert_eq!(functions(tokens.clone(), "walk_span").len(), 1);
    assert_eq!(functions(tokens, "walk_is_match").len(), 1);
}

#[test]
fn exact_literal_count_has_no_redundant_required_scan_and_large_sets_use_dfa() {
    for pattern in [
        r"(abcabc!|abcabd!|abdabc!|abdabd!)",
        r"(\x{3b1}\x{3b2}\x{3b1}\x{3b2}!|\x{3b1}\x{3b2}\x{3b1}\x{3b3}!|\x{3b1}\x{3b3}\x{3b1}\x{3b2}!|\x{3b1}\x{3b3}\x{3b1}\x{3b3}!)",
    ] {
        let (tokens, facts) = RegexBuilder::new("ExactLiteralCount", pattern)
            .dialect(Dialect::Rust)
            .force_operation_backend(
                RegexOperation::Count,
                PlanBackend::CountKernel(CountKernel::LiteralSet),
            )
            .build_reporting()
            .expect("exact literal alternatives compile");
        assert_eq!(
            facts.plans.count.backend,
            PlanBackend::CountKernel(CountKernel::LiteralSet),
            "{pattern}"
        );
        let body = selected_count::body(tokens, "ExactLiteralCount");
        assert!(
            body.contains("COUNT_LITERALS . get_or_init"),
            "{pattern}: {body}"
        );
        assert!(body.contains(". count (bytes)"), "{pattern}: {body}");
        for redundant in ["contains_byte", "REQUIRED", "find_byte", "return 0"] {
            assert!(!body.contains(redundant), "{pattern}: {body}");
        }
    }
    // Each set starts with a one-byte literal. A longer one is a prefilter
    // that the search prefers to the table.
    for pattern in [
        r"((x[ab]c|x[ab][cd]){5})!",
        r"((x\x{3b2}|x[\x{3b2}\x{3b3}]){4})!",
    ] {
        let (tokens, facts) = RegexBuilder::new("CountSpanLiteralSet", pattern)
            .dialect(Dialect::Rust)
            .build_reporting()
            .expect("exact literal alternatives compile");
        assert_eq!(facts.plans.count.backend, PlanBackend::Dfa);
        let source = tokens.to_string();
        let body = selected_count::body(tokens, "CountSpanLiteralSet");
        assert!(
            body.contains("count_f_find_end (bytes , from , COUNT_TERMINATOR)"),
            "{pattern}: {body}"
        );
        assert!(
            body.contains("DfaOutcome :: Found (end)") && body.contains("from = end"),
            "{pattern}: {body}"
        );
        assert!(
            body.contains("DfaOutcome :: NoMatch => break"),
            "{pattern}: {body}"
        );
        assert!(
            body.contains(r#"unreachable ! ("nonquitting DFA returned Quit")"#),
            "{pattern}: {body}"
        );
        assert!(
            !body.contains("count_matches") && !body.contains("find_start"),
            "{pattern}: {body}"
        );
        assert!(
            source.contains("f_find_end as count_f_find_end"),
            "{source}"
        );
        assert!(
            source.contains("fn f_tables") && source.contains("DfaTables"),
            "{source}"
        );
    }
}
