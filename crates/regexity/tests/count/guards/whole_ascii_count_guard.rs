//! Public Count must honor capture dependencies, assertions, and commitment.

#![allow(missing_docs, reason = "integration test fixtures")]

use std::ops::Range;

use regexity::{Regex, regex};
use std::thread;

regex!(Relative, r"(a+)\g{-1}", dialect = Pcre);
regex!(NullableCapture, r"(a*)\1", dialect = Pcre);
regex!(EmptyCapture, r"()a+\1", dialect = Pcre);
regex!(UnsetCapture, r"(a)?b+\1", dialect = Pcre);
regex!(ReusedCapture, r"(?:(a)|(b))+\1", dialect = Pcre);
regex!(NamedCapture, r"(?<part>[ab]+)\k<part>", dialect = Pcre);
regex!(Ahead, r"(a+)((?=b))", dialect = Pcre);
regex!(Behind, r"((?<=b))a+", dialect = Pcre);
regex!(Negative, r"a+((?!b))", dialect = Pcre);
regex!(Nonboundary, r"a+(\B)", dialect = Rust);
regex!(Boundary, r"a+(\b)", dialect = Rust);
regex!(EndAssertion, r"a+($)", dialect = Rust);
regex!(CommittedPrefix, r"(a++)a", dialect = Pcre);
regex!(NestedAtomic, r"(?>(?>a+))a", dialect = Pcre);
regex!(RepeatedAtomic, r"(a++){2,}", dialect = Pcre);
regex!(NullableAtomic, r"(a*+)a+", dialect = Pcre);
regex!(TerminalAtomic, r"a(a++)", dialect = Pcre);
regex!(Reset, r"a+(\K)a", dialect = Pcre);
regex!(SafeWords, r"([\w+.-]+)(:)?(\w+)", dialect = Rust);
regex!(DisjointColon, r"([\w+.-]+)(:*+)(\w+)", dialect = Pcre);

type Groups = Vec<Option<Range<usize>>>;

fn capture_groups(captures: &regexity::Captures<'_, str>) -> Groups {
    (0..captures.len())
        .map(|index| captures.get(index).map(|matched| matched.range()))
        .collect()
}

fn check(matcher: &impl Regex, text: &str, expected: &[Groups]) {
    let spans: Vec<_> = expected
        .iter()
        .map(|groups| groups[0].clone().expect("whole match"))
        .collect();
    // Repeat across Count calls and reuse the capture buffer, including misses.
    let mut locations = matcher.capture_locations();
    for _ in 0..2 {
        assert_eq!(matcher.count(text), spans.len(), "Count {text:?}");
        assert_eq!(
            matcher
                .find_iter(text)
                .map(|m| m.range())
                .collect::<Vec<_>>(),
            spans,
            "FindIter {text:?}"
        );
        assert_eq!(
            matcher.find(text).map(|m| m.range()),
            spans.first().cloned(),
            "Find {text:?}"
        );
        assert_eq!(matcher.is_match(text), !spans.is_empty(), "{text:?}");
        assert_eq!(
            matcher
                .captures_iter(text)
                .map(|c| capture_groups(&c))
                .collect::<Vec<_>>(),
            expected,
            "CapturesIter {text:?}"
        );
        assert_eq!(
            matcher.captures(text).as_ref().map(capture_groups),
            expected.first().cloned(),
            "Captures {text:?}"
        );
        assert_eq!(
            matcher
                .captures_read(&mut locations, text)
                .map(|m| m.range()),
            spans.first().cloned(),
            "capture locations {text:?}"
        );
        if let Some(groups) = expected.first() {
            assert_eq!(
                (0..locations.len())
                    .map(|group| locations.get(group).map(|(start, end)| start..end))
                    .collect::<Groups>(),
                *groups,
                "{text:?}"
            );
        }
        assert_eq!(
            matcher.count(text),
            spans.len(),
            "Count after captures {text:?}"
        );
    }
}

fn rust_oracle(matcher: &impl Regex, pattern: &str, text: &str) {
    let reference = regex::Regex::new(pattern).expect("shared Rust oracle");
    let expected: Vec<Groups> = reference
        .captures_iter(text)
        .map(|captures| captures.iter().map(|m| m.map(|m| m.range())).collect())
        .collect();
    check(matcher, text, &expected);
}

#[test]
fn relative_backreferences_require_the_complete_captured_text() {
    regex::Regex::new(Relative.as_str()).expect_err("Rust regex does not support backreferences");
    for text in ["", "a", "b", "\u{e9}a"] {
        check(&Relative, text, &[]);
    }
    check(&Relative, "aaaaa", &[vec![Some(0..4), Some(0..2)]]);
    check(
        &Relative,
        "\u{e9}aa!aa",
        &[vec![Some(2..4), Some(2..3)], vec![Some(5..7), Some(5..6)]],
    );
}

#[test]
fn nullable_backreferences_preserve_empty_matches_and_utf8_progress() {
    regex::Regex::new(NullableCapture.as_str())
        .expect_err("Rust regex does not support backreferences");
    check(&NullableCapture, "", &[vec![Some(0..0), Some(0..0)]]);
    check(
        &NullableCapture,
        "a",
        &[vec![Some(0..0), Some(0..0)], vec![Some(1..1), Some(1..1)]],
    );
    check(&NullableCapture, "aa", &[vec![Some(0..2), Some(0..1)]]);
    check(
        &NullableCapture,
        "\u{e9}",
        &[vec![Some(0..0), Some(0..0)], vec![Some(2..2), Some(2..2)]],
    );
}

#[test]
fn empty_captures_are_set_but_unmatched_optional_captures_are_not() {
    for text in ["", "bbb"] {
        check(&EmptyCapture, text, &[]);
        check(&UnsetCapture, text, &[]);
    }
    check(&EmptyCapture, "aaa", &[vec![Some(0..3), Some(0..0)]]);
    check(
        &EmptyCapture,
        "!a!aa",
        &[vec![Some(1..2), Some(1..1)], vec![Some(3..5), Some(3..3)]],
    );
    check(&UnsetCapture, "abba", &[vec![Some(0..4), Some(0..1)]]);
    check(&UnsetCapture, "abb", &[]);
}

#[test]
fn alternation_reuses_prior_iteration_captures_without_reusing_search_state() {
    regex::Regex::new(ReusedCapture.as_str())
        .expect_err("Rust regex does not support backreferences");
    for _ in 0..3 {
        check(
            &ReusedCapture,
            "baa",
            &[vec![Some(0..3), Some(1..2), Some(0..1)]],
        );
        check(&ReusedCapture, "b", &[]);
        check(&ReusedCapture, "aa", &[vec![Some(0..2), Some(0..1), None]]);
        check(&ReusedCapture, "ab", &[]);
    }
}

#[test]
fn named_backreferences_do_not_become_unconditional_nullable_suffixes() {
    regex::Regex::new(NamedCapture.as_str())
        .expect_err("Rust regex does not support backreferences");
    check(&NamedCapture, "a", &[]);
    check(&NamedCapture, "ab", &[]);
    check(&NamedCapture, "abab", &[vec![Some(0..4), Some(0..2)]]);
    check(
        &NamedCapture,
        "aa!bb",
        &[vec![Some(0..2), Some(0..1)], vec![Some(3..5), Some(3..4)]],
    );
}

#[test]
fn captured_positive_lookahead_is_a_requirement_not_an_empty_path() {
    for text in ["", "a", "aaaa", "\u{e9}a"] {
        check(&Ahead, text, &[]);
    }
    check(&Ahead, "aaba", &[vec![Some(0..2), Some(0..2), Some(2..2)]]);
    check(
        &Ahead,
        "ab!aab",
        &[
            vec![Some(0..1), Some(0..1), Some(1..1)],
            vec![Some(3..5), Some(3..5), Some(5..5)],
        ],
    );
}

#[test]
fn captured_lookbehind_and_negative_lookahead_keep_original_context() {
    check(&Behind, "a", &[]);
    check(
        &Behind,
        "baa!ba",
        &[vec![Some(1..3), Some(1..1)], vec![Some(5..6), Some(5..5)]],
    );
    check(&Negative, "ab", &[]);
    check(&Negative, "aab", &[vec![Some(0..1), Some(1..1)]]);
    check(&Negative, "aaa", &[vec![Some(0..3), Some(3..3)]]);
}

#[test]
fn captured_boundaries_and_anchors_are_checked_after_backtracking() {
    for text in ["", "a", "aa", "ab", "aa!", "!aaa!", "a\n", "\u{e9}aaa"] {
        rust_oracle(&Nonboundary, Nonboundary.as_str(), text);
        rust_oracle(&Boundary, Boundary.as_str(), text);
        rust_oracle(&EndAssertion, EndAssertion.as_str(), text);
    }
}

#[test]
fn committed_repetitions_cannot_supply_later_required_characters() {
    for text in ["", "a", "aa", "aaaa", "!aaaa!", "\u{e9}aaa"] {
        check(&CommittedPrefix, text, &[]);
        check(&NestedAtomic, text, &[]);
        check(&RepeatedAtomic, text, &[]);
        check(&NullableAtomic, text, &[]);
    }
}

#[test]
fn terminal_atomic_repetition_still_matches_its_complete_run() {
    for text in ["", "a", "!a!"] {
        check(&TerminalAtomic, text, &[]);
    }
    check(&TerminalAtomic, "aaaa", &[vec![Some(0..4), Some(1..4)]]);
    check(
        &TerminalAtomic,
        "aa!aaa",
        &[vec![Some(0..2), Some(1..2)], vec![Some(3..6), Some(4..6)]],
    );
}

#[test]
fn match_start_reset_preserves_reported_match_and_empty_capture_positions() {
    check(&Reset, "a", &[]);
    check(&Reset, "aaa", &[vec![Some(2..3), Some(2..2)]]);
    check(
        &Reset,
        "aa!aa",
        &[vec![Some(1..2), Some(1..1)], vec![Some(4..5), Some(4..4)]],
    );
}

#[test]
fn safe_ascii_proofs_fall_back_for_separators_and_utf8_haystacks() {
    for text in [
        "",
        "a",
        "ab",
        "abc",
        "a:b",
        "a::b",
        "++",
        "ab!cd",
        "\u{e9}a",
        "\u{e9}:\u{3bb}",
        "\u{1f642}ab!cd",
        "a\0b",
        "\nword:tail\nnext:value",
    ] {
        rust_oracle(&SafeWords, SafeWords.as_str(), text);
        // Possessive ':' is disjoint from both neighboring alphabets.
        rust_oracle(&DisjointColon, r"([\w+.-]+)(:*)(\w+)", text);
    }
    for width in [2, 3, 31, 32, 33, 127, 128, 129, 4097] {
        let text = "a".repeat(width);
        rust_oracle(&SafeWords, SafeWords.as_str(), &text);
        rust_oracle(&DisjointColon, r"([\w+.-]+)(:*)(\w+)", &text);
    }
}

#[test]
fn capture_dependent_count_calls_are_independent_between_threads() {
    thread::scope(|scope| {
        let threads: Vec<_> = (0..4)
            .map(|_| {
                scope.spawn(|| {
                    for _ in 0..4 {
                        check(&Relative, "aaaa", &[vec![Some(0..4), Some(0..2)]]);
                        check(&Relative, "a", &[]);
                        check(&Ahead, "a", &[]);
                        check(&RepeatedAtomic, "aaaa", &[]);
                    }
                })
            })
            .collect();
        for thread in threads {
            thread.join().expect("independent Count and capture state");
        }
    });
}
