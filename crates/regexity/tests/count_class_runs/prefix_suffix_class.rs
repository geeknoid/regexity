#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

const PATTERN: &str = r"VPCMP(EQ|GT|U)?[BWDQ]|VCMPP[SD]";

regex!(
    PrefixSuffixClasses,
    r"VPCMP(EQ|GT|U)?[BWDQ]|VCMPP[SD]",
    dialect = Go
);
regex!(PrefixAmbiguity, r"AB(?:C)?[XY]|ABC[ZW]", dialect = Go);
regex!(RepeatedLead, r"ABA(?:C|DD)?[A-Z]|AAB[0-9]", dialect = Go);
regex!(TwoLeads, r"ABC[A-Z]|DEC[0-9]", dialect = Go);
regex!(RequiredDigitRun, r"[0-9]{2}[0-9]+[xy]", dialect = Rust);
regex!(NonzeroDigitRun, r"[1-9][0-9]*", dialect = Rust);
regex!(RestrictedLetterRun, r"[b-z][a-z]*", dialect = Rust);
regex!(CapturedRestrictedRun, r"([C-F])([A-F]*)", dialect = Rust);
regex!(NumericSuffix, r"([1-9][0-9]+)-?bit", dialect = Rust);
regex!(HeldoutNumericSuffix, r"([2-7][0-9]+)-?MiB", dialect = Rust);
regex!(
    CapturedReleaseSuffix,
    r"([0-9.]+-[a-z0-9]+)-RELEASE",
    dialect = Rust
);
regex!(
    FixedSeparatedAsciiFields,
    r"([0-9a-z]{4})_([0-9a-z]{4})_([0-9a-z]{5})([0-9a-z]{13})",
    dialect = Rust
);
regex!(
    HeldoutFixedAsciiFields,
    r"([A-Z0-9]{5})-([A-Z0-9]{7})-([A-Z0-9]{6})([A-Z0-9]{9})",
    dialect = Rust
);
regex!(OctalSuffixRun, r"[0-7]{3,}[qr]", dialect = Rust);
regex!(GroupedHexSuffixRun, r"(?:[a-f]{2,}[UVWX])+", dialect = Rust);
regex!(OverlappingDigitSuffix, r"[0-9]{3,}[3xy]", dialect = Rust);
regex!(
    MixedPrefixFollows,
    r"(?:%9|\{)(?:[a-f]x|[g-m]y|[n-s])+z\b",
    dialect = Rust
);
regex!(
    ContextualHexRun,
    r"(?:\s|^|\{)([0-9a-f]{6,48})(?:\s|$|\}|[.,;](\s|$))",
    dialect = Rust
);

#[test]
fn finite_required_byte_contexts_preserve_matches_and_unicode_gaps() {
    let references = [
        FixedSeparatedAsciiFields.as_str(),
        HeldoutFixedAsciiFields.as_str(),
    ]
    .map(|pattern| {
        regex::Regex::new(pattern).expect("test fixture must compile or produce the expected match")
    });
    let counts: [&dyn Fn(&str) -> usize; 2] =
        [&|text| FixedSeparatedAsciiFields.count(text), &|text| {
            HeldoutFixedAsciiFields.count(text)
        }];
    for length in [0, 1, 31, 32, 63, 64, 255, 256, 257, 4096] {
        for text in [
            format!(
                "{}_ _- - {}{}",
                "λ".repeat(length),
                "a".repeat(32),
                "Z".repeat(32)
            ),
            format!(
                "{}abcd_1234_{} ABC12-ABCDEFG-{}",
                "λ".repeat(length),
                "a".repeat(18),
                "Z".repeat(15)
            ),
            "abcd_1234_abcdefghijklmnopqr ABC12-ABCDEFG-ABCDEFGHIJKLMNO λ ".repeat(length),
            format!(
                "{}{}_{}_{}",
                "a".repeat(length),
                "a".repeat(3),
                "b".repeat(4),
                "c".repeat(18)
            ),
        ] {
            for (count, reference) in counts.iter().zip(&references) {
                assert_eq!(count(&text), reference.find_iter(&text).count(), "{text:?}");
            }
        }
    }
}

#[test]
fn independent_prefix_guards_preserve_long_suffix_matches() {
    let references = [
        NumericSuffix.as_str(),
        HeldoutNumericSuffix.as_str(),
        CapturedReleaseSuffix.as_str(),
    ]
    .map(|pattern| {
        regex::Regex::new(pattern).expect("test fixture must compile or produce the expected match")
    });
    let counts: [&dyn Fn(&str) -> usize; 3] = [
        &|text| NumericSuffix.count(text),
        &|text| HeldoutNumericSuffix.count(text),
        &|text| CapturedReleaseSuffix.count(text),
    ];
    for length in [31, 32, 255, 256, 257, 4096, 65536] {
        for text in [
            "bit MiB RELEASE ".repeat(length),
            format!("{}12bit 24-MiB 1.2-name-RELEASE", "λ".repeat(length)),
            format!("12bit 24-MiB 1.2-name-RELEASE{}", "λ".repeat(length)),
            format!("{}1bit 2-MiB .-RELEASE ０１２bit", " ".repeat(length)),
            "12bit 24MiB 7.8-name-RELEASE λ ".repeat(length),
            format!("{}bit MiB RELEASE 3 end", "x".repeat(length)),
        ] {
            for (count, reference) in counts.iter().zip(&references) {
                assert_eq!(count(&text), reference.find_iter(&text).count(), "{text:?}");
            }
        }
    }
}

#[test]
fn restricted_ascii_range_starts_preserve_nonoverlap_and_unicode_gaps() {
    let references = [
        NonzeroDigitRun.as_str(),
        RestrictedLetterRun.as_str(),
        CapturedRestrictedRun.as_str(),
    ]
    .map(|pattern| {
        regex::Regex::new(pattern).expect("test fixture must compile or produce the expected match")
    });
    let counts: [&dyn Fn(&str) -> usize; 3] = [
        &|text| NonzeroDigitRun.count(text),
        &|text| RestrictedLetterRun.count(text),
        &|text| CapturedRestrictedRun.count(text),
    ];
    let pieces = [
        "", "0", "1", "9", "a", "b", "z", "A", "C", "F", " ", "\n", "λ", "９",
    ];
    for first in pieces {
        for second in pieces {
            for third in pieces {
                let text = format!("{first}{second}{third}");
                for (count, reference) in counts.iter().zip(&references) {
                    assert_eq!(count(&text), reference.find_iter(&text).count(), "{text:?}");
                }
            }
        }
    }
    for length in [0, 1, 31, 32, 63, 64, 255, 256, 257, 4096, 65536] {
        for text in [
            "0".repeat(length),
            format!(
                "{}0001009000 {}aaabzz λCFA",
                "0".repeat(length),
                "a".repeat(length)
            ),
            "00001009 aaabaz AABCCF λ".repeat(length),
        ] {
            for (count, reference) in counts.iter().zip(&references) {
                assert_eq!(count(&text), reference.find_iter(&text).count(), "{text:?}");
            }
        }
    }
}

#[test]
fn required_runs_preserve_context_and_minimum_lengths() {
    fn parity(matcher: &impl Regex<str>, samples: &[String]) {
        let reference = regex::Regex::new(matcher.as_str())
            .expect("test fixture must compile or produce the expected match");
        for text in samples {
            assert_eq!(
                matcher.count(text),
                reference.find_iter(text).count(),
                "{text:?}"
            );
            assert_eq!(
                matcher
                    .find_iter(text)
                    .map(|matched| matched.range())
                    .collect::<Vec<_>>(),
                reference
                    .find_iter(text)
                    .map(|matched| matched.range())
                    .collect::<Vec<_>>(),
                "{text:?}",
            );
        }
    }

    let samples = [
        String::new(),
        "12x 123x 12345y 1y 99999x".to_owned(),
        "abcde abcdef 012345, 012345; x".to_owned(),
        "{abcde} {abcdef} abcdefé éabcdef".to_owned(),
        "é123x １２３x 🦀abcdef\n".to_owned(),
        format!("{}xy{}", "q".repeat(4096), "z".repeat(4096)),
        "not hex 12345 ordinary text\n".repeat(256),
        " abcdef, 123x {012345} ".repeat(128),
        "{{x} %9x{field} {%9Xbody} %9X%9xok} {%9wrong}".to_owned(),
        "%9x{field} {{missing %9X%9xok} ".repeat(512),
        "%9abc} {ggh; {x; %9a} %9mm;".repeat(128),
        "%9axz {myz {nnz %9aaxz é{myzé {myzz ".repeat(128),
    ];

    parity(&RequiredDigitRun, &samples);
    parity(&ContextualHexRun, &samples);
    parity(&MixedPrefixFollows, &samples);
}

#[test]
fn disjoint_suffix_classes_preserve_grouping_and_nonoverlap() {
    let cases: [&dyn Fn(&str) -> usize; 4] = [
        &|text| RequiredDigitRun.count(text),
        &|text| OctalSuffixRun.count(text),
        &|text| GroupedHexSuffixRun.count(text),
        &|text| OverlappingDigitSuffix.count(text),
    ];
    let patterns = [
        RequiredDigitRun.as_str(),
        OctalSuffixRun.as_str(),
        GroupedHexSuffixRun.as_str(),
        OverlappingDigitSuffix.as_str(),
    ];
    let references = patterns.map(|pattern| {
        regex::Regex::new(pattern).expect("test fixture must compile or produce the expected match")
    });
    let pieces = [
        "0",
        "7",
        "8",
        "3",
        "x",
        "y",
        "q",
        "r",
        "a",
        "f",
        "U",
        "V",
        "W",
        "X",
        "é",
        "٣",
        " ",
        "123x",
        "007q",
        "ffU",
        "aaV",
        "1233",
        "１２３x",
    ];
    let mut state = 0x8946_eb4a_d1f2_3175_u64;
    for round in 0..800 {
        let mut text = String::new();
        for _ in 0..=round % 96 {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            text.push_str(pieces[(state >> 33) as usize % pieces.len()]);
        }
        for (count, reference) in cases.iter().zip(&references) {
            assert_eq!(count(&text), reference.find_iter(&text).count(), "{text:?}");
        }
    }
    for text in [
        "123x456y007q777r".repeat(512),
        "aaVffU".repeat(1024),
        format!("{}xyzqrUVW{}", "x".repeat(4096), "7".repeat(4096)),
    ] {
        for (count, reference) in cases.iter().zip(&references) {
            assert_eq!(count(&text), reference.find_iter(&text).count(), "{text:?}");
        }
    }
}

#[test]
fn prefix_suffix_class_counts_match_reference() {
    let reference = regex::Regex::new(PATTERN)
        .expect("test fixture must compile or produce the expected match");
    let mut valid = Vec::new();
    for suffix in ["", "EQ", "GT", "U"] {
        for final_char in ['B', 'W', 'D', 'Q'] {
            valid.push(format!("VPCMP{suffix}{final_char}"));
        }
    }
    valid.extend(["VCMPPS".to_string(), "VCMPPD".to_string()]);
    for haystack in &valid {
        assert_eq!(PrefixSuffixClasses.count(haystack), 1, "{haystack:?}");
    }

    let adjacent = valid.join("");
    assert_eq!(
        PrefixSuffixClasses.count(&adjacent),
        reference.find_iter(&adjacent).count()
    );
    let dense_misses = "VPCMPVPCMPVPCMP".repeat(16 * 1024);
    for haystack in [
        "",
        "VPCMP",
        "VPCMPEQ",
        "VPCMPEQX",
        "VPCMPGTS",
        "VCMPPB",
        "VPCMPXVPCMPXVPCMPX",
        dense_misses.as_str(),
    ] {
        assert_eq!(
            PrefixSuffixClasses.count(haystack),
            reference.find_iter(haystack).count(),
            "{haystack:?}"
        );
    }
}

#[test]
fn prefix_ambiguity_and_capture_apis_preserve_priority() {
    assert_eq!(
        PrefixAmbiguity
            .find("ABCZ")
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "ABCZ"
    );
    assert_eq!(PrefixAmbiguity.count("ABCXABCZABY"), 3);

    let captures = PrefixSuffixClasses
        .captures("VPCMPGTW")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        captures
            .get(0)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "VPCMPGTW"
    );
    assert_eq!(
        captures
            .get(1)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "GT"
    );
}

#[test]
#[expect(
    clippy::type_complexity,
    reason = "the test matrix records optional match spans and their capture or callback data explicitly"
)]
fn dense_candidates_and_prefix_skips_match_reference() {
    let cases: [(&dyn Fn(&str) -> usize, &str); 4] = [
        (&|haystack| PrefixSuffixClasses.count(haystack), PATTERN),
        (
            &|haystack| PrefixAmbiguity.count(haystack),
            r"AB(?:C)?[XY]|ABC[ZW]",
        ),
        (
            &|haystack| RepeatedLead.count(haystack),
            r"ABA(?:C|DD)?[A-Z]|AAB[0-9]",
        ),
        (&|haystack| TwoLeads.count(haystack), r"ABC[A-Z]|DEC[0-9]"),
    ];
    // Gaps of about 64 bytes move the search between its tiers, and the
    // pieces overlap partial prefixes with the starts that follow them.
    let gaps = [
        "x".repeat(40),
        "x".repeat(64),
        "x".repeat(65),
        "x".repeat(200),
    ];
    let mut pieces = vec![
        "VPCMP", "VPCMPEQ", "VPCMPU", "VCMPP", "VPCMPB", "VCMPPS", "V", "P", "Q", "S", "E", "ABA",
        "ABAB", "ABAC", "ABADD", "AAB", "0", "9", "DD", "AB", "A", "B", "C", "X", "Y", "Z", "W",
        "DEC", "DE", "ABC", "é",
    ];
    pieces.extend(gaps.iter().map(String::as_str));
    let references = cases.map(|(_, pattern)| {
        regex::Regex::new(pattern).expect("test fixture must compile or produce the expected match")
    });
    let mut state = 0x2545_f491_4f6c_dd1d_u64;
    for round in 0..600 {
        let mut haystack = String::new();
        for _ in 0..=round % 64 {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            haystack.push_str(pieces[(state >> 33) as usize % pieces.len()]);
        }
        for ((count, pattern), reference) in cases.iter().zip(&references) {
            assert_eq!(
                count(&haystack),
                reference.find_iter(&haystack).count(),
                "{pattern} {haystack:?}"
            );
        }
    }
}
