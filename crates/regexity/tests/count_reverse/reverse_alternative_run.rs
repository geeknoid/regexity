#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

const PATTERN: &str = r"(?i)(?:\s|^)(\d{1,2}|[ivx]+)\s*$";

regex!(
    TrailingNumber,
    r"(?i)(?:\s|^)(\d{1,2}|[ivx]+)\s*$",
    dialect = Rust
);

fn assert_parity(haystack: &str) {
    let reference = regex::Regex::new(PATTERN)
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        TrailingNumber.count(haystack),
        reference.find_iter(haystack).count(),
        "{haystack:?}"
    );
    assert_eq!(
        TrailingNumber
            .find(haystack)
            .map(|matched| matched.as_str()),
        reference.find(haystack).map(|matched| matched.as_str()),
        "{haystack:?}"
    );
}

#[test]
fn reverse_alternative_runs_preserve_bounds_folding_and_unicode() {
    for haystack in [
        "",
        "1",
        "12",
        "123",
        "١",
        "١٢",
        "١٢٣",
        "iv",
        "XIV",
        "xViIx",
        "prefix XIV",
        "prefix\u{2003}١٢\u{00a0}",
        "prefix IX\n",
        "prefix i2",
        "prefix 2x",
        "prefix abc",
        "prefix 12 trailing",
        "aXIV",
    ] {
        assert_parity(haystack);
    }
}

#[test]
fn reverse_alternative_runs_preserve_capture_text() {
    let captures = TrailingNumber
        .captures("prefix\u{2003}Xiv\u{00a0}")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(captures.get(1).map(|matched| matched.as_str()), Some("Xiv"));
}
