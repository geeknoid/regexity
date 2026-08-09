//! Public-operation witnesses for compiler route selection.

use std::any::type_name_of_val;
use std::vec::Vec;

use regexity::Regex;

regexity::regex!(Priority, r"(a|ab)");
regexity::regex!(Nullable, r"((a?)*)((b?)*)c");
regexity::regex!(WildcardChain, r"(.*a.*b)");
regexity::regex!(WildcardClass, r"(.*[ab].*c)");
regexity::regex!(BoundedRepeat, r"(a(b){1,3}c?z)");
regexity::regex!(BoundedOnePass, r"(a(b){1,3}c?z)", force_backend = OnePass);
regexity::regex!(SoftEnd, r"([ab]+)(b?)\Z", dialect = Pcre);

fn assert_oracle(matcher: &impl Regex, pattern: &str, haystacks: &[&str]) {
    let reference = ::regex::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match");
    let route = type_name_of_val(matcher);
    for &haystack in haystacks {
        assert_eq!(
            matcher.count(haystack),
            reference.find_iter(haystack).count(),
            "{route} {pattern:?} {haystack:?}"
        );
        assert_eq!(
            matcher
                .find_iter(haystack)
                .map(|matched| (matched.start(), matched.end()))
                .collect::<Vec<_>>(),
            reference
                .find_iter(haystack)
                .map(|matched| (matched.start(), matched.end()))
                .collect::<Vec<_>>(),
            "{route} {pattern:?} {haystack:?}"
        );
        for from in (0..=haystack.len()).filter(|&from| haystack.is_char_boundary(from)) {
            assert_eq!(
                matcher
                    .find_at(haystack, from)
                    .map(|matched| (matched.start(), matched.end())),
                reference
                    .find_at(haystack, from)
                    .map(|matched| (matched.start(), matched.end())),
                "{route} {pattern:?} {haystack:?} from={from}"
            );
            assert_eq!(
                matcher.is_match_at(haystack, from),
                reference.is_match_at(haystack, from),
                "{route} {pattern:?} {haystack:?} from={from}"
            );
            assert_eq!(
                matcher.captures_at(haystack, from).map(|captures| {
                    captures
                        .iter()
                        .map(|matched| matched.map(|matched| (matched.start(), matched.end())))
                        .collect::<Vec<_>>()
                }),
                reference.captures_at(haystack, from).map(|captures| {
                    captures
                        .iter()
                        .map(|matched| matched.map(|matched| (matched.start(), matched.end())))
                        .collect::<Vec<_>>()
                }),
                "{route} {pattern:?} {haystack:?} from={from}"
            );
        }
    }
}

#[test]
fn hybrid_counts_preserve_priority_unicode_quits_and_nullable_advancement() {
    regexity::regex!(
        ShortFirst,
        r"(?i)\b((?:pre\.)?[AB]map|[AB]map\s{1,2}flag|(?:un)?flag|t[uv]ne)\b",
        dialect = Rust
    );
    regexity::regex!(
        LongFirst,
        r"(?i)\b([AB]map\s{1,2}flag|(?:pre\.)?[AB]map|(?:un)?flag|t[uv]ne)\b",
        dialect = Rust
    );
    regexity::regex!(
        FoldedUnicode,
        r"(?i)\b((?:pre\.)?[KS]map|[KS]map\s{1,2}flag|(?:un)?flag|t[uv]ne)\b",
        dialect = Rust
    );
    regexity::regex!(
        NullableHybrid,
        r"(?i)\b((?:pre\.)?[AB]map|[AB]map\s{1,2}flag|(?:un)?flag|t[uv]ne)?\b",
        dialect = Rust
    );
    let haystacks = [
        "",
        "!",
        "amap flag",
        "amap flag amap flag",
        "pre.amap flag tune unflag",
        "tune flag turn",
        "\u{e9}amap flag",
        "amap\u{e9} flag",
        "amap\u{301} flag",
        "amap\u{1f600}flag",
        "\u{1f600}amap flag",
        "amap\u{2003}flag",
        "\u{212a}map flag",
        "\u{17f}map flag",
        "amap flag ; \u{212a}map flag ; pre.\u{17f}map",
        "tune ; \u{e9}amap ; unflag ; \u{1f600}amap flag",
    ];
    assert_oracle(&ShortFirst, ShortFirst.as_str(), &haystacks);
    assert_oracle(&LongFirst, LongFirst.as_str(), &haystacks);
    assert_oracle(&FoldedUnicode, FoldedUnicode.as_str(), &haystacks);
    assert_oracle(&NullableHybrid, NullableHybrid.as_str(), &haystacks);
}

#[test]
fn priority_and_nullable_repetitions_preserve_public_operations() {
    let haystacks = ["", "a", "ab", "abc", "aaabbc", "acbc", "xxc", "\u{e9}abc"];
    assert_oracle(&Priority, r"(a|ab)", &haystacks);
    assert_oracle(&Nullable, r"((a?)*)((b?)*)c", &haystacks);
}

#[test]
fn nullable_rust_cps_preserves_consuming_and_initial_empty_captures() {
    regexity::regex!(Cps, r"((a?)*)((b?)*)c", dialect = Rust, force_backend = Cps);
    let haystacks = [
        "",
        "c",
        "ac",
        "bc",
        "abc",
        "aaabbc",
        "acbc",
        "ab",
        "cc",
        "\u{e9}abc\u{1f600}c",
    ];
    assert_oracle(&Cps, r"((a?)*)((b?)*)c", &haystacks);
}

#[test]
fn nullable_rust_pike_preserves_consuming_and_initial_empty_captures() {
    regexity::regex!(
        Pike,
        r"((a?)*)((b?)*)c",
        dialect = Rust,
        force_backend = Nfa
    );
    let haystacks = [
        "",
        "c",
        "ac",
        "bc",
        "abc",
        "aaabbc",
        "acbc",
        "ab",
        "cc",
        "\u{e9}abc\u{1f600}c",
    ];
    assert_oracle(&Pike, r"((a?)*)((b?)*)c", &haystacks);
}

macro_rules! nullable_loop_cases {
    ($name:ident, $pattern:literal) => {
        mod $name {
            use super::*;

            regexity::regex!(Automatic, $pattern, dialect = Rust);
            regexity::regex!(Forced, $pattern, dialect = Rust, force_backend = Cps);
            const HAYSTACKS: &[&str] = &[
                "",
                "b",
                "ab",
                "aaab",
                "aababb",
                "ac",
                "aac",
                "aaac",
                "a",
                "\u{e9}ab\u{1f600}b",
            ];
            #[test]
            fn automatic_preserves_capture_priority() {
                assert_oracle(&Automatic, $pattern, HAYSTACKS);
            }
            #[test]
            fn forced_cps_preserves_capture_priority() {
                assert_oracle(&Forced, $pattern, HAYSTACKS);
            }
        }
    };
}

nullable_loop_cases!(nullable_plus, r"((a?)+)b");
nullable_loop_cases!(nullable_minimum_two, r"((a?){2,})b");
nullable_loop_cases!(nullable_lazy, r"((a?)*?)b");
nullable_loop_cases!(nullable_nested_outer, r"(((a?)*)*)b");
nullable_loop_cases!(nullable_backtracking, r"((a?)*)(a)c");

macro_rules! finite_nullable_cases {
    ($name:ident, $pattern:literal) => {
        mod $name {
            use super::*;

            regexity::regex!(Automatic, $pattern, dialect = Rust);
            regexity::regex!(Cps, $pattern, dialect = Rust, force_backend = Cps);
            regexity::regex!(Nfa, $pattern, dialect = Rust, force_backend = Nfa);

            const HAYSTACKS: &[&str] = &[
                "",
                "b",
                "ab",
                "aab",
                "aaab",
                "aaaab",
                "aaaaab",
                "a",
                "aa",
                "ac",
                "abaabb",
                "\u{e9}ab\u{1f600}b",
            ];

            #[test]
            fn automatic_preserves_finite_empty_iterations() {
                assert_oracle(&Automatic, $pattern, HAYSTACKS);
            }

            #[test]
            fn forced_cps_preserves_finite_empty_iterations() {
                assert_oracle(&Cps, $pattern, HAYSTACKS);
            }

            #[test]
            fn forced_nfa_preserves_finite_empty_iterations() {
                assert_oracle(&Nfa, $pattern, HAYSTACKS);
            }
        }
    };
}

// Finite repeats may retain a final empty capture after a consuming iteration.
finite_nullable_cases!(finite_nullable_one_to_two, r"(a?){1,2}b");
finite_nullable_cases!(finite_nullable_zero_to_two, r"(a?){0,2}b");
finite_nullable_cases!(finite_nullable_nested, r"((a?){1,2}){1,2}b");
finite_nullable_cases!(finite_nullable_mandatory_empty, r"(a?){2,3}b");
finite_nullable_cases!(finite_nullable_adjacent, r"(a?){1,2}(a?){1,2}b");

macro_rules! finite_pcre_cases {
    ($name:ident, $pattern:literal, $cases:expr) => {
        mod $name {
            use super::*;

            regexity::regex!(Automatic, $pattern, dialect = Pcre);
            regexity::regex!(Cps, $pattern, dialect = Pcre, force_backend = Cps);

            fn check(matcher: &impl Regex) {
                // Each row explicitly specifies (offset, final capture start, end).
                for (haystack, start, end, captures_by_offset) in $cases {
                    assert_eq!(matcher.count(haystack), 1, "{haystack:?}");
                    assert_eq!(
                        matcher
                            .find_iter(haystack)
                            .map(|matched| (matched.start(), matched.end()))
                            .collect::<Vec<_>>(),
                        vec![(start, end)],
                        "{haystack:?}"
                    );
                    for from in (0..=haystack.len()).filter(|&from| haystack.is_char_boundary(from))
                    {
                        let expected = captures_by_offset.iter().find_map(
                            |&(offset, capture_start, capture_end)| {
                                (offset == from).then_some(vec![
                                    Some((start.max(from), end)),
                                    Some((capture_start, capture_end)),
                                ])
                            },
                        );
                        assert_eq!(
                            matcher.is_match_at(haystack, from),
                            expected.is_some(),
                            "{haystack:?} from={from}"
                        );
                        assert_eq!(
                            matcher
                                .find_at(haystack, from)
                                .map(|matched| (matched.start(), matched.end())),
                            expected.as_ref().map(|captures| captures[0]
                                .expect("test fixture must compile or produce the expected match")),
                            "{haystack:?} from={from}"
                        );
                        assert_eq!(
                            matcher.captures_at(haystack, from).map(|captures| captures
                                .iter()
                                .map(|matched| matched
                                    .map(|matched| (matched.start(), matched.end())))
                                .collect::<Vec<_>>()),
                            expected,
                            "{haystack:?} from={from}"
                        );
                    }
                }
                for haystack in ["", "a", "aa", "ac", "\u{e9}\u{1f600}"] {
                    assert_eq!(matcher.count(haystack), 0, "{haystack:?}");
                    assert!(matcher.find_iter(haystack).next().is_none());
                    for from in (0..=haystack.len()).filter(|&from| haystack.is_char_boundary(from))
                    {
                        assert!(!matcher.is_match_at(haystack, from));
                        assert!(matcher.find_at(haystack, from).is_none());
                        assert!(matcher.captures_at(haystack, from).is_none());
                    }
                }
            }

            #[test]
            fn automatic_retains_explicit_finite_captures() {
                check(&Automatic);
            }

            #[test]
            fn forced_cps_retains_explicit_finite_captures() {
                check(&Cps);
            }
        }
    };
}

macro_rules! finite_pcre_maximum_two {
    ($name:ident, $pattern:literal) => {
        finite_pcre_cases!(
            $name,
            $pattern,
            [
                ("b", 0, 1, &[(0, 0, 0)][..]),
                ("ab", 0, 2, &[(0, 1, 1), (1, 1, 1)][..]),
                ("aab", 0, 3, &[(0, 1, 2), (1, 2, 2), (2, 2, 2)][..]),
                (
                    "aaab",
                    1,
                    4,
                    &[(0, 2, 3), (1, 2, 3), (2, 3, 3), (3, 3, 3)][..]
                ),
                ("\u{e9}ab", 2, 4, &[(0, 3, 3), (2, 3, 3), (3, 3, 3)][..]),
            ]
        );
    };
}

finite_pcre_maximum_two!(finite_pcre_one_to_two, r"(a?){1,2}b");
finite_pcre_maximum_two!(finite_pcre_zero_to_two, r"(a?){0,2}b");
finite_pcre_cases!(
    finite_pcre_mandatory_empty,
    r"(a?){2,3}b",
    [
        ("b", 0, 1, &[(0, 0, 0)][..]),
        ("ab", 0, 2, &[(0, 1, 1), (1, 1, 1)][..]),
        ("aab", 0, 3, &[(0, 2, 2), (1, 2, 2), (2, 2, 2)][..]),
        (
            "aaab",
            0,
            4,
            &[(0, 2, 3), (1, 3, 3), (2, 3, 3), (3, 3, 3)][..]
        ),
        ("\u{e9}ab", 2, 4, &[(0, 3, 3), (2, 3, 3), (3, 3, 3)][..]),
    ]
);

#[test]
fn nullable_pcre_routes_retain_final_empty_captures() {
    regexity::regex!(Automatic, r"((a?)*)((b?)*)c", dialect = Pcre);
    regexity::regex!(
        Forced,
        r"((a?)*)((b?)*)c",
        dialect = Pcre,
        force_backend = Cps
    );

    fn check(matcher: &impl Regex) {
        for (haystack, start, a_end, b_end) in [
            ("c", 0, 0, 0),
            ("ac", 0, 1, 1),
            ("bc", 0, 0, 1),
            ("abc", 0, 1, 2),
            ("aaabbc", 0, 3, 5),
            ("\u{e9}abc", 2, 3, 4),
        ] {
            let end = b_end + 1;
            let expected = vec![
                Some((start, end)),
                Some((start, a_end)),
                Some((a_end, a_end)),
                Some((a_end, b_end)),
                Some((b_end, b_end)),
            ];
            assert_eq!(matcher.count(haystack), 1, "{haystack:?}");
            assert_eq!(
                matcher
                    .find_iter(haystack)
                    .map(|m| (m.start(), m.end()))
                    .collect::<Vec<_>>(),
                vec![(start, end)],
                "{haystack:?}"
            );
            for from in (0..=haystack.len()).filter(|&from| haystack.is_char_boundary(from)) {
                // Starting after the first 'a' or 'b' still permits a suffix match.
                let match_start = from.max(start);
                let present = match_start < end;
                assert_eq!(
                    matcher.is_match_at(haystack, from),
                    present,
                    "{haystack:?} {from}"
                );
                assert_eq!(
                    matcher
                        .find_at(haystack, from)
                        .map(|m| (m.start(), m.end())),
                    present.then_some((match_start, end)),
                    "{haystack:?} {from}"
                );
                let mut suffix = expected.clone();
                suffix[0] = Some((match_start, end));
                suffix[1] = Some((match_start, a_end.max(match_start)));
                suffix[2] = Some((a_end.max(match_start), a_end.max(match_start)));
                suffix[3] = Some((a_end.max(match_start), b_end));
                assert_eq!(
                    matcher.captures_at(haystack, from).map(|captures| captures
                        .iter()
                        .map(|m| m.map(|m| (m.start(), m.end())))
                        .collect::<Vec<_>>()),
                    present.then_some(suffix),
                    "{haystack:?} {from}"
                );
            }
        }
        for haystack in ["", "a", "ab", "\u{e9}"] {
            assert!(!matcher.is_match(haystack));
            assert_eq!(matcher.count(haystack), 0);
            assert!(matcher.find(haystack).is_none());
            assert!(matcher.captures(haystack).is_none());
        }
    }
    check(&Automatic);
    check(&Forced);
}

#[test]
fn single_character_fold_scanners_preserve_unicode_and_byte_membership() {
    regexity::regex!(Kelvin, r"(?i:[Kk])", dialect = Rust);
    regexity::regex!(KelvinCps, r"(?i:[Kk])", dialect = Rust, force_backend = Cps);
    regexity::regex!(LongS, r"(?i:[Ss])", dialect = Rust);
    regexity::regex!(LongSCps, r"(?i:[Ss])", dialect = Rust, force_backend = Cps);
    let haystacks = [
        "",
        "ASCII",
        "KkSs",
        "\u{212a}\u{17f}",
        "\u{212b}\u{2129}\u{17e}\u{180}",
        "\u{e9}\u{1f600}k\u{212a}xS\u{17f}",
        "\u{212a}tail\u{17f}\n\u{212b}K",
    ];
    assert_oracle(&Kelvin, r"(?i:[Kk])", &haystacks);
    assert_oracle(&KelvinCps, r"(?i:[Kk])", &haystacks);
    assert_oracle(&LongS, r"(?i:[Ss])", &haystacks);
    assert_oracle(&LongSCps, r"(?i:[Ss])", &haystacks);

    regexity::regex!(ByteKelvin, r"(?i-u:[Kk])", bytes, dialect = Rust);
    regexity::regex!(ByteLongS, r"(?i-u:[Ss])", bytes, dialect = Rust);
    fn bytes(matcher: &impl Regex<[u8]>, pattern: &str, haystacks: &[&str]) {
        let reference = ::regex::bytes::Regex::new(pattern)
            .expect("test fixture must compile or produce the expected match");
        for haystack in haystacks {
            let haystack = haystack.as_bytes();
            assert_eq!(
                matcher.count(haystack),
                reference.find_iter(haystack).count()
            );
            assert_eq!(
                matcher
                    .find_iter(haystack)
                    .map(|m| m.range())
                    .collect::<Vec<_>>(),
                reference
                    .find_iter(haystack)
                    .map(|m| m.range())
                    .collect::<Vec<_>>()
            );
            for from in 0..=haystack.len() {
                assert_eq!(
                    matcher.is_match_at(haystack, from),
                    reference.is_match_at(haystack, from)
                );
                assert_eq!(
                    matcher.find_at(haystack, from).map(|m| m.range()),
                    reference.find_at(haystack, from).map(|m| m.range())
                );
            }
        }
    }
    bytes(&ByteKelvin, r"(?i-u:[Kk])", &haystacks);
    bytes(&ByteLongS, r"(?i-u:[Ss])", &haystacks);
}

#[test]
fn wildcard_chain_and_nonchain_preserve_capture_endpoints() {
    let haystacks = [
        "",
        "ab",
        "ac",
        "abc",
        "aabbcc",
        "xxaabyyb",
        "a\nb",
        "\u{e9}a\u{1f600}bc",
    ];
    assert_oracle(&WildcardChain, r"(.*a.*b)", &haystacks);
    assert_oracle(&WildcardClass, r"(.*[ab].*c)", &haystacks);
}

#[test]
fn bounded_onepass_repetitions_preserve_last_capture() {
    let haystacks = [
        "",
        "az",
        "abz",
        "abbz",
        "abbbcz",
        "abbbbz",
        "abczabbbz",
        "\u{e9}abbcz",
    ];
    assert_oracle(&BoundedRepeat, r"(a(b){1,3}c?z)", &haystacks);
    assert_oracle(&BoundedOnePass, r"(a(b){1,3}c?z)", &haystacks);
}

#[test]
fn soft_end_preserves_forward_spans_and_captures() {
    for (haystack, end) in [
        ("", None),
        ("ab", Some(2)),
        ("abb", Some(3)),
        ("ab\n", Some(2)),
        ("abb\r\n", None),
    ] {
        assert_eq!(
            SoftEnd
                .find(haystack)
                .map(|matched| (matched.start(), matched.end())),
            end.map(|end| (0, end)),
            "{haystack:?}"
        );
        assert_eq!(SoftEnd.is_match(haystack), end.is_some(), "{haystack:?}");
        assert_eq!(
            SoftEnd.count(haystack),
            usize::from(end.is_some()),
            "{haystack:?}"
        );
        assert_eq!(
            SoftEnd.captures(haystack).map(|captures| {
                captures
                    .iter()
                    .map(|matched| matched.map(|matched| (matched.start(), matched.end())))
                    .collect::<Vec<_>>()
            }),
            end.map(|end| vec![Some((0, end)), Some((0, end)), Some((end, end))]),
            "{haystack:?}"
        );
    }
}

#[cfg(feature = "unicode-script")]
#[test]
fn greek_script_runs_preserve_public_operations_at_utf8_boundaries() {
    regexity::regex!(Greek, r"\p{Greek}+");
    regexity::regex!(GreekPair, r"\p{Greek}{2,}");
    regexity::regex!(GreekCps, r"\p{Greek}+", force_backend = Cps);
    regexity::regex!(GreekPairCps, r"\p{Greek}{2,}", force_backend = Cps);
    let haystacks = [
        "",
        "ASCII",
        "\u{e9}\u{4e2d}\u{1f600}",
        "\u{3b1}",
        "\u{3b1}\u{3b2}",
        "\u{10140}\u{10141}",
        "\u{1d200}\u{1d201}",
        "x\u{3b1}\u{3b2}y\u{10140}\u{3b3}z",
        "\u{3b1}x\u{3b2}\u{3b3}\n\u{3b4}",
    ];
    assert_oracle(&Greek, r"\p{Greek}+", &haystacks);
    assert_oracle(&GreekPair, r"\p{Greek}{2,}", &haystacks);
    assert_oracle(&GreekCps, r"\p{Greek}+", &haystacks);
    assert_oracle(&GreekPairCps, r"\p{Greek}{2,}", &haystacks);
}
