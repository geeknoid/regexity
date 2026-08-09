//! Independent admission contracts for rejection-only prefix preparation.

use regexity_macros_impl::{PlanBackend, RegexBuilder, dialect::Dialect};

#[test]
fn finite_shared_runs_really_emit_the_cps_guard() {
    for quantifier in ["{2,6}", "{2,6}?", "{2,6}+", "{2,32}"] {
        let pattern =
            format!("[0-9]{quantifier}-hs33|[0-9]{quantifier}-ir34|[0-9]{quantifier}-jq35");
        for heuristics in [false, true] {
            let (tokens, facts) = RegexBuilder::new("SharedRunAdmission", &pattern)
                .bytes(true)
                .dialect(Dialect::Pcre)
                .heuristics(heuristics)
                .force_backend(PlanBackend::Cps)
                .build_reporting()
                .expect("finite CPS fixture");
            assert_eq!(facts.operations.find().backends.chosen, PlanBackend::Cps);
            let source = tokens.to_string();
            assert!(source.contains("let prefix_limit"), "{pattern}: {source}");
            assert!(
                source.contains("bytes . len () . min (pos . saturating_add (")
                    && source.contains("let mut prefix_end = pos")
                    && source.contains("while prefix_end < prefix_limit")
                    && source.contains("let ch = bytes [prefix_end] as char")
                    && source.contains("prefix_end += 1")
                    && source.contains("if prefix_end - pos < 2")
                    && source.contains(
                        "bytes . get (prefix_end) != :: core :: option :: Option :: Some (& 45)"
                    ),
                "{pattern}: {source}"
            );
        }
    }
    let (tokens, facts) = RegexBuilder::new(
        "PositiveDiagnostic",
        r"[0-9]{2,6}-hs33|[0-9]{2,6}-ir34|[0-9]{2,6}-jq35",
    )
    .dialect(Dialect::Rust)
    .force_backend(PlanBackend::Cps)
    .build_reporting()
    .expect("exact match-heavy diagnostic settings");
    assert_eq!(facts.operations.find().backends.chosen, PlanBackend::Cps);
    assert!(tokens.to_string().contains("let prefix_limit"));
}

#[test]
fn unsafe_shared_run_shapes_decline_the_guard() {
    for pattern in [
        r"[0-9]{0,6}-hs33|[0-9]{0,6}-ir34",
        r"[0-9]{2,33}-hs33|[0-9]{2,33}-ir34",
        r"[0-9]{2,}-hs33|[0-9]{2,}-ir34",
        r"[0-9]{2,6}-hs33|[0-9]{3,6}-ir34",
        r"([0-9]{2,6})-hs33|([0-9]{2,6})-ir34",
        r"\b[0-9]{2,6}-hs33|\B[0-9]{2,6}-ir34",
        r"[0-9]{2,6}1hs33|[0-9]{2,6}1ir34",
    ] {
        let source = RegexBuilder::new("SharedRunDecline", pattern)
            .bytes(true)
            .heuristics(false)
            .force_backend(PlanBackend::Cps)
            .build()
            .expect("CPS control compiles")
            .to_string();
        assert!(!source.contains("let prefix_limit"), "{pattern}: {source}");
    }
}

#[test]
fn compact_prefix_is_present_in_actual_generated_vm() {
    let (tokens, _) = RegexBuilder::new("CompactPrefixAdmission", r"long-prefix-(a|aa)+z")
        .dialect(Dialect::Rust)
        .build_reporting()
        .expect("compact fixture compiles");
    let source = tokens.to_string();
    assert!(source.contains("fn literal_entry_start"), "{source}");
    assert!(
        source.contains("literal_entry_start (bytes , from) ?"),
        "{source}"
    );
    assert!(source.contains("direct_find_span"), "{source}");
    assert!(!source.contains("PikeTables"), "{source}");
}

#[test]
fn compact_prefix_declines_nullable_folded_and_forced_controls() {
    for pattern in [
        r"(?:long-prefix-(a|aa)+z)?",
        r"(?i:long-prefix-)(a|aa)+z",
        r"(?:long-prefix-|other-)(a|aa)+z",
        r"x(a|aa)+z",
    ] {
        let source = RegexBuilder::new("CompactPrefixDecline", pattern)
            .dialect(Dialect::Rust)
            .build()
            .expect("compact control compiles")
            .to_string();
        assert!(!source.contains("fn literal_entry_start"), "{pattern}");
    }
    for (index, builder) in [
        RegexBuilder::new("CompactForced", r"long-prefix-(a|aa)+z").heuristics(false),
        RegexBuilder::new("CompactForced", r"long-prefix-(a|aa)+z").force_backend(PlanBackend::Nfa),
    ]
    .into_iter()
    .enumerate()
    {
        let source = builder.build().expect("forced control").to_string();
        assert!(
            !source.contains("fn literal_entry_start"),
            "forcing control {index}"
        );
    }
    let (tokens, facts) = RegexBuilder::new("BoundedForced", r"long-prefix-(a|aa){1,3}z")
        .force_backend(PlanBackend::Cps)
        .build_reporting()
        .expect("eligible forced CPS control");
    assert_eq!(facts.operations.find().backends.chosen, PlanBackend::Cps);
    assert!(!tokens.to_string().contains("fn literal_entry_start"));
}
