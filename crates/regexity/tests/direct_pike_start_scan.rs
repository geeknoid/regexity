#![allow(
    missing_docs,
    clippy::unwrap_used,
    reason = "targeted generated-backend regression tests"
)]

use regexity::{Regex, regex};
use regexity_macros_impl::{PlanBackend, RegexBuilder};

regex!(Lazy, r"a+?b", force_backend = Nfa);
regex!(Tagged, r"(a+?)b", force_backend = Nfa);
regex!(Branches, r"(?:ab|a)+?c", force_backend = Nfa);
regex!(Three, r"[a-c]+?z", force_backend = Nfa);
regex!(Wide, r"[a-d]+?z", force_backend = Nfa);
regex!(Boundary, r"(?-u:\b)a+?b", force_backend = Nfa);
regex!(Anchored, r"^a+?b", force_backend = Nfa);
regex!(Optional, r"a?b", force_backend = Nfa);
regex!(SaveOptional, r"(a?)b", force_backend = Nfa);
regex!(Nullable, r"a*?", force_backend = Nfa);
regex!(EmptyAssertion, r"a|(?-u:\B)", force_backend = Nfa);
regex!(Unicode, r"\u{e9}+?z", force_backend = Nfa);
regex!(ByteLazy, r"a+?b", bytes, force_backend = Nfa);
regex!(ByteTagged, r"(a+?)b", bytes, force_backend = Nfa);
regex!(
    CompactPrefix,
    r"a(?:b?c?d?e?f?g?h?i?)z",
    force_backend = Nfa
);
regex!(
    CompactTaggedPrefix,
    r"(a(?:b?c?d?e?f?g?h?i?))z",
    force_backend = Nfa
);
regex!(
    CompactBoundary,
    r"(?-u:\b)a(?:b?c?d?e?f?g?h?i?)z",
    force_backend = Nfa
);
regex!(CompactNullable, r"(?:a?){13}", force_backend = Nfa);
regex!(TaggedNullable, r"(a?)", force_backend = Nfa);
regex!(TaggedEmptyLoop, r"((a?)*)", force_backend = Nfa);
regex!(TaggedPriority, r"(?:.*b)|(a?)", force_backend = Nfa);
regex!(TaggedBoundary, r"(\b[a-z]+)", force_backend = Nfa);
regex!(TaggedCompactNullable, r"((?:a?){13})", force_backend = Nfa);
regex!(
    CompactAbsoluteNullable,
    r"\A((?:a?){13})",
    force_backend = Nfa
);
regex!(
    CompactOptionalAbsolute,
    r"(?:\A)?((?:a?){13})z",
    force_backend = Nfa
);
regex!(
    CompactMultiline,
    r"(?m:^)((?:a?){13})z",
    force_backend = Nfa
);
regex!(
    CompactLookAbsolute,
    r"(?-u:\b)\A((?:a?){13})z",
    force_backend = Nfa
);
regex!(
    FloorAssignment,
    r#"(\w+)=(?:"([^"]+)"|(\S+))END"#,
    dialect = Rust
);
regex!(FloorSeparator, r"(?:(\w+)[:=](\w+))END", dialect = Rust);
regex!(FixedFloor, r"\A(?:(a.)|(.a)){4,8}b\z", dialect = Rust);
regex!(
    PartitionFloor,
    r"\A((?:ab|ba|bc|cb|cd|dc|de|ed){20,60})z\z",
    dialect = Rust
);
regex!(
    WideUnicodeChoices,
    r#"(?:\w="[^"]*"|\w=\w|\w)+"#,
    dialect = Rust,
    force_backend = Nfa
);
regex!(
    WideUnicodeTagged,
    r#"((?:\w="[^"]*"|\w=\w|\w)+)(\w)?"#,
    dialect = Rust,
    force_backend = Nfa
);
regex!(
    AbsentAlternativeTagged,
    r#"((?:\w="[^"]*"|\w=\w|(\w))+)"#,
    dialect = Rust,
    force_backend = Nfa
);
regex!(
    AbsentAlternativeSelected,
    r#"(?:\w="[^"]*"|\w=\w|\w)+"#,
    dialect = Rust
);
regex!(
    AbsentAlternativeAscii,
    r"(?:[a-z]:[0-9]|[a-z])+",
    dialect = Rust,
    force_backend = Nfa
);
regex!(
    LocalClassFirst,
    r#"(?:\w|\w="[^"]*"|\w=\w)+"#,
    dialect = Rust,
    force_backend = Nfa
);
regex!(
    LocalEmptyTail,
    r"(?:\w=\w|\w=|\w)+",
    dialect = Rust,
    force_backend = Nfa
);

#[test]
fn local_class_runs_preserve_marker_priority_and_failed_tails() {
    assert_eq!(local_class_run_screens(), 6_932);
}

pub(crate) fn local_class_run_screens() -> usize {
    let atoms = [
        "", "a", "b", "3", "é", "字", "\u{300}", "=", "\"", " ", "\n", "🦀",
    ];
    let mut screens = 0;
    for first in atoms {
        for second in atoms {
            for third in atoms {
                let text = format!("{first}{second}{third}");
                check_local_class_runs(&[&text]);
                screens += 4;
            }
        }
    }
    let prose = "status=200 path=/api/v1/users\n".repeat(4);
    let samples = [
        "status=200 path=/api/v1/users",
        prose.as_str(),
        "word=\"multiple words and = markers\"tail=é",
        "word=\"multiple words and = markers with no close",
        "é字=\"α β\"z=٣ a= b==c a=\"\"",
    ];
    check_local_class_runs(&samples);
    screens += samples.len() * 4;
    screens
}

fn check_local_class_runs(haystacks: &[&str]) {
    check(&AbsentAlternativeSelected, haystacks);
    check(&WideUnicodeChoices, haystacks);
    check(&LocalClassFirst, haystacks);
    check(&LocalEmptyTail, haystacks);
}

#[test]
fn absent_alternatives_reduce_count_without_changing_spans_or_captures() {
    assert!(absent_alternative_screens() > 5_000);
}

pub(crate) fn absent_alternative_screens() -> usize {
    let samples = [
        "",
        "a",
        "abc def",
        "é 字\u{300}٣",
        "🦀alpha🦀β",
        "a=b",
        "a=\"b c\"",
        "a=\"b",
        "abc def=",
        "a=\"\"z=é",
        "a:3 b:9 c:",
        "a🦀=",
    ];
    check(&AbsentAlternativeTagged, &samples);
    check(&AbsentAlternativeSelected, &samples);
    check(&AbsentAlternativeAscii, &samples);
    let atoms = [
        "", "a", "b", "3", "=", ":", "\"", " ", "é", "字", "🦀", "\u{300}",
    ];
    let mut screens = samples.len() * 3;
    for first in atoms {
        for second in atoms {
            for third in atoms {
                let text = format!("{first}{second}{third}");
                check(&AbsentAlternativeTagged, &[&text]);
                check(&AbsentAlternativeSelected, &[&text]);
                check(&AbsentAlternativeAscii, &[&text]);
                screens += 3;
            }
        }
    }
    screens
}

#[test]
fn wide_byte_prefix_emission_preserves_priority_and_capture_histories() {
    let samples = [
        "",
        "a",
        "a=b",
        "a=\"b c\"",
        "a=\"b",
        "aa=b",
        "é=٣",
        "字=\"α β\"",
        "🦀a",
        "a🦀",
        "αβγ",
        "_=é",
        "\u{300}\u{200d}",
        "a=\"\"z=é",
    ];
    check(&WideUnicodeChoices, &samples);
    check(&WideUnicodeTagged, &samples);
}
fn check(ours: &impl Regex<str>, haystacks: &[&str]) {
    let reference = regex::Regex::new(ours.as_str()).unwrap();
    for &haystack in haystacks {
        let spans = ours
            .find_iter(haystack)
            .map(|m| (m.start(), m.end()))
            .collect::<Vec<_>>();
        let expected = reference
            .find_iter(haystack)
            .map(|m| (m.start(), m.end()))
            .collect::<Vec<_>>();
        assert_eq!(spans, expected, "{}/{haystack:?}", ours.as_str());
        assert_eq!(ours.count(haystack), expected.len());
        assert_eq!(ours.is_match(haystack), reference.is_match(haystack));
        for at in haystack
            .char_indices()
            .map(|(at, _)| at)
            .chain(std::iter::once(haystack.len()))
        {
            assert_eq!(
                ours.find_at(haystack, at).map(|m| (m.start(), m.end())),
                reference
                    .find_at(haystack, at)
                    .map(|m| (m.start(), m.end())),
                "{}/{haystack:?}/{at}",
                ours.as_str()
            );
            let actual = ours.captures_at(haystack, at).map(|captures| {
                captures
                    .iter()
                    .map(|m| m.map(|m| (m.start(), m.end())))
                    .collect::<Vec<_>>()
            });
            let expected = reference.captures_at(haystack, at).map(|captures| {
                captures
                    .iter()
                    .map(|m| m.map(|m| (m.start(), m.end())))
                    .collect::<Vec<_>>()
            });
            assert_eq!(actual, expected, "{}/{haystack:?}/{at}", ours.as_str());
        }
    }
}

#[test]
fn idle_restart_scan_preserves_matches_captures_and_live_thread_priority() {
    let haystacks = [
        "",
        "~~~~",
        "ab",
        "~~~aaaab",
        "aaaabaaaab",
        "~~~b",
        "xaaaaac",
        "xabac",
        "cbbaz",
        "xab",
        "x ab",
        "\u{e9}aaaab\u{e9}ab",
        "\u{e9}\u{e9}z",
        "a\u{e9}",
    ];
    check(&Lazy, &haystacks);
    check(&Tagged, &haystacks);
    check(&Branches, &haystacks);
    check(&Three, &haystacks);
    check(&Wide, &haystacks);
    check(&Boundary, &haystacks);
    check(&Anchored, &haystacks);
    check(&Optional, &haystacks);
    check(&SaveOptional, &haystacks);
    check(&Nullable, &haystacks);
    check(&EmptyAssertion, &haystacks);
    check(&Unicode, &haystacks);
}

#[test]
fn byte_restart_scan_accepts_invalid_utf8_and_every_supplied_offset() {
    let reference = regex::bytes::Regex::new(r"a+?b").unwrap();
    let tagged_reference = regex::bytes::Regex::new(r"(a+?)b").unwrap();
    for haystack in [
        &b""[..],
        &b"\xff\x80aaaab\xffab"[..],
        &b"\x80aaaab"[..],
        &b"aa\xffab"[..],
    ] {
        assert_eq!(
            ByteTagged.count(haystack),
            tagged_reference.find_iter(haystack).count()
        );
        for at in 0..=haystack.len() {
            assert_eq!(
                ByteLazy.find_at(haystack, at).map(|m| (m.start(), m.end())),
                reference
                    .find_at(haystack, at)
                    .map(|m| (m.start(), m.end())),
            );
            let actual = ByteTagged.captures_at(haystack, at).map(|captures| {
                captures
                    .iter()
                    .map(|m| m.map(|m| (m.start(), m.end())))
                    .collect::<Vec<_>>()
            });
            let expected = tagged_reference.captures_at(haystack, at).map(|captures| {
                captures
                    .iter()
                    .map(|m| m.map(|m| (m.start(), m.end())))
                    .collect::<Vec<_>>()
            });
            assert_eq!(actual, expected);
        }
    }
}

#[test]
fn fixtures_really_use_the_direct_pike_lowering() {
    for (name, pattern, form) in [
        ("IdlePlan", r"a+?b", "direct_find_span"),
        ("TaggedIdlePlan", r"(a+?)b", "direct_find_span_captures"),
        ("ThreeIdlePlan", r"[a-c]+?z", "direct_find_span"),
    ] {
        let (tokens, facts) = RegexBuilder::new(name, pattern)
            .force_backend(PlanBackend::Nfa)
            .build_reporting()
            .unwrap();
        assert_eq!(facts.backends.chosen, PlanBackend::Nfa);
        assert!(tokens.to_string().contains(form));
    }
}

#[test]
fn compact_entry_skip_preserves_absolute_assertion_and_capture_offsets() {
    let haystacks = [
        "",
        "~~~~",
        "az",
        "~~~~az",
        "\u{e9}\u{e9}az",
        "abcdefghiz",
        "xabcdefghiz",
        "x abcdefghiz",
        "abczaz",
        "abYzaz",
        "a\u{e9}",
    ];
    check(&CompactPrefix, &haystacks);
    check(&CompactTaggedPrefix, &haystacks);
    check(&CompactBoundary, &haystacks);
    check(&CompactNullable, &haystacks);
}

#[test]
fn erased_count_preserves_nullable_priority_and_assertion_semantics() {
    let haystacks = [
        "",
        "~~~",
        "a",
        "aa",
        "aba",
        "aaaaabaaa",
        "\u{e9}a\u{e9}aa",
        "x abc xyz",
    ];
    check(&TaggedNullable, &haystacks);
    check(&TaggedEmptyLoop, &haystacks);
    check(&TaggedPriority, &haystacks);
    check(&TaggedBoundary, &haystacks);
    check(&TaggedCompactNullable, &haystacks);
}

#[test]
fn guarded_floor_count_preserves_matches_and_capture_publication() {
    let haystacks = [
        "",
        "name=value",
        "name=valueEND",
        r#"name="value"END"#,
        "name:valueEND name=otherEND",
        "~~~name=valueEND~~~",
        "\u{e9}=\u{e9}END",
        "name=valueEND\u{e9}=otherEND",
    ];
    check(&FloorAssignment, &haystacks);
    check(&FloorSeparator, &haystacks);
}

fn check_count_boundary(ours: &impl Regex<str>) {
    let reference = regex::Regex::new(ours.as_str()).unwrap();
    let suffix = "name:valueEND~name=otherEND";
    for length in [4_096, 4_097] {
        let text = format!("{}{suffix}", "~".repeat(length - suffix.len()));
        assert_eq!(text.len(), length);
        assert_eq!(
            ours.count(&text),
            reference.find_iter(&text).count(),
            "{}/{length}",
            ours.as_str()
        );
        let from = length - suffix.len();
        let actual = ours.captures_at(&text, from).map(|captures| {
            captures
                .iter()
                .map(|m| m.map(|m| (m.start(), m.end())))
                .collect::<Vec<_>>()
        });
        let expected = reference.captures_at(&text, from).map(|captures| {
            captures
                .iter()
                .map(|m| m.map(|m| (m.start(), m.end())))
                .collect::<Vec<_>>()
        });
        assert_eq!(actual, expected);
    }
}

#[test]
fn guarded_count_and_captures_cross_the_same_primary_band_boundary() {
    check_count_boundary(&FloorAssignment);
    check_count_boundary(&FloorSeparator);
}

#[test]
fn anchored_floor_count_retains_ambiguous_capture_priority_and_guards() {
    let unicode = format!("{}b", "a\u{e9}".repeat(4));
    check(
        &FixedFloor,
        &["", "aaaaaaaab", "aaaaaaaaaaaaaaaab", "aaaaaaab", &unicode],
    );
    let positive = format!("{}z", "ab".repeat(20));
    let longest = format!("{}z", "ab".repeat(60));
    let too_short = format!("{}z", "ab".repeat(19));
    let too_long = format!("{}z", "ab".repeat(61));
    check(
        &PartitionFloor,
        &["", &positive, &longest, &too_short, &too_long],
    );
}

#[test]
fn compact_absolute_start_does_not_suppress_optional_or_multiline_restarts() {
    let haystacks = [
        "",
        "z",
        "aaaaaz",
        "aaaaaaaaaaaaaaz",
        "~~~aaaaaz",
        "x\naaaaz",
        "\u{e9}aaaaz",
        "aaaaz\naaz",
        "a",
    ];
    check(&CompactAbsoluteNullable, &haystacks);
    check(&CompactOptionalAbsolute, &haystacks);
    check(&CompactMultiline, &haystacks);
    check(&CompactLookAbsolute, &haystacks);
}
