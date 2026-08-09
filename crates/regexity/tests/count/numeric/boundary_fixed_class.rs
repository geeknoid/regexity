#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

const PATTERN: &str = r"\b(((?:19[0-9]|20[0-9])[0-9]))\b";

regex!(Year, r"\b(((?:19[0-9]|20[0-9])[0-9]))\b", dialect = Go);

fn assert_parity(haystack: &str) {
    let reference = regex::Regex::new(PATTERN)
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        Year.count(haystack),
        reference.find_iter(haystack).count(),
        "{haystack:?}"
    );
    assert_eq!(
        Year.find(haystack).map(|matched| matched.as_str()),
        reference.find(haystack).map(|matched| matched.as_str()),
        "{haystack:?}"
    );
}

#[test]
fn fixed_prefix_numeric_count_preserves_boundaries_and_width() {
    for haystack in [
        "",
        "1999",
        "2000",
        "1899",
        "2100",
        "199",
        "19999",
        "_1999",
        "1999_",
        "x1999",
        "1999x",
        "1999 2000",
        "1999,2000",
        "19992000",
        "é1999",
        "1999é",
        "世界2001世界",
        "１９９９ 1999",
    ] {
        assert_parity(haystack);
    }
}

#[test]
fn fixed_prefix_numeric_count_preserves_captures_and_non_overlap() {
    let haystack = "1999 2000 19992000 2099";
    assert_eq!(Year.count(haystack), 3);
    assert_eq!(
        Year.captures(haystack)
            .and_then(|captures| captures.get(1))
            .map(|matched| matched.as_str()),
        Some("1999")
    );
}
