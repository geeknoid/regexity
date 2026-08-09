//! Differential contract for candidate-start scans, including ineligible starts.
//!
//! Forcing requests `OnePass` but may fall back for an ineligible pattern. Backend
//! attribution must therefore accompany this suite with compiler-plan evidence.

#![allow(
    missing_docs,
    clippy::unwrap_used,
    clippy::too_many_lines,
    reason = "focused differential integration tests"
)]

use regexity::{Regex, regex};

type Groups = Vec<Option<(usize, usize)>>;

fn parity<R: Regex>(ours: &R, reference: &regex::Regex, text: &str, offsets: &[usize]) {
    let context = (ours.as_str(), text.len());
    assert_eq!(ours.is_match(text), reference.is_match(text), "{context:?}");
    assert_eq!(
        ours.find(text).map(|m| (m.start(), m.end())),
        reference.find(text).map(|m| (m.start(), m.end())),
        "{context:?}"
    );
    let expected: Vec<_> = reference
        .find_iter(text)
        .map(|m| (m.start(), m.end()))
        .collect();
    assert_eq!(
        ours.find_iter(text)
            .map(|m| (m.start(), m.end()))
            .collect::<Vec<_>>(),
        expected,
        "{context:?}"
    );
    assert_eq!(ours.count(text), expected.len(), "{context:?}");
    assert_eq!(
        ours.count_span_bytes(text),
        expected
            .iter()
            .map(|(start, end)| end - start)
            .sum::<usize>(),
        "{context:?}"
    );
    let expected_groups: Vec<Groups> = reference
        .captures_iter(text)
        .map(|caps| {
            caps.iter()
                .map(|m| m.map(|m| (m.start(), m.end())))
                .collect()
        })
        .collect();
    assert_eq!(
        ours.captures_iter(text)
            .map(|caps| {
                (0..caps.len())
                    .map(|i| caps.get(i).map(|m| (m.start(), m.end())))
                    .collect::<Groups>()
            })
            .collect::<Vec<_>>(),
        expected_groups,
        "{context:?}"
    );
    assert_eq!(
        ours.capture_names().collect::<Vec<_>>(),
        reference.capture_names().collect::<Vec<_>>(),
        "{context:?}"
    );

    let mut locations = ours.capture_locations();
    // Alternating successful and unsuccessful searches exercises reused slots.
    for &at in offsets.iter().chain(offsets.iter().rev()) {
        let expected = reference.captures_at(text, at).map(|caps| {
            caps.iter()
                .map(|m| m.map(|m| (m.start(), m.end())))
                .collect::<Groups>()
        });
        let actual = ours.captures_at(text, at).map(|caps| {
            (0..caps.len())
                .map(|i| caps.get(i).map(|m| (m.start(), m.end())))
                .collect::<Groups>()
        });
        assert_eq!(actual, expected, "{context:?}, offset={at}");
        let expected_span = reference.find_at(text, at).map(|m| (m.start(), m.end()));
        assert_eq!(
            ours.find_at(text, at).map(|m| (m.start(), m.end())),
            expected_span,
            "{context:?}, offset={at}"
        );
        assert_eq!(
            ours.is_match_at(text, at),
            reference.is_match_at(text, at),
            "{context:?}, offset={at}"
        );
        let read = ours
            .captures_read_at(&mut locations, text, at)
            .map(|m| (m.start(), m.end()));
        assert_eq!(read, expected_span, "{context:?}, offset={at}");
        if read.is_some() {
            assert_eq!(
                Some(
                    (0..locations.len())
                        .map(|i| locations.get(i))
                        .collect::<Groups>()
                ),
                expected,
                "{context:?}, reused captures, offset={at}"
            );
        }
    }
}

fn short_cases<R: Regex>(ours: &R) {
    let reference = regex::Regex::new(ours.as_str())
        .expect("test fixture must compile or produce the expected match");
    let mut level = vec![String::new()];
    for _ in 0..=4 {
        for text in &level {
            let offsets: Vec<_> = (0..=text.len() + 1).collect();
            parity(ours, &reference, text, &offsets);
        }
        level = level
            .iter()
            .flat_map(|prefix| ['a', 'b', 'c', 'z', 'x'].map(|ch| format!("{prefix}{ch}")))
            .collect();
    }
    for text in [
        "aazabczaz",
        "abzaczaz",
        "abbbczabbzaz",
        "abcdezadezabcz",
        "adezabczadyaz",
        "abcbczadebcz",
        "azabczazabz",
        "\u{e9}bz a\u{e9}z \u{e9}z az",
        "\u{1f980}a\u{e9}z\u{e9}bz",
        "xaz\naz\nabz\nx\naz\n",
        "az\nabz",
    ] {
        let offsets: Vec<_> = text
            .char_indices()
            .map(|(at, _)| at)
            .chain([text.len(), text.len() + 1])
            .collect();
        parity(ours, &reference, text, &offsets);
    }
}

macro_rules! case {
    ($test:ident, $matcher:ident, $pattern:literal) => {
        regex!($matcher, $pattern, force_backend = OnePass);
        #[test]
        fn $test() {
            short_cases(&$matcher);
        }
    };
}

case!(optional_sequence, OptionalSequence, r"(a(?:b?c?)z)");
case!(
    named_optional_captures,
    NamedOptional,
    r"(?P<whole>a(?P<b>b)?(?P<c>c)?z)"
);
case!(prefix_alternation, PrefixAlternation, r"(a(?:b|c)d?z)");
case!(
    alternate_capture_histories,
    AlternateCaptures,
    r"(a(?:(b)c|(d)e)z)"
);
case!(
    shared_byte_short_alternate_captures,
    ShortAlternateCaptures,
    r"(a(?:(b)|(c))?z)"
);
case!(multiple_leading_bytes, MultipleLeading, r"([ab](c)?z)");
case!(bounded_repeat, BoundedRepeat, r"(a(b){1,3}c?z)");
case!(unbounded_repeat, UnboundedRepeat, r"(a(b)*c?z)");
case!(optional_literal_pairs, OptionalPairs, r"(a(?:bc)?(?:de)?z)");
case!(nested_captures, NestedCaptures, r"((a)b?)(c?)z");
case!(
    shared_leading_byte_separate_groups,
    SharedGroups,
    r"(a(?:b?c?)z)|(a(?:d?e?)y)"
);
case!(
    shared_leading_byte_distinct_continuations,
    SharedContinuation,
    r"(a(?:b?c?)z|a(?:d?e?)y)"
);
case!(repeated_alternation, RepeatedAlternation, r"(a(?:bc|de)+z)");
case!(repeated_whole_capture, RepeatedWhole, r"(a(?:b?c?)z){1,3}");
case!(
    compact_optional_captures,
    CompactOptional,
    r"(a(b)?(c)?(d)?(e)?(f)?(g)?(h)?(i)?(j)?(k)?(l)?(m)?z)"
);
case!(
    multibyte_leading_literal,
    MultibyteLeading,
    r"(\x{e9}(b)?z)"
);
case!(
    multibyte_continuation,
    MultibyteContinuation,
    r"(a(\x{e9})?z)"
);
case!(multiline_anchors, Multiline, r"(?m)^(a(b)?z)$");
case!(start_anchor, StartAnchor, r"\A(a(b)?z)");
case!(end_anchor, EndAnchor, r"(a(b)?z)\z");
case!(nullable_optional_excluded, NullableOptional, r"(a(b)?z)?");
case!(nullable_repeat_excluded, NullableRepeat, r"(a(b)?z)*");
case!(short_alternative_has_priority, ShortFirst, r"(a|ab)");
case!(long_alternative_has_priority, LongFirst, r"(ab|a)");

regex!(AutomaticOptional, r"(a(?:b?c?)z)");

fn long_cases<R: Regex>(ours: &R) {
    let reference = regex::Regex::new(ours.as_str())
        .expect("test fixture must compile or produce the expected match");
    for len in [15, 16, 4096, 65_536] {
        let miss = "x".repeat(len);
        let early = format!("abcz{}", "x".repeat(len - 4));
        let late = format!("{}abcz", "x".repeat(len - 4));
        let dense = format!("{}{}", "az".repeat(len / 2), "x".repeat(len % 2));
        let failed_candidates = format!(
            "{}{}az",
            "abx".repeat((len - 2) / 3),
            "x".repeat((len - 2) % 3)
        );
        let competing = format!("{}adyabcz", "x".repeat(len - 7));
        for text in [miss, early, late, dense, failed_candidates, competing] {
            let mut offsets = vec![0, 1, 14, 15, 16, len / 2, len.saturating_sub(4)];
            offsets.extend([text.len().saturating_sub(1), text.len(), text.len() + 1]);
            offsets.sort_unstable();
            offsets.dedup();
            parity(ours, &reference, &text, &offsets);
        }
    }
}

#[test]
fn long_forced_onepass_operations() {
    long_cases(&OptionalSequence);
    long_cases(&NamedOptional);
    long_cases(&AlternateCaptures);
    long_cases(&ShortAlternateCaptures);
    long_cases(&SharedContinuation);
    long_cases(&CompactOptional);
}

#[test]
fn long_automatically_selected_operations() {
    long_cases(&AutomaticOptional);
}

#[test]
fn leftmost_priority_and_repeated_capture_history_are_explicit() {
    assert_eq!(
        ShortFirst
            .find("xab")
            .expect("test fixture must compile or produce the expected match")
            .range(),
        1..2
    );
    assert_eq!(
        LongFirst
            .find("xab")
            .expect("test fixture must compile or produce the expected match")
            .range(),
        1..3
    );
    let caps = RepeatedWhole
        .captures("xazabczaz")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        caps.get(0)
            .expect("test fixture must compile or produce the expected match")
            .range(),
        1..9
    );
    assert_eq!(
        caps.get(1)
            .expect("test fixture must compile or produce the expected match")
            .range(),
        7..9
    );
    let caps = UnboundedRepeat
        .captures("xabbcz")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        caps.get(2)
            .expect("test fixture must compile or produce the expected match")
            .range(),
        3..4
    );
    let caps = NamedOptional
        .captures("xabcz az")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        caps.name("whole")
            .expect("test fixture must compile or produce the expected match")
            .range(),
        1..5
    );
    assert_eq!(
        caps.name("b")
            .expect("test fixture must compile or produce the expected match")
            .range(),
        2..3
    );
    assert_eq!(
        caps.name("c")
            .expect("test fixture must compile or produce the expected match")
            .range(),
        3..4
    );
}

#[test]
fn reused_capture_locations_clear_absent_optional_groups() {
    let mut locations = NamedOptional.capture_locations();
    for text in ["abcz", "miss", "az", "abz", "acz", "", "abcz", "az"] {
        let reference = regex::Regex::new(NamedOptional.as_str())
            .expect("test fixture must compile or produce the expected match");
        let matched = NamedOptional.captures_read(&mut locations, text);
        let expected = reference.captures(text);
        assert_eq!(matched.is_some(), expected.is_some(), "{text:?}");
        if let Some(expected) = expected {
            for group in 0..locations.len() {
                assert_eq!(
                    locations.get(group),
                    expected.get(group).map(|m| (m.start(), m.end())),
                    "{text:?}, group={group}"
                );
            }
        }
    }
}

#[test]
fn partial_utf8_offsets_panic_but_out_of_bounds_offsets_do_not() {
    use std::panic::catch_unwind;

    let text = "\u{e9}\u{1f980}a\u{e9}z";
    for at in [1, 3, 4, 5, 8] {
        assert!(!text.is_char_boundary(at));
        catch_unwind(|| MultibyteContinuation.find_at(text, at))
            .expect_err("find_at must reject a partial UTF-8 offset");
        catch_unwind(|| MultibyteContinuation.captures_at(text, at))
            .expect_err("captures_at must reject a partial UTF-8 offset");
        catch_unwind(|| MultibyteContinuation.is_match_at(text, at))
            .expect_err("is_match_at must reject a partial UTF-8 offset");
        catch_unwind(|| {
            let mut locations = MultibyteContinuation.capture_locations();
            MultibyteContinuation.captures_read_at(&mut locations, text, at)
        })
        .expect_err("captures_read_at must reject a partial UTF-8 offset");
    }
    let mut locations = MultibyteContinuation.capture_locations();
    for at in [text.len() + 1, usize::MAX] {
        assert!(MultibyteContinuation.find_at(text, at).is_none());
        assert!(MultibyteContinuation.captures_at(text, at).is_none());
        assert!(!MultibyteContinuation.is_match_at(text, at));
        assert!(
            MultibyteContinuation
                .captures_read_at(&mut locations, text, at)
                .is_none()
        );
    }
}
