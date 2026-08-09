//! Semantic checks for the matcher instruction-loss families.

#[expect(
    dead_code,
    reason = "shared benchmark fixtures include unused workloads"
)]
#[path = "../../benches/matcher_loss_families/fixtures.rs"]
mod fixtures;
use regexity::Regex;
use regexity::regex;

regex!(
    HeldOutErrors,
    r"(?i)([A-Za-z]+Failure\b|because|\bfail\b)",
    dialect = Rust
);
regex!(
    DigitStart,
    r"\d+(?:x|y)",
    dialect = Rust,
    force_backend = Nfa
);
regex!(NullableStart, r"\d*x?", dialect = Rust, force_backend = Nfa);
regex!(ContextEnd, r"(?<=[A-Z].{64})\d{4}\z", dialect = DotNet);
regex!(SegmentedColon, r"\b\d+(:\d+)+(/[A-Z]+)?\b", dialect = Rust);
regex!(
    FixedColon,
    r"r?\d+:\d+:\d+(?:/[A-F0-9]+(?::[A-F0-9]+)*)?(?:@[a-z]+(?::[a-z]+)*)?",
    dialect = Rust
);
regex!(
    PrefixedAsciiRuns,
    r"[$%]?(?:q[xy][a-c]+|w[uv][d-f]+|[a-f][a-f_]*)",
    dialect = Rust
);
regex!(
    BoundedBeforeUnbounded,
    r"\b[0-9]{6,12}\b|\b[0-9]+:[0-9]+\b",
    dialect = Rust
);
regex!(
    ByteStart,
    r"[\x80-\xff]+z",
    bytes,
    dialect = Rust,
    force_backend = Nfa
);

macro_rules! check {
    ($matcher:expr, $text:expr, $reference:expr) => {{
        let text = $text;
        let reference = $reference;
        let spans: Vec<_> = reference
            .find_iter(text)
            .map(|m| (m.start(), m.end()))
            .collect();
        assert_eq!($matcher.count(text), spans.len(), "{text:?}");
        assert_eq!(
            $matcher
                .find_iter(text)
                .map(|m| (m.start(), m.end()))
                .collect::<Vec<_>>(),
            spans,
            "{text:?}"
        );
        let captures = reference.captures(text).map(|c| {
            c.iter()
                .map(|m| m.map(|m| (m.start(), m.end())))
                .collect::<Vec<_>>()
        });
        assert_eq!(
            $matcher.captures(text).map(|c| {
                c.iter()
                    .map(|m| m.map(|m| (m.start(), m.end())))
                    .collect::<Vec<_>>()
            }),
            captures,
            "{text:?}"
        );
    }};
}

#[test]
fn loss_families_preserve_spans_captures_and_count() {
    for (index, fixture) in fixtures::ORDINARY.iter().enumerate() {
        let reference = regex::Regex::new(fixture.pattern).expect("fixture pattern compiles");
        for regime in [
            "empty",
            "valid",
            "unicode-valid",
            "near-miss",
            "a-run-256",
            "literal-dense",
        ] {
            let text = fixtures::input(fixture, regime);
            match index {
                0 => check!(fixtures::ErrorDetector, &text, &reference),
                1 => check!(fixtures::EndDigits, &text, &reference),
                2 => check!(fixtures::NumericAlternation, &text, &reference),
                3 => check!(fixtures::SemanticVersion, &text, &reference),
                4 => check!(fixtures::NumericVersion, &text, &reference),
                5 => check!(fixtures::Integer, &text, &reference),
                _ => unreachable!(),
            }
        }
    }
}

#[test]
fn unicode_count_fallback_preserves_matches_and_misses() {
    let reference = regex::Regex::new(fixtures::ERROR.pattern).expect("fixture pattern compiles");
    for text in [
        "é ERROR αError caused by",
        "界xxcaused by suffix αERR",
        "abcExceptioné abcException ",
        "é :١٢:٣٤: .go:١٢",
    ] {
        check!(fixtures::ErrorDetector, text, &reference);
    }
    for text in [
        format!("{}é", "a".repeat(4096)),
        format!("é{} caused by", "a".repeat(4096)),
        "\u{e9}Errorx \u{17f}Exception \u{212a}Error cau\u{17f}ed by exit \u{17f}tatus \u{661} ".repeat(16),
        "\u{754c}ERROR\u{754c} ERROR\u{301} :\u{661}:\u{662}: x.go:\u{663} exit status \u{661} exit status 1 ".repeat(16),
        "\u{2003}at FATAL\r\n\u{2028}File \"α\"\n\u{200d}WARN ".repeat(16),
        "\u{3b1}\u{301}\u{200d}ERR xException\u{e9} xError\u{200c} PANIC\u{203f} ".repeat(16),
    ] {
        assert_eq!(
            fixtures::ErrorDetector.count(&text),
            reference.find_iter(&text).count()
        );
    }
    let alphabet = ["é", "١", "\u{301}", "\u{2003}", "E", " ", ":"];
    for index in 0..alphabet.len().pow(4) {
        let mut text = String::from("é ");
        let mut digits = index;
        for _ in 0..4 {
            text.push_str(alphabet[digits % alphabet.len()]);
            digits /= alphabet.len();
        }
        text.push_str(&"a".repeat(256));
        assert_eq!(
            fixtures::ErrorDetector.count(&text),
            reference.find_iter(&text).count(),
            "{text:?}"
        );
    }
}

#[test]
fn end_digits_preserve_unicode_and_final_anchor_semantics() {
    let reference = regex::Regex::new(fixtures::END.pattern).expect("fixture pattern compiles");
    for text in [
        "1234",
        "x ١٢٣٤",
        "x 𝟙𝟚𝟛𝟜",
        "1234\n",
        "12345",
        "x1234",
        "١٢٣",
        "é 12345",
        "é 1234",
        "é1234",
        "\u{301}1234",
        "\u{200d}1234",
        "\u{2003}1234",
        "é ١٢34",
        "𝟙234",
    ] {
        check!(fixtures::EndDigits, text, &reference);
    }
    for padding in 0..20 {
        for suffix in [
            " 1234",
            " \u{0661}\u{0662}\u{0663}\u{0664}",
            " \u{1d7d9}\u{1d7da}\u{1d7db}\u{1d7dc}",
        ] {
            let text = "\u{e9}".repeat(256 + padding) + suffix;
            check!(fixtures::EndDigits, &text, &reference);
        }
    }
}

#[test]
fn bounded_end_guards_preserve_distant_lookbehind_requirements() {
    let text = "A".to_owned() + &"x".repeat(64) + "1234";
    assert_eq!(ContextEnd.count(&text), 1);
    assert_eq!(
        ContextEnd.find(&text).map(|m| (m.start(), m.end())),
        Some((65, 69))
    );
}

#[test]
fn held_out_error_suffixes_preserve_internal_alternatives() {
    let reference = regex::Regex::new(r"(?i)([A-Za-z]+Failure\b|because|\bfail\b)")
        .expect("fixture pattern compiles");
    for text in [
        "abcFailure",
        "xxbecause suffix",
        "FAIL abcFailure",
        "xFailurex",
        "becauseFailure",
    ] {
        check!(HeldOutErrors, text, &reference);
    }
    let miss = "a".repeat(4096);
    check!(HeldOutErrors, &miss, &reference);
    for text in [
        "\u{e9} xFailure because FAIL\u{301} \u{17f}Failure ".repeat(16),
        format!("{}é becauseFailure", "a".repeat(4096)),
    ] {
        check!(HeldOutErrors, &text, &reference);
    }
}

#[test]
fn native_start_scans_preserve_unicode_and_nullable_positions() {
    let digit_reference = regex::Regex::new(r"\d+(?:x|y)").expect("fixture pattern compiles");
    let nullable_reference = regex::Regex::new(r"\d*x?").expect("fixture pattern compiles");
    for text in ["a123x", "a١٢x", "a𝟙𝟚y", "a١x١y", "x", "", "é١y", "0z9x"] {
        check!(DigitStart, text, &digit_reference);
        check!(NullableStart, text, &nullable_reference);
    }

    let byte_reference =
        regex::bytes::Regex::new(r"(?-u:[\x80-\xff]+z)").expect("fixture pattern compiles");
    for text in [
        b"abc\x80\xffz".as_slice(),
        b"\xffz\x80z".as_slice(),
        b"\xc3\xa9z".as_slice(),
    ] {
        let expected: Vec<_> = byte_reference
            .find_iter(text)
            .map(|m| (m.start(), m.end()))
            .collect();
        assert_eq!(ByteStart.count(text), expected.len());
        assert_eq!(
            ByteStart
                .find_iter(text)
                .map(|m| (m.start(), m.end()))
                .collect::<Vec<_>>(),
            expected
        );
    }
}

#[test]
fn scalar_segment_counts_preserve_backtracking_and_unicode_boundaries() {
    let version = regex::Regex::new(fixtures::VERSION.pattern).expect("fixture compiles");
    let colon = regex::Regex::new(r"\b\d+(:\d+)+(/[A-Z]+)?\b").expect("fixture compiles");
    for text in [
        "١.٢",
        "𝟙.𝟚.𝟛-β",
        "١.٢.٣x",
        "١.٢x.٣.٤",
        "a١.٢.٣",
        "١.٢-",
        "١.٢-a",
        "١.٢-\u{301}",
        "١.٢-\u{200d}",
        "١.٢\u{301}.٣.٤",
        "١.٢.٣x.٤.٥",
        "١.٢--٣.٤",
        "é 1.2.3x 4.5-β",
        "١:٢:٣x ٤:٥/β",
        "١:٢/ABC",
        "١:٢/ABx",
        "\u{301}١.٢.٣ ٤.٥",
    ] {
        check!(fixtures::NumericVersion, text, &version);
        check!(SegmentedColon, text, &colon);
    }
    let alphabet = ["١", ".", "-", "a", " ", "𝟙", "\u{301}"];
    for index in 0..alphabet.len().pow(4) {
        let mut text = String::from("é ");
        let mut digits = index;
        for _ in 0..4 {
            text.push_str(alphabet[digits % alphabet.len()]);
            digits /= alphabet.len();
        }
        assert_eq!(
            fixtures::NumericVersion.count(&text),
            version.find_iter(&text).count(),
            "{text:?}"
        );
    }
}

#[test]
#[expect(
    clippy::too_many_lines,
    reason = "the test keeps its table fixture and all dependent assertions together"
)]
fn segment_candidates_preserve_ascii_boundaries_and_failed_runs() {
    let version = regex::Regex::new(fixtures::VERSION.pattern).expect("fixture compiles");
    let colon = regex::Regex::new(r"\b\d+(:\d+)+(/[A-Z]+)?\b").expect("fixture compiles");
    for text in [
        "x123.456.789x ",
        "x1.2x3.4 ",
        "x1.2_3.4 ",
        "x1.2x.3.4 ",
        "x1.2x\0 3.4 ",
        "x1.2.3x.4.5_ 6.7 ",
        "x1.2x...3.4-rc ",
        "x1.2x\0.3.4x 5.6 ",
        "x1.2x",
        "123.456.789x ",
        "x123.456.789 ",
        "x123..456.789 ",
        "x123.x456.789.123 ",
        "x123.456.789.123x ",
        "x123.456.789-rc.123.456 ",
        "x123.456x.789.123 ",
        "x123.456.789..123.456 ",
        "123.456-abc.789.123 ",
        "123.456.789x.123.456 ",
        "_123.456 123.456_ 123.456- ",
        "x123:456:789x 123:456/ABx:789:123 ",
    ] {
        let long = text.repeat(256);
        assert_eq!(
            fixtures::NumericVersion.count(&long),
            version.find_iter(&long).count(),
            "{text:?}"
        );
        assert_eq!(
            SegmentedColon.count(&long),
            colon.find_iter(&long).count(),
            "{text:?}"
        );
    }
    for text in [
        "1.2.3x.4.5",
        "x1.2.3 4.5",
        "1..2.3",
        "1.2.3x 4.5-a",
        "1.2-.3.4",
        "1.2-abc.3.4",
        "1:2:3x 4:5/ABC",
        "1:2/ABx:3:4",
        "1:2/:3:4",
        "1:2/ABC:3:4",
    ] {
        check!(fixtures::NumericVersion, text, &version);
        check!(SegmentedColon, text, &colon);
    }

    for regime in [
        "version-dense",
        "version-punctuation",
        "version-digit-near",
        "version-boundary-near",
        "version-chain",
        "version-unicode-prose",
    ] {
        let text = fixtures::input(&fixtures::VERSION, regime);
        assert_eq!(
            fixtures::NumericVersion.count(&text),
            version.find_iter(&text).count(),
            "{regime}"
        );
    }
    for index in 0..8usize.pow(3) {
        let mut digits = index;
        let mut fragment = String::new();
        for _ in 0..3 {
            fragment.push_str(["1", ".", "-", "x", " ", ":", "/", "A"][digits % 8]);
            digits /= 8;
        }
        let text = format!("x1.{}1.2-rc 3:4/AB", fragment.repeat(128));
        assert_eq!(
            fixtures::NumericVersion.count(&text),
            version.find_iter(&text).count(),
            "{fragment:?}"
        );
        assert_eq!(
            SegmentedColon.count(&text),
            colon.find_iter(&text).count(),
            "{fragment:?}"
        );
    }
    let alphabet = ["1", ".", "-", "x", " ", ":", "/", "A"];
    for index in 0..alphabet.len().pow(5) {
        let mut text = String::new();
        let mut digits = index;
        for _ in 0..5 {
            text.push_str(alphabet[digits % alphabet.len()]);
            digits /= alphabet.len();
        }
        assert_eq!(
            fixtures::NumericVersion.count(&text),
            version.find_iter(&text).count(),
            "{text:?}"
        );
        assert_eq!(
            SegmentedColon.count(&text),
            colon.find_iter(&text).count(),
            "{text:?}"
        );
    }
}

#[test]
fn fixed_segment_candidates_preserve_optional_prefixes_and_suffix_priority() {
    fn short_inputs(
        alphabet: &[&str],
        width: u32,
        count: fn(&str) -> usize,
        reference: &regex::Regex,
    ) {
        for index in 0..alphabet.len().pow(width) {
            let mut text = String::new();
            let mut digits = index;
            for _ in 0..width {
                text.push_str(alphabet[digits % alphabet.len()]);
                digits /= alphabet.len();
            }
            assert_eq!(count(&text), reference.find_iter(&text).count(), "{text:?}");
        }
    }
    let semver = regex::Regex::new(fixtures::SEMVER.pattern).expect("fixture compiles");
    let colon =
        regex::Regex::new(r"r?\d+:\d+:\d+(?:/[A-F0-9]+(?::[A-F0-9]+)*)?(?:@[a-z]+(?::[a-z]+)*)?")
            .expect("fixture compiles");
    for text in [
        "1.2.3.4.5.6",
        "12.34",
        "v123.45.6 V1.2.3",
        "a1.2.3b",
        "1.2.3-rc..1+build.4",
        "1.2.3-+build",
        "1.2.3+build-rc",
        "1.2.3--.---+b",
        "١.٢.٣-rc.1+build 𝟙.𝟚.𝟛",
        "١.٢.٣\u{301}.٤.٥.٦",
        "r١:٢:٣/A:F@abc:def",
        "١:٢:٣/A:G@abc",
        "r1:2:3/AF@abc:XYZ 4:5:6@a:b",
    ] {
        check!(fixtures::SemanticVersion, text, &semver);
        check!(FixedColon, text, &colon);
    }
    for regime in [
        "semver-dense",
        "semver-dots",
        "semver-incomplete",
        "semver-chain",
        "semver-suffix",
        "semver-suffix-near",
        "semver-suffix-unbroken",
        "semver-unicode",
        "semver-unicode-prose",
    ] {
        let text = fixtures::input(&fixtures::SEMVER, regime);
        assert_eq!(
            fixtures::SemanticVersion.count(&text),
            semver.find_iter(&text).count(),
            "{regime}"
        );
    }
    short_inputs(
        &["1", ".", "-", "+", "v", "x", " "],
        6,
        |text| fixtures::SemanticVersion.count(text),
        &semver,
    );
    short_inputs(
        &["1", ":", "/", "@", "A", "a", "r", " "],
        5,
        |text| FixedColon.count(text),
        &colon,
    );
    short_inputs(
        &["١", ".", "-", "+", "𝟙", "v", "\u{301}"],
        5,
        |text| fixtures::SemanticVersion.count(text),
        &semver,
    );
}

#[test]
fn error_count_acceleration_preserves_exits_assertions_and_suffix_priority() {
    let reference = regex::Regex::new(fixtures::ERROR.pattern).expect("fixture compiles");
    for fragment in [
        "aAbBcCdDgGiIlLmMnNoOuUrRtTvVxX",
        "causErrorException",
        "causedErrorxExceptionx",
        "ExceptionErrorcaused",
    ] {
        for width in [16, 17, 31, 255, 256, 257, 4096] {
            let prefix: String = fragment.chars().cycle().take(width).collect();
            for suffix in [
                "",
                "Error",
                "Exception",
                "Errorx",
                "Exception_",
                "caused by",
                " byx",
                " by Error",
                " WARN",
                "\n at x",
                "é TypeError",
            ] {
                let text = format!("{prefix}{suffix} {}TypeError", fragment.repeat(32));
                check!(fixtures::ErrorDetector, text.as_str(), &reference);
            }
        }
    }
    for fragment in [
        "TypeError OtherException ",
        "TypeErrorx OtherException_ WARN FATAL ",
        "xErrorx xException_ caused by ",
        "\tat TypeError\n File \"x\" :12:34: x.go:12 ",
    ] {
        for suffix in ["", "TypeError", "OtherExceptionx", " WARN", "\n"] {
            let text = fragment.repeat(32) + suffix;
            check!(fixtures::ErrorDetector, text.as_str(), &reference);
        }
    }
    for width in [
        0, 1, 2, 7, 8, 9, 15, 16, 63, 64, 65, 127, 128, 129, 255, 256, 257, 1024,
    ] {
        for byte in ['a', 'C', 'E', 'x', ' ', '0'] {
            let prefix = byte.to_string().repeat(width);
            for suffix in [
                "",
                "Error",
                "Errorx",
                "Exception",
                "Exception_",
                "caused by",
                " caused by",
                " x.go:١",
                " :١:٢:",
                "é TypeError",
                "\u{212a}Error",
                "ſException",
                "\n FATAL",
            ] {
                let text = format!("{prefix}{suffix}");
                check!(fixtures::ErrorDetector, text.as_str(), &reference);
            }
        }
    }
    for regime in [
        "error-mixed-letters",
        "error-suffix-dense",
        "error-suffix-near",
        "error-prefix-long",
        "error-branches",
        "error-unicode-folded",
        "error-unicode-prose",
        "error-unicode-hit",
        "error-unicode-near",
        "error-minimal-prefix",
        "error-punctuation-hit",
        "error-delayed-punctuation",
    ] {
        let text = fixtures::input(&fixtures::ERROR, regime);
        assert_eq!(
            fixtures::ErrorDetector.count(&text),
            reference.find_iter(&text).count(),
            "{regime}"
        );
    }
    let alphabet = ['a', 'e', 'r', 'o', 'c', ' ', ':', '\n'];
    for mut index in 0..alphabet.len().pow(5) {
        let mut text = String::new();
        for _ in 0..5 {
            text.push(alphabet[index % alphabet.len()]);
            index /= alphabet.len();
        }
        assert_eq!(
            fixtures::ErrorDetector.count(&text),
            reference.find_iter(&text).count(),
            "{text:?}"
        );
    }
}

#[test]
fn numeric_alternation_count_preserves_bounded_ends_and_escaped_components() {
    let reference = regex::Regex::new(fixtures::ALTERNATION.pattern).expect("fixture compiles");
    for regime in [
        "alternation-long-digits",
        "alternation-date-prefix",
        "alternation-escaped-long",
        "alternation-dash-long",
        "alternation-dense-dates",
        "alternation-widths",
        "alternation-unicode",
        "alternation-ordinary-dots",
        "alternation-boundary",
        "alternation-unicode-long",
    ] {
        let text = fixtures::input(&fixtures::ALTERNATION, regime);
        check!(fixtures::NumericAlternation, text.as_str(), &reference);
    }
    let held =
        regex::Regex::new(r"\b[0-9]{6,12}\b|\b[0-9]+:[0-9]+\b").expect("held-out fixture compiles");
    for length in [64, 65, 255, 256, 257] {
        for prefix in ["Fatal", "_word", "x123456x"] {
            for middle in [" ", "\n", "\0", "_", "x"] {
                let text = format!("{prefix} 123456{middle}12\\.34");
                let text = format!("{text:width$}123456", width = length - 6);
                assert_eq!(text.len(), length);
                check!(fixtures::NumericAlternation, text.as_str(), &reference);
                check!(BoundedBeforeUnbounded, text.as_str(), &held);
            }
        }
    }
    for width in [1, 5, 6] {
        for separator in [".", " ", "\n", "\0", "\\."] {
            for suffix in ["123456", "12\\.34-rc", "123456:12", "123456x", "١٢٣٤٥٦"] {
                let text = format!(
                    "{}{suffix}",
                    format!("{}{separator}", "2".repeat(width)).repeat(128)
                );
                check!(fixtures::NumericAlternation, text.as_str(), &reference);
                check!(BoundedBeforeUnbounded, text.as_str(), &held);
            }
        }
    }
    for width in [
        0, 1, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 63, 64, 65, 127, 128, 129, 255, 256, 257,
        4096,
    ] {
        let digits = "2".repeat(width);
        for text in [
            digits.clone(),
            format!("{digits}\\.123-rc"),
            format!("{digits}-123456\\.78"),
            format!("x{digits}\\.{digits}x"),
            format!("{digits}:12"),
            format!("{digits}é"),
        ] {
            check!(fixtures::NumericAlternation, text.as_str(), &reference);
            check!(BoundedBeforeUnbounded, text.as_str(), &held);
        }
    }
    for text in [
        "x123456x _123456 123456x 123456_ 123456 ".repeat(32),
        "12.34 1.2.3 12\\.34 ".repeat(32),
        format!("{}123456", "x123456x ".repeat(64)),
        format!("{}x123456x", "_123456x 123456 ".repeat(32)),
        format!("{}20123456", "x123456x\0_123456x\n".repeat(32)),
        format!("{}123456:12", "123456:123456x ".repeat(32)),
        format!("{}12\\.34x.56", "12345678_ 12\\.34-rc ".repeat(32)),
        "٢٠١٢٣٤٥٦ ١٢٣٤٥٦ ١٢\\.٣٤-rc ".repeat(64),
        "é١٢٣٤٥٦ ١٢٣٤٥٦\u{301} ١٢٣٤٥٦_ ١٢٣٤٥٦ ".repeat(32),
        "𝟙𝟚\\.𝟛𝟜-β ١٢-٣٤٥٦٧٨\\.٩ ١٢.٣٤ ".repeat(32),
        "٢٠١٢٣٤٥٦x 20123456 19123456 ١٢٣٤٥٦٧٨٩ ".repeat(32),
        format!("{}\\.١٢٣-β", "٢".repeat(4096)),
        format!("{}é", "٢".repeat(4096)),
    ] {
        check!(fixtures::NumericAlternation, text.as_str(), &reference);
        check!(BoundedBeforeUnbounded, text.as_str(), &held);
    }
    let alphabet = ["١", "\\.", "-", "x", " ", "\u{301}", "."];
    for index in 0..alphabet.len().pow(4) {
        let mut text = String::from("é ");
        let mut digits = index;
        for _ in 0..4 {
            text.push_str(alphabet[digits % alphabet.len()]);
            digits /= alphabet.len();
        }
        text.push_str(&"٢".repeat(256));
        assert_eq!(
            fixtures::NumericAlternation.count(&text),
            reference.find_iter(&text).count(),
            "{text:?}"
        );
    }
}

#[test]
fn integer_count_preserves_prefix_priority_signs_and_decimal_fallback() {
    let reference = regex::Regex::new(fixtures::INTEGER.pattern).expect("fixture compiles");
    for regime in [
        "integer-dense",
        "integer-long-decimal",
        "integer-long-hex",
        "integer-long-binary",
        "integer-invalid-prefix",
        "integer-overlap",
        "integer-signs",
        "integer-unicode",
        "integer-near",
        "integer-minimal",
    ] {
        let text = fixtures::input(&fixtures::INTEGER, regime);
        check!(fixtures::Integer, text.as_str(), &reference);
    }
    for text in [
        "",
        "+",
        "--1",
        "++0xabc",
        "0x",
        "0xg",
        "0b2",
        "0o8",
        "0x_",
        "-0b_",
        "0b10210",
        "0o7789",
        "0x_0o_",
        "0Xaa___ 00_1",
        "é-42١0b10",
        "١٢٣",
    ] {
        check!(fixtures::Integer, text, &reference);
    }
    for width in [0, 1, 7, 8, 9, 15, 16, 255, 256, 257, 4096] {
        for (prefix, byte, suffix) in [
            ("0x", 'a', "g"),
            ("0b", '1', "2"),
            ("+0o", '7', "8"),
            ("-", '9', "_é"),
        ] {
            let text = format!("{prefix}{}{suffix}", byte.to_string().repeat(width));
            check!(fixtures::Integer, text.as_str(), &reference);
        }
    }

    for width in [0, 1, 8, 511, 512, 513, 1023, 1024, 1025] {
        for byte in ['x', '\0'] {
            for suffix in ["", "-0xabc", "0xg 42"] {
                let text = format!(
                    "{}{suffix}{}",
                    byte.to_string().repeat(width),
                    byte.to_string().repeat(2048),
                );
                check!(fixtures::Integer, text.as_str(), &reference);
            }
        }
    }

    let held = regex::Regex::new(r"[$%]?(?:q[xy][a-c]+|w[uv][d-f]+|[a-f][a-f_]*)")
        .expect("held-out fixture compiles");
    for text in ["$qxabc", "%wuddff", "qyc_a", "$qu", "qxa__df", "é%wvdéabc"] {
        check!(PrefixedAsciiRuns, text, &held);
    }
    let counts: [fn(&str) -> usize; 2] = [
        |text| fixtures::Integer.count(text),
        |text| PrefixedAsciiRuns.count(text),
    ];
    let alphabets = [
        ['0', '1', 'b', 'x', '_', '+', '-', ' '],
        ['q', 'x', 'w', 'u', 'a', 'd', '$', ' '],
    ];
    for ((count, reference), alphabet) in counts.into_iter().zip([&reference, &held]).zip(alphabets)
    {
        for mut ordinal in 0..alphabet.len().pow(5) {
            let mut text = String::new();
            for _ in 0..5 {
                text.push(alphabet[ordinal % alphabet.len()]);
                ordinal /= alphabet.len();
            }
            assert_eq!(count(&text), reference.find_iter(&text).count(), "{text:?}");
        }
    }
}
