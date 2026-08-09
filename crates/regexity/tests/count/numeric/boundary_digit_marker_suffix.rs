#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

const PATTERN: &str = r"(?i)\b(\d+)g\s*(sáng|trưa|chiều|tối|khuya)\b";

regex!(
    VietnameseTime,
    r"(?i)\b(\d+)g\s*(sáng|trưa|chiều|tối|khuya)\b",
    dialect = Rust
);

fn assert_parity(haystack: &str) {
    let reference = regex::Regex::new(PATTERN)
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        VietnameseTime.count(haystack),
        reference.find_iter(haystack).count(),
        "{haystack:?}"
    );
    assert_eq!(
        VietnameseTime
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
fn digit_marker_suffix_count_preserves_unicode_and_boundaries() {
    for haystack in [
        "",
        "7g sáng",
        "12G SÁNG",
        "١٢g\u{2003}trưa",
        "１２g chiều",
        "1g tối 2g khuya",
        "1g sáng\n2g trưa",
        "a1g sáng",
        "1g sángx",
        "1h sáng",
        "1g sang",
        "g sáng",
        "1g",
        "1g ",
        "1g sáng2g tối",
        "prefix 3g CHIỀU suffix",
    ] {
        assert_parity(haystack);
    }
}

#[test]
fn digit_marker_suffix_count_preserves_captures() {
    let captures = VietnameseTime
        .captures("lúc ١٢g chiều")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(captures.get(1).map(|matched| matched.as_str()), Some("١٢"));
    assert_eq!(
        captures.get(2).map(|matched| matched.as_str()),
        Some("chiều")
    );
}
