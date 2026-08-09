//! Public plan reporting and actual lowering of the structural marker family.

use regexity_macros_impl::dialect::Dialect;
use regexity_macros_impl::{ComplexityBound, PlanBackend, RegexBuilder};

#[test]
fn selected_public_span_family_has_linear_proof_and_live_entry_points() {
    for (pattern, dialect) in [
        (r"[a-z]+:[0-9]+", Dialect::Rust),
        (r"[A-F]{2,}->[02468]{3,}", Dialect::Rust),
        (
            r"(?P<record>(?P<left>([a-f]{2,}))(?P<marker>=>)(?P<right>([0-9]{2,})))",
            Dialect::Rust,
        ),
        (r"(?P<left>[\p{L}]{2,})@(?P<right>[0-9]+)", Dialect::Rust),
        (r"(?P<left>[^,;]+);(?P<right>[0-9]+)", Dialect::Rust),
        (r"[a-z]+::[a-z:0-9]+", Dialect::Rust),
        (r"a+:[a:0-9]{100000,}", Dialect::Rust),
        (r"([G-P]{2,})%([13579]+)", Dialect::Rust),
        (
            r"(?P<left>(?>[A-F]{2,}))=>(?P<right>[0-9]{2,}+)",
            Dialect::Pcre,
        ),
    ] {
        let (tokens, facts) = RegexBuilder::new("Heldout", pattern)
            .dialect(dialect)
            .build_reporting()
            .expect("documented supported pattern");
        assert_eq!(facts.backends.chosen, PlanBackend::Span, "{pattern}");
        let attempt = facts
            .backends
            .iter()
            .find(|attempt| attempt.backend == PlanBackend::Span)
            .expect("selected span recorded");
        assert_eq!(
            attempt.complexity,
            ComplexityBound::LinearBytes,
            "{pattern}"
        );
        assert!(facts.work.worst_case_total(65_537).is_some(), "{pattern}");
        let source = tokens.to_string();
        // Pin the selected operation bodies, not merely unused helper definitions.
        for route in [
            "positional_contains (bytes , from)",
            "positional_find_captures (bytes , from)",
            "positional_count (bytes)",
        ] {
            assert!(source.contains(route), "{pattern}: missing {route}");
        }
        assert_eq!(
            source
                .matches("positional_find_captures (bytes , from)")
                .count(),
            3,
            "{pattern}: run_from, run_find_from and run_captures_from must delegate"
        );
        assert!(!source.contains("pike_find_span"), "{pattern}");
        assert!(!source.contains("onepass_find"), "{pattern}");
    }
}

#[test]
fn operation_metadata_names_the_selected_public_span_backend() {
    let facts = RegexBuilder::new("Metadata", r"[a-z]+:[0-9]+")
        .dialect(Dialect::Rust)
        .codegen_facts()
        .expect("valid structural pattern");
    assert_eq!(facts.backends.chosen, PlanBackend::Span);
    assert_eq!(facts.plans.find.backend, PlanBackend::Span);
    assert_eq!(facts.plans.captures.backend, PlanBackend::Span);
}

#[test]
fn unsound_shapes_do_not_emit_the_positional_descriptor() {
    for pattern in [
        r"^[a-z]+:[0-9]+",
        r"[a-z]+:[0-9]+\z",
        r"[a-z]+?:[0-9]+",
        r"[a-z]+:[0-9]+?",
        r"[a-z]*:[0-9]+",
        r"[a-z]+:[0-9]*",
        r"[a-z]+:[0-9]{1,3}",
        r"[a-z:]+:[0-9]+",
        r"[a-z]+:\p{N}+",
        r"[a-z]+:[^\n]+",
        r"(?i)[a-z]+s[0-9]+",
    ] {
        let source = RegexBuilder::new("Declined", pattern)
            .dialect(Dialect::Rust)
            .build()
            .expect("valid fallback pattern")
            .to_string();
        assert!(!source.contains("fn positional_bounds"), "{pattern}");
    }
}

#[test]
fn disabled_heuristics_bytes_and_reverse_search_decline_descriptor() {
    for builder in [
        RegexBuilder::new("NoHeuristics", r"[a-z]+:[0-9]+").heuristics(false),
        RegexBuilder::new("Bytes", r"[a-z]+:[0-9]+").bytes(true),
        RegexBuilder::new("Reverse", r"[a-z]+:[0-9]+")
            .dialect(Dialect::DotNet)
            .right_to_left(true),
    ] {
        let source = builder
            .build()
            .expect("valid alternate API mode")
            .to_string();
        assert!(!source.contains("fn positional_bounds"));
    }
}
