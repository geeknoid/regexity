//! Follow the generated public Count binding, not unrelated emitted helpers.

use regexity_macros_impl::dialect::Dialect;
use regexity_macros_impl::proc_macro2::{Delimiter, TokenStream, TokenTree};
use regexity_macros_impl::{CountKernel, PlanBackend, RegexBuilder};

fn ident(token: &TokenTree, name: &str) -> bool {
    matches!(token, TokenTree::Ident(value) if value == name)
}

fn block(stream: TokenStream, kind: &str, name: &str) -> Option<TokenStream> {
    let tokens: Vec<_> = stream.into_iter().collect();
    for (index, pair) in tokens.windows(2).enumerate() {
        if ident(&pair[0], kind) && ident(&pair[1], name) {
            for token in &tokens[index + 2..] {
                if let TokenTree::Group(group) = token
                    && group.delimiter() == Delimiter::Brace
                {
                    return Some(group.stream());
                }
            }
        }
    }
    None
}

fn has_ident(stream: TokenStream, name: &str) -> bool {
    stream.into_iter().any(|token| match token {
        TokenTree::Group(group) => has_ident(group.stream(), name),
        token => ident(&token, name),
    })
}

fn public_count(tokens: TokenStream) -> TokenStream {
    let top: Vec<_> = tokens.clone().into_iter().collect();
    let invocation = top
        .windows(3)
        .find_map(|window| {
            if ident(&window[0], "impl_regex")
                && matches!(&window[1], TokenTree::Punct(punct) if punct.as_char() == '!')
                && let TokenTree::Group(group) = &window[2]
            {
                return Some(group.stream());
            }
            None
        })
        .expect("generated matcher has a public Regex implementation binding");
    let args: Vec<_> = invocation.into_iter().collect();
    assert!(
        ident(&args[2], "Proof"),
        "binding must belong to this matcher"
    );
    if [
        "ltr",
        "ltr_span",
        "ltr_reset",
        "ltr_prefilter",
        "ltr_operations",
    ]
    .iter()
    .any(|arm| ident(&args[1], arm))
    {
        // These runtime macro arms count via run_from, not module::count.
        // Keep the explicit binding as evidence; never inspect an unused helper.
        return args.into_iter().collect();
    }
    assert!(
        [
            "ltr_count",
            "ltr_operations_count",
            "ltr_span_operations",
            "ltr_prefilter_count",
            "ltr_memo",
            "ltr_span_memo"
        ]
        .iter()
        .any(|arm| ident(&args[1], arm)),
        "public arm does not bind module::count: {args:?}"
    );
    let TokenTree::Ident(module) = &args[4] else {
        unreachable!("the public binding names its generated module")
    };
    let scope = block(tokens, "mod", &module.to_string()).expect("bound module exists");
    block(scope, "fn", "count").expect("bound module exposes the actual Count entry point")
}

#[test]
fn an_unbound_helper_cannot_satisfy_a_public_count_proof() {
    let tokens: TokenStream = r"
        mod __regexity_proof {
            pub fn count(bytes: &[u8]) -> usize { count_byte(bytes, 10) + 1 }
        }
        ::regexity::impl_regex!(@ltr Proof, __regexity_proof, str, true);
    "
    .parse()
    .expect("test token fixture");
    assert!(!has_ident(public_count(tokens), "count_byte"));
}

fn built(builder: &RegexBuilder) -> (TokenStream, regexity_macros_impl::CodegenFacts) {
    let (tokens, facts) = builder
        .build_reporting()
        .expect("admission fixture compiles");
    (public_count(tokens), facts)
}

#[test]
fn natural_line_count_binds_the_selected_shared_body() {
    for pattern in [r"(?m)^", r"(?m)$", r"(?m)(^)"] {
        let (body, facts) = built(&RegexBuilder::new("Proof", pattern).dialect(Dialect::Rust));
        assert_ne!(
            facts.plans.count.backend,
            PlanBackend::NotGenerated,
            "{pattern}"
        );
        assert!(has_ident(body.clone(), "count_byte"), "{pattern}: {body}");
        assert!(!has_ident(body, "onepass_count"), "{pattern}");
    }
}

#[test]
fn forced_line_primary_routes_report_actual_count_admission() {
    for backend in [PlanBackend::Cps, PlanBackend::Nfa, PlanBackend::Dfa] {
        let (body, facts) = built(
            &RegexBuilder::new("Proof", r"(?m)^")
                .dialect(Dialect::Rust)
                .force_backend(backend),
        );
        assert_eq!(facts.backends.chosen, backend);
        assert_eq!(
            facts.plans.count.backend == PlanBackend::NotGenerated,
            has_ident(body.clone(), "ltr"),
            "{backend:?}: {body}"
        );
    }
}

#[test]
fn natural_beginning_first_literal_count_binds_utf8_progress_and_literal_set() {
    for pattern in [r"\A|ab|a|bc", r"(\A|abc|ab|cd)", r"\A|\x{1f642}a|\x{e9}|a"] {
        let (body, facts) = built(&RegexBuilder::new("Proof", pattern).dialect(Dialect::Rust));
        assert_ne!(
            facts.plans.count.backend,
            PlanBackend::NotGenerated,
            "{pattern}"
        );
        assert!(
            has_ident(body.clone(), "onepass_next_start"),
            "{pattern}: {body}"
        );
        assert!(has_ident(body.clone(), "LiteralSet"), "{pattern}: {body}");
    }
}

#[test]
fn forced_beginning_primary_routes_report_actual_count_admission() {
    for backend in [PlanBackend::Cps, PlanBackend::Nfa, PlanBackend::Dfa] {
        let (body, facts) = built(
            &RegexBuilder::new("Proof", r"\A|ab|a|bc")
                .dialect(Dialect::Rust)
                .force_backend(backend),
        );
        assert_eq!(facts.backends.chosen, backend);
        assert_eq!(
            facts.plans.count.backend == PlanBackend::NotGenerated,
            has_ident(body.clone(), "ltr"),
            "{backend:?}: {body}"
        );
    }
}

#[test]
fn compound_and_negated_unions_bind_character_count_not_class_runs() {
    for pattern in [
        r"[^a]|[b-d]",
        r"[^a]|[^b]",
        r"[a-z&&[^aeiou]]|[b-d]",
        r"[a-z--[b-y]]|[^a-z]",
        r"(?<all>([^a])|([b-d]))",
    ] {
        let (body, facts) = built(&RegexBuilder::new("Proof", pattern).dialect(Dialect::Rust));
        assert_eq!(
            facts.plans.count.backend,
            PlanBackend::CountKernel(CountKernel::ClassRun),
            "{pattern}"
        );
        assert!(
            has_ident(body.clone(), "filter")
                || has_ident(body.clone(), "decode_char")
                || has_ident(body.clone(), "COUNTER"),
            "{pattern}: {body}"
        );
        assert!(
            !has_ident(body.clone(), "count_class_runs"),
            "{pattern}: {body}"
        );
    }
}

#[test]
fn absolute_crlf_and_context_anchors_decline_the_line_counter() {
    for pattern in [
        r"^",
        r"$",
        r"\A|\z",
        r"(?mR)^",
        r"(?mR)$",
        r"(?m)^[ab]",
        r"(?m)^$",
        r"(?m)(?:^|$)",
    ] {
        let (body, _) = built(&RegexBuilder::new("Proof", pattern).dialect(Dialect::Rust));
        assert!(!has_ident(body.clone(), "count_byte"), "{pattern}: {body}");
    }
}

#[test]
fn branch_order_nullable_folded_and_asserted_literals_decline_initial_empty_body() {
    for pattern in [
        r"ab|a|\A",
        r"\A|a?|bc",
        r"(?i:\A|ab|a)",
        r"\A|ab\b",
        r"(?:\A|ab)\z",
        r"\A|\z",
    ] {
        let (body, _) = built(&RegexBuilder::new("Proof", pattern).dialect(Dialect::Rust));
        assert!(!has_ident(body.clone(), "LITERALS"), "{pattern}: {body}");
    }
}

#[test]
fn custom_ascii_terminator_is_bound_and_nonascii_text_terminator_is_rejected() {
    let (body, _) = built(
        &RegexBuilder::new("Proof", r"(?m)^")
            .dialect(Dialect::Rust)
            .line_terminator(b';'),
    );
    assert!(has_ident(body, "count_byte"));
    let error = RegexBuilder::new("Proof", r"(?m)^")
        .dialect(Dialect::Rust)
        .line_terminator(0x85)
        .build_reporting()
        .expect_err("the documented text terminator must be ASCII");
    assert_eq!(
        error.kind(),
        regexity_macros_impl::CompileErrorKind::Options
    );
}

#[test]
fn byte_and_disabled_heuristic_gates_are_not_inferred_from_text_metadata() {
    let (body, _) = built(
        &RegexBuilder::new("Proof", r"\A|ab|a")
            .dialect(Dialect::Rust)
            .bytes(true),
    );
    assert!(has_ident(body, "onepass_next_start"));
    for pattern in [r"(?m)^", r"\A|ab|a", r"[^a]|[b-d]"] {
        let (body, _) = built(
            &RegexBuilder::new("Proof", pattern)
                .dialect(Dialect::Rust)
                .heuristics(false),
        );
        assert!(!has_ident(body.clone(), "count_byte"), "{pattern}: {body}");
        assert!(!has_ident(body.clone(), "LITERALS"), "{pattern}: {body}");
    }
}

#[test]
fn root_empty_absence_guard_is_in_the_real_count_entry() {
    for pattern in [r"ax|ay|", r"ax+|ay+|", r"(ax|ay|)"] {
        let (body, _) = built(&RegexBuilder::new("Proof", pattern).dialect(Dialect::Rust));
        assert!(
            has_ident(body.clone(), "contains_byte"),
            "{pattern}: {body}"
        );
        assert!(has_ident(body.clone(), "filter"), "{pattern}: {body}");
    }
}

#[test]
fn disjoint_required_bytes_guard_is_bound_to_actual_public_count() {
    let (body, _) = built(&RegexBuilder::new("Proof", r"a[0-9]+|b[0-9]+|").dialect(Dialect::Rust));
    assert!(has_ident(body.clone(), "contains_byte"), "{body}");
    assert!(has_ident(body.clone(), "filter"), "{body}");
}

#[test]
fn nonempty_nullable_and_context_dependent_survivors_do_not_get_empty_guard() {
    for (pattern, dialect) in [
        (r"ax|ay", Dialect::Rust),
        (r"ax|a*|", Dialect::Rust),
        (r"ax|(?=b)", Dialect::Pcre),
    ] {
        let (body, _) = built(&RegexBuilder::new("Proof", pattern).dialect(dialect));
        assert!(!has_ident(body.clone(), "filter"), "{pattern}: {body}");
    }
}

#[test]
fn backreference_dependencies_keep_the_budgeted_matcher_not_a_class_kernel() {
    let (body, facts) = built(&RegexBuilder::new("Proof", r"(a)\1|").dialect(Dialect::Pcre));
    assert_ne!(
        facts.plans.count.backend,
        PlanBackend::CountKernel(CountKernel::ClassRun)
    );
    // An existing required-byte guard is valid when the backreference's
    // defining capture cannot match. Its presence is not unsafe erasure.
    assert!(has_ident(body, "WorkBudget"));
}
