#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

const PATTERN: &str = r"/(?:[^\\/\[\n\r]|\\.|\[(?:[^\]\\\n\r]|\\.)*\])+/[A-Za-z]*";

regex!(
    EscapedDelimitedClass,
    r"/(?:[^\\/\[\n\r]|\\.|\[(?:[^\]\\\n\r]|\\.)*\])+/[A-Za-z]*"
);

#[test]
fn escaped_delimited_counts_match_reference() {
    let reference = regex::Regex::new(PATTERN)
        .expect("test fixture must compile or produce the expected match");
    let long_body = format!("/{}/gi", "alpha界".repeat(32 * 1024));
    let dense_slashes = "/".repeat(256 * 1024);
    for haystack in [
        "",
        "/a/",
        "/alpha/gi",
        r"/\//",
        r"/[/]/",
        r"/[\\\]]/flags",
        "//",
        "/a",
        "/[]/",
        "/[abc/",
        "/a\n/",
        "/\\\n/",
        "/a\r/",
        "/[/abc/",
        "/a//b/g",
        "before /a/ middle /[x/y]/m after",
        long_body.as_str(),
        dense_slashes.as_str(),
    ] {
        assert_eq!(
            EscapedDelimitedClass.count(haystack),
            reference.find_iter(haystack).count(),
            "{haystack:?}"
        );
    }
}

#[test]
fn escaped_delimited_find_preserves_greedy_span() {
    let haystack = r"before /a\/b/[x/y]/gi after";
    let reference = regex::Regex::new(PATTERN)
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        EscapedDelimitedClass
            .find(haystack)
            .map(|matched| matched.range()),
        reference.find(haystack).map(|matched| matched.range())
    );
}

#[test]
fn escaped_delimited_short_inputs_match_reference() {
    let reference = regex::Regex::new(PATTERN)
        .expect("test fixture must compile or produce the expected match");
    let alphabet = ['/', '[', ']', '\\', 'a', '\n', '\r'];
    let mut haystack = String::new();
    for length in 0..=6 {
        let combinations = alphabet.len().pow(length);
        for mut value in 0..combinations {
            haystack.clear();
            for _ in 0..length {
                haystack.push(alphabet[value % alphabet.len()]);
                value /= alphabet.len();
            }
            assert_eq!(
                EscapedDelimitedClass.count(&haystack),
                reference.find_iter(&haystack).count(),
                "{haystack:?}"
            );
        }
    }
}
