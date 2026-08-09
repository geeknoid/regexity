#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

const PATTERN: &str = r#"(?x)((?:\r\n|\r|\n)|[^\r\n'"]+|"(?:[^"\\]|\\.)*"|'(?:[^'\\]|\\.)*')"#;

regex!(
    SourceTokens,
    r#"(?x)((?:\r\n|\r|\n)|[^\r\n'"]+|"(?:[^"\\]|\\.)*"|'(?:[^'\\]|\\.)*')"#,
    dialect = Rust
);

fn assert_parity(haystack: &str) {
    let reference = regex::Regex::new(PATTERN).unwrap();
    assert_eq!(
        SourceTokens.count(haystack),
        reference.find_iter(haystack).count(),
        "{haystack:?}"
    );
    assert_eq!(
        SourceTokens
            .find_iter(haystack)
            .map(|matched| matched.as_str())
            .collect::<Vec<_>>(),
        reference
            .find_iter(haystack)
            .map(|matched| matched.as_str())
            .collect::<Vec<_>>(),
        "{haystack:?}"
    );
    assert_eq!(
        SourceTokens
            .captures(haystack)
            .and_then(|captures| captures.get(1))
            .map(|matched| matched.as_str()),
        reference
            .captures(haystack)
            .and_then(|captures| captures.get(1))
            .map(|matched| matched.as_str()),
        "{haystack:?}"
    );
}

#[test]
fn token_alternation_preserves_newlines_runs_quotes_and_escapes() {
    for haystack in [
        "",
        "\r\n\r\n",
        "plain text\r\nnext\nlast\r",
        r#""""''"a""b"'c''d'"#,
        r#""escaped \" quote and \\ slash"'single \\' quote'"#,
        "\"unterminated text\nnext 'closed'",
        "\"backslash before newline\\\nstill text\"",
        "Шерлок 世界 café\n\"αβγ\" '東京'",
    ] {
        assert_parity(haystack);
    }
}

#[test]
fn token_alternation_handles_dense_delimiters_and_malformed_spans() {
    let haystack = format!(
        "{}{}{}",
        "\"'\\".repeat(128),
        "\r\n".repeat(64),
        "unicode-世界 ".repeat(64),
    );
    assert_parity(&haystack);
}
