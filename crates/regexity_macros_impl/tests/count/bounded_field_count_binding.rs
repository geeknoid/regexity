//! Follow the public Count binding, not unused generated scanners or plan labels.

use regexity_macros_impl::dialect::Dialect;
use regexity_macros_impl::proc_macro2::{Delimiter, TokenStream, TokenTree};
use regexity_macros_impl::{CountKernel, PlanBackend, RegexBuilder, RegexOperation};

fn compact(tokens: &TokenStream) -> String {
    tokens.to_string().split_whitespace().collect()
}

fn ident(token: &TokenTree, name: &str) -> bool {
    matches!(token, TokenTree::Ident(value) if value == name)
}

fn binding(tokens: TokenStream) -> Option<(String, String)> {
    let items: Vec<_> = tokens.into_iter().collect();
    for window in items.windows(3) {
        if ident(&window[0], "impl_regex")
            && matches!(&window[1], TokenTree::Punct(p) if p.as_char() == '!')
            && let TokenTree::Group(arguments) = &window[2]
        {
            let arguments: Vec<_> = arguments.stream().into_iter().collect();
            if arguments.len() >= 5
                && matches!(&arguments[0], TokenTree::Punct(p) if p.as_char() == '@')
                && ident(&arguments[2], "Heldout")
                && let (TokenTree::Ident(shape), TokenTree::Ident(module)) =
                    (&arguments[1], &arguments[4])
            {
                return Some((shape.to_string(), module.to_string()));
            }
        }
    }
    items.into_iter().find_map(|item| match item {
        TokenTree::Group(group) => binding(group.stream()),
        _ => None,
    })
}

fn module(tokens: TokenStream, name: &str) -> Option<TokenStream> {
    let items: Vec<_> = tokens.into_iter().collect();
    for window in items.windows(3) {
        if ident(&window[0], "mod")
            && ident(&window[1], name)
            && let TokenTree::Group(body) = &window[2]
            && body.delimiter() == Delimiter::Brace
        {
            return Some(body.stream());
        }
    }
    items.into_iter().find_map(|item| match item {
        TokenTree::Group(group) => module(group.stream(), name),
        _ => None,
    })
}

fn direct_function(tokens: TokenStream, name: &str) -> Option<TokenStream> {
    let items: Vec<_> = tokens.into_iter().collect();
    for (index, pair) in items.windows(2).enumerate() {
        if ident(&pair[0], "fn") && ident(&pair[1], name) {
            return items[index + 2..].iter().find_map(|item| match item {
                TokenTree::Group(body) if body.delimiter() == Delimiter::Brace => {
                    Some(body.stream())
                }
                _ => None,
            });
        }
    }
    None
}

fn public_count(tokens: &TokenStream) -> Option<TokenStream> {
    let (shape, name) = binding(tokens.clone()).expect("public Heldout impl_regex binding");
    // These runtime macro arms call exactly the bound module's `count`.
    if ![
        "ltr_count",
        "ltr_operations_count",
        "ltr_prefilter_count",
        "ltr_memo",
        "ltr_span_memo",
        "ltr_span_operations",
    ]
    .contains(&shape.as_str())
    {
        return None;
    }
    direct_function(
        module(tokens.clone(), &name).expect("bound matcher module"),
        "count",
    )
}

fn bounded_count(tokens: &TokenStream) -> Option<String> {
    public_count(tokens)
        .map(|body| compact(&body))
        .filter(|body| {
            body.contains("BOUNDED_FIELD_OPENER.get_or_init(")
                && body.contains("finder.find(bytes,from)")
                && body.contains("prev_char_boundary(bytes,end)")
                && body.contains("letat=end;")
                && body.contains("from=end;")
        })
}

fn admitted(builder: &RegexBuilder) -> String {
    let (tokens, facts) = builder.build_reporting().expect("valid admission fixture");
    assert_eq!(
        facts.operations.count().backends.chosen,
        PlanBackend::CountKernel(CountKernel::Record),
        "{builder:?}"
    );
    let body = bounded_count(&tokens);
    assert!(
        body.is_some(),
        "selected public Count does not execute bounded kernel: {builder:?}"
    );
    let body = body.expect("selected bounded Count");
    assert!(body.contains("length<"), "{builder:?}");
    assert!(body.contains("byte.is_ascii()"), "{builder:?}");
    assert!(body.contains("decode_char(bytes,end)"), "{builder:?}");
    assert!(body.contains("bytes[at..].starts_with("), "{builder:?}");
    body
}

fn declined(builder: &RegexBuilder) {
    let (tokens, _) = builder
        .build_reporting()
        .expect("valid conservative fixture");
    assert!(bounded_count(&tokens).is_none(), "{builder:?}");
}

#[test]
fn inspector_rejects_unused_kernel_and_default_public_count() {
    let tokens = quote::quote! {
        mod unused {
            fn count(bytes: &[u8]) {
                BOUNDED_FIELD_OPENER.get_or_init(|| ());
                finder.find(bytes, from);
                prev_char_boundary(bytes, end);
                let at = end;
                from = end;
            }
        }
        mod actual { fn count(_: &[u8]) -> usize { 0 } }
        impl_regex!(@ltr_count Heldout, actual, str, true);
    };
    assert!(bounded_count(&tokens).is_none());
    let default = quote::quote! {
        mod actual { fn count(_: &[u8]) -> usize { 0 } }
        impl_regex!(@ltr Heldout, actual, str, true);
    };
    assert!(public_count(&default).is_none());
}

#[test]
fn inspector_does_not_confuse_nested_span_companion_with_direct_count() {
    let tokens = quote::quote! {
        mod actual {
            mod companion {
                fn count(bytes: &[u8]) {
                    BOUNDED_FIELD_OPENER.get_or_init(|| ());
                    finder.find(bytes, from);
                    prev_char_boundary(bytes, end);
                    let at = end;
                    from = end;
                }
            }
            fn count(_: &[u8]) -> usize { 0 }
        }
        impl_regex!(@ltr_span_memo Heldout, actual, str, true);
    };
    assert_eq!(compact(&public_count(&tokens).expect("direct count")), "0");
    assert!(bounded_count(&tokens).is_none());
}

#[test]
fn actual_hp_patterns_bind_public_count_to_new_kernel() {
    for pattern in [
        r"; {0,2}HP ([^/]{1,50})(?: Build|\) AppleWebKit)",
        r"; {0,2}HP ([^/]{1,4})(?: Build|\) AppleWebKit)",
        r"; {0,2}HP ([^/]{0,50})(?: Build|\) AppleWebKit)",
        r"; {0,2}HP ([a-zA-Z\x{e9}\x{1f603}]{1,50})(?: Build|\) AppleWebKit)",
    ] {
        admitted(&RegexBuilder::new("Heldout", pattern).dialect(Dialect::Rust));
    }
}

#[test]
fn independent_openers_fields_and_bounds_are_structural() {
    for opener in ["Q=", r"\x{1f603}=", "xyz:"] {
        for (minimum, maximum) in [(0, 1), (0, 2), (1, 2), (2, 100), (100, 100)] {
            let pattern = format!("{opener}[^/]{{{minimum},{maximum}}}(?:AX|BY)");
            admitted(&RegexBuilder::new("Heldout", pattern).dialect(Dialect::Rust));
        }
    }
}

#[test]
fn adjacent_greedy_fields_and_capture_wrappers_are_admitted() {
    for pattern in [
        r";[ab]{0,2}[^/]{0,100}(?:AX|BY)",
        r"(?P<record>;(?P<first>[ab]{0,2}):(?P<last>[^/]{1,100})(?P<end>AX|BY))",
        r";[a\x{e9}\x{100}\x{1f603}]{0,100}(?:AX|BY)",
    ] {
        admitted(&RegexBuilder::new("Heldout", pattern).dialect(Dialect::Rust));
    }
}

#[test]
fn factored_overlapping_suffixes_conservatively_use_existing_routes() {
    for pattern in [
        r";[^/]{0,100}(?: AX| AXY)",
        r";[^/]{0,100}(?: AXY| AX)",
        r";[^/]{0,100}(?:X|Y)",
        r";[^/]{0,100}(?: AX| BY)",
    ] {
        declined(&RegexBuilder::new("Heldout", pattern).dialect(Dialect::Rust));
    }
}

#[test]
fn disjoint_atomic_prefix_admits_but_committed_overlap_does_not() {
    admitted(
        &RegexBuilder::new("Heldout", r";[ab]{0,2}+: [ab]{0,100}(?:AX|BY)").dialect(Dialect::Pcre),
    );
    for pattern in [
        r";[ab]{0,2}+a[^/]{0,100}(?:AX|BY)",
        r";[^/]{0,100}+(?:AX|BY)",
        r"(?>(;[^/]{0,100}))(?:AX|BY)",
    ] {
        declined(&RegexBuilder::new("Heldout", pattern).dialect(Dialect::Pcre));
    }
}

#[test]
fn unsupported_and_dependent_shapes_do_not_enter_new_kernel() {
    for pattern in [
        r";[^/]*(?:AX|BY)",
        r";[^/]{0,100}?(?:AX|BY)",
        r";[^/]{0,100}(?:AX|)",
        r";[^/]{0,100}(?:AX|[BY])",
        r";[^/]{0,100}(?:AX|BY)\z",
        r";(?=a)[^/]{0,100}(?:AX|BY)",
        r";([ab]{1,2})(?:AX|BY)\1",
    ] {
        declined(&RegexBuilder::new("Heldout", pattern).dialect(Dialect::Pcre));
    }
}

#[test]
fn disabled_heuristics_preserve_opt_out_contract() {
    declined(
        &RegexBuilder::new("Heldout", r";[^/]{0,100}(?:AX|BY)")
            .dialect(Dialect::Rust)
            .heuristics(false),
    );
}

#[test]
fn forced_count_family_selects_real_kernel_without_replacing_find() {
    let pattern = r";[^/]{0,100}(?:AX|BY)";
    let ordinary = RegexBuilder::new("Heldout", pattern).dialect(Dialect::Rust);
    let (_, facts) = ordinary.build_reporting().expect("ordinary facts");
    for builder in [
        ordinary
            .clone()
            .force_backend(PlanBackend::CountKernel(CountKernel::Record)),
        ordinary.force_operation_backend(
            RegexOperation::Count,
            PlanBackend::CountKernel(CountKernel::Record),
        ),
    ] {
        let (_, forced) = builder.build_reporting().expect("forced Count facts");
        assert_eq!(
            forced.operations.find().backends.chosen,
            facts.operations.find().backends.chosen
        );
        admitted(&builder);
    }
}

#[test]
fn explicit_cps_count_is_not_silently_replaced_by_new_kernel() {
    let builder = RegexBuilder::new("Heldout", r";[^/]{0,100}(?:AX|BY)")
        .dialect(Dialect::Rust)
        .force_operation_backend(RegexOperation::Count, PlanBackend::Cps);
    let (tokens, facts) = builder.build_reporting().expect("forced CPS fixture");
    assert_eq!(facts.operations.count().backends.chosen, PlanBackend::Cps);
    assert!(bounded_count(&tokens).is_none());
}

#[test]
fn forced_primary_nfa_keeps_primary_backend_contract() {
    let (_, facts) = RegexBuilder::new("Heldout", r";[^/]{0,100}(?:AX|BY)")
        .dialect(Dialect::Rust)
        .force_backend(PlanBackend::Nfa)
        .build_reporting()
        .expect("forced NFA fixture");
    assert_eq!(facts.backends.chosen, PlanBackend::Nfa);
}

#[test]
fn byte_mode_conservatively_declines_scalar_only_count() {
    declined(
        &RegexBuilder::new("Heldout", r";[^/]{0,100}(?:AX|BY)")
            .dialect(Dialect::Rust)
            .bytes(true),
    );
}

#[test]
fn atomic_commitment_witnesses_decline_unsafe_record_count() {
    for pattern in [r";[aX]{0,2}+(?:X|Y)", r"(?>(;[aX]{0,2}))(?:X|Y)"] {
        let (tokens, facts) = RegexBuilder::new("Heldout", pattern)
            .dialect(Dialect::Pcre)
            .build_reporting()
            .expect("atomic commitment fixture");
        assert!(bounded_count(&tokens).is_none(), "{pattern}");
        eprintln!(
            "atomic witness {pattern:?}: binding={:?}, backend={:?}, direct_count={:?}",
            binding(tokens.clone()),
            facts.operations.count().backends.chosen,
            public_count(&tokens).map(|body| compact(&body)),
        );
        assert_ne!(
            facts.operations.count().backends.chosen,
            PlanBackend::CountKernel(CountKernel::Record),
            "{pattern}: unsafe old Record must decline",
        );
        let direct = public_count(&tokens).map_or_else(String::new, |body| compact(&body));
        assert!(
            !direct.contains("count_fixed_field_sequence")
                && !direct.contains("count_fixed_opener_field_sequences"),
            "{pattern}: public Count still calls the unsafe field kernel: {direct}",
        );
    }
}
