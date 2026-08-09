#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

const PATTERN: &str = r"\b(\d{1,2})[/\-.](\d{1,2})[/\-.](\d{2,4})\b";

regex!(
    NumericFields,
    r"\b(\d{1,2})[/\-.](\d{1,2})[/\-.](\d{2,4})\b",
    dialect = Rust
);
regex!(
    FourNumericFields,
    r"\b\d{1,3}[-/]\d{2}[-/]\d{2,5}[-/]\d{1,2}\b",
    dialect = Rust
);
regex!(UnboundedDecimal, r"\b(\d+)\.(\d+)\b", dialect = Rust);
regex!(
    OptionalLeadScientific,
    r"\b\d*\.\d+([eE][+-]?\d+)?\b",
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
fn numeric_fields_preserve_separators_bounds_and_boundaries() {
    for haystack in [
        "",
        "1/2/34 12-31-2024 9.8.765",
        "1-2/2024 3.4-56 7/8.9999",
        "١/٢/٣٤ १२-३१-२०२४",
        "0/0/00,1/2/3456",
        "1/2/34-3/4/56",
        "x1/2/34 1/2/34x _1/2/34 1/2/34_",
        "(1/2/34) é1/2/34 1/2/34é",
        "123/2/34 1/234/56 1/2/3 1/2/34567",
        "1//2/34 1/2//34 1:2:34",
        "/.-/.-/.-",
        "111111111111111111111111111111111111111111111111",
        "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
    ] {
        assert_parity(&NumericFields, PATTERN, haystack);
    }
}

#[test]
fn generalized_four_field_shape_preserves_mixed_separators() {
    let pattern = r"\b\d{1,3}[-/]\d{2}[-/]\d{2,5}[-/]\d{1,2}\b";
    for haystack in [
        "1-23/45-6",
        "123/45/67890/12",
        "١/٢٣-٤٥/٦",
        "1234/45/67/8",
        "1/2/34/5",
        "x1/23/45/6",
        "1/23/45/6 2-34-567-8",
    ] {
        assert_parity(&FourNumericFields, pattern, haystack);
    }
}

#[test]
fn captures_and_greedy_field_widths_are_unchanged() {
    let reference = regex::Regex::new(PATTERN)
        .expect("test fixture must compile or produce the expected match");
    for haystack in ["12/3/2024", "١٢-٣-٢٠٢٤", "prefix 1.23.456 suffix"] {
        let ours = NumericFields
            .captures(haystack)
            .expect("test fixture must compile or produce the expected match");
        let theirs = reference
            .captures(haystack)
            .expect("test fixture must compile or produce the expected match");
        for group in 0..=3 {
            assert_eq!(
                ours.get(group).map(|matched| matched.as_str()),
                theirs.get(group).map(|matched| matched.as_str()),
                "{haystack:?}, group {group}"
            );
        }
    }
}

#[test]
fn dense_false_separator_candidates_remain_linear() {
    let dense = "/.-".repeat(16_384);
    assert_parity(&NumericFields, PATTERN, &dense);
    let digits = "1".repeat(65_536);
    assert_parity(&NumericFields, PATTERN, &digits);
}

#[test]
fn unbounded_optional_lead_and_scientific_decimals_match_reference() {
    let cases = [
        "",
        "1.2",
        "1.2.3",
        "1.2.3.4",
        "a12.3",
        "12.3a",
        ".5",
        " .5 ",
        "x.5",
        "12.345678901234567890",
        "1.2e3 1.2E+34 1.2e-5 .5e+2 a12.3e4",
        "1.2e3x 1.2e+ 1.2e 1.2e+3.4 1.2e3.4",
        "١.٢ ١.٢e+٣ a١.٢",
        "prose. with. many. dots. and 3.1415926535 end.",
    ];
    for haystack in cases {
        assert_parity(&UnboundedDecimal, r"\b(\d+)\.(\d+)\b", haystack);
        assert_parity(
            &OptionalLeadScientific,
            r"\b\d*\.\d+([eE][+-]?\d+)?\b",
            haystack,
        );
    }
}
