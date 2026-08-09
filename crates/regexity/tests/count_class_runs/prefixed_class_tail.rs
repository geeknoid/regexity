#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

const PATTERN: &str = r"&#x[0-9a-fA-F]*;|\\u[0-9a-fA-F]{4}|\\U[0-9a-fA-F]{8}|\\x[0-9a-fA-F]{2}|\\[0-7]{3}|\\[abtnvfr]";

regex!(
    Escapes,
    r"&#x[0-9a-fA-F]*;|\\u[0-9a-fA-F]{4}|\\U[0-9a-fA-F]{8}|\\x[0-9a-fA-F]{2}|\\[0-7]{3}|\\[abtnvfr]",
    dialect = Rust
);

fn assert_parity(haystack: &str) {
    let reference = regex::Regex::new(PATTERN)
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        Escapes.count(haystack),
        reference.find_iter(haystack).count(),
        "{haystack:?}"
    );
    assert_eq!(
        Escapes.find(haystack).map(|matched| matched.as_str()),
        reference.find(haystack).map(|matched| matched.as_str()),
        "{haystack:?}"
    );
}

#[test]
fn prefixed_class_tails_preserve_widths_priority_and_terminators() {
    for haystack in [
        "",
        r"\u1234\U12345678\xAF\777\n",
        r"\u123\U1234567\xA\78\q",
        r"\u12345",
        r"\U123456789",
        r"\xABC",
        r"\7777",
        r"\u12xz\123",
        r"\a\u0000\b",
        "&#x;&#x0;&#xdeadBEEF;",
        "&#x12 &#x12g; &#X12;",
        r"\\u1234",
        "é\\u1234世界",
        "\\",
        "&",
        "\\é\\u1234\\",
        "&é&#x1;&",
    ] {
        assert_parity(haystack);
    }
}

#[test]
fn prefixed_class_tails_handle_long_greedy_and_adjacent_matches() {
    let long = format!("&#x{};\\u1234\\xAF\\777\\n", "aB09".repeat(16_384));
    assert_parity(&long);
    assert_eq!(Escapes.count(&long), 5);
}

#[test]
fn prefixed_class_tails_handle_dense_false_openers() {
    for haystack in [
        "\\".repeat(128 * 1024),
        "&".repeat(128 * 1024),
        r"\q".repeat(64 * 1024),
        "&#y".repeat(64 * 1024),
        r"\u12x\U1234567z\xG0\888".repeat(16 * 1024),
    ] {
        assert_parity(&haystack);
    }
}
