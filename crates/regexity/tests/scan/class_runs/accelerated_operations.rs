//! Independent public contracts for accelerated class and ordered-tail searches.

#![allow(
    missing_docs,
    clippy::unwrap_used,
    clippy::too_many_lines,
    reason = "held-out differential test assertions"
)]

use std::panic::{AssertUnwindSafe, catch_unwind};

use regexity::{Regex, regex};
use std::thread;

regex!(AsciiRun, r"[a-f0-9]{32,}", dialect = Rust);
regex!(ComplementRun, r#"[^";]{33,}"#, dialect = Rust);
regex!(UnaryRun, r"x{31,}", dialect = Rust);
regex!(UnicodeRun, r"\p{L}{3,}", dialect = Rust);
regex!(UnicodePair, r"(?:\p{L}+:\p{L}+|\p{L})+", dialect = Rust);
regex!(P20, r#"(?:\w="[^"]*"|\w=\w|\w)+"#, dialect = Rust);
regex!(
    ForcedP20,
    r#"(?:\w="[^"]*"|\w=\w|\w)+"#,
    dialect = Rust,
    force_backend = Nfa
);
regex!(
    ForcedMarkers,
    r"(?:[g-m]~\{[^{}]{2,}\}|[g-m]@'[g-m]+'|[g-m])+",
    dialect = Rust,
    force_backend = Nfa
);
regex!(
    ForcedCaptured,
    r"(?:(?<key>[g-m])~\{(?<value>[^{}]{2,})\}|(?<bare>[g-m]))+",
    dialect = Rust,
    force_backend = Nfa
);
regex!(
    NestedNullable,
    r"((a?)*)",
    dialect = Rust,
    force_backend = Nfa
);
regex!(
    SimpleNullable,
    r"(a?)*",
    dialect = Rust,
    force_backend = Nfa
);
regex!(
    SimpleNullablePlus,
    r"(a?)+",
    dialect = Rust,
    force_backend = Nfa
);
regex!(
    NullableAlternativesPlus,
    r"(a|b|)+",
    dialect = Rust,
    force_backend = Nfa
);
regex!(
    NullableBeforeTail,
    r"((a?)*)b",
    dialect = Rust,
    force_backend = Nfa
);
regex!(
    NullableAlternatives,
    r"((?:(a?)|(b?))*)",
    dialect = Rust,
    force_backend = Nfa
);
regex!(
    NamedNullable,
    r"(?:(?<outer>(?<inner>a)?))*",
    dialect = Rust,
    force_backend = Nfa
);
regex!(
    DifferentMarkers,
    r"(?:[g-m]~\{[^{}]{2,}\}|[g-m]@'[g-m]+'|[g-m])+",
    dialect = Rust
);
regex!(
    NegatedFallback,
    r"(?:[^~; \t\r\n]~\{[^{}]+\}|[^~; \t\r\n])+",
    dialect = Rust
);
regex!(
    CapturedMarkers,
    r"(?:(?<key>[g-m])~\{(?<value>[^{}]{2,})\}|(?<bare>[g-m]))+",
    dialect = Rust
);
regex!(BareFirst, r"(?:[g-m]|[g-m]~\{[^{}]{2,}\})+", dialect = Rust);
regex!(NullableRun, r"(?:[g-m]~ab|[g-m]?)+", dialect = Rust);
regex!(EmptyRun, r"[a-f0-9]*", dialect = Rust);
regex!(LazyRun, r"[a-f0-9]{2,}?", dialect = Rust);
regex!(
    CapturedRun,
    r"(?<run>[a-f0-9]{2,})(?<end>!)?",
    dialect = Rust
);
regex!(
    BoundedTail,
    r"(?<run>\p{L}{2,})~(?<tail>[0-9]{2,4})",
    dialect = Rust
);
regex!(
    NullableTail,
    r"(?<run>\p{L}{2,})~(?<tail>[0-9]*)",
    dialect = Rust
);
regex!(
    LazyTail,
    r"(?<run>\p{L}{2,}?)~(?<tail>[0-9]+?)",
    dialect = Rust
);
regex!(
    ClassTail,
    r"(?<run>[g-m]{2,})~(?<tail>[0-9]{2,})",
    dialect = Rust
);

type Groups = Vec<Option<(usize, usize)>>;

fn parity<R: Regex>(matcher: &R, text: &str) {
    let reference = regex::Regex::new(matcher.as_str())
        .expect("test fixture must compile or produce the expected match");
    let context = (matcher.as_str(), text);
    let expected: Vec<_> = reference
        .find_iter(text)
        .map(|matched| (matched.start(), matched.end()))
        .collect();
    assert_eq!(matcher.is_match(text), !expected.is_empty(), "{context:?}");
    assert_eq!(matcher.count(text), expected.len(), "{context:?}");
    assert_eq!(
        matcher.count_span_bytes(text),
        expected
            .iter()
            .map(|(start, end)| end - start)
            .sum::<usize>(),
        "{context:?}"
    );
    assert_eq!(
        matcher
            .find_iter(text)
            .map(|m| (m.start(), m.end()))
            .collect::<Vec<_>>(),
        expected,
        "{context:?}"
    );
    let expected_captures: Vec<Groups> = reference
        .captures_iter(text)
        .map(|caps| {
            caps.iter()
                .map(|m| m.map(|m| (m.start(), m.end())))
                .collect()
        })
        .collect();
    assert_eq!(
        matcher
            .captures_iter(text)
            .map(|caps| {
                (0..caps.len())
                    .map(|i| caps.get(i).map(|m| (m.start(), m.end())))
                    .collect::<Groups>()
            })
            .collect::<Vec<_>>(),
        expected_captures,
        "{context:?}"
    );
    let mut locations = matcher.capture_locations();
    let starts: Vec<_> = text
        .char_indices()
        .map(|(at, _)| at)
        .chain([text.len()])
        .collect();
    for &at in starts.iter().chain(starts.iter().rev()) {
        let expected_span = reference.find_at(text, at).map(|m| (m.start(), m.end()));
        assert_eq!(
            matcher.find_at(text, at).map(|m| (m.start(), m.end())),
            expected_span,
            "{context:?} at={at}"
        );
        assert_eq!(
            matcher.is_match_at(text, at),
            expected_span.is_some(),
            "{context:?} at={at}"
        );
        let expected_groups = reference.captures_at(text, at).map(|caps| {
            caps.iter()
                .map(|m| m.map(|m| (m.start(), m.end())))
                .collect::<Groups>()
        });
        assert_eq!(
            matcher.captures_at(text, at).map(|caps| {
                (0..caps.len())
                    .map(|i| caps.get(i).map(|m| (m.start(), m.end())))
                    .collect::<Groups>()
            }),
            expected_groups,
            "{context:?} at={at}"
        );
        assert_eq!(
            matcher
                .captures_read_at(&mut locations, text, at)
                .map(|m| (m.start(), m.end())),
            expected_span,
            "{context:?} at={at}"
        );
        if expected_span.is_some() {
            assert_eq!(
                Some(
                    (0..locations.len())
                        .map(|i| locations.get(i))
                        .collect::<Groups>()
                ),
                expected_groups,
                "{context:?} at={at}"
            );
        }
    }
    assert_eq!(
        matcher.replace_all(text, "<${0}|${1}>"),
        reference.replace_all(text, "<${0}|${1}>"),
        "{context:?}"
    );
    assert_eq!(
        matcher.split(text).collect::<Vec<_>>(),
        reference.split(text).collect::<Vec<_>>(),
        "{context:?}"
    );
}

#[test]
fn ascii_and_complement_runs_preserve_vector_boundary_minima() {
    for prefix in [0, 1, 15, 16, 17, 31, 32, 33, 63, 64, 65] {
        for length in [0, 1, 2, 30, 31, 32, 33, 63, 64, 65] {
            let text = format!(
                "{}{};{}",
                ";".repeat(prefix),
                "a".repeat(length),
                "b".repeat(33)
            );
            parity(&AsciiRun, &text);
            parity(&ComplementRun, &text);
            let text = format!("{}{}!xx", "!".repeat(prefix), "x".repeat(length));
            parity(&UnaryRun, &text);
        }
    }
}

macro_rules! minimum_case {
    ($test:ident, $matcher:ident, $pattern:literal, $minimum:literal) => {
        regex!($matcher, $pattern, dialect = Rust, force_backend = Nfa);
        #[test]
        fn $test() {
            for prefix in [0, 1, 15, 16, 17, 31, 32, 33, 63, 64, 65] {
                for length in [$minimum - 1, $minimum, $minimum + 1] {
                    parity(
                        &$matcher,
                        &format!(
                            "{}{}!{}",
                            "!".repeat(prefix),
                            "a".repeat(length),
                            "f".repeat($minimum)
                        ),
                    );
                }
            }
        }
    };
}

minimum_case!(minimum_01, Min01, r"[a-f0-9]{1,}", 1);
minimum_case!(minimum_02, Min02, r"[a-f0-9]{2,}", 2);
minimum_case!(minimum_03, Min03, r"[a-f0-9]{3,}", 3);
minimum_case!(minimum_04, Min04, r"[a-f0-9]{4,}", 4);
minimum_case!(minimum_05, Min05, r"[a-f0-9]{5,}", 5);
minimum_case!(minimum_06, Min06, r"[a-f0-9]{6,}", 6);
minimum_case!(minimum_07, Min07, r"[a-f0-9]{7,}", 7);
minimum_case!(minimum_08, Min08, r"[a-f0-9]{8,}", 8);
minimum_case!(minimum_09, Min09, r"[a-f0-9]{9,}", 9);
minimum_case!(minimum_10, Min10, r"[a-f0-9]{10,}", 10);
minimum_case!(minimum_11, Min11, r"[a-f0-9]{11,}", 11);
minimum_case!(minimum_12, Min12, r"[a-f0-9]{12,}", 12);
minimum_case!(minimum_13, Min13, r"[a-f0-9]{13,}", 13);
minimum_case!(minimum_14, Min14, r"[a-f0-9]{14,}", 14);
minimum_case!(minimum_15, Min15, r"[a-f0-9]{15,}", 15);
minimum_case!(minimum_16, Min16, r"[a-f0-9]{16,}", 16);
minimum_case!(minimum_17, Min17, r"[a-f0-9]{17,}", 17);
minimum_case!(minimum_18, Min18, r"[a-f0-9]{18,}", 18);
minimum_case!(minimum_19, Min19, r"[a-f0-9]{19,}", 19);
minimum_case!(minimum_20, Min20, r"[a-f0-9]{20,}", 20);
minimum_case!(minimum_21, Min21, r"[a-f0-9]{21,}", 21);
minimum_case!(minimum_22, Min22, r"[a-f0-9]{22,}", 22);
minimum_case!(minimum_23, Min23, r"[a-f0-9]{23,}", 23);
minimum_case!(minimum_24, Min24, r"[a-f0-9]{24,}", 24);
minimum_case!(minimum_25, Min25, r"[a-f0-9]{25,}", 25);
minimum_case!(minimum_26, Min26, r"[a-f0-9]{26,}", 26);
minimum_case!(minimum_27, Min27, r"[a-f0-9]{27,}", 27);
minimum_case!(minimum_28, Min28, r"[a-f0-9]{28,}", 28);
minimum_case!(minimum_29, Min29, r"[a-f0-9]{29,}", 29);
minimum_case!(minimum_30, Min30, r"[a-f0-9]{30,}", 30);
minimum_case!(minimum_31, Min31, r"[a-f0-9]{31,}", 31);
minimum_case!(minimum_32, Min32, r"[a-f0-9]{32,}", 32);
minimum_case!(minimum_33, Min33, r"[a-f0-9]{33,}", 33);
minimum_case!(minimum_65, Min65, r"[a-f0-9]{65,}", 65);

#[test]
fn unicode_minima_count_characters_not_encoded_bytes() {
    for text in [
        "",
        "\u{e9}",
        "\u{e9}\u{4e2d}",
        "\u{e9}\u{4e2d}\u{10400}",
        "!\u{e9}\u{4e2d}!\u{10400}ab!",
        "aa\u{301}bbb",
        "a\u{e9}\u{4e2d}!",
    ] {
        parity(&UnicodeRun, text);
    }
    assert!(!UnicodeRun.is_match("\u{e9}\u{4e2d}"));
    assert_eq!(
        UnicodeRun
            .find("\u{e9}\u{4e2d}\u{10400}")
            .expect("test fixture must compile or produce the expected match")
            .len(),
        9
    );
}

#[test]
fn repeated_pairs_allow_only_one_join_in_each_match() {
    for text in [
        "",
        ":",
        "a:b:c",
        "abc:def:ghi",
        "a::b",
        "a:b:",
        ":a:b",
        "\u{e9}:\u{4e2d}:\u{10400}",
        "aa:\u{4e2d}\u{4e2d}:bb",
        "a\u{301}:b",
        "\u{1f642}a:b\u{1f642}c:d",
    ] {
        parity(&UnicodePair, text);
    }
    assert_eq!(
        UnicodePair
            .find_iter("a:b:c")
            .map(|m| m.as_str())
            .collect::<Vec<_>>(),
        ["a:b", "c"]
    );
}

#[test]
fn ordered_tail_recognizer_handles_other_markers_bounds_and_negated_classes() {
    for text in [
        "",
        "!",
        "g",
        "ghijk",
        "g~{}",
        "g~{a}",
        "g~{ab}",
        "g~{abc}",
        "g~{\u{e9}}",
        "g~{\u{e9}\u{4e2d}}",
        "g~{ab}h@'ij'k",
        "g~{open",
        "g~{a{bc}",
        "g@''h",
        "g@'h'i",
        "g~{ab}~{cd}",
        "g~{ab}h~{cd}i",
        "g~{a}h~{bc}",
        ";x~{yz};\u{10400}~{ab}",
    ] {
        parity(&DifferentMarkers, text);
        parity(&NegatedFallback, text);
        parity(&CapturedMarkers, text);
        parity(&BareFirst, text);
        parity(&ForcedMarkers, text);
        parity(&ForcedCaptured, text);
    }
}

#[test]
fn class_start_filters_do_not_cache_a_category_or_utf8_prefix_as_a_character() {
    // U+00D7/U+00F7 reject as letters while U+00D8/U+00F8 share their first byte.
    let rejects = "\u{d7}\u{f7}\u{301}\u{20ac}\u{1f642}7!?";
    for gap in [1, 15, 16, 17, 31, 32, 33, 63, 64, 65] {
        let prefix = rejects.repeat(gap);
        for suffix in [
            "",
            "abc",
            "\u{d8}:\u{f8}",
            "\u{10400}:\u{4e2d}",
            "\u{d8}=\"x\"\u{f8}=a",
            "g~{ab}h",
            "\u{d7}\u{d8}\u{f7}\u{f8}",
        ] {
            let text = format!("{prefix}{suffix}");
            parity(&UnicodePair, &text);
            parity(&P20, &text);
            parity(&ForcedP20, &text);
            parity(&DifferentMarkers, &text);
        }
    }
}

#[test]
fn empty_nullable_lazy_and_capture_paths_keep_priority_and_last_groups() {
    for text in [
        "",
        "!",
        "ab",
        "abc!def",
        "g~ab",
        "g~ag~ab",
        "gg~ab",
        "\u{e9}abc!\u{10400}ff",
        "aab!cc!def",
        "aaa",
    ] {
        parity(&EmptyRun, text);
        parity(&NullableRun, text);
        parity(&LazyRun, text);
        parity(&CapturedRun, text);
    }
}

#[test]
fn tagged_nested_nullable_cycles_preserve_the_last_consuming_capture() {
    for text in ["", "a", "aa", "b", "ab", "aba", "\u{e9}a", "a\u{10400}"] {
        parity(&NestedNullable, text);
    }
}

#[test]
fn tagged_named_optional_cycles_preserve_participating_capture_history() {
    for text in ["", "a", "aa", "b", "ab", "aba", "\u{e9}a", "a\u{10400}"] {
        parity(&NamedNullable, text);
    }
}

#[test]
fn tagged_single_nullable_loop_preserves_initial_and_final_capture_priority() {
    for text in ["", "a", "aa", "b", "ab", "\u{e9}a", "a\u{10400}"] {
        parity(&SimpleNullable, text);
        parity(&SimpleNullablePlus, text);
    }
}

#[test]
fn tagged_nullable_loop_before_required_tail_preserves_capture_priority() {
    for text in ["", "a", "aa", "b", "ab", "aab", "\u{e9}ab", "ab\u{10400}"] {
        parity(&NullableBeforeTail, text);
    }
}

#[test]
fn tagged_nullable_alternatives_preserve_leftmost_capture_priority() {
    for text in ["", "a", "aa", "b", "ab", "aab", "\u{e9}ab", "ab\u{10400}"] {
        parity(&NullableAlternatives, text);
        parity(&NullableAlternativesPlus, text);
    }
}

#[test]
fn captured_class_literal_tails_preserve_bounds_and_sparse_unicode() {
    for text in [
        "",
        "~",
        "gg~12",
        "g~12",
        "gg~1",
        "gg~12345",
        "gg~",
        "\u{e9}~12",
        "\u{e9}\u{4e2d}~12",
        "\u{e9}\u{4e2d}~12345",
        "!\u{d7}\u{e9}\u{4e2d}~12!gh~345!",
        "gg~12gg~345",
    ] {
        parity(&BoundedTail, text);
        parity(&NullableTail, text);
        parity(&LazyTail, text);
        parity(&ClassTail, text);
    }
}

#[test]
fn invalid_character_offsets_panic_and_past_end_offsets_return_none() {
    fn offsets<R: Regex>(matcher: &R) {
        let text = "\u{e9}a=\"\u{10400}\"gg~{ab}";
        for at in 0..text.len() {
            if text.is_char_boundary(at) {
                continue;
            }
            {
                catch_unwind(AssertUnwindSafe(|| matcher.find_at(text, at)))
                    .expect_err("operation must reject the invalid input");
            };
            {
                catch_unwind(AssertUnwindSafe(|| matcher.is_match_at(text, at)))
                    .expect_err("operation must reject the invalid input");
            };
            {
                catch_unwind(AssertUnwindSafe(|| matcher.captures_at(text, at)))
                    .expect_err("operation must reject the invalid input");
            };
            let mut locations = matcher.capture_locations();
            {
                catch_unwind(AssertUnwindSafe(|| {
                    matcher.captures_read_at(&mut locations, text, at)
                }))
                .expect_err("operation must reject the invalid input");
            };
        }
        for at in [text.len() + 1, usize::MAX] {
            assert!(matcher.find_at(text, at).is_none());
            assert!(!matcher.is_match_at(text, at));
            assert!(matcher.captures_at(text, at).is_none());
            let mut locations = matcher.capture_locations();
            assert!(matcher.captures_read_at(&mut locations, text, at).is_none());
        }
    }
    offsets(&AsciiRun);
    offsets(&ComplementRun);
    offsets(&UnicodeRun);
    offsets(&UnicodePair);
    offsets(&P20);
    offsets(&DifferentMarkers);
    offsets(&CapturedMarkers);
}

#[test]
fn nullable_class_run_past_end_offsets_return_none() {
    // Unlike Rust regex, Regexity explicitly documents past-end searches as misses.
    for at in [2, usize::MAX] {
        assert!(
            matches!(catch_unwind(|| EmptyRun.find_at("a", at)), Ok(None)),
            "nullable Find must return None beyond the haystack, at={at}"
        );
        assert!(
            matches!(catch_unwind(|| EmptyRun.is_match_at("a", at)), Ok(false)),
            "nullable IsMatch must return false beyond the haystack, at={at}"
        );
        assert!(
            matches!(catch_unwind(|| EmptyRun.captures_at("a", at)), Ok(None)),
            "nullable Captures must return None beyond the haystack, at={at}"
        );
    }
}

#[test]
fn concurrent_shared_matchers_preserve_initialization_and_per_search_state() {
    thread::scope(|scope| {
        let threads: Vec<_> = (0..8)
            .map(|worker| {
                scope.spawn(move || {
                    for iteration in 0..8 {
                        let text = format!(
                            "{}\u{d8}=\"{}\"\u{f8}=a!",
                            "!".repeat(worker * 17),
                            iteration
                        );
                        parity(&P20, &text);
                        parity(&UnicodePair, &text);
                        parity(&CapturedRun, &text);
                    }
                })
            })
            .collect();
        for thread in threads {
            thread.join().expect("shared matcher worker must not panic");
        }
    });
}
