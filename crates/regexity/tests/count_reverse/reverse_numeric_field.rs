#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

const DIMENSION_PATTERN: &str = r"\s*[x×]\s?\d+\s*$";
const MONEY_PATTERN: &str = r"(?:^|\s)\$?\d+[.,]\d{2}-?\s*$";

regex!(DimensionField, r"\s*[x×]\s?\d+\s*$", dialect = Python);
regex!(MoneyField, r"(?:^|\s)\$?\d+[.,]\d{2}-?\s*$", dialect = Rust);

fn assert_parity(matcher: &impl Regex, pattern: &str, haystack: &str) {
    let reference = regex::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        matcher.count(haystack),
        reference.find_iter(haystack).count(),
        "{haystack:?}"
    );
    assert_eq!(
        matcher.find(haystack).map(|matched| matched.as_str()),
        reference.find(haystack).map(|matched| matched.as_str()),
        "{haystack:?}"
    );
}

#[test]
fn reverse_dimension_field_preserves_unicode_and_end_z() {
    for haystack in [
        "",
        "x1",
        "prefix × 123",
        "prefix\u{2003}x\u{2009}١٢٣\u{00a0}",
        "x１２３\n",
        "x",
        "x  ",
        "123",
        "x12 trailing",
        "prefix y 12",
        "prefix × -12",
    ] {
        assert_parity(&DimensionField, DIMENSION_PATTERN, haystack);
    }
}

#[test]
fn reverse_money_field_preserves_optional_parts_and_decimal_width() {
    for haystack in [
        "",
        "12.34",
        "$12,34-",
        "total $12.34",
        "total\u{2003}$١٢,٣٤-\u{00a0}",
        "12.34\n",
        "x12.34",
        "$12.3",
        "$12.345",
        "$.34",
        "$12:34",
        "$12.34--",
        "$12.34 trailing",
    ] {
        assert_parity(&MoneyField, MONEY_PATTERN, haystack);
    }
}
