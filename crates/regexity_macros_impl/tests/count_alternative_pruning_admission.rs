//! Admission must affect the actual public Count entry, not unused helper text.

use regexity_macros_impl::dialect::Dialect;
use regexity_macros_impl::{CodegenFacts, PlanBackend, RegexBuilder};

fn emitted(builder: RegexBuilder) -> (String, CodegenFacts) {
    let (tokens, facts) = builder
        .build_reporting()
        .expect("admission fixture compiles");
    (tokens.to_string(), facts)
}

fn count_bodies(source: &str) -> Vec<&str> {
    source
        .match_indices("pub fn count (")
        .map(|(start, _)| {
            let start = start + source[start..].find('{').expect("Count body");
            let mut depth = 0;
            for (offset, character) in source[start..].char_indices() {
                match character {
                    '{' => depth += 1,
                    '}' => {
                        depth -= 1;
                        if depth == 0 {
                            return &source[start..=start + offset];
                        }
                    }
                    _ => {}
                }
            }
            panic!("unterminated Count entry")
        })
        .collect()
}

fn builder(pattern: &str) -> RegexBuilder {
    RegexBuilder::new("Heldout", pattern)
        .dialect(Dialect::Rust)
        .force_backend(PlanBackend::Nfa)
}

#[test]
fn natural_timeout_family_selects_span_and_calls_ordered_survivors() {
    let (source, facts) =
        emitted(RegexBuilder::new("Natural", r"[A-Za-z]+/[A-Za-z]+|all").dialect(Dialect::Rust));
    assert_eq!(facts.backends.chosen, PlanBackend::Nfa);
    assert_eq!(facts.plans.count.backend, PlanBackend::Span);
    let bodies = count_bodies(&source);
    assert!(!bodies.is_empty());
    assert!(
        bodies
            .iter()
            .any(|body| body.contains("SURVIVING_LITERALS") && body.contains(". count (bytes)")),
        "{source}"
    );
}

#[test]
fn forced_live_count_entries_preserve_literal_order_and_guard_before_iteration() {
    for pattern in [
        r"[a-z]+/[a-z]+|a|aa",
        r"[a-z]+/[a-z]+|a|baa|b",
        r"[a-z]+/[a-z]+|ab|[0-9]+/[0-9]+|b",
        r"([a-z]+/[a-z]+)|(a)|(aa)|b",
    ] {
        let (source, facts) = emitted(builder(pattern));
        assert_eq!(facts.backends.chosen, PlanBackend::Nfa);
        let body = count_bodies(&source)
            .into_iter()
            .find(|body| body.contains("SURVIVING_LITERALS"))
            .expect("live survivor Count entry");
        assert!(body.contains("contains_byte"), "{pattern}: {body}");
        assert!(body.contains("LiteralSet :: new"), "{pattern}: {body}");
        assert!(body.contains(". count (bytes)"), "{pattern}: {body}");
        assert!(
            body.find("contains_byte").expect("proof")
                < body.find("SURVIVING_LITERALS").expect("survivors")
        );
        if pattern.ends_with("|a|aa") {
            assert!(body.contains("[\"a\" , \"aa\"]"), "{body}");
        }
    }
}

#[test]
fn absence_without_a_common_proof_or_nonempty_exact_survivors_declines() {
    for pattern in [
        r"[a-z]+/[a-z]+|a|[0-9]+:[0-9]+",
        r"[a-z]+/?|ab",
        r"[^/]+|ab",
        r"[a-z]+/[a-z]+||ab",
        r"[a-z]+/[a-z]+|a*|b",
        r"[a-z]+/[a-z]+|(?i:all)",
        r"(?i:k)+|all",
    ] {
        let (source, _) = emitted(builder(pattern));
        assert!(
            !source.contains("SURVIVING_LITERALS"),
            "unsound admission: {pattern}"
        );
    }
}

#[test]
fn disabled_heuristics_and_byte_modes_do_not_emit_survivor_guard() {
    for candidate in [
        builder(r"[a-z]+/[a-z]+|a|aa").heuristics(false),
        builder(r"[a-z]+/[a-z]+|a|aa").bytes(true),
    ] {
        let (source, _) = emitted(candidate);
        assert!(!source.contains("SURVIVING_LITERALS"), "{source}");
    }
}

#[test]
fn stateful_dialect_exclusions_decline_instead_of_disappearing_from_suite() {
    for pattern in [r"(a)\1|b", r"a\K|b"] {
        let (source, _) = emitted(RegexBuilder::new("Stateful", pattern).dialect(Dialect::Pcre));
        assert!(!source.contains("SURVIVING_LITERALS"), "{pattern}");
    }
    for pattern in [r"(?=a)a|b", r"(?>a|ab)c|x"] {
        assert!(
            RegexBuilder::new("RustRejects", pattern)
                .dialect(Dialect::Rust)
                .build()
                .is_err(),
            "Rust must reject {pattern}"
        );
        emitted(RegexBuilder::new("PcreAccepts", pattern).dialect(Dialect::Pcre));
    }
}

#[test]
fn existing_class_run_guard_is_still_called_from_count() {
    let (source, facts) = emitted(builder(r"(?:[a-z]=[0-9]|[a-z])+"));
    assert_eq!(facts.plans.count.backend, PlanBackend::Span);
    assert!(
        count_bodies(&source)
            .iter()
            .any(|body| body.contains("count_class_runs") && body.contains("contains_byte"))
    );
}

#[test]
fn general_mandatory_ascii_absence_returns_zero_in_live_count() {
    let (source, facts) = emitted(builder(r"[a-z]+/[0-9]+"));
    assert_eq!(facts.plans.count.backend, PlanBackend::Span);
    assert!(
        count_bodies(&source)
            .iter()
            .any(|body| body.contains("contains_byte") && body.contains("return 0")),
        "{source}"
    );
}
