#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::unwrap_used,
    clippy::panic,
    dead_code,
    reason = "test/bench/example code"
)]
//! Public-operation parity for bounded optional chains and their suffix scanner.

include!("../../support/strategy.rs");

use regexity::Regex;
use regexity_macros_impl::PlanBackend;

const PATTERN: &str = r"a?a?a?a?a?a?a?a?a?a?a?a?a?a?a?a{16}b";
// Unlike a trailing `a` after an all-`a` chain, this cannot merge into one run.
const OVERLAPPING: &str = r"[ab]{16,31}a";
const CAPTURED: &str = r"(?<run>a?a?a?a?a?a?a?a?a?a?a?a?a?a?a?a{16})(?<tail>b)";

regexity::regex!(OptionalChain, r"a?a?a?a?a?a?a?a?a?a?a?a?a?a?a?a{16}b");
regexity::regex!(OverlappingChain, r"[ab]{16,31}a");
regexity::regex!(
    CapturedChain,
    r"(?<run>a?a?a?a?a?a?a?a?a?a?a?a?a?a?a?a{16})(?<tail>b)"
);
regexity::regex!(
    NfaControl,
    r"a?a?a?a?a?a?a?a?a?a?a?a?a?a?a?a{16}b",
    force_backend = Nfa
);

fn compare_operations(ours: &impl Regex, reference: &regex::Regex, haystack: &str) {
    let expected: Vec<_> = reference
        .find_iter(haystack)
        .map(|m| (m.start(), m.end()))
        .collect();
    assert_eq!(
        ours.find_iter(haystack)
            .map(|m| (m.start(), m.end()))
            .collect::<Vec<_>>(),
        expected,
        "iteration on {haystack:?}"
    );
    assert_eq!(
        ours.count(haystack),
        expected.len(),
        "count on {haystack:?}"
    );
    assert_eq!(
        ours.count_span_bytes(haystack),
        expected
            .iter()
            .map(|(start, end)| end - start)
            .sum::<usize>(),
        "span bytes on {haystack:?}"
    );
    assert_eq!(
        ours.is_match(haystack),
        reference.is_match(haystack),
        "is_match on {haystack:?}"
    );
    assert_eq!(
        ours.replace_all(haystack, "<$0>"),
        reference.replace_all(haystack, "<$0>"),
        "replacement on {haystack:?}"
    );
    assert_eq!(
        ours.split(haystack).collect::<Vec<_>>(),
        reference.split(haystack).collect::<Vec<_>>(),
        "split on {haystack:?}"
    );
    assert_eq!(
        ours.captures_iter(haystack)
            .map(|captures| {
                (0..ours.captures_len())
                    .map(|group| captures.get(group).map(|m| (m.start(), m.end())))
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>(),
        reference
            .captures_iter(haystack)
            .map(|captures| {
                (0..reference.captures_len())
                    .map(|group| captures.get(group).map(|m| (m.start(), m.end())))
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>(),
        "capture iteration on {haystack:?}"
    );
    assert_eq!(ours.replacen(haystack, 0, "#"), haystack);
    for limit in [0, 1, 2, usize::MAX] {
        // Regexity uses MAX for unlimited replacements; regex uses zero.
        let reference_limit = if limit == usize::MAX { 0 } else { limit };
        if limit != 0 {
            assert_eq!(
                ours.replacen(haystack, limit, "#"),
                reference.replacen(haystack, reference_limit, "#"),
                "replacen {limit} on {haystack:?}"
            );
        }
        assert_eq!(
            ours.splitn(haystack, limit).collect::<Vec<_>>(),
            reference.splitn(haystack, limit).collect::<Vec<_>>(),
            "splitn {limit} on {haystack:?}"
        );
    }
}

fn compare_offsets(ours: &impl Regex, reference: &regex::Regex, haystack: &str) {
    let mut locations = ours.capture_locations();
    let mut reference_locations = reference.capture_locations();
    for start in haystack
        .char_indices()
        .map(|(offset, _)| offset)
        .chain([haystack.len()])
    {
        let expected = reference
            .find_at(haystack, start)
            .map(|m| (m.start(), m.end()));
        assert_eq!(
            ours.find_at(haystack, start).map(|m| (m.start(), m.end())),
            expected,
            "find_at {start} on {haystack:?}"
        );
        assert_eq!(
            ours.is_match_at(haystack, start),
            reference.is_match_at(haystack, start),
            "is_match_at {start} on {haystack:?}"
        );
        assert_eq!(
            ours.captures_at(haystack, start).map(|captures| {
                (0..ours.captures_len())
                    .map(|group| captures.get(group).map(|m| (m.start(), m.end())))
                    .collect::<Vec<_>>()
            }),
            reference.captures_at(haystack, start).map(|captures| {
                (0..reference.captures_len())
                    .map(|group| captures.get(group).map(|m| (m.start(), m.end())))
                    .collect::<Vec<_>>()
            }),
            "captures_at {start} on {haystack:?}"
        );
        let got = ours
            .captures_read_at(&mut locations, haystack, start)
            .map(|m| (m.start(), m.end()));
        let expected = reference
            .captures_read_at(&mut reference_locations, haystack, start)
            .map(|m| (m.start(), m.end()));
        assert_eq!(got, expected, "captures_read_at {start} on {haystack:?}");
        if got.is_some() {
            for group in 0..ours.captures_len() {
                assert_eq!(
                    locations.get(group),
                    reference_locations.get(group),
                    "reused group {group}, offset {start} on {haystack:?}"
                );
            }
        }
    }
}

#[test]
fn optional_chains_select_the_linear_suffix_scanner() {
    for pattern in [PATTERN, OVERLAPPING] {
        let selected = facts(pattern, Dialect::Rust);
        assert_eq!(selected.strategy, SearchStrategy::Literal);
        assert_eq!(selected.plans.find.backend, PlanBackend::Span);
        assert_eq!(selected.backends.chosen, PlanBackend::Span);
        let backend = selected
            .backends
            .iter()
            .find(|attempt| attempt.backend == selected.backends.chosen)
            .expect("test fixture must compile or produce the expected match");
        assert_eq!(
            backend.complexity,
            regexity_macros_impl::ComplexityBound::LinearBytes
        );
    }
    let control = RegexBuilder::new("Control", PATTERN)
        .force_backend(PlanBackend::Nfa)
        .codegen_facts()
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(control.plans.find.backend, PlanBackend::Nfa);
    assert_ne!(
        control.plans.find.backend,
        facts(PATTERN, Dialect::Rust).plans.find.backend
    );
    assert_ne!(
        facts(CAPTURED, Dialect::Rust).plans.find.backend,
        PlanBackend::Span
    );
}

#[test]
fn absent_short_maximal_and_overlong_chains_match_the_reference() {
    let reference = regex::Regex::new(PATTERN)
        .expect("test fixture must compile or produce the expected match");
    for length in 0..=70 {
        for suffix in ["", "b", "c", "bb"] {
            let haystack = format!("x{}{suffix}", "a".repeat(length));
            compare_operations(&OptionalChain, &reference, &haystack);
            compare_operations(&NfaControl, &reference, &haystack);
        }
    }
}

#[test]
fn greedy_chain_has_explicit_minimum_and_maximum_spans() {
    for (length, expected) in [
        (15, None),
        (16, Some((0, 17))),
        (31, Some((0, 32))),
        (32, Some((1, 33))),
        (64, Some((33, 65))),
    ] {
        let haystack = format!("{}b", "a".repeat(length));
        assert_eq!(
            OptionalChain.find(&haystack).map(|m| (m.start(), m.end())),
            expected,
            "length {length}"
        );
    }
}

#[test]
fn failed_suffix_candidates_do_not_hide_later_valid_chains() {
    let reference = regex::Regex::new(PATTERN)
        .expect("test fixture must compile or produce the expected match");
    for haystack in [
        format!("{}b{}b", "a".repeat(15), "a".repeat(16)),
        format!("{}c{}b", "a".repeat(40), "a".repeat(31)),
        format!("b{}b\u{2603}\n{}b", "a".repeat(8), "a".repeat(32)),
        format!("{}b{}b{}b", "a".repeat(16), "a".repeat(31), "a".repeat(17)),
    ] {
        compare_operations(&OptionalChain, &reference, &haystack);
        compare_offsets(&OptionalChain, &reference, &haystack);
        compare_offsets(&NfaControl, &reference, &haystack);
    }
}

#[test]
fn overlapping_suffixes_keep_leftmost_greedy_nonoverlapping_matches() {
    let reference = regex::Regex::new(OVERLAPPING)
        .expect("test fixture must compile or produce the expected match");
    for length in [0, 16, 17, 31, 32, 33, 48, 64, 65, 96] {
        let haystack = format!("\u{e9}\n{}\u{1f642}{}", "a".repeat(length), "a".repeat(33));
        compare_operations(&OverlappingChain, &reference, &haystack);
        compare_offsets(&OverlappingChain, &reference, &haystack);
    }
    for haystack in [
        format!("{}a", "b".repeat(32)),
        format!("{}ab{}a", "b".repeat(15), "ab".repeat(20)),
        format!("\u{e9}{}c{}a", "ab".repeat(20), "ba".repeat(17)),
    ] {
        compare_operations(&OverlappingChain, &reference, &haystack);
        compare_offsets(&OverlappingChain, &reference, &haystack);
    }
    let haystack = "a".repeat(65);
    assert_eq!(
        OverlappingChain
            .find_iter(&haystack)
            .map(|m| (m.start(), m.end()))
            .collect::<Vec<_>>(),
        [(0, 32), (32, 64)]
    );
}

#[test]
fn every_utf8_origin_preserves_absolute_offsets_and_captures() {
    let reference = regex::Regex::new(PATTERN)
        .expect("test fixture must compile or produce the expected match");
    let captured_reference = regex::Regex::new(CAPTURED)
        .expect("test fixture must compile or produce the expected match");
    for prefix in ["", "\n", "\u{e9}\n", "\u{2603}\r\n\u{1f642}"] {
        let haystack = format!(
            "{prefix}{}b\n{}b\u{e9}{}b",
            "a".repeat(15),
            "a".repeat(32),
            "a".repeat(16)
        );
        compare_offsets(&OptionalChain, &reference, &haystack);
        compare_offsets(&CapturedChain, &captured_reference, &haystack);
        compare_operations(&CapturedChain, &captured_reference, &haystack);
        assert_eq!(
            CapturedChain.replace_all(&haystack, "${tail}:${run}"),
            captured_reference.replace_all(&haystack, "${tail}:${run}")
        );
    }
}

#[test]
fn capture_storage_survives_success_failure_and_reuse() {
    let reference = regex::Regex::new(CAPTURED)
        .expect("test fixture must compile or produce the expected match");
    let mut locations = CapturedChain.capture_locations();
    let mut reference_locations = reference.capture_locations();
    for length in [31, 0, 16, 15, 32, 1, 17] {
        let haystack = format!("\u{e9}{}b", "a".repeat(length));
        let got = CapturedChain
            .captures_read(&mut locations, &haystack)
            .map(|m| (m.start(), m.end()));
        let expected = reference
            .captures_read(&mut reference_locations, &haystack)
            .map(|m| (m.start(), m.end()));
        assert_eq!(got, expected, "length {length}");
        if got.is_some() {
            for group in 0..3 {
                assert_eq!(locations.get(group), reference_locations.get(group));
            }
            let captures = CapturedChain
                .captures(&haystack)
                .expect("test fixture must compile or produce the expected match");
            assert_eq!(
                captures
                    .name("tail")
                    .expect("test fixture must compile or produce the expected match")
                    .as_str(),
                "b"
            );
            assert_eq!(
                captures
                    .name("run")
                    .expect("test fixture must compile or produce the expected match")
                    .as_str(),
                "a".repeat(length.min(31))
            );
        }
    }
}

#[test]
fn offsets_beyond_the_haystack_return_no_match() {
    let haystack = format!("\u{e9}{}b", "a".repeat(31));
    for start in [haystack.len() + 1, usize::MAX] {
        assert!(OptionalChain.find_at(&haystack, start).is_none());
        assert!(OptionalChain.captures_at(&haystack, start).is_none());
        assert!(!OptionalChain.is_match_at(&haystack, start));
        let mut locations = OptionalChain.capture_locations();
        assert!(
            OptionalChain
                .captures_read_at(&mut locations, &haystack, start)
                .is_none()
        );
    }
}

#[test]
#[should_panic(expected = "start index is not a character boundary")]
fn mid_character_origin_rejects_invalid_utf8_boundaries() {
    OptionalChain.find_at("\u{e9}aaaaaaaaaaaaaaaab", 1);
}
