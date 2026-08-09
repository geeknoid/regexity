//! Compiler-side witnesses that heldouts reach bounded native capture walks.

use regexity_macros_impl::{PlanBackend, RegexBuilder, SearchStrategy, dialect::Dialect};

fn emitted(pattern: &str) -> String {
    let (tokens, facts) = RegexBuilder::new("TaggedArenaRoute", pattern)
        .dialect(Dialect::Rust)
        .force_backend(PlanBackend::Nfa)
        .build_reporting()
        .expect("regular forced-NFA fixture");
    assert_eq!(facts.backends.chosen, PlanBackend::Nfa);
    tokens.to_string()
}

#[test]
fn wide_nonnullable_captures_use_heap_backed_native_walk() {
    let source = emitted(r"((ab|ac|ba|bc|ca|cb){1,3})(a)(b)(c)");
    assert!(source.contains("direct_find_span_captures"), "{source}");
    assert!(source.contains("Vec"), "{source}");
    assert!(!source.contains("PikeTables"), "{source}");
}

#[test]
fn nullable_replay_uses_bounded_native_capture_history() {
    for pattern in [r"((a?)*)((b?)*)((c?)*)a(b?)", r"((ab?|a?)*)((b?)*)((c?)*)a"] {
        let source = emitted(pattern);
        assert!(source.contains("direct_find_span_captures"), "{source}");
        assert!(source.contains("DirectFrame :: Revisit"), "{source}");
        assert!(source.contains("closed_indices"), "{source}");
        assert!(!source.contains("PikeTables"), "{source}");
    }
}

#[test]
fn legacy_nullable_replay_uses_bounded_native_capture_history() {
    let (tokens, facts) = RegexBuilder::new("LegacyQueuedHistory", r"((a?)*)a(b?)(c?)(d?)(e?)")
        .dialect(Dialect::Pcre)
        .force_backend(PlanBackend::Nfa)
        .build_reporting()
        .expect("regular legacy replay fixture");
    assert_eq!(facts.backends.chosen, PlanBackend::Nfa);
    let source = tokens.to_string();
    assert!(source.contains("direct_find_span_captures"), "{source}");
    assert!(source.contains("DirectFrame :: Revisit"), "{source}");
    assert!(source.contains("closed_indices"), "{source}");
    assert!(!source.contains("PikeTables"), "{source}");
}

#[test]
fn unoptimized_baseline_cannot_be_silently_replaced_by_nfa() {
    let (tokens, facts) = RegexBuilder::new("UnoptimizedTaggedArena", r"(a|ab)")
        .dialect(Dialect::Rust)
        .heuristics(false)
        .build_reporting()
        .expect("unoptimized baseline remains supported");
    assert_eq!(facts.backends.chosen, PlanBackend::Cps);
    assert_eq!(facts.strategy, SearchStrategy::Disabled);
    let source = tokens.to_string();
    assert!(source.contains("pub fn run_from"), "{source}");
    assert!(!source.contains("pike_find_span"), "{source}");
    assert!(!source.contains("direct_find_span"), "{source}");
}

#[test]
fn disabled_optional_heuristics_preserve_the_ambiguous_nfa_safety_floor() {
    let (tokens, facts) = RegexBuilder::new("BoundedTaggedArena", r"((a?)*)((b?)*)c")
        .dialect(Dialect::Rust)
        .heuristics(false)
        .build_reporting()
        .expect("ambiguous baseline requires bounded execution");
    assert_eq!(facts.backends.chosen, PlanBackend::Nfa);
    assert_eq!(facts.strategy, SearchStrategy::None);
    let source = tokens.to_string();
    assert!(source.contains("pub fn run_span_from"), "{source}");
    assert!(source.contains("pub fn run_from"), "{source}");
    assert!(source.contains("direct_find_span_captures"), "{source}");
    for optional in ["CiSubstring", "SubstringSearcher", "next_start"] {
        assert!(!source.contains(optional), "{optional}: {source}");
    }
}
