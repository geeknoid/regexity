#![allow(missing_docs, reason = "integration test")]

//! Capture publication must preserve the Rust regex API, not merely match presence.

use std::thread;

use regexity::{Regex, regex};

fn snapshot(matched: regexity::Match<'_, str>) -> (usize, usize, &str) {
    (matched.start(), matched.end(), matched.as_str())
}

fn assert_oracle(matcher: &impl Regex, pattern: &str, haystacks: &[&str]) {
    let reference = regex::Regex::new(pattern).expect("Rust oracle pattern");
    assert_eq!(matcher.captures_len(), reference.captures_len());
    let names: Vec<_> = reference.capture_names().collect();
    assert_eq!(matcher.capture_names().collect::<Vec<_>>(), names);
    let mut locations = matcher.capture_locations();
    let mut expected_locations = reference.capture_locations();
    for &haystack in haystacks {
        for from in haystack
            .char_indices()
            .map(|(index, _)| index)
            .chain([haystack.len(), haystack.len() + 1])
        {
            let actual = matcher.captures_at(haystack, from);
            let expected = reference.captures_at(haystack, from);
            assert_eq!(
                actual.is_some(),
                expected.is_some(),
                "{pattern:?}, {haystack:?}, from={from}"
            );
            if let (Some(actual), Some(expected)) = (actual, expected) {
                assert_eq!(
                    actual.overall().range(),
                    expected.get(0).expect("group 0").range()
                );
                for (group, name) in names.iter().enumerate() {
                    assert_eq!(
                        actual.get(group).map(snapshot),
                        expected
                            .get(group)
                            .map(|m| (m.start(), m.end(), m.as_str())),
                        "{pattern:?}, {haystack:?}, from={from}, group={group}"
                    );
                    if let Some(name) = name {
                        assert_eq!(
                            actual.name(name).map(snapshot),
                            expected
                                .name(name)
                                .map(|m| (m.start(), m.end(), m.as_str())),
                            "{pattern:?}, {haystack:?}, name={name}"
                        );
                    }
                }
                assert!(actual.get(names.len()).is_none());
            }
            let actual = matcher.captures_read_at(&mut locations, haystack, from);
            let expected = reference.captures_read_at(&mut expected_locations, haystack, from);
            assert_eq!(
                actual.map(|m| m.range()),
                expected.map(|m| m.range()),
                "reused locations: {pattern:?}, {haystack:?}, from={from}"
            );
            if expected.is_some() {
                for group in 0..names.len() {
                    assert_eq!(
                        locations.get(group),
                        expected_locations.get(group),
                        "reused locations: {pattern:?}, {haystack:?}, group={group}"
                    );
                }
            }
        }
        let actual: Vec<_> = matcher
            .captures_iter(haystack)
            .map(|caps| {
                (0..names.len())
                    .map(|group| caps.get(group).map(|m| (m.start(), m.end(), m.as_str())))
                    .collect::<Vec<_>>()
            })
            .collect();
        let expected: Vec<_> = reference
            .captures_iter(haystack)
            .map(|caps| {
                (0..names.len())
                    .map(|group| caps.get(group).map(|m| (m.start(), m.end(), m.as_str())))
                    .collect::<Vec<_>>()
            })
            .collect();
        assert_eq!(actual, expected, "iteration: {pattern:?}, {haystack:?}");
    }
}

macro_rules! witness {
    ($test:ident, $matcher:ident, $pattern:literal, $haystacks:expr) => {
        regex!($matcher, $pattern, dialect = Rust, force_backend = OnePass);
        #[test]
        fn $test() {
            assert_oracle(&$matcher, $pattern, $haystacks);
        }
    };
}

witness!(
    direct_ascii,
    DirectAscii,
    r"\A(a)(b)(c)(d)(e)(f)(g)(h)",
    &[
        "",
        "abcdefgh",
        "abcdefg",
        "abcdefghx",
        "xabcdefgh",
        "abcxefgh",
        "abcdefgh\n"
    ]
);

witness!(
    packed_twelve_groups,
    PackedTwelve,
    r"\A(a)(b)(c)(d)(e)(f)(g)(h)(i)(j)(k)(l)",
    &[
        "",
        "abcdefghijkl",
        "abcdefghijk",
        "abcdefghijklm",
        "xabcdefghijkl",
        "abcdefghijxl"
    ]
);

witness!(
    packed_twenty_eight_groups,
    PackedTwentyEight,
    r"\A(a)(b)(c)(d)(e)(f)(g)(h)(i)(j)(k)(l)(m)(n)(o)(p)(q)(r)(s)(t)(u)(v)(w)(x)(y)(z)(a)(b)",
    &[
        "",
        "abcdefghijklmnopqrstuvwxyzab",
        "abcdefghijklmnopqrstuvwxyza",
        "abcdefghijklmnopqrstuvwxyzabc",
        "abcdefghijklmnopqrstuvwxYzab"
    ]
);

// These are the two distinct raw literals in the original attribution benchmark.
// A raw backslash-newline and its indentation are part of the pattern, not x-mode.
witness!(
    original_forty_group_macro_literal,
    OriginalFortyMacro,
    r"\A(a)(b)(c)(d)(e)(f)(g)(h)(i)(j)(k)(l)(m)(n)(o)(p)(q)(r)(s)(t)(u)(v)(w)(x)(y)(z)\
     (a)(b)(c)(d)(e)(f)(g)(h)(i)(j)(k)(l)(m)(n)",
    &[
        "",
        "abcdefghijklmnopqrstuvwxyzabcdefghijklmn",
        "abcdefghijklmnopqrstuvwxyz\n     abcdefghijklmn",
        "abcdefghijklmnopqrstuvwxyz\n    abcdefghijklmn",
        "abcdefghijklmnopqrstuvwxyz\n      abcdefghijklmn",
        "abcdefghijklmnopqrstuvwxyz\n     abcdefghijklm",
        "abcdefghijklmnopqrstuvwxyz\n     abcdefghijklmn!",
        "abcdefghijklmnopqrstuvwxyZ\n     abcdefghijklmn",
    ]
);

witness!(
    original_forty_group_cases_literal,
    OriginalFortyCases,
    r"\A(a)(b)(c)(d)(e)(f)(g)(h)(i)(j)(k)(l)(m)(n)(o)(p)(q)(r)(s)(t)(u)(v)(w)(x)(y)(z)\
                  (a)(b)(c)(d)(e)(f)(g)(h)(i)(j)(k)(l)(m)(n)",
    &[
        "abcdefghijklmnopqrstuvwxyzabcdefghijklmn",
        "abcdefghijklmnopqrstuvwxyz\n                  abcdefghijklmn",
        "abcdefghijklmnopqrstuvwxyz\n                 abcdefghijklmn",
        "abcdefghijklmnopqrstuvwxyz\n     abcdefghijklmn",
    ]
);

witness!(
    named_nested_empty_and_fixed_unicode,
    NamedNested,
    r"(?P<zero>())(?P<outer>(a)(?P<inner>\x{e9})(\x{1f980}))(?P<tail>())",
    &[
        "",
        "a\u{e9}\u{1f980}",
        "\u{3b2}a\u{e9}\u{1f980}!",
        "a\u{e9}x a\u{e9}\u{1f980}",
        "a\u{e9}\u{1f980}a\u{e9}\u{1f980}"
    ]
);

witness!(
    fixed_unicode_class_width,
    UnicodeClass,
    r"([\x{3b1}-\x{3b3}])(\x{e9})(a)(b)(c)(d)(e)(f)",
    &[
        "",
        "\u{3b1}\u{e9}abcdef",
        "\u{3b3}\u{e9}abcdef",
        "\u{3b4}\u{e9}abcdef",
        "\u{1f980}\u{3b2}\u{e9}abcdef!",
        "\u{3b1}\u{e9}abcde"
    ]
);

witness!(
    complete_machine_checks_anchors_and_suffix,
    AnchoredClass,
    r"\A()(a)([b-d])(e)(f)(g)(h)()\z",
    &[
        "", "acefgh", "abefgh", "adefgh", "acefgh!", "xacefgh", "acefgh\n", "acefg", "axefgh"
    ]
);

witness!(
    restart_checks_entire_pattern,
    Restart,
    r"(a)(b)(c)(d)(e)(f)(g)(h)",
    &[
        "",
        "abXdefgh abcdefgh",
        "\u{1f980}abXdefgh\u{e9}abcdefgh!",
        "abcdefghabcdefgh",
        "abcdefghXabcdefgh",
        "abc"
    ]
);

witness!(
    ascii_word_boundaries_use_original_context,
    WordContext,
    r"(?-u:\b)(a)(b)(c)(d)(e)(f)(g)(h)(?-u:\b)",
    &[
        "abcdefgh",
        "xabcdefgh",
        "abcdefghx",
        "!abcdefgh!",
        "abcdefgh abcdefgh",
        "\u{e9}abcdefgh\u{e9}",
        "abXdefgh abcdefgh"
    ]
);

witness!(
    multiline_anchors_use_original_context,
    LineContext,
    r"(?m)^(a)(b)(c)(d)(e)(f)(g)(h)$",
    &[
        "",
        "abcdefgh",
        "x\nabcdefgh\ny",
        "xabcdefgh\nabcdefghx",
        "\u{e9}\nabcdefgh\nabcdefgh",
        "abcdefgh\r\n",
        "abcdefgh\n"
    ]
);

witness!(
    empty_pattern_captures_at_zero_and_utf8_boundaries,
    EmptyCaptures,
    r"(?P<outer>(()()))",
    &["", "a", "\u{e9}\u{1f980}"]
);

witness!(
    optional_and_alternate_participation_fallback,
    OptionalAlternate,
    r"(?P<outer>(?:(a)|(b)))(c?)(d)?",
    &["", "a", "b", "ac", "bd", "acd b a", "\u{e9}bcd!", "x"]
);

witness!(
    repeated_capture_retains_last_iteration,
    Repeated,
    r"\A(a){2}(b)(c)(d)(e)(f)(g)(h)",
    &[
        "",
        "aabcdefgh",
        "aabcdefgh!",
        "abcdefgh",
        "aaaabcdefgh",
        "aabcdefg"
    ]
);

witness!(
    variable_utf8_fold_orbit_fallback,
    Folded,
    r"(?i:(k)(s))(a)(b)(c)(d)(e)(f)",
    &[
        "ksabcdef",
        "KSabcdef",
        "\u{212a}\u{17f}abcdef",
        "\u{e9}\u{212a}sabcdef",
        "ksabcde",
        "kxabcdef"
    ]
);

witness!(
    exact_ascii_folded_literal_capture_offsets,
    ExactFolded,
    r"(?i:(a)(b)(c)(d)(e)(f)(g)(h))",
    &[
        "",
        "abcdefgh",
        "ABCDEFGH",
        "aBcDeFgH",
        "\u{e9}AbCdEfGh!",
        "abcdXfgh abcdefgh",
        "abcdefg",
        "abcdefghABCDEFGH"
    ]
);

witness!(
    fixed_opener_uuid_capture_uses_byte_offsets_after_prefix,
    FixedOpenerUuid,
    r"PARTUUID=([0-9A-Fa-f]{8}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{12})",
    &[
        "",
        "PARTUUID=12345678-abCD-0123-abcd-0123456789ab",
        "\u{e9}PARTUUID=12345678-abCD-0123-abcd-0123456789ab!",
        "PARTUUID=12345678-abCD-0123-abcd-0123456789a",
        "PARTUUID=12345678-abCD-0123-abcd-0123456789ag",
        "PARTUUID=bad PARTUUID=12345678-abCD-0123-abcd-0123456789ab",
        "PARTUUID=12345678_abCD-0123-abcd-0123456789ab",
    ]
);

regex!(
    NaturalTwelve,
    r"\A(a)(b)(c)(d)(e)(f)(g)(h)(i)(j)(k)(l)",
    dialect = Rust
);

#[test]
fn naturally_selected_public_capture_operation() {
    assert_oracle(
        &NaturalTwelve,
        r"\A(a)(b)(c)(d)(e)(f)(g)(h)(i)(j)(k)(l)",
        &[
            "",
            "abcdefghijkl",
            "abcdefghijk",
            "abcdefghijklm",
            "abcdefghijxl",
        ],
    );
}

#[test]
fn original_raw_forty_groups_are_not_the_contiguous_forty_byte_input() {
    let negative = "abcdefghijklmnopqrstuvwxyzabcdefghijklmn";
    let macro_positive = "abcdefghijklmnopqrstuvwxyz\n     abcdefghijklmn";
    let cases_positive = "abcdefghijklmnopqrstuvwxyz\n                  abcdefghijklmn";
    let original_source =
        include_str!("../../../../regexity_benches/benches/backend_attribution.rs");
    assert!(original_source.contains(OriginalFortyMacro.as_str()));
    assert!(original_source.contains(OriginalFortyCases.as_str()));
    assert_eq!(negative.len(), 40);
    assert_eq!(macro_positive.len(), 46);
    assert_eq!(cases_positive.len(), 59);
    for (matcher_pattern, positive) in [
        (OriginalFortyMacro.as_str(), macro_positive),
        (OriginalFortyCases.as_str(), cases_positive),
    ] {
        let oracle = regex::Regex::new(matcher_pattern).expect("original raw pattern");
        assert!(oracle.captures(negative).is_none());
        assert_eq!(
            oracle
                .captures(positive)
                .expect("literal whitespace match")
                .len(),
            41
        );
    }
    let captures = OriginalFortyMacro
        .captures(macro_positive)
        .expect("macro literal positive");
    assert_eq!(
        captures.get(27).expect("capture after whitespace").range(),
        32..33
    );
    let captures = OriginalFortyCases
        .captures(cases_positive)
        .expect("CASES literal positive");
    assert_eq!(
        captures.get(27).expect("capture after whitespace").range(),
        45..46
    );
}

#[test]
fn deterministic_fixed_width_mutations_preserve_every_capture() {
    let pattern = r"\A(a)(b)(c)(d)(e)(f)(g)(h)(i)(j)(k)(l)";
    let valid = "abcdefghijkl";
    for end in 0..=valid.len() {
        assert_oracle(&PackedTwelve, pattern, &[&valid[..end]]);
    }
    for index in 0..valid.len() {
        for replacement in ["a", "z", "\n", "\u{e9}", "\u{1f980}"] {
            let mut mutation = valid.to_owned();
            mutation.replace_range(index..=index, replacement);
            assert_oracle(&PackedTwelve, pattern, &[&mutation]);
            let appended = format!("{mutation} {valid}");
            assert_oracle(&PackedTwelve, pattern, &[&appended]);
        }
    }
}

#[test]
fn maximal_start_offset_is_rejected_by_the_documented_public_api() {
    // Rust regex panics for this offset; regexity documents out-of-range rejection.
    for haystack in ["", "abcdefghijkl", "\u{e9}\u{1f980}"] {
        assert!(PackedTwelve.captures_at(haystack, usize::MAX).is_none());
        assert!(EmptyCaptures.captures_at(haystack, usize::MAX).is_none());
        let mut locations = PackedTwelve.capture_locations();
        assert!(
            PackedTwelve
                .captures_read_at(&mut locations, haystack, usize::MAX)
                .is_none()
        );
    }
}

#[test]
fn concurrent_capture_publication_has_no_shared_slots() {
    thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                for _ in 0..8 {
                    assert_oracle(
                        &PackedTwelve,
                        r"\A(a)(b)(c)(d)(e)(f)(g)(h)(i)(j)(k)(l)",
                        &["abcdefghijkl", "abcdefghijk", "abcdefghijklm"],
                    );
                }
            });
        }
    });
}
