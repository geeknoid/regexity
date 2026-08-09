#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

regex!(Comma, r",");

#[test]
#[expect(
    clippy::trivial_regex,
    reason = "the reference regex engine is deliberately compared on this literal fixture"
)]
fn single_byte_literal_count_matches_reference() {
    let reference =
        regex::Regex::new(",").expect("test fixture must compile or produce the expected match");
    let large_absent = "a".repeat(256 * 1024);
    let large_dense = ",".repeat(256 * 1024);
    let large_alternating = "a,".repeat(128 * 1024);

    for haystack in [
        "",
        "no commas here",
        ",",
        ",,,,,,,,",
        "a,b,c,d,e",
        large_absent.as_str(),
        large_dense.as_str(),
        large_alternating.as_str(),
    ] {
        assert_eq!(
            Comma.count(haystack),
            reference.find_iter(haystack).count(),
            "{haystack:?}"
        );
    }
}

#[test]
fn single_byte_literal_find_apis_preserve_spans() {
    let haystack = "alpha,beta,,gamma";
    assert_eq!(
        Comma.find(haystack).map(|matched| matched.range()),
        Some(5..6)
    );
    assert_eq!(
        Comma
            .captures(haystack)
            .and_then(|captures| captures.get(0))
            .map(|matched| matched.range()),
        Some(5..6)
    );
}
