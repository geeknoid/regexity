#![allow(
    missing_docs,
    clippy::unwrap_used,
    reason = "targeted generated-backend regression tests"
)]

use regexity::{Regex, regex};
use regexity_macros_impl::{PlanBackend, RegexBuilder};

regex!(Priority, r"\A(?:(a)|(a))\z", force_backend = Nfa);
regex!(Restore, r"\A(?:(a)c|(ab))\z", force_backend = Nfa);
regex!(GreedyLazy, r"\A(a+?)(a*)\z", force_backend = Nfa);
regex!(
    EmptyLoop,
    r"\A((a?)*)\z",
    dialect = Rust,
    force_backend = Nfa
);
regex!(
    PcreEmptyLoop,
    r"\A((a?)*)\z",
    dialect = Pcre,
    force_backend = Nfa
);
regex!(
    PcreAlternationPlus,
    r"\A(a|b|)+\z",
    dialect = Pcre,
    force_backend = Nfa
);
regex!(UnicodeBoundary, r"(a)|(?-u:(\B))", force_backend = Nfa);

#[expect(
    clippy::needless_pass_by_value,
    reason = "the fixture helper accepts owned inputs to keep matcher and builder call sites uniform"
)]
fn ours_spans(captures: regexity::Captures<'_>) -> Vec<Option<(usize, usize)>> {
    (0..captures.len())
        .map(|group| captures.get(group).map(|m| (m.start(), m.end())))
        .collect()
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "the fixture helper accepts owned inputs to keep matcher and builder call sites uniform"
)]
fn reference_spans(captures: regex::Captures<'_>) -> Vec<Option<(usize, usize)>> {
    captures
        .iter()
        .map(|group| group.map(|m| (m.start(), m.end())))
        .collect()
}

fn assert_captures(ours: Option<regexity::Captures<'_>>, reference: Option<regex::Captures<'_>>) {
    assert_eq!(ours.map(ours_spans), reference.map(reference_spans));
}

#[test]
fn direct_tagged_programs_are_selected_only_for_the_small_fixtures() {
    for (name, pattern) in [
        ("PriorityPlan", r"\A(?:(a)|(a))\z"),
        ("RestorePlan", r"\A(?:(a)c|(ab))\z"),
        ("GreedyLazyPlan", r"\A(a+?)(a*)\z"),
        ("EmptyLoopPlan", r"\A((a?)*)\z"),
        ("UnicodeBoundaryPlan", r"(a)|(?-u:(\B))"),
    ] {
        let (tokens, facts) = RegexBuilder::new(name, pattern)
            .force_backend(PlanBackend::Nfa)
            .build_reporting()
            .expect("small tagged fixture compiles");
        assert_eq!(facts.backends.chosen, PlanBackend::Nfa);
        assert!(
            tokens.to_string().contains("direct_find_span_captures"),
            "{pattern} did not use direct tagged Pike lowering"
        );
    }
}

#[test]
fn branch_priority_and_save_restoration_match_regex() {
    for (ours, pattern, haystack) in [
        (Priority.captures("a"), r"\A(?:(a)|(a))\z", "a"),
        (Restore.captures("ab"), r"\A(?:(a)c|(ab))\z", "ab"),
    ] {
        let reference = regex::Regex::new(pattern)
            .expect("test fixture must compile or produce the expected match");
        assert_captures(ours, reference.captures(haystack));
    }
}

#[test]
fn greedy_lazy_and_bounded_empty_history_replay_are_preserved() {
    let reference = regex::Regex::new(r"\A(a+?)(a*)\z")
        .expect("test fixture must compile or produce the expected match");
    assert_captures(GreedyLazy.captures("aaa"), reference.captures("aaa"));

    let reference = regex::Regex::new(r"\A((a?)*)\z")
        .expect("test fixture must compile or produce the expected match");
    for haystack in ["", "a", "aa"] {
        assert_captures(EmptyLoop.captures(haystack), reference.captures(haystack));
    }
}

#[test]
fn explicit_pcre_retains_the_existing_empty_history_replay_contract() {
    assert_eq!(
        ours_spans(
            PcreEmptyLoop
                .captures("a")
                .expect("test fixture must compile or produce the expected match")
        ),
        vec![Some((0, 1)), Some((0, 1)), Some((1, 1))]
    );
    assert_eq!(
        ours_spans(
            PcreEmptyLoop
                .captures("")
                .expect("test fixture must compile or produce the expected match")
        ),
        vec![Some((0, 0)), Some((0, 0)), Some((0, 0))]
    );
    assert_eq!(
        ours_spans(
            PcreAlternationPlus
                .captures("ab")
                .expect("test fixture must compile or produce the expected match")
        ),
        vec![Some((0, 2)), Some((2, 2))]
    );
}

#[test]
fn tagged_restart_never_publishes_an_interior_utf8_offset() {
    let haystack = "a\u{e9}";
    let ours = UnicodeBoundary
        .captures_iter(haystack)
        .map(ours_spans)
        .collect::<Vec<_>>();
    let reference = regex::Regex::new(r"(a)|(?-u:(\B))")
        .expect("test fixture must compile or produce the expected match");
    let expected = reference
        .captures_iter(haystack)
        .map(reference_spans)
        .collect::<Vec<_>>();
    assert_eq!(ours, expected);
    assert!(ours.iter().flatten().flatten().all(|&(start, end)| {
        haystack.is_char_boundary(start) && haystack.is_char_boundary(end)
    }));
}
