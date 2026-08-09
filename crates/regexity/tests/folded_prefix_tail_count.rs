#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

regex!(
    QuerySecret,
    r#"(?i)([?&](?:key|client_secret|access_token|refresh_token)=)[^&"\s]+"#,
    dialect = Rust
);

#[test]
fn query_secret_count_matches_rust_regex() {
    let samples = [
        "",
        "?key=value",
        "&CLIENT_SECRET=abc_123",
        "?access_TOKEN=é值",
        "?refresh_token=",
        "?key=one&key=two",
        "?key=\"quoted\"",
        "?key=one two",
        "noise?KEY=value&client_secret=next",
        "???&&&key=nope ?refresh_token=yes",
        "?acceſs_token=value",
    ];
    let reference = ::regex::RegexBuilder::new(
        r#"(?i)([?&](?:key|client_secret|access_token|refresh_token)=)[^&"\s]+"#,
    )
    .build()
    .unwrap();

    for sample in samples {
        assert_eq!(
            QuerySecret.count(sample),
            reference.find_iter(sample).count(),
            "{sample:?}"
        );
        assert_eq!(
            QuerySecret.find(sample).map(|m| m.as_str()),
            reference.find(sample).map(|m| m.as_str()),
            "{sample:?}"
        );
    }
}

#[test]
fn query_secret_dense_false_candidates_match() {
    let sample = format!(
        "{}?KEY=value{}&refresh_TOKEN=last",
        "?key=&client_secret=\"&access_token= ".repeat(1024),
        "&key=value".repeat(128),
    );
    let reference = ::regex::RegexBuilder::new(
        r#"(?i)([?&](?:key|client_secret|access_token|refresh_token)=)[^&"\s]+"#,
    )
    .build()
    .unwrap();
    assert_eq!(
        QuerySecret.count(&sample),
        reference.find_iter(&sample).count()
    );
}
