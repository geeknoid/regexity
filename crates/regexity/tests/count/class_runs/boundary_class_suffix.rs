#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

const PATTERN: &str = r"\b(([0-9]{3,4}p))\b";

regex!(Resolution, r"\b(([0-9]{3,4}p))\b", dialect = Go);
regex!(DigitSuffix, r"\b\d+d\b");
regex!(LetterSuffix, r"\b[a-c]+xyz\b");

#[test]
fn required_class_suffix_preserves_unicode_predecessors_and_boundaries() {
    let padding = " ".repeat(512);
    let reference = regex::Regex::new(r"\b\d+d\b")
        .expect("test fixture must compile or produce the expected match");
    for tail in [
        "1d",
        "١٢d",
        "１２d",
        "xd",
        "d",
        "1dx",
        "x1d",
        "1d 22d",
        "١d\n２d",
        "١x d",
        "1d\u{301}",
        "1d界",
    ] {
        let haystack = format!("{padding}{tail}");
        assert_eq!(
            DigitSuffix.count(&haystack),
            reference.find_iter(&haystack).count(),
            "{haystack:?}"
        );
    }
    let reference = regex::Regex::new(r"\b[a-c]+xyz\b")
        .expect("test fixture must compile or produce the expected match");
    for tail in ["abcxyz", "axyz bxyz", "xyz", "dxyz", "abcxy", "aaxyz界"] {
        let haystack = format!("{padding}{tail}");
        assert_eq!(
            LetterSuffix.count(&haystack),
            reference.find_iter(&haystack).count(),
            "{haystack:?}"
        );
    }
}

fn assert_parity(haystack: &str) {
    let reference = regex::Regex::new(PATTERN)
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        Resolution.count(haystack),
        reference.find_iter(haystack).count(),
        "{haystack:?}"
    );
    assert_eq!(
        Resolution.find(haystack).map(|matched| matched.as_str()),
        reference.find(haystack).map(|matched| matched.as_str()),
        "{haystack:?}"
    );
}

#[test]
fn bounded_class_suffix_count_preserves_width_and_boundaries() {
    for haystack in [
        "",
        "12p",
        "123p",
        "1234p",
        "12345p",
        "x123p",
        "123px",
        "_123p",
        "123p_",
        "é123p",
        "123pé",
        "世界1234p世界",
        "１２３p",
    ] {
        assert_parity(haystack);
    }
}

#[test]
fn bounded_class_suffix_count_preserves_priority_captures_and_non_overlap() {
    let haystack = "1234p 123p,456p 7890p 12p";
    assert_parity(haystack);
    assert_eq!(Resolution.count(haystack), 4);
    assert_eq!(
        Resolution
            .captures(haystack)
            .and_then(|captures| captures.get(1))
            .map(|matched| matched.as_str()),
        Some("1234p")
    );
}
