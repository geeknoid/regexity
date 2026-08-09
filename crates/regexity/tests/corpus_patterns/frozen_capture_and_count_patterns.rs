#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

regex!(
    Expression3107,
    r"(image/*|audio/*|video/*|application/octet-stream|multipart/form-data)",
    dialect = DotNet
);
regex!(
    Expression7541,
    r"\\u+(00[0-1][\dA-Fa-f]|00[8-9][\dA-Fa-f]|00[aA][dD]|034[fF]|070[fF]|180[eE]|200[b-fB-F]|202[a-eA-E]|206[0-4a-fA-F]|[fF]{3}[9a-bA-B]|[fF][eE][fF]{2})",
    dialect = Java
);
regex!(
    Expression712,
    r"(.+)\[([^\]]+)\]\.?(.*)$",
    dialect = JavaScript
);
regex!(Expression2569, r"([a-z]+?){1}", dialect = Pcre);
regex!(
    Expression5334,
    r#"["'“”‘’][^"'“”‘’]*["'“”‘’]"#,
    dialect = Rust
);
regex!(
    Expression7822,
    r"\b[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}\b",
    dialect = JavaScript
);
regex!(
    Expression5848,
    "[^\t\n\r -~\u{80}-\u{d7ff}\u{e000}-\u{fffd}\u{10000}-\u{10ffff}]",
    dialect = Rust
);
regex!(
    SurrogateEdgesWithIntersection,
    r"[^\u{d7ff}\u{e000}&&\u{d7ff}]",
    dialect = Rust
);
regex!(
    SurrogateEdgeSingletons,
    r"[^\u{d7ff}\u{e000}]",
    dialect = Rust
);
regex!(Expression6919, r"\<[^\[\]]*\>$", dialect = Rust);
regex!(Expression127, r" ([^:\']+) \z ", dialect = Rust);
regex!(Expression14943, r#".+?"|\S+"#, dialect = Rust);

fn spans<R: Regex>(regex: &R, haystack: &str) -> Vec<(usize, usize)> {
    regex
        .find_iter(haystack)
        .map(|m| (m.start(), m.end()))
        .collect()
}

fn oracle_spans(regex: &regex::Regex, haystack: &str) -> Vec<(usize, usize)> {
    regex
        .find_iter(haystack)
        .map(|m| (m.start(), m.end()))
        .collect()
}

#[test]
fn total_compilation_witnesses_execute() {
    assert!(Expression3107.is_match("image/png"));
    assert!(Expression7541.is_match(r"\u00ad"));
    assert!(Expression7822.is_match("550e8400-e29b-41d4-a716-446655440000"));
}

#[test]
fn expression_5848_matches_regex_at_unicode_range_boundaries() {
    let pattern = "[^\t\n\r -~\u{80}-\u{d7ff}\u{e000}-\u{fffd}\u{10000}-\u{10ffff}]";
    let oracle = regex::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match");
    let haystack = format!("{pattern}\u{7f}\u{fffe}");

    assert_eq!(
        spans(&Expression5848, &haystack),
        oracle_spans(&oracle, &haystack)
    );
    assert_eq!(Expression5848.count(&haystack), 4);

    let set_pattern = r"[^\u{d7ff}\u{e000}&&\u{d7ff}]";
    let set_oracle = regex::Regex::new(set_pattern)
        .expect("test fixture must compile or produce the expected match");
    for haystack in ["\u{d7ff}", "\u{e000}", "a"] {
        assert_eq!(
            spans(&SurrogateEdgesWithIntersection, haystack),
            oracle_spans(&set_oracle, haystack),
            "{set_pattern:?} on {haystack:?}"
        );
    }

    let singleton_pattern = r"[^\u{d7ff}\u{e000}]";
    let singleton_oracle = regex::Regex::new(singleton_pattern)
        .expect("test fixture must compile or produce the expected match");
    for haystack in ["\u{d7ff}", "\u{e000}", "a"] {
        assert_eq!(
            spans(&SurrogateEdgeSingletons, haystack),
            oracle_spans(&singleton_oracle, haystack),
            "{singleton_pattern:?} on {haystack:?}"
        );
    }
}

#[test]
fn expression_6919_uses_regex_directed_word_boundaries() {
    let pattern = r"\<[^\[\]]*\>$";
    let oracle = regex::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match");

    for haystack in [
        pattern, "a", "abc", " abc ", "é", "_", "0", "<abc>", "[abc]", "!",
    ] {
        assert_eq!(
            spans(&Expression6919, haystack),
            oracle_spans(&oracle, haystack),
            "{haystack:?}"
        );
        assert_eq!(
            Expression6919.count(haystack),
            oracle.find_iter(haystack).count(),
            "{haystack:?}"
        );
    }
}

#[test]
fn corpus_count_fallbacks_preserve_non_overlapping_match_semantics() {
    let pattern = r" ([^:\']+) \z ";
    let oracle = regex::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match");
    for haystack in [" ".repeat(8_192), pattern.to_owned()] {
        assert_eq!(
            Expression127.count(&haystack),
            oracle.find_iter(&haystack).count(),
            "{pattern:?} on {haystack:?}"
        );
    }

    let pattern = r#".+?"|\S+"#;
    let oracle = regex::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match");
    for haystack in [pattern, r#""a" b"#] {
        assert_eq!(
            Expression14943.count(haystack),
            oracle.find_iter(haystack).count(),
            "{pattern:?} on {haystack:?}"
        );
    }
}

#[test]
fn specialized_count_witnesses_match_regex_1_12_4_spans_and_captures() {
    fn assert_case<R: Regex>(ours: &R, pattern: &str, haystacks: &[&str]) {
        let oracle = regex::Regex::new(pattern)
            .expect("test fixture must compile or produce the expected match");
        for &haystack in haystacks {
            assert_eq!(
                spans(ours, haystack),
                oracle_spans(&oracle, haystack),
                "{pattern:?} on {haystack:?}"
            );
            assert_eq!(
                ours.count(haystack),
                oracle.find_iter(haystack).count(),
                "{pattern:?} on {haystack:?}"
            );
            let got = ours.captures(haystack).map(|captures| {
                (0..captures.len())
                    .map(|index| captures.get(index).map(|m| (m.start(), m.end())))
                    .collect::<Vec<_>>()
            });
            let want = oracle.captures(haystack).map(|captures| {
                (0..captures.len())
                    .map(|index| captures.get(index).map(|m| (m.start(), m.end())))
                    .collect::<Vec<_>>()
            });
            assert_eq!(got, want, "{pattern:?} captures on {haystack:?}");
        }
    }

    assert_case(
        &Expression712,
        r"(.+)\[([^\]]+)\]\.?(.*)$",
        &[r"(.+)\[([^\]]+)\]\.?(.*)$", "prefix[field].tail"],
    );
    assert_case(
        &Expression2569,
        r"([a-z]+?){1}",
        &["abcdefghijklmnopqrstuvwxyz", "a1bc2def"],
    );
    assert_case(
        &Expression5334,
        r#"["'“”‘’][^"'“”‘’]*["'“”‘’]"#,
        &[r#"["'“”‘’][^"'“”‘’]*["'“”‘’]"#, r#""a" 'b' “c”"#],
    );
}
