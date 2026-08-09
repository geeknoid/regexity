//! Independent public capture contracts; shared syntax uses the locked regex 1.13.1 oracle.

#![allow(
    missing_docs,
    clippy::unwrap_used,
    reason = "differential integration test assertions"
)]

use std::panic;
use std::thread;

use regexity::{Regex, regex};

type Groups = Vec<Option<(usize, usize)>>;

macro_rules! span_fixture {
    ($name:ident, $pattern:literal) => {
        regex!(
            $name,
            $pattern,
            dialect = Rust,
            force_operation = CapturesSpan
        );
    };
}

span_fixture!(Eight, r"\A(a)(b)(c)(d)(e)(f)(g)(h)");
span_fixture!(Nested, r"(?P<outer>(a)(?P<middle>(b)(c)))(d)(e)(f)(g)(h)");
span_fixture!(
    EmptySiblings,
    r"()(ab)()((c)(d))([e-f]{2})(\x{e9})(\x{1f980})()"
);
span_fixture!(
    Scalars,
    r"(\x{e9})([\x{3b1}-\x{3b3}]{2})(\x{1f980})(a)(b)(c)(d)(e)"
);
span_fixture!(AsciiContext, r"(?-u:\b)(a)(b)(c)(d)(e)(f)(g)(h)(?-u:\b)");
span_fixture!(Lines, r"(?m)^(a)(b)(c)(d)(e)(f)(g)(h)$");
span_fixture!(Absolute, r"\A()(a)(b)(c)(d)(e)(f)(g)(h)()\z");
span_fixture!(Folded, r"(?i:(k)(s))(a)(b)(c)(d)(e)(f)");
span_fixture!(Repeated, r"(a){2}(b)(c)(d)(e)(f)(g)(h)");
span_fixture!(Greedy, r"(a+)(a?)(b)(c)(d)(e)(f)(g)(h)");
span_fixture!(Lazy, r"(a+?)(a?)(b)(c)(d)(e)(f)(g)(h)");
span_fixture!(SmallEmpty, r"()(a)()((b)(c))(d)(e)");
span_fixture!(ScalarAccent, r"(\x{e9})(a)(b)(c)(d)(e)(f)(g)");
span_fixture!(ScalarCrab, r"(\x{1f980})(a)(b)(c)(d)(e)(f)(g)");
span_fixture!(SmallFold, r"(?i:(k))(a)(b)(c)");
span_fixture!(Bounded, r"(a{1,2})(b)(c)(d)");
span_fixture!(FixedClassLoop, r"([a-c]{2})(d)(e)(f)(g)(h)(i)(j)");
span_fixture!(
    FixedUnicodeClass,
    r"([\x{3b1}-\x{3b3}])(a)(b)(c)(d)(e)(f)(g)"
);
span_fixture!(FixedUnicodeLoop, r"([\x{3b1}-\x{3b3}]{2})(a)(b)(c)(d)");
regex!(
    Alternatives,
    r"((ab)|(a))(c?)(d?)(e?)(f?)(g?)(h?)",
    dialect = Rust,
    force_backend = OnePass
);
regex!(
    UnicodeContext,
    r"\b(a)(b)(c)(d)(e)(f)(g)(h)\b",
    dialect = Rust,
    force_backend = OnePass
);
regex!(LookAhead, r"(?=(a))(a)(b)", dialect = Pcre);
regex!(LookBehind, r"(?<=(a))(b)(c)", dialect = Pcre);
regex!(Atomic, r"(?>(a|ab))(c)", dialect = Pcre);
regex!(Reset, r"(a)\K(b)(c)", dialect = Pcre);

fn groups(captures: &regexity::Captures<'_, str>) -> Groups {
    (0..captures.len())
        .map(|group| captures.get(group).map(|m| (m.start(), m.end())))
        .collect()
}

fn oracle_groups(captures: &regex::Captures<'_>) -> Groups {
    captures
        .iter()
        .map(|m| m.map(|m| (m.start(), m.end())))
        .collect()
}

fn parity<R: Regex>(matcher: &R, text: &str) {
    let oracle = regex::Regex::new(matcher.as_str())
        .expect("test fixture must compile or produce the expected match");
    let context = (matcher.as_str(), text);
    assert_eq!(matcher.is_match(text), oracle.is_match(text), "{context:?}");
    let spans: Vec<_> = oracle.find_iter(text).map(|m| m.range()).collect();
    assert_eq!(
        matcher
            .find_iter(text)
            .map(|m| m.range())
            .collect::<Vec<_>>(),
        spans,
        "{context:?}"
    );
    assert_eq!(matcher.count(text), spans.len(), "{context:?}");
    assert_eq!(
        matcher.count_span_bytes(text),
        spans.iter().map(std::ops::Range::len).sum::<usize>(),
        "{context:?}"
    );
    assert_eq!(
        matcher.capture_names().collect::<Vec<_>>(),
        oracle.capture_names().collect::<Vec<_>>(),
        "{context:?}"
    );
    assert_eq!(
        matcher
            .captures_iter(text)
            .map(|c| groups(&c))
            .collect::<Vec<_>>(),
        oracle
            .captures_iter(text)
            .map(|c| oracle_groups(&c))
            .collect::<Vec<_>>(),
        "{context:?}"
    );
    let offsets: Vec<_> = text
        .char_indices()
        .map(|(at, _)| at)
        .chain([text.len(), text.len() + 1])
        .collect();
    let mut locations = matcher.capture_locations();
    for &at in offsets.iter().chain(offsets.iter().rev()) {
        let expected = oracle.captures_at(text, at);
        let expected_span = oracle.find_at(text, at).map(|m| m.range());
        assert_eq!(
            matcher.find_at(text, at).map(|m| m.range()),
            expected_span,
            "{context:?} from {at}"
        );
        assert_eq!(
            matcher.is_match_at(text, at),
            oracle.is_match_at(text, at),
            "{context:?} from {at}"
        );
        assert_eq!(
            matcher.captures_at(text, at).as_ref().map(groups),
            expected.as_ref().map(oracle_groups),
            "{context:?} from {at}"
        );
        assert_eq!(
            matcher
                .captures_read_at(&mut locations, text, at)
                .map(|m| m.range()),
            expected_span,
            "{context:?} from {at}"
        );
        // CaptureLocations documents the last successful read, not failure clearing.
        if let Some(expected) = expected {
            assert_eq!(
                (0..locations.len())
                    .map(|i| locations.get(i))
                    .collect::<Groups>(),
                oracle_groups(&expected),
                "{context:?} from {at}"
            );
            assert_eq!(
                locations.participating_len(),
                expected.iter().flatten().count()
            );
        }
    }
}

#[test]
fn nested_named_capture_layout_is_not_traversal_order() {
    for text in [
        "",
        "abcdefgh",
        "xabcdefgh",
        "abcdefghabcdefgh",
        "abcdefg",
        "xbcdefgh",
    ] {
        parity(&Nested, text);
    }
    let captures = Nested
        .captures("xabcdefgh")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        captures
            .name("outer")
            .expect("test fixture must compile or produce the expected match")
            .range(),
        1..4
    );
    assert_eq!(
        captures
            .name("middle")
            .expect("test fixture must compile or produce the expected match")
            .range(),
        2..4
    );
}

#[test]
fn empty_and_sibling_groups_publish_byte_offsets() {
    for text in [
        "",
        "abcdee\u{e9}\u{1f980}",
        "xabcdee\u{e9}\u{1f980}!",
        "abcdee\u{e9}\u{1f980}abcdf f",
        "abcde\u{e9}\u{1f980}",
    ] {
        parity(&EmptySiblings, text);
    }
    let captures = EmptySiblings
        .captures("abcdee\u{e9}\u{1f980}")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        captures
            .get(1)
            .expect("test fixture must compile or produce the expected match")
            .range(),
        0..0
    );
    assert_eq!(
        captures
            .get(3)
            .expect("test fixture must compile or produce the expected match")
            .range(),
        2..2
    );
    assert_eq!(
        captures
            .get(10)
            .expect("test fixture must compile or produce the expected match")
            .range(),
        12..12
    );
}

#[test]
fn unicode_scalar_width_is_not_utf8_byte_width() {
    for text in [
        "",
        "\u{e9}\u{3b1}\u{3b3}\u{1f980}abcde",
        "\u{1f980}\u{e9}\u{3b2}\u{3b2}\u{1f980}abcde!",
        "\u{e9}\u{3b1}\u{1f980}abcde",
        "\u{e9}\u{3b1}\u{3b3}xabcde",
    ] {
        parity(&Scalars, text);
    }
}

#[test]
fn admitted_empty_layout_publishes_distinct_zero_width_groups() {
    for text in ["", "abcde", "xabcde!", "abcdeabcde", "abcd", "abxde"] {
        parity(&SmallEmpty, text);
    }
    assert_eq!(
        groups(
            &SmallEmpty
                .captures("xabcde")
                .expect("test fixture must compile or produce the expected match")
        ),
        vec![
            Some((1, 6)),
            Some((1, 1)),
            Some((1, 2)),
            Some((2, 2)),
            Some((2, 4)),
            Some((2, 3)),
            Some((3, 4)),
            Some((4, 5)),
            Some((5, 6)),
        ]
    );
}

#[test]
fn admitted_unicode_layouts_publish_two_and_four_byte_scalar_captures() {
    for text in [
        "",
        "\u{e9}abcdefg",
        "\u{1f980}abcdefg",
        "x\u{e9}abcdefg!\u{1f980}abcdefg",
        "\u{e9}abcdef",
        "\u{1f980}abcxefg",
    ] {
        parity(&ScalarAccent, text);
        parity(&ScalarCrab, text);
    }
    assert_eq!(
        ScalarAccent
            .captures("\u{e9}abcdefg")
            .expect("test fixture must compile or produce the expected match")
            .get(1)
            .expect("test fixture must compile or produce the expected match")
            .range(),
        0..2
    );
    assert_eq!(
        ScalarCrab
            .captures("\u{1f980}abcdefg")
            .expect("test fixture must compile or produce the expected match")
            .get(1)
            .expect("test fixture must compile or produce the expected match")
            .range(),
        0..4
    );
}

#[test]
fn admitted_variable_width_layouts_use_tagged_capture_confirmation() {
    for text in [
        "",
        "kabc",
        "Kabc",
        "\u{212a}abc",
        "!\u{212a}abc kabc",
        "abcd",
        "aabcd",
        "aaabcd",
        "abxd",
    ] {
        parity(&SmallFold, text);
        parity(&Bounded, text);
    }
}

#[test]
fn fixed_class_loops_publish_the_full_captured_leaf() {
    for first in ["aa", "ab", "ac", "ba", "bb", "bc", "ca", "cb", "cc"] {
        for prefix in ["", "!", "\u{e9}"] {
            parity(&FixedClassLoop, &format!("{prefix}{first}defghij!"));
        }
    }
    for text in ["", "adefghij", "abcd efghij", "aadexghij", "aadefghi"] {
        parity(&FixedClassLoop, text);
    }
    assert_eq!(
        FixedClassLoop
            .captures("xabdefghij")
            .expect("test fixture must compile or produce the expected match")
            .get(1)
            .expect("test fixture must compile or produce the expected match")
            .range(),
        1..3
    );
}

#[test]
fn fixed_width_unicode_classes_keep_scalar_capture_boundaries() {
    for scalar in ["\u{3b1}", "\u{3b2}", "\u{3b3}", "\u{3b4}", "a", "\u{1f980}"] {
        for prefix in ["", "!", "\u{e9}"] {
            parity(&FixedUnicodeClass, &format!("{prefix}{scalar}abcdefg!"));
        }
    }
}

#[test]
fn fixed_unicode_class_loop_captures_both_scalars_in_byte_coordinates() {
    for first in ["\u{3b1}", "\u{3b2}", "\u{3b3}", "\u{3b4}"] {
        for second in ["\u{3b1}", "\u{3b2}", "\u{3b3}", "a"] {
            parity(&FixedUnicodeLoop, &format!("!{first}{second}abcd!"));
        }
    }
    assert_eq!(
        FixedUnicodeLoop
            .captures("!\u{3b1}\u{3b3}abcd")
            .expect("test fixture must compile or produce the expected match")
            .get(1)
            .expect("test fixture must compile or produce the expected match")
            .range(),
        1..5
    );
}

#[test]
fn ascii_boundaries_keep_the_original_haystack_context() {
    for text in [
        "abcdefgh",
        "xabcdefgh",
        "abcdefghx",
        "!abcdefgh!",
        "\u{e9}abcdefgh\u{e9}",
        "abcdefgh abcdefgh",
    ] {
        parity(&AsciiContext, text);
    }
}

#[test]
fn unicode_boundaries_do_not_treat_a_search_offset_as_start_of_text() {
    for text in [
        "\u{e9}abcdefgh",
        "abcdefgh\u{3b1}",
        "\u{1f980}abcdefgh!",
        "!abcdefgh!",
    ] {
        parity(&UnicodeContext, text);
    }
}

#[test]
fn line_anchors_verify_both_sides_before_publishing_captures() {
    for text in [
        "",
        "abcdefgh",
        "xabcdefgh\nabcdefgh\nabcdefghx",
        "\nabcdefgh\nabcdefgh\n",
        "abcdefgh\r\n",
        "\u{e9}\nabcdefgh\n",
    ] {
        parity(&Lines, text);
    }
}

#[test]
fn absolute_anchors_do_not_move_with_nonzero_search_offsets() {
    for text in [
        "",
        "abcdefgh",
        "abcdefgh\n",
        "xabcdefgh",
        "abcdefghabcdefgh",
    ] {
        parity(&Absolute, text);
        parity(&Eight, text);
    }
}

#[test]
fn casefold_orbits_with_variable_utf8_width_preserve_capture_ends() {
    for first in ["k", "K", "\u{212a}"] {
        for second in ["s", "S", "\u{17f}"] {
            for prefix in ["", "!", "\u{1f980}"] {
                parity(&Folded, &format!("{prefix}{first}{second}abcdef!"));
            }
        }
    }
    for text in ["", "ksabcde", "xsabcdef", "ksabcdefksabcdef"] {
        parity(&Folded, text);
    }
}

#[test]
fn repeated_capture_publishes_the_last_iteration_not_the_whole_repeat() {
    for text in ["", "aabcdefgh", "aaabcdefgh", "xaabcdefgh", "aabcdefg"] {
        parity(&Repeated, text);
    }
    assert_eq!(
        Repeated
            .captures("aabcdefgh")
            .expect("test fixture must compile or produce the expected match")
            .get(1)
            .expect("test fixture must compile or produce the expected match")
            .range(),
        1..2
    );
}

#[test]
fn greedy_and_lazy_tagged_fallbacks_keep_priority() {
    for text in [
        "",
        "abcdefgh",
        "aaaabcdefgh",
        "xaaaabcdefgh aaaabcdefgh",
        "aaaa",
    ] {
        parity(&Greedy, text);
        parity(&Lazy, text);
    }
    assert_eq!(
        Greedy
            .captures("aaaabcdefgh")
            .expect("test fixture must compile or produce the expected match")
            .get(1)
            .expect("test fixture must compile or produce the expected match")
            .range(),
        0..4
    );
    assert_eq!(
        Lazy.captures("aaaabcdefgh")
            .expect("test fixture must compile or produce the expected match")
            .get(1)
            .expect("test fixture must compile or produce the expected match")
            .range(),
        0..3
    );
}

#[test]
fn alternative_capture_histories_clear_unmatched_slots_on_reuse() {
    let oracle = regex::Regex::new(Alternatives.as_str())
        .expect("test fixture must compile or produce the expected match");
    let mut locations = Alternatives.capture_locations();
    for text in [
        "abcdefgh", "acdefgh", "miss", "a", "", "ab", "a", "abcdefgh",
    ] {
        parity(&Alternatives, text);
        let expected = oracle.captures(text);
        let actual = Alternatives.captures_read(&mut locations, text);
        assert_eq!(actual.is_some(), expected.is_some());
        if let Some(expected) = expected {
            assert_eq!(
                (0..locations.len())
                    .map(|i| locations.get(i))
                    .collect::<Groups>(),
                oracle_groups(&expected)
            );
        }
    }
}

#[test]
fn anchored_mandatory_byte_guard_cannot_search_a_later_candidate() {
    for len in [0, 7, 8, 15, 16, 31, 32, 63, 64, 257, 4096] {
        for text in [
            "x".repeat(len),
            format!("abcdefgh{}", "x".repeat(len)),
            format!("{}abcdefgh", "x".repeat(len)),
            "abcdefgh".repeat(len / 8),
        ] {
            parity(&Eight, &text);
        }
    }
}

#[test]
fn every_interior_utf8_offset_is_rejected_by_all_public_start_apis() {
    let text = "\u{1f980}\u{e9}\u{3b1}\u{3b3}\u{1f980}abcde";
    for at in (0..text.len()).filter(|&at| !text.is_char_boundary(at)) {
        panic::catch_unwind(|| Scalars.find_at(text, at))
            .expect_err("find_at rejects an interior UTF-8 offset");
        panic::catch_unwind(|| Scalars.is_match_at(text, at))
            .expect_err("is_match_at rejects an interior UTF-8 offset");
        panic::catch_unwind(|| Scalars.captures_at(text, at))
            .expect_err("captures_at rejects an interior UTF-8 offset");
        panic::catch_unwind(|| {
            let mut locations = Scalars.capture_locations();
            Scalars.captures_read_at(&mut locations, text, at)
        })
        .expect_err("captures_read_at rejects an interior UTF-8 offset");
    }
}

#[test]
fn maximum_start_is_a_miss_without_arithmetic_overflow() {
    // regex 1.13.1 rejects this offset as an invalid span; regexity promises a miss.
    let text = "\u{e9}\u{3b1}\u{3b3}\u{1f980}abcde";
    let mut locations = Scalars.capture_locations();
    assert!(Scalars.find_at(text, usize::MAX).is_none());
    assert!(!Scalars.is_match_at(text, usize::MAX));
    assert!(Scalars.captures_at(text, usize::MAX).is_none());
    assert!(
        Scalars
            .captures_read_at(&mut locations, text, usize::MAX)
            .is_none()
    );
}

#[test]
fn immutable_matchers_and_thread_local_capture_buffers_are_independent() {
    thread::scope(|scope| {
        for worker in 0..8 {
            scope.spawn(move || {
                for turn in 0..16 {
                    parity(&Nested, &format!("{}abcdefgh!", "x".repeat(worker + turn)));
                    parity(&Folded, "\u{212a}\u{17f}abcdef ksabcdef");
                    parity(&EmptySiblings, "abcdee\u{e9}\u{1f980}");
                }
            });
        }
    });
}

#[test]
fn pcre_lookaround_context_captures_are_not_fixed_relative_to_group_zero() {
    // Rust regex intentionally has no lookaround; these expectations use PCRE semantics.
    assert_eq!(
        groups(
            &LookAhead
                .captures("xab")
                .expect("test fixture must compile or produce the expected match")
        ),
        vec![Some((1, 3)), Some((1, 2)), Some((1, 2)), Some((2, 3))]
    );
    assert_eq!(
        groups(
            &LookBehind
                .captures("xabc")
                .expect("test fixture must compile or produce the expected match")
        ),
        vec![Some((2, 4)), Some((1, 2)), Some((2, 3)), Some((3, 4))]
    );
    assert!(LookAhead.captures("ac").is_none());
    assert!(LookBehind.captures("xbc").is_none());
}

#[test]
fn pcre_atomic_priority_and_reset_start_remain_observable() {
    assert!(Atomic.captures("abc").is_none());
    assert_eq!(
        groups(
            &Atomic
                .captures("xac")
                .expect("test fixture must compile or produce the expected match")
        ),
        vec![Some((1, 3)), Some((1, 2)), Some((2, 3))]
    );
    assert_eq!(
        groups(
            &Reset
                .captures("xabc")
                .expect("test fixture must compile or produce the expected match")
        ),
        vec![Some((2, 4)), Some((1, 2)), Some((2, 3)), Some((3, 4))]
    );
    assert!(Reset.captures("xbc").is_none());
}
