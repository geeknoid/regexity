#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

const LONG_TOKEN_PATTERN: &str = r"[A-Za-z0-9+/=_-]{32,}";
const BOUNDED_BASE64_PATTERN: &str =
    r"(?:^|[^A-Za-z0-9+/])(?:[A-Za-z0-9+/]{40,}={0,2})(?:$|[^A-Za-z0-9+/=])";

regex!(LongToken, r"[A-Za-z0-9+/=_-]{32,}", dialect = Rust);
regex!(JavaDigitSpaceTail, r"\d+ .+", dialect = Java);
regex!(MinimumHexRun, r"[A-F0-9]{17,}", dialect = Rust);
regex!(RepeatedSemicolon, r";{2,}", dialect = Rust);
regex!(RepeatedLetter, r"z{3,}", dialect = Rust);
regex!(CapturedRepeatedTilde, r"([~]{4,})", dialect = Rust);
regex!(MinimumPaddedRun, r"[G-Z2-7]{23,}[:;]{0,3}", dialect = Rust);
regex!(SingleWordField, r"#\w+[;,]", dialect = Rust);
regex!(SingleDigitField, r"!\d+[;:]", dialect = Rust);
regex!(OverlappingFieldOpener, r"q\w+[;,]", dialect = Rust);
regex!(
    SeparatedLabel,
    r"[a-z._]+:[a-z._]+\.[a-z]{2,}",
    dialect = Rust
);
regex!(
    SeparatedLabelGo,
    r"[a-z._]+:[a-z._]+\.[a-z]{2,}",
    dialect = Go
);
regex!(HorizontalWhitespace, r"[ \t]{2,}", dialect = Rust);
regex!(
    SpaceRunAlternative,
    r"( {2,})(?: [+*{?]|[^+*{?]|$)",
    dialect = Rust
);
regex!(
    TabRunAlternative,
    r"(\t{3,})(?:\t[+?]|[^+?]|$)",
    dialect = Rust
);
regex!(SingleMinimum, r"[ab]+", dialect = Rust);
regex!(
    RepeatedUnicodePrefix,
    r"(?:αβ|γδ)+\s*[:]*\s+(\d+(?:-\d+)?)",
    dialect = Rust
);
regex!(
    OptionalUnicodePrefix,
    r"(?:αβ|γδε?)+\s*[:]*\s+(\d+(?:-\d+)?)",
    dialect = Rust
);
regex!(
    AsciiIdentifierDotTail,
    r"\b[A-Za-z_][A-Za-z0-9_.]*\b",
    dialect = Rust
);
regex!(
    AsciiIdentifierPunctuationTail,
    r"\b[A-Za-z_][A-Za-z0-9_.-]*\b",
    dialect = Rust
);

#[test]
fn repeated_unicode_prefix_class_guards_preserve_whitespace_and_digit_semantics() {
    for (pattern, count) in [
        (
            RepeatedUnicodePrefix.as_str(),
            (|text| RepeatedUnicodePrefix.count(text)) as fn(&str) -> usize,
        ),
        (
            OptionalUnicodePrefix.as_str(),
            (|text| OptionalUnicodePrefix.count(text)) as fn(&str) -> usize,
        ),
    ] {
        let reference = ::regex::Regex::new(pattern).expect("reference compiles");
        for body in [
            pattern,
            "αβ",
            "γδε",
            "αβγδ 12",
            "γδε: 12-34",
            "αβ:::12",
            "αβ:: ١٢-٣٤",
            "γδ\u{85}12",
            "γδε\u{a0}１２",
            "αβ\u{1680}12",
            "γδ\u{2003}12",
            "αβ\u{2028}12",
            "γδε\u{202f}12",
            "αβ\u{205f}12",
            "γδ\u{3000}12 αβ 34",
            "αβ\u{200b}12",
        ] {
            for padding in [0, 1, 63, 64, 127, 128, 255, 256, 257] {
                let text = format!("{}{body}", ".".repeat(padding));
                for at in text.char_indices().map(|(at, _)| at).chain([text.len()]) {
                    let suffix = &text[at..];
                    assert_eq!(
                        count(suffix),
                        reference.find_iter(suffix).count(),
                        "{pattern:?}/{suffix:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn ascii_identifier_tail_skips_preserve_unicode_boundaries_and_backtracking() {
    for (pattern, count, is_match) in [
        (
            r"\b[A-Za-z_][A-Za-z0-9_.]*\b",
            (|text| AsciiIdentifierDotTail.count(text)) as fn(&str) -> usize,
            (|text| AsciiIdentifierDotTail.is_match(text)) as fn(&str) -> bool,
        ),
        (
            r"\b[A-Za-z_][A-Za-z0-9_.-]*\b",
            (|text| AsciiIdentifierPunctuationTail.count(text)) as fn(&str) -> usize,
            (|text| AsciiIdentifierPunctuationTail.is_match(text)) as fn(&str) -> bool,
        ),
    ] {
        let reference = ::regex::Regex::new(pattern).expect("reference compiles");
        for prefix in ["", ".", "0", "é", "界", "\u{301}", "\u{200c}", " "] {
            for width in [1, 2, 15, 16, 31, 32, 63, 64, 255, 256, 257] {
                for tail in [
                    "", ".", "...", ".b", ".b...", ".b.é", ".é", "é", "é.b", "-b", " ",
                ] {
                    let text = format!("{prefix}{}{tail} x.y..é z...", "a".repeat(width));
                    assert_eq!(
                        count(&text),
                        reference.find_iter(&text).count(),
                        "{pattern:?} {text:?}",
                    );
                    assert_eq!(
                        is_match(&text),
                        reference.is_match(&text),
                        "{pattern:?} {text:?}",
                    );
                }
            }
        }
        for text in ["aé", "a.é", "a.bé", "a.b.cé", "éa", "0a", "a..."] {
            assert_eq!(count(text), reference.find_iter(text).count(), "{text:?}");
            assert_eq!(is_match(text), reference.is_match(text), "{text:?}");
        }
    }
}

#[test]
fn repeated_whitespace_dfa_candidates_preserve_suffix_backtracking() {
    let patterns = [
        (
            r"( {2,})(?: [+*{?]|[^+*{?]|$)",
            (|text| SpaceRunAlternative.count(text)) as fn(&str) -> usize,
            ' ',
        ),
        (
            r"(\t{3,})(?:\t[+?]|[^+?]|$)",
            (|text| TabRunAlternative.count(text)) as fn(&str) -> usize,
            '\t',
        ),
    ];
    for (pattern, count, whitespace) in patterns {
        let reference = ::regex::Regex::new(pattern).expect("reference compiles");
        for offset in [0, 1, 30, 31, 32, 63, 64, 255, 256, 257] {
            for width in 0..=6 {
                for tail in ["", "+", "*", "{", "?", "a", "界", "\n", " +  ?"] {
                    let text = format!(
                        "{}{}{}a{}{}",
                        "x".repeat(offset),
                        whitespace.to_string().repeat(width),
                        tail,
                        whitespace.to_string().repeat(width),
                        tail,
                    );
                    assert_eq!(
                        count(&text),
                        reference.find_iter(&text).count(),
                        "{pattern:?} {text:?}",
                    );
                }
            }
        }
    }
}
regex!(
    UnicodeRecordPunctuation,
    r"[,\x{ff0c};\x{ff1b}\x{3001}\r\n]+",
    dialect = Rust
);
regex!(BridgedRuns, r"x+(.x+)+", dialect = Rust);
regex!(BridgedClass, r"[wx]+(.[wx]+)+", dialect = Rust);
regex!(BridgedDisjoint, r"q+(-q+)+", dialect = Rust);
regex!(BridgedUnicode, r"x+(界x+)+", dialect = Rust);
regex!(PartialBridge, r"[wx]+(w[wx]+)+", dialect = Rust);
regex!(CapturedWhitespace, r"([ \t]{2,})", dialect = Rust);
regex!(
    AsciiExpressionTokens,
    r"^(value\(|[0-9]|[-+*/])+$",
    dialect = Rust
);
regex!(
    AsciiTwoExpressionTokens,
    r"^(value\(|[0-9]){2,}$",
    dialect = Rust
);
regex!(
    PaddedPunctuation,
    r"[;:]+[ \t]*|[ \t]*[;:]+",
    dialect = Rust
);
regex!(
    BoundedPunctuationPadding,
    r"[ \t]{0,2}([;:]{2,})[ \t]{0,3}",
    dialect = Rust
);
regex!(
    AlternatePunctuationMinima,
    r"(\s*[;:]{2,})|([;:]{3,}\s*)",
    dialect = Rust
);
regex!(
    OverlappingPunctuationPadding,
    r"[;:]+[; ]*|[; ]*[;:]+",
    dialect = Rust
);
regex!(
    LazyPunctuationRuns,
    r"[;:]+?[ ]*|[ ]*[;:]+?",
    dialect = Rust
);
regex!(
    BoundedPunctuationRuns,
    r"[;:]{1,2}\s*|\s*[;:]{1,2}",
    dialect = Rust
);
regex!(
    SubsetRun,
    r"\b[A-F][A-F0-9]{3,}(?:_[A-F0-9]+)*\b",
    dialect = Rust
);
regex!(
    OptionalRunSeparator,
    r"\b[A-F]-?[A-F0-9]{2}\b",
    dialect = Rust
);
regex!(
    LiteralOrLongRun,
    r"Build Mark: (<local build>)|([0-9a-fA-F]{24})",
    dialect = Rust
);
regex!(
    BoundedBase64,
    r"(?:^|[^A-Za-z0-9+/])(?:[A-Za-z0-9+/]{40,}={0,2})(?:$|[^A-Za-z0-9+/=])",
    dialect = Rust
);

fn assert_parity(matcher: &impl Regex, pattern: &str, haystack: &str) {
    let reference = regex::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        matcher.count(haystack),
        reference.find_iter(haystack).count(),
        "{haystack:?}"
    );
    assert_eq!(
        matcher
            .find_iter(haystack)
            .map(|matched| matched.as_str())
            .collect::<Vec<_>>(),
        reference
            .find_iter(haystack)
            .map(|matched| matched.as_str())
            .collect::<Vec<_>>(),
        "{haystack:?}"
    );
}

#[test]
fn sparse_unicode_punctuation_preserves_runs_and_shared_lead_bytes() {
    let pattern = r"[,\x{ff0c};\x{ff1b}\x{3001}\r\n]+";
    for padding in [0, 1, 15, 16, 31, 32, 63, 64, 255, 256, 257, 4096] {
        let prefix = "x".repeat(padding);
        for text in [
            prefix.clone(),
            format!("{prefix},;\r\n"),
            format!("{prefix}\u{ff0c}\u{ff1b}\u{3001},x;"),
            format!("{prefix}\u{3000}\u{ff10}"),
            format!("{prefix}\u{3000}\u{3001}\u{ff10}\u{ff0c}"),
            format!("\u{ff0c}{prefix}\u{3001}"),
            format!("{prefix},\u{ff0c};\u{ff1b}\u{3001}\r\n"),
        ] {
            assert_parity(&UnicodeRecordPunctuation, pattern, &text);
        }
    }
}

#[test]
fn repeated_literal_prefilters_preserve_maximal_runs_and_search_boundaries() {
    fn check(matcher: &impl Regex, pattern: &str, byte: char, minimum: usize) {
        let run = byte.to_string().repeat(minimum);
        let isolated = format!("{byte}x");
        for padding in [
            0, 1, 15, 31, 32, 60, 61, 62, 63, 64, 65, 127, 255, 256, 1_024,
        ] {
            let prefix = "x".repeat(padding);
            for text in [
                prefix.clone(),
                isolated.repeat(padding),
                format!("{prefix}{byte}"),
                format!("{prefix}{run}"),
                format!("{prefix}{run}x{run}{byte}"),
                format!("{run}{prefix}{run}"),
                format!("界{prefix}{byte}λ{run}δ{run}"),
                byte.to_string().repeat(padding),
            ] {
                assert_parity(matcher, pattern, &text);
            }
        }
    }
    check(&RepeatedSemicolon, r";{2,}", ';', 2);
    check(&RepeatedLetter, r"z{3,}", 'z', 3);
    check(&CapturedRepeatedTilde, r"([~]{4,})", '~', 4);
}

#[test]
fn required_range_scanners_preserve_native_digit_counts() {
    let reference = regex::Regex::new(r"[0-9]+ .+")
        .expect("test fixture must compile or produce the expected match");
    for text in [
        String::new(),
        "1 a".to_owned(),
        "32 a\n7 b".to_owned(),
        "ordinary prose without a digit".to_owned(),
        "١ value".to_owned(),
        "9 λ界\n٣ value\n8 δ".to_owned(),
        format!("{} text", "7".repeat(4_096)),
        format!("{} 1 value", "x".repeat(4_096)),
    ] {
        let expected = reference
            .find_iter(&text)
            .map(|m| m.range())
            .collect::<Vec<_>>();
        assert_eq!(JavaDigitSpaceTail.count(&text), expected.len(), "{text:?}");
        assert_eq!(
            JavaDigitSpaceTail
                .find_iter(&text)
                .map(|m| m.range())
                .collect::<Vec<_>>(),
            expected,
            "{text:?}"
        );
    }
}

#[test]
fn whole_ascii_proofs_preserve_unicode_rejection_and_multibyte_tokens() {
    for len in [0, 1, 15, 16, 31, 32, 33, 255, 256, 8_192] {
        let digits = "0".repeat(len);
        for text in [
            digits.clone(),
            format!("{digits}value("),
            format!("{digits}界"),
            format!("{digits}\n"),
            format!("{digits}+1/*2-3"),
        ] {
            assert_parity(
                &AsciiExpressionTokens,
                AsciiExpressionTokens.as_str(),
                &text,
            );
            assert_parity(
                &AsciiTwoExpressionTokens,
                AsciiTwoExpressionTokens.as_str(),
                &text,
            );
        }
    }
}

regex!(LongDotOrCr, r"(?:.{12,}|\r)", dialect = Rust);
regex!(
    AsciiIdentTrailingBoundary,
    r"[a-zA-Z_][a-zA-Z0-9_]*\b",
    dialect = Rust
);
regex!(
    AsciiWordPlusTrailingBoundary,
    r"[a-zA-Z0-9_]+\b",
    dialect = Rust
);

#[test]
fn maximal_class_run_with_byte_fallback_preserves_utf8_and_fallback_bytes() {
    for text in [
        String::new(),
        "\r".to_owned(),
        "\r\r\n\r".to_owned(),
        "a".repeat(11),
        "a".repeat(12),
        format!("{}\r{}", "a".repeat(11), "b".repeat(12)),
        format!("{}\r{}\n{}\r", "a".repeat(5), "b".repeat(6), "c".repeat(11)),
        format!("{}\r\n{}", "é".repeat(11), "🦀".repeat(12)),
        format!(
            "{}é\r{}\n\r{}",
            "x".repeat(10),
            "y".repeat(20),
            "z".repeat(12)
        ),
    ] {
        assert_parity(&LongDotOrCr, LongDotOrCr.as_str(), &text);
    }
}

#[test]
fn ascii_word_run_with_trailing_boundary_handles_unicode_tails() {
    for text in [
        "",
        "foo",
        "foo bar_1 9abc",
        "fooé bar_λ baz界 qux!",
        "123fooé _baré a1_🦀",
        "foo+bar foo_bar",
        "éfooé",
    ] {
        assert_parity(
            &AsciiIdentTrailingBoundary,
            AsciiIdentTrailingBoundary.as_str(),
            text,
        );
        assert_parity(
            &AsciiWordPlusTrailingBoundary,
            AsciiWordPlusTrailingBoundary.as_str(),
            text,
        );
    }
}

#[test]
fn disjoint_padding_preserves_run_counts_but_not_find_ranges() {
    fn verify(matcher: &impl Regex) {
        let reference = regex::Regex::new(matcher.as_str())
            .expect("test fixture must compile or produce the expected match");
        let alphabet = [';', ':', ' ', '\t', 'x', '\u{2003}'];
        for len in 0..=4 {
            for mut encoded in 0..alphabet.len().pow(len) {
                let text: String = (0..len)
                    .map(|_| {
                        let character = alphabet[encoded % alphabet.len()];
                        encoded /= alphabet.len();
                        character
                    })
                    .collect();
                assert_eq!(
                    matcher.count(&text),
                    reference.find_iter(&text).count(),
                    "{}: {text:?}",
                    matcher.as_str(),
                );
                assert_eq!(
                    matcher
                        .find_iter(&text)
                        .map(|matched| matched.start()..matched.end())
                        .collect::<Vec<_>>(),
                    reference
                        .find_iter(&text)
                        .map(|matched| matched.start()..matched.end())
                        .collect::<Vec<_>>(),
                    "{}: {text:?}",
                    matcher.as_str(),
                );
            }
        }
    }
    verify(&PaddedPunctuation);
    verify(&BoundedPunctuationPadding);
    verify(&AlternatePunctuationMinima);
    verify(&OverlappingPunctuationPadding);
    verify(&LazyPunctuationRuns);
    verify(&BoundedPunctuationRuns);
}

#[test]
fn alternative_run_covers_preserve_overlaps_and_preferred_match_ends() {
    for text in [
        String::new(),
        LiteralOrLongRun.as_str().to_owned(),
        "Build Mark: <local build>".to_owned(),
        "a".repeat(23),
        "a".repeat(24),
        "a".repeat(49),
        format!("{}Build Mark: <local build>", "a".repeat(23)),
        format!("Build Mark: <local build>{}", "a".repeat(24)),
        "ordinary prose 1234 café — text".repeat(512),
    ] {
        assert_parity(&LiteralOrLongRun, LiteralOrLongRun.as_str(), &text);
    }
}

#[test]
fn mandatory_subset_runs_preserve_optional_separators_and_unicode_boundaries() {
    for text in [
        "",
        "A",
        "A12",
        "A123",
        "A123_FF",
        "AA22 B123F",
        "A123界B234",
        "A-12 B-23",
        "A1B A-1B",
        "A-\u{3000}12",
    ] {
        assert_parity(&SubsetRun, SubsetRun.as_str(), text);
        assert_parity(&OptionalRunSeparator, OptionalRunSeparator.as_str(), text);
    }
}

#[test]
fn maximal_class_runs_count_each_run_once() {
    let below = "A".repeat(31);
    let exact = "A".repeat(32);
    let long = "A".repeat(65_536);
    let separated = format!("{exact}!{exact}?{below}");
    for haystack in ["", "ordinary prose", &below, &exact, &long, &separated] {
        assert_parity(&LongToken, LONG_TOKEN_PATTERN, haystack);
    }
}

#[test]
fn minimum_run_rejections_preserve_byte_lengths_and_padding() {
    for len in [0, 1, 16, 17, 18, 22, 23, 24, 31, 32, 63, 64, 65] {
        let hex = "A".repeat(len);
        let padded = "Q".repeat(len);
        for text in [
            hex.clone(),
            padded.clone(),
            format!("λ{hex}界{hex}"),
            format!("λ{padded}:;界{padded};;;"),
            "界".repeat(len),
        ] {
            assert_parity(&MinimumHexRun, MinimumHexRun.as_str(), &text);
            assert_parity(&MinimumPaddedRun, MinimumPaddedRun.as_str(), &text);
        }
    }
}

#[test]
fn required_separators_preserve_matches_and_dense_repeated_members() {
    for len in [63, 64, 65, 255, 256, 257] {
        for suffix in ["aa:bb.cc", "aa.bb.cc", "aa:bb.c", "λaa:bb.cc界dd:ee.ff"] {
            let text = format!("{}{}", ".".repeat(len - suffix.len()), suffix);
            assert_parity(&SeparatedLabel, SeparatedLabel.as_str(), &text);
            assert_parity(&SeparatedLabelGo, SeparatedLabelGo.as_str(), &text);
        }
    }
    for text in [
        String::new(),
        "aa:aa.aa".to_owned(),
        "aa:aa.aa bb:bb.bb".to_owned(),
        "aa.aa.aa".repeat(1_024),
        format!("{}:aa.aa", "a.".repeat(1_024)),
        format!("λaa:aa.aa界{}:bb.bb", "b.".repeat(1_024)),
        ":aa.aa aa:aa.a aa:aa.aa:bb.bb".to_owned(),
    ] {
        assert_parity(&SeparatedLabel, SeparatedLabel.as_str(), &text);
    }
}

#[test]
fn single_run_byte_fields_preserve_unicode_recovery_and_nonoverlap() {
    for text in [
        String::new(),
        "#".repeat(4_096),
        "!".repeat(4_096),
        "#a;#b, !1;!2:".to_owned(),
        "λ#αβ;界!١٢: qαβ;".to_owned(),
        "qq; qqq, qaqa; qabcqdefx!".to_owned(),
        "##a; !!2; #a!b; !a!3: #a".to_owned(),
        "#a\u{301}; #\u{200c}; !٢}".to_owned(),
        format!("{}#abc;!123:qabc;", "ordinary prose ".repeat(512)),
    ] {
        assert_parity(&SingleWordField, SingleWordField.as_str(), &text);
        assert_parity(&SingleDigitField, SingleDigitField.as_str(), &text);
        assert_parity(
            &OverlappingFieldOpener,
            OverlappingFieldOpener.as_str(),
            &text,
        );
    }
}

#[test]
fn mandatory_bridges_preserve_pure_runs_unicode_and_nonoverlap() {
    let long = "x".repeat(4_096);
    for text in [
        "",
        "x",
        "xx",
        "xxx",
        "xxxx",
        "xx!xx",
        "x!x!x",
        "x!!x",
        "x\nx",
        "x界x界x",
        "xéx",
        "x\u{301}x",
        "q-q-qq qq--q q-q",
        "wxwx xxwwx ww\nww",
        &long,
        &format!("{}x界x", "x!!x ".repeat(512)),
    ] {
        assert_parity(&BridgedRuns, r"x+(.x+)+", text);
        assert_parity(&BridgedClass, r"[wx]+(.[wx]+)+", text);
        assert_parity(&BridgedDisjoint, r"q+(-q+)+", text);
        assert_parity(&BridgedUnicode, r"x+(界x+)+", text);
        assert_parity(&PartialBridge, r"[wx]+(w[wx]+)+", text);
    }
}

#[test]
fn mandatory_bridge_counts_match_randomized_cluster_boundaries() {
    let alphabet = ['w', 'x', 'q', '-', '!', ' ', '\n', '界', 'é', '\u{301}'];
    let mut seed = 0xD1B5_4A32_D192_ED03_u64;
    for _ in 0..256 {
        let mut text = String::new();
        for _ in 0..64 {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            text.push(alphabet[(seed >> 24) as usize % alphabet.len()]);
        }
        assert_parity(&BridgedRuns, r"x+(.x+)+", &text);
        assert_parity(&BridgedClass, r"[wx]+(.[wx]+)+", &text);
        assert_parity(&BridgedDisjoint, r"q+(-q+)+", &text);
        assert_parity(&BridgedUnicode, r"x+(界x+)+", &text);
        assert_parity(&PartialBridge, r"[wx]+(w[wx]+)+", &text);
    }
}

#[test]
fn small_ascii_runs_preserve_thresholds_and_capture_transparency() {
    let whitespace_reference = regex::Regex::new(r"[ \t]{2,}")
        .expect("test fixture must compile or produce the expected match");
    let captured_reference = regex::Regex::new(r"([ \t]{2,})")
        .expect("test fixture must compile or produce the expected match");
    for haystack in [
        "",
        " ",
        "  ",
        "\t\t",
        " \t \t",
        "a  b\t\tc \td",
        "ordinary prose with single spaces",
        &" \t".repeat(32_768),
    ] {
        assert_eq!(
            HorizontalWhitespace.count(haystack),
            whitespace_reference.find_iter(haystack).count(),
            "{haystack:?}"
        );
        assert_eq!(
            CapturedWhitespace.count(haystack),
            captured_reference.find_iter(haystack).count(),
            "{haystack:?}"
        );
        assert_eq!(
            CapturedWhitespace
                .find_iter(haystack)
                .map(|matched| matched.as_str())
                .collect::<Vec<_>>(),
            captured_reference
                .find_iter(haystack)
                .map(|matched| matched.as_str())
                .collect::<Vec<_>>(),
            "{haystack:?}"
        );
    }

    let single_reference = regex::Regex::new(r"[ab]+")
        .expect("test fixture must compile or produce the expected match");
    for haystack in ["", "a", "abba", "a!bb?aba", "ccc", &"ab!".repeat(16_384)] {
        assert_eq!(
            SingleMinimum.count(haystack),
            single_reference.find_iter(haystack).count(),
            "{haystack:?}"
        );
    }
}

#[test]
fn wrapped_runs_preserve_padding_boundaries_and_non_overlap() {
    let below = "A".repeat(39);
    let exact = "A".repeat(40);
    let long = "A".repeat(65_536);
    let adjacent = format!("!{exact}!{exact}?");
    let split_after_bad_padding = format!("{exact}==={exact}!");
    let one_padding = format!("{exact}=");
    let two_padding = format!("{exact}==");
    let three_padding = format!("{exact}===");
    let bounded = format!("!{exact}?");
    let unicode_bounded = format!("é{exact}。");
    let bounded_below = format!("!{below}?");
    for haystack in [
        "",
        &below,
        &exact,
        &one_padding,
        &two_padding,
        &three_padding,
        &bounded,
        &unicode_bounded,
        &bounded_below,
        &long,
        &adjacent,
        &split_after_bad_padding,
        "dense prose with AAAAA and symbols +/= but no sufficiently long token",
    ] {
        assert_parity(&BoundedBase64, BOUNDED_BASE64_PATTERN, haystack);
    }
}
