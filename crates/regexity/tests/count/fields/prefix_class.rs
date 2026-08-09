#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

regex!(FoldedR, r"(?i)\b(R([0-9]))\b", dialect = Go);
regex!(
    NumericTrailer,
    r"(-\s+([0-9]{1,})(?:[^0-9]|$))",
    dialect = Go
);
regex!(
    Options,
    r"(\$[-a-zA-Z0-9_]+|--[-a-zA-Z0-9_]+)",
    dialect = Rust
);
regex!(
    Vat,
    r"(?i)\bVAT\s+(?:registration\s+)?number\s*[:#]?\s*\d{8}[A-Z]\b",
    dialect = Go
);
regex!(Minutes, r"'(\d+)m'", dialect = Go);
regex!(Megabytes, r"'(\d+)M'", dialect = Go);

#[expect(
    clippy::needless_pass_by_value,
    reason = "the fixture helper accepts owned inputs to keep matcher and builder call sites uniform"
)]
fn assert_parity<R: Regex<str>>(compiled: R, pattern: &str, haystacks: &[&str]) {
    let reference = regex::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match");
    for haystack in haystacks {
        assert_eq!(
            compiled.count(haystack),
            reference.find_iter(haystack).count(),
            "{pattern:?} on {haystack:?}"
        );
        assert_eq!(
            compiled.find(haystack).map(|matched| matched.as_str()),
            reference.find(haystack).map(|matched| matched.as_str()),
            "find parity for {pattern:?} on {haystack:?}"
        );
    }
}

#[test]
fn folded_boundary_class_token_preserves_ascii_class_and_boundaries() {
    let pattern = r"(?i)\b(R([0-9]))\b";
    let dense = "rrrrrrrr".repeat(16_384);
    assert_parity(
        FoldedR,
        pattern,
        &[
            "",
            "R1 r2",
            "xR1 R2x",
            "éR3—r4",
            "R\u{661}",
            "R12",
            "R_",
            &dense,
        ],
    );
    let captures = FoldedR
        .captures("r7")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(captures.get(1).map(|matched| matched.as_str()), Some("r7"));
    assert_eq!(captures.get(2).map(|matched| matched.as_str()), Some("7"));
}

#[test]
fn numeric_trailer_preserves_required_extent_and_ascii_digits() {
    let pattern = r"(-\s+([0-9]{1,})(?:[^0-9]|$))";
    let dense = "-0".repeat(32_768);
    assert_parity(
        NumericTrailer,
        pattern,
        &[
            "",
            "- 123",
            "-\u{2003}123x",
            "- 123\u{661}",
            "- 1234x - 56!",
            "-123x",
            "- x",
            "- 12345",
            &dense,
        ],
    );
    let captures = NumericTrailer
        .captures("- 123!")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        captures.get(1).map(|matched| matched.as_str()),
        Some("- 123!")
    );
    assert_eq!(captures.get(2).map(|matched| matched.as_str()), Some("123"));
}

#[test]
fn alternate_prefix_class_runs_preserve_priority_and_greediness() {
    let pattern = r"(\$[-a-zA-Z0-9_]+|--[-a-zA-Z0-9_]+)";
    let dense = "$--_a0--".repeat(16_384);
    assert_parity(
        Options,
        pattern,
        &[
            "",
            "$name --option",
            "$- --_ --",
            "$é --名",
            "$one--two",
            "---value",
            &dense,
        ],
    );
    assert_eq!(
        Options
            .captures("--long-option")
            .and_then(|captures| captures.get(1))
            .map(|matched| matched.as_str()),
        Some("--long-option")
    );
}

#[test]
fn folded_vat_record_preserves_optional_label_unicode_and_boundaries() {
    let pattern = r"(?i)\bVAT\s+(?:registration\s+)?number\s*[:#]?\s*\d{8}[A-Z]\b";
    let dense = "vatvatvatvat".repeat(8_192);
    assert_parity(
        Vat,
        pattern,
        &[
            "",
            "VAT number 12345678A",
            "vat registration number:# 12345678z",
            "VAT\u{2003}registration\u{2003}number\u{2003}:\u{2003}\u{661}\u{662}\u{663}\u{664}\u{665}\u{666}\u{667}\u{668}\u{212a}",
            "xVAT number 12345678A",
            "VAT registrationnumber 12345678A",
            "VAT registration number 1234567A",
            "VAT number 123456789A",
            "VAT number 12345678AA",
            &dense,
        ],
    );
}

#[test]
fn suffix_probed_numeric_fields_preserve_unicode_and_case_sensitive_suffixes() {
    let minutes_pattern = r"'(\d+)m'";
    let megabytes_pattern = r"'(\d+)M'";
    let dense = "'123x'".repeat(16_384);
    assert_parity(
        Minutes,
        minutes_pattern,
        &[
            "",
            "'12m'",
            "'\u{661}\u{662}m'",
            "'12M'",
            "x'1m''2m'y",
            "'m'",
            &dense,
        ],
    );
    assert_parity(
        Megabytes,
        megabytes_pattern,
        &[
            "",
            "'12M'",
            "'\u{661}\u{662}M'",
            "'12m'",
            "x'1M''2M'y",
            "'M'",
            &dense,
        ],
    );
    assert_eq!(
        Minutes
            .captures("'42m'")
            .and_then(|captures| captures.get(1))
            .map(|matched| matched.as_str()),
        Some("42")
    );
    assert_eq!(
        Megabytes
            .captures("'42M'")
            .and_then(|captures| captures.get(1))
            .map(|matched| matched.as_str()),
        Some("42")
    );
}
