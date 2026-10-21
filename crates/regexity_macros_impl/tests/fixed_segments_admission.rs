//! Structural fixed-ASCII-segment admission and calibration provenance.

use regexity_macros_impl::dialect::Dialect;
use regexity_macros_impl::{CodegenFacts, PlanBackend, RegexBuilder, WorkCalibration};

fn pattern(width: usize, repetitions: usize, delimiter: &str) -> String {
    format!("(?:[A-F0-9]{{{width}}}{delimiter}){{{repetitions}}}[A-F0-9]{{{width}}}")
}

fn reporting(builder: &RegexBuilder) -> (String, CodegenFacts) {
    let (tokens, facts) = builder
        .build_reporting()
        .expect("admission fixture must compile, even when the scanner is ineligible");
    (tokens.to_string().split_whitespace().collect(), facts)
}

fn has_fixed_segments_scanner(tokens: &str) -> bool {
    // Span is shared by unrelated families; also identify this scanner's body.
    tokens.contains("fnvalid(candidate:&[u8])->bool")
        && tokens.contains("letfinal_start=")
        && tokens.contains("find_byte_set(bytes,at,&[")
}

fn assert_admitted(builder: &RegexBuilder, width: usize, repetitions: usize, delimiter: u8) {
    let (tokens, facts) = reporting(builder);
    assert!(has_fixed_segments_scanner(&tokens), "{builder:?}");
    assert_eq!(facts.backends.chosen, PlanBackend::Span, "{builder:?}");
    assert_eq!(facts.plans.find.backend, PlanBackend::Span, "{builder:?}");
    let segments = repetitions + 1;
    let minimum = width * segments + repetitions;
    assert!(
        tokens.contains(&format!("pubconstMIN_LEN:usize={minimum};")),
        "{builder:?}"
    );
    assert!(
        tokens.contains(&format!("letfinal_start=({segments}-1)*({width}+1);")),
        "{builder:?}"
    );
    for segment in 1..segments {
        let offset = segment * (width + 1) - 1;
        assert!(
            tokens.contains(&format!("candidate[{offset}]!={delimiter}")),
            "{builder:?}: missing separator check {segment}"
        );
    }
    let expected = if width == 8 && repetitions == 9 && delimiter == b'-' {
        WorkCalibration::MeasuredHeldOut
    } else {
        WorkCalibration::LoweringDerived
    };
    assert_eq!(facts.work.calibration, expected, "{builder:?}");
}

fn assert_declined(builder: &RegexBuilder) {
    let (tokens, _) = reporting(builder);
    assert!(!has_fixed_segments_scanner(&tokens), "{builder:?}");
}

#[test]
fn all_72_dimensions_select_the_scanner_with_honest_provenance() {
    for width in 1..=8 {
        for repetitions in 1..=9 {
            for delimiter in [b':', b'/', b'-', b'_'] {
                let expression = pattern(width, repetitions, &char::from(delimiter).to_string());
                let builder = RegexBuilder::new("FixedSegmentsGrid", expression);
                assert_admitted(&builder, width, repetitions, delimiter);
            }
        }
    }
}

#[test]
fn reduced_single_sets_and_flattened_single_repetitions_are_admitted() {
    for (expression, width, repetitions) in [
        (r"[A-F0-9]:[A-F0-9]", 1, 1),
        (r"(?:[A-F0-9]:){2}[A-F0-9]", 1, 2),
        (r"[A-F0-9]{2}:[A-F0-9]{2}", 2, 1),
        (r"(?:(?:[A-F0-9]{1}):){1}(?:[A-F0-9]{1})", 1, 1),
    ] {
        let builder = RegexBuilder::new("ReducedFixedSegments", expression);
        assert_admitted(&builder, width, repetitions, b':');
    }
}

#[test]
fn equivalent_class_spellings_are_structural_not_pattern_string_whitelists() {
    for class in ["[0-9A-F]", "[ABCDEF0123456789]", "[A-C D-F0-9]"] {
        let expression = format!("(?:{class}{{3}}/){{4}}{class}{{3}}");
        let builder = RegexBuilder::new("EquivalentFixedSegments", expression)
            .ignore_whitespace(class.contains(' '));
        assert_admitted(&builder, 3, 4, b'/');
        let reference = regex::RegexBuilder::new(&format!(r"\A{class}\z"))
            .ignore_whitespace(class.contains(' '))
            .build()
            .expect("Rust class spelling");
        for byte in 0u8..=127 {
            assert_eq!(
                reference.is_match(&char::from(byte).to_string()),
                matches!(byte, b'A'..=b'F' | b'0'..=b'9'),
                "{class}: byte {byte}"
            );
        }
        let (tokens, _) = reporting(&builder);
        assert_eq!(
            tokens
                .matches("matches!(*byte,b'A'..=b'F'|b'0'..=b'9')")
                .count(),
            2,
            "both final and preceding segments must use the exact class: {class}"
        );
    }
    let equivalent_measured = RegexBuilder::new(
        "EquivalentMeasuredSegments",
        r"(?:[0-9A-F]{8}-){9}[0-9A-F]{8}",
    );
    assert_admitted(&equivalent_measured, 8, 9, b'-');
}

#[test]
fn significant_class_spaces_decline_the_hex_scanner() {
    for (class, extended) in [
        ("[A-C D-F0-9]", false),
        (r"[A-C\ D-F0-9]", true),
        (r"(?-x:[A-C D-F0-9])", true),
    ] {
        let expression = format!("(?:{class}{{3}}/){{4}}{class}{{3}}");
        let builder =
            RegexBuilder::new("SignificantClassSpace", &expression).ignore_whitespace(extended);
        assert_declined(&builder);
        let reference = regex::RegexBuilder::new(&format!(r"\A{expression}\z"))
            .ignore_whitespace(extended)
            .build()
            .expect("significant-space control");
        assert!(reference.is_match("A  /A  /A  /A  /A  "));
        assert!(reference.is_match("ABC/DEF/012/345/678"));
        assert!(!reference.is_match("ABG/DEF/012/345/678"));
    }
    // Unlike Rust, Python x-mode retains unescaped class whitespace.
    assert_declined(
        &RegexBuilder::new(
            "PythonSignificantClassSpace",
            "(?:[A-C D-F0-9]{3}/){4}[A-C D-F0-9]{3}",
        )
        .dialect(Dialect::Python)
        .ignore_whitespace(true),
    );
    let ignored = regex::Regex::new(r"(?x:\A(?:[A-C D-F0-9]{3}/){4}[A-C D-F0-9]{3}\z)")
        .expect("Rust extended class control");
    assert!(ignored.is_match("ABC/DEF/012/345/678"));
    assert!(!ignored.is_match("A  /A  /A  /A  /A  "));
}

#[test]
fn mismatched_or_nonexact_hex_runs_are_declined() {
    for expression in [
        r"(?:[A-F0-9]{2}:){2}[A-F0-9]{3}",
        r"(?:[A-F0-9]{2}:){2}[A-Fa-f0-9]{2}",
        r"(?:[A-Fa-f0-9]{2}:){2}[A-F0-9]{2}",
        r"(?:[A-G0-9]{2}:){2}[A-G0-9]{2}",
        r"(?:[A-E0-9]{2}:){2}[A-E0-9]{2}",
        r"(?:[a-f0-9]{2}:){2}[a-f0-9]{2}",
        r"(?:[A-F0-9\x{100}]{2}:){2}[A-F0-9\x{100}]{2}",
        r"(?:[A-F0-9]{1,2}:){2}[A-F0-9]{2}",
        r"(?:[A-F0-9]{2}:){1,2}[A-F0-9]{2}",
        r"(?:[A-F0-9]{9}:){2}[A-F0-9]{9}",
        r"(?:[A-F0-9]{2}:){10}[A-F0-9]{2}",
    ] {
        assert_declined(&RegexBuilder::new("NonExactFixedSegments", expression));
    }
    assert_declined(
        &RegexBuilder::new("FoldedFixedSegments", pattern(2, 2, ":")).case_insensitive(true),
    );
}

#[test]
fn separators_must_be_one_ascii_character_outside_the_hex_class() {
    for delimiter in ["A", "F", "0", "9", r"\x{e9}", "::", "[:/]"] {
        let expression = pattern(2, 2, delimiter);
        assert_declined(&RegexBuilder::new("InvalidFixedSeparator", expression));
    }
    // Other letters are legal: exclusion from HEX, not punctuation, is the rule.
    for delimiter in [b'G', b'a', b'z'] {
        let expression = pattern(2, 2, &char::from(delimiter).to_string());
        assert_admitted(
            &RegexBuilder::new("ExcludedAsciiSeparator", expression),
            2,
            2,
            delimiter,
        );
    }
}

#[test]
fn captures_and_anchors_do_not_enter_the_capture_free_unanchored_scanner() {
    for expression in [
        r"([A-F0-9]{2}:){2}[A-F0-9]{2}",
        r"(?:([A-F0-9]{2}):){2}[A-F0-9]{2}",
        r"((?:[A-F0-9]{2}:){2}[A-F0-9]{2})",
        r"^(?:[A-F0-9]{2}:){2}[A-F0-9]{2}",
        r"(?:[A-F0-9]{2}:){2}[A-F0-9]{2}$",
        r"\A(?:[A-F0-9]{2}:){2}[A-F0-9]{2}\z",
    ] {
        assert_declined(&RegexBuilder::new("ConstrainedFixedSegments", expression));
    }
}

#[test]
fn bytes_right_to_left_and_disabled_heuristics_do_not_select_the_scanner() {
    let expression = pattern(2, 2, ":");
    assert_declined(&RegexBuilder::new("ByteFixedSegments", &expression).bytes(true));
    assert_declined(
        &RegexBuilder::new("ReverseFixedSegments", &expression)
            .dialect(Dialect::DotNet)
            .right_to_left(true),
    );
    assert_declined(&RegexBuilder::new("UnoptimizedFixedSegments", expression).heuristics(false));
}
