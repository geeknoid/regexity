#![allow(
    missing_docs,
    clippy::unwrap_used,
    reason = "targeted generated one-pass regression tests"
)]

use regexity::{Regex, regex};

regex!(CandidateStarted, r"(needle)(x[0-9])");
regex!(
    ReverseCandidateStarted,
    r"(a?)(bneedle)([0-9])",
    force_backend = OnePass
);

fn spans<R: Regex<str>>(re: &R, haystack: &str) -> Vec<Vec<Option<(usize, usize)>>> {
    re.captures_iter(haystack)
        .map(|captures| {
            (0..captures.len())
                .map(|group| captures.get(group).map(|m| (m.start(), m.end())))
                .collect()
        })
        .collect()
}

#[test]
fn candidate_started_one_pass_matches_the_rust_oracle() {
    let oracle = regex::Regex::new(r"(needle)(x[0-9])")
        .expect("test fixture must compile or produce the expected match");
    for haystack in [
        "",
        "xxxxxxxx",
        "xxneedlex3",
        "needlex0",
        "xxneedlex3yyneedlex7",
        "\u{e9}\u{e9}needlex9",
    ] {
        let ours = spans(&CandidateStarted, haystack);
        let expected = oracle
            .captures_iter(haystack)
            .map(|captures| {
                captures
                    .iter()
                    .map(|group| group.map(|m| (m.start(), m.end())))
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();
        assert_eq!(ours, expected, "{haystack:?}");
        assert_eq!(
            CandidateStarted.replace_all(haystack, "<${1}|${2}>"),
            oracle.replace_all(haystack, "<${1}|${2}>"),
            "{haystack:?}"
        );
        assert_eq!(
            CandidateStarted.split(haystack).collect::<Vec<_>>(),
            oracle.split(haystack).collect::<Vec<_>>(),
            "{haystack:?}"
        );
    }
}

#[test]
fn reverse_candidate_started_one_pass_matches_the_rust_oracle() {
    let oracle = regex::Regex::new(r"(a?)(bneedle)([0-9])")
        .expect("test fixture must compile or produce the expected match");
    for haystack in [
        "",
        "xxxxxxxx",
        "xbneedle0",
        "xabneedle9",
        "xaabneedle5",
        "abneedle3 bneedle7",
    ] {
        assert_eq!(
            spans(&ReverseCandidateStarted, haystack),
            oracle
                .captures_iter(haystack)
                .map(|captures| {
                    captures
                        .iter()
                        .map(|group| group.map(|m| (m.start(), m.end())))
                        .collect::<Vec<_>>()
                })
                .collect::<Vec<_>>(),
            "{haystack:?}"
        );
    }
}
