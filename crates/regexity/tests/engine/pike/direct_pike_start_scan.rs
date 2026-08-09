#![allow(
    missing_docs,
    clippy::unwrap_used,
    reason = "targeted generated-backend regression tests"
)]

use regexity::{Regex, regex};
use regexity_macros_impl::{PlanBackend, RegexBuilder};
use std::iter;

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
    TerminalEnd,
    r"[a-z]*needle\z",
    dialect = Rust,
    force_backend = Nfa
);
regex!(
    TaggedTerminalEnd,
    r"([a-z]*)(needle)\z",
    dialect = Rust,
    force_backend = Nfa
);
regex!(
    UnicodeTerminalEnd,
    r"([a-z]*)(?:needle|é)\z",
    dialect = Rust,
    force_backend = Nfa
);
regex!(
    NullableTerminalEnd,
    r"(?:[a-z]*needle)?\z",
    dialect = Rust,
    force_backend = Nfa
);
regex!(
    TerminalLine,
    r"(?m:([a-z]*needle)$)",
    dialect = Rust,
    force_backend = Nfa
);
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
regex!(
    LiteralBoundaryPrefix,
    r"\bno\s+(?:argument|parameter|param|filter|identifier|id)\b[^.\n]*\bprovided\b",
    dialect = Rust
);
regex!(
    CompactAsciiCount,
    r"\b[A-Z][A-Z0-9_]*(?:CLIENT[_-]?ID|SESSION[_-]?ID|OBJECT[_-]?ID|LABEL|MARK|ALIAS|NAME|TAG)[A-Z0-9_]*\b",
    dialect = Rust
);
regex!(
    CompactFoldedAsciiCount,
    r"(?i)\b\S+\.(?:docx|text|json)\b",
    dialect = Rust
);
regex!(
    BandedAsciiCount,
    r"(?i)\b(?:ticket|message|record|marker|handle)\s*[=:]\s*\S+",
    dialect = Rust
);
regex!(
    OrdinalContextCount,
    r"((?:\b|_)\d{1,4}(?:st|th|rd|nd)(?:\b|_))",
    dialect = Rust
);
regex!(
    ExtendedProtocolPrefix,
    r#"\b(?:gopher|nntps?|wss?|telnet|gemini|news|irc)://[^\s<>]+"#,
    dialect = Rust
);
regex!(
    ExtendedCallPrefix,
    r#"\b(?:read|patch|store)\.(?:Fetch|Push|Remove)\("([^"]+)""#,
    dialect = Rust
);

#[test]
fn extended_alternation_prefixes_keep_optional_branches_and_captures() {
    let samples = [
        "",
        "nntp://host nntps://other",
        "ws://host wss://other gemini://example/",
        "énntp://host 🦀gopher://host",
        r#"read.Fetch("one" store.Remove("two""#,
        r#"patch.Push("é" éread.Fetch("no""#,
        r#"read.Remove("" store.Fetch("last""#,
        ExtendedProtocolPrefix.as_str(),
        ExtendedCallPrefix.as_str(),
    ];
    check(&ExtendedProtocolPrefix, &samples);
    check(&ExtendedCallPrefix, &samples);
}

#[test]
fn mandatory_literal_context_keeps_unicode_digits_and_later_valid_candidates() {
    let samples = [
        "",
        "st nd rd th",
        "first nd then 21st and _42nd_",
        "١st १२nd 3rd ４th",
        "é1st 1sté 🦀2nd 12345th",
        "NAME XNAME éXNAME XCLIENT_ID",
        "ALIAS XALIAS OBJECT_ID XOBJECT_ID",
        OrdinalContextCount.as_str(),
        CompactAsciiCount.as_str(),
    ];
    check(&OrdinalContextCount, &samples);
    check(&CompactAsciiCount, &samples);
    for text in [
        "nd 21st _42nd_ ١st 3rd ".repeat(24),
        "NAME XNAME éXNAME XCLIENT_ID ".repeat(24),
    ] {
        check(&OrdinalContextCount, &[&text]);
        check(&CompactAsciiCount, &[&text]);
    }
}

#[test]
fn compact_ascii_counts_preserve_unicode_boundaries_and_greedy_ends() {
    fn check_repeated(matcher: &impl Regex<str>) {
        let reference = regex::Regex::new(matcher.as_str())
            .expect("test fixture must compile or produce the expected match");
        for text in [
            "AMARK AID_ file.text other.JSON ".repeat(24),
            "AMARKé éAMARK file.text/other.JSON ".repeat(24),
        ] {
            assert_eq!(matcher.count(&text), reference.find_iter(&text).count());
        }
    }

    let samples = [
        "",
        "AMARK ACLIENT_ID_ ACLIENT_IDAMARK",
        "AMARKé éAMARK AMARK!",
        "AMARK\u{300} AMARK🦀AMARK",
        "file.text other.JSON",
        "file.text/other.JSON",
        "éfile.TEXT file.jſon file.jsoné",
        "🦀file.docx/file.JSON!",
    ];
    check(&CompactAsciiCount, &samples);
    check(&CompactFoldedAsciiCount, &samples);

    check_repeated(&CompactAsciiCount);
    check_repeated(&CompactFoldedAsciiCount);
}

#[test]
fn banded_ascii_count_keeps_word_boundaries_and_unicode_values() {
    check(
        &BandedAsciiCount,
        &[
            "",
            "ticket=42 message:hello record = value",
            "éticket=42 ticket=é marker:\u{300} handle:🦀",
            "preticket=42 ticket =\u{2003}value",
            "message=firstrecord=second handle=end",
        ],
    );
    let reference = regex::Regex::new(BandedAsciiCount.as_str())
        .expect("test fixture must compile or produce the expected match");
    for text in [
        "ticket=42 message:hello record = value ".repeat(24),
        "éticket=42 ticket=é marker:\u{300} handle:🦀 ".repeat(24),
    ] {
        assert_eq!(
            BandedAsciiCount.count(&text),
            reference.find_iter(&text).count()
        );
    }
}
regex!(
    LiteralNonBoundaryPrefix,
    r"\Bno\s+(?:argument|parameter|param|filter|identifier|id)\b[^.\n]*\bprovided\b",
    dialect = Rust
);

#[test]
fn literal_entry_assertions_skip_false_prefixes_without_losing_later_matches() {
    let long = format!(
        "{} no argument was provided",
        "xno argument provided ".repeat(8)
    );
    let samples = [
        "",
        "no argument provided",
        "xno argument provided",
        "éno argument provided",
        "🦀no argument provided",
        "\u{300}no argument provided",
        "xno argument provided; no parameter provided",
        "nope no id provided",
        "no argument missing. no filter provided",
        "no argument provided no identifier provided",
        long.as_str(),
    ];
    check(&LiteralBoundaryPrefix, &samples);
    check(&LiteralNonBoundaryPrefix, &samples);
}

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
    let reference = regex::Regex::new(ours.as_str())
        .expect("test fixture must compile or produce the expected match");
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
            .chain(iter::once(haystack.len()))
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
fn forced_nfa_terminal_rejection_preserves_short_inputs_captures_and_unicode_ends() {
    let samples = [
        "",
        "e",
        "needle",
        "xneedle",
        "xneedle!",
        "needle\n",
        "needle\r\n",
        "needle\nx",
        "needle\nneedle",
        "needlé",
        "é",
        "xé",
        "needle🦀",
        "🦀needle",
    ];
    check(&TerminalEnd, &samples);
    check(&TaggedTerminalEnd, &samples);
    check(&UnicodeTerminalEnd, &samples);
    check(&NullableTerminalEnd, &samples);
    check(&TerminalLine, &samples);
    for length in [0, 1, 31, 32, 63, 64, 255, 256, 511, 512, 513] {
        for suffix in ["!", "needle", "é", "needle\n"] {
            let text = format!("{}{suffix}", "a".repeat(length));
            check(&TerminalEnd, &[&text]);
            check(&TaggedTerminalEnd, &[&text]);
            check(&UnicodeTerminalEnd, &[&text]);
            check(&NullableTerminalEnd, &[&text]);
            check(&TerminalLine, &[&text]);
            assert_eq!(
                TaggedTerminalEnd.replace_all(&text, "$2:$1").as_ref(),
                regex::Regex::new(TaggedTerminalEnd.as_str())
                    .expect("test fixture must compile or produce the expected match")
                    .replace_all(&text, "$2:$1")
                    .as_ref()
            );
            assert_eq!(
                TerminalEnd.split(&text).collect::<Vec<_>>(),
                regex::Regex::new(TerminalEnd.as_str())
                    .expect("test fixture must compile or produce the expected match")
                    .split(&text)
                    .collect::<Vec<_>>()
            );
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
    let reference = regex::bytes::Regex::new(r"a+?b")
        .expect("test fixture must compile or produce the expected match");
    let tagged_reference = regex::bytes::Regex::new(r"(a+?)b")
        .expect("test fixture must compile or produce the expected match");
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
            .expect("test fixture must compile or produce the expected match");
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
    let reference = regex::Regex::new(ours.as_str())
        .expect("test fixture must compile or produce the expected match");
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

regex!(
    DenseLiteralSeeds,
    r"(?:sk-[a-zA-Z0-9_\-\^=]{20,}|api-key-[a-zA-Z0-9_\-]{16,}|AIza[0-9A-Za-z\-_]{35}|ghp_[0-9A-Za-z]{36}|github_pat_[0-9A-Za-z_]{22,}|glpat-[0-9A-Za-z\-_]{20,}|hf_[0-9A-Za-z]{34}|eyJ[a-zA-Z0-9_\-]{20,}\.[a-zA-Z0-9_\-]{20,}\.[a-zA-Z0-9_\-]{20,}|AKIA[0-9A-Z]{16}|Bearer\s+[A-Za-z0-9_\-\\.=]{20,})"
);

#[test]
fn dense_rejected_literal_hits_seed_like_the_oracle() {
    let code = RegexBuilder::new("DenseLiteralSeeds", DenseLiteralSeeds.as_str())
        .build()
        .expect("test fixture must compile or produce the expected match")
        .to_string();
    assert!(
        code.contains("seed_step"),
        "the pattern did not take the literal seed scan"
    );
    let gapped = |gap: usize| {
        format!(
            "{}Bearer {}",
            format!("Bearer{}", "x".repeat(gap)).repeat(12),
            "A".repeat(20)
        )
    };
    let samples = [
        format!(
            "{}Bearer {}{}",
            "Bearer".repeat(40),
            "a".repeat(20),
            "Bearer".repeat(5)
        ),
        format!("{}ghp_{}", "ghp_".repeat(20), "a".repeat(36)),
        format!("{}github_pat_{}", "github_pat_".repeat(9), "0".repeat(22)),
        format!(
            "gghp_ghghp_glpat-{}github_pat_{}",
            "1".repeat(29),
            "_".repeat(22)
        ),
        format!("{}AKIA{}", "AKIAAIza".repeat(9), "Q".repeat(16)),
        format!("{}sk-{}", "sk-".repeat(30), "q".repeat(20)),
        format!("{}Bearer", "Bearer".repeat(30)),
        gapped(9),
        gapped(10),
        gapped(11),
        gapped(15),
        gapped(40),
    ];
    let samples: Vec<&str> = samples.iter().map(String::as_str).collect();
    check(&DenseLiteralSeeds, &samples);
}
