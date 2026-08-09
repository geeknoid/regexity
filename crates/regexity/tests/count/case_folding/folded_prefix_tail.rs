#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

regex!(
    QuerySecret,
    r#"(?i)([?&](?:key|client_secret|access_token|refresh_token)=)[^&"\s]+"#,
    dialect = Rust
);
regex!(
    FoldedWords,
    r"(?i)mask|socket|secure|ticket|author",
    dialect = Rust
);
regex!(GreekPrefix, r"(?i)αsocket|βticket", dialect = Rust);
regex!(FoldedTitle, r"(?i)<title>(.*?)</title>", dialect = Rust);
regex!(FoldedRow, r"(?i)<tr[^>]*>(.*?)</tr>", dialect = Rust);
regex!(FoldedStyle, r"(?i)<style>(.*?)</style>", dialect = Rust);

#[test]
fn folded_tag_dfa_counts_preserve_short_guards_and_long_offsets() {
    for padding in [0, 31, 255, 256, 257, 4096] {
        for sample in [
            "",
            "<title></title>",
            "<TITLE>界🙂</tItLe>",
            "<title>a</title><title>b</title>",
            "<title>one\ntwo</title>",
            "<title>unfinished",
            "<title>x</not-title>",
            "<tr></TR>",
            "<TR class='a'>é</tr><tr>b</TR>",
            "<tr\nclass='a'>x</tr>",
            "<tr>x\ny</tr>",
            "<trailing>text</tr>",
            "<ſtyle>界</ſtyle>",
            "<style>a</style><STYLE>b</STYLE>",
            "<style>missing</style",
            "(?i)<title>(.*?)</title>",
        ] {
            let text = format!("{}{sample}", "!".repeat(padding));
            for (pattern, count) in [
                (FoldedTitle.as_str(), FoldedTitle.count(&text)),
                (FoldedRow.as_str(), FoldedRow.count(&text)),
                (FoldedStyle.as_str(), FoldedStyle.count(&text)),
            ] {
                let reference = regex::Regex::new(pattern)
                    .expect("test fixture must compile or produce the expected match");
                assert_eq!(
                    count,
                    reference.find_iter(&text).count(),
                    "pattern={pattern:?} padding={padding} sample={sample:?}"
                );
            }
        }
    }
}

#[test]
fn folded_word_counts_distinguish_unicode_leads_from_actual_fold_variants() {
    for text in [
        "",
        "ordinary — text",
        "mask \u{17f}ecure \u{17f}oc\u{212a}et tic\u{212a}et AUTHOR",
        "\u{3b1}socket \u{391}\u{17f}oc\u{212a}et \u{3b2}ticket \u{392}tic\u{212a}et",
        "— socket — mask — secure",
        "\u{160}ocket \u{2126} ticket",
    ] {
        let reference = ::regex::Regex::new(FoldedWords.as_str())
            .expect("test fixture must compile or produce the expected match");
        assert_eq!(
            FoldedWords.count(text),
            reference.find_iter(text).count(),
            "{text:?}"
        );
        let reference = ::regex::Regex::new(GreekPrefix.as_str())
            .expect("test fixture must compile or produce the expected match");
        assert_eq!(
            GreekPrefix.count(text),
            reference.find_iter(text).count(),
            "{text:?}"
        );
    }
    let text = format!(
        "{}\u{17f}ecure tic\u{212a}et",
        "ordinary — text ".repeat(512)
    );
    let reference = ::regex::Regex::new(FoldedWords.as_str())
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(FoldedWords.count(&text), reference.find_iter(&text).count());
}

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
    .expect("test fixture must compile or produce the expected match");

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
    .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        QuerySecret.count(&sample),
        reference.find_iter(&sample).count()
    );
}
