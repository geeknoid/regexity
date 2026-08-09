#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

const PATTERN: &str = r"\b(([0-9]{3,4}p))\b";

regex!(Resolution, r"\b(([0-9]{3,4}p))\b", dialect = Go);

fn assert_parity(haystack: &str) {
    let reference = regex::Regex::new(PATTERN).unwrap();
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
