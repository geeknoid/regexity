#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

regex!(OptionalDot, r"www\.?");

fn assert_parity(haystack: &str) {
    let reference = regex::Regex::new(r"www\.?")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        OptionalDot.count(haystack),
        reference.find_iter(haystack).count(),
        "{haystack:?}"
    );
    assert_eq!(
        OptionalDot.find(haystack).map(|matched| matched.range()),
        reference.find(haystack).map(|matched| matched.range()),
        "{haystack:?}"
    );
}

#[test]
fn optional_literal_dense_candidates_remain_non_overlapping() {
    for haystack in [
        "",
        "www",
        "www.",
        "wwwwww",
        "wwwwww.",
        "www.www",
        "xwww.www.y",
        &"w".repeat(8_190),
        &"www.".repeat(2_048),
    ] {
        assert_parity(haystack);
    }
}

#[test]
fn optional_literal_keeps_greedy_adjacent_match_ends() {
    let reference = regex::Regex::new(r"www\.?")
        .expect("test fixture must compile or produce the expected match");
    let haystack = "www.www";
    let ours = OptionalDot
        .find_iter(haystack)
        .map(|matched| matched.range())
        .collect::<Vec<_>>();
    let theirs = reference
        .find_iter(haystack)
        .map(|matched| matched.range())
        .collect::<Vec<_>>();
    assert_eq!(ours, theirs);
    assert_eq!(ours, [0..4, 4..7]);
}
