#![allow(missing_docs, reason = "test code")]

use core::iter;

use regexity::{Regex, regex};

const PATTERN: &str = r#"(?x)((?:\r\n|\r|\n)|[^\r\n'"]+|"(?:[^"\\]|\\.)*"|'(?:[^'\\]|\\.)*')"#;

regex!(
    SourceTokens,
    r#"(?x)((?:\r\n|\r|\n)|[^\r\n'"]+|"(?:[^"\\]|\\.)*"|'(?:[^'\\]|\\.)*')"#,
    dialect = Rust
);

regex!(
    LazyTokens,
    r#"(?x)((?:\r\n|\r|\n)|[^\r\n'"]+?|"(?:[^"\\]|\\.)*"|'(?:[^'\\]|\\.)*')"#,
    dialect = Rust
);
regex!(
    SwappedTokens,
    r#"(?x)((?:\r\n|\r|\n)|[^\r\n'"]+|"(?:[^"\\]|\\.)*"|'(?:[^'\\]|\\.)*')"#,
    dialect = Rust,
    swap_greed
);
regex!(
    SwappedLazyTokens,
    r#"(?x)((?:\r\n|\r|\n)|[^\r\n'"]+?|"(?:[^"\\]|\\.)*"|'(?:[^'\\]|\\.)*')"#,
    dialect = Rust,
    swap_greed
);
regex!(
    InlineSwappedTokens,
    r#"(?xU)((?:\r\n|\r|\n)|[^\r\n'"]+|"(?:[^"\\]|\\.)*"|'(?:[^'\\]|\\.)*')"#,
    dialect = Rust
);
regex!(
    InlineSwappedLazyTokens,
    r#"(?xU)((?:\r\n|\r|\n)|[^\r\n'"]+?|"(?:[^"\\]|\\.)*"|'(?:[^'\\]|\\.)*')"#,
    dialect = Rust
);
regex!(
    LazyQuotedTokens,
    r#"(?x)((?:\r\n|\r|\n)|[^\r\n'"]+|"(?:[^"\\]|\\.)*?"|'(?:[^'\\]|\\.)*?')"#,
    dialect = Rust
);

regex!(
    AtomicLazyQuotedTokens,
    r#"(?x)((?:\r\n|\r|\n)|[^\r\n'"]+|"(?>(?:[^"\\]|\\.)*?)"|'(?:[^'\\]|\\.)*')"#,
    dialect = Pcre
);
regex!(
    DotNetAtomicLazyQuotedTokens,
    r#"(?x)((?:\r\n|\r|\n)|[^\r\n'"]+|"(?>(?:[^"\\]|\\.)*?)"|'(?:[^'\\]|\\.)*')"#,
    dialect = DotNet
);
regex!(
    CapturedAtomicLazyQuotedTokens,
    r#"(?x)((?:\r\n|\r|\n)|[^\r\n'"]+|"((?>(?:[^"\\]|\\.)*?))"|'(?:[^'\\]|\\.)*')"#,
    dialect = DotNet
);
regex!(
    AtomicCapturedLazyQuotedTokens,
    r#"(?x)((?:\r\n|\r|\n)|[^\r\n'"]+|"(?>( (?:[^"\\]|\\.)*? ))"|'(?:[^'\\]|\\.)*')"#,
    dialect = DotNet
);

fn assert_known_token_spans<R: Regex>(re: &R, haystack: &str, expected: &[(usize, usize)]) {
    let actual = re
        .find_iter(haystack)
        .map(|matched| (matched.start(), matched.end()))
        .collect::<Vec<_>>();
    assert_eq!(actual, expected, "{haystack:?}");
    assert_eq!(re.count(haystack), expected.len(), "{haystack:?}");
    assert_eq!(re.count(haystack), actual.len(), "{haystack:?}");
}

#[test]
fn atomic_lazy_quoted_tokens_preserve_known_spans_and_count() {
    // The atomic body commits zero iterations before the closing quote is tested.
    // These spans are independent fixtures: regex does not support atomic groups.
    let fixtures: &[(&str, &[(usize, usize)])] = &[
        ("", &[]),
        ("\"\"", &[(0, 2)]),
        ("\"a\nb\"", &[(1, 2), (2, 3), (3, 4)]),
        ("\"a\r\nb\"", &[(1, 2), (2, 4), (4, 5)]),
        ("\"a\nb", &[(1, 2), (2, 3), (3, 4)]),
        ("\"a\\\"b\"", &[(1, 3), (4, 5)]),
        ("\"\u{03b1}\n\u{03b2}\"", &[(1, 3), (3, 4), (4, 6)]),
        ("'a\nb'", &[(0, 5)]),
    ];
    for &(haystack, expected) in fixtures {
        assert_known_token_spans(&AtomicLazyQuotedTokens, haystack, expected);
        assert_known_token_spans(&DotNetAtomicLazyQuotedTokens, haystack, expected);
        assert_known_token_spans(&CapturedAtomicLazyQuotedTokens, haystack, expected);
        assert_known_token_spans(&AtomicCapturedLazyQuotedTokens, haystack, expected);
    }

    assert_known_token_spans(&LazyQuotedTokens, "\"a\nb\"", &[(0, 5)]);
}

fn assert_parity(haystack: &str) {
    let reference = regex::Regex::new(PATTERN)
        .expect("test fixture must compile or produce the expected match");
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

fn assert_variant<R: Regex>(re: &R, pattern: &str, swap_greed: bool, haystack: &str) {
    let reference = regex::RegexBuilder::new(pattern)
        .swap_greed(swap_greed)
        .build()
        .expect("test fixture must compile or produce the expected match");
    let got = re
        .find_iter(haystack)
        .map(|m| (m.start(), m.end()))
        .collect::<Vec<_>>();
    let want = reference
        .find_iter(haystack)
        .map(|m| (m.start(), m.end()))
        .collect::<Vec<_>>();
    assert_eq!(got, want, "{pattern:?} U={swap_greed} {haystack:?}");
    assert_eq!(re.count(haystack), want.len(), "{pattern:?} {haystack:?}");
    assert_eq!(re.count(haystack), got.len(), "{pattern:?} {haystack:?}");
}

#[test]
fn lazy_plain_tokens_count_individual_unicode_scalars() {
    for haystack in ["abc", "\u{03b1}\u{03b2}\u{03b3}"] {
        assert_eq!(LazyTokens.count(haystack), 3);
        assert_eq!(SwappedTokens.count(haystack), 3);
        assert_eq!(InlineSwappedTokens.count(haystack), 3);
        assert_eq!(SourceTokens.count(haystack), 1);
        assert_eq!(SwappedLazyTokens.count(haystack), 1);
        assert_eq!(InlineSwappedLazyTokens.count(haystack), 1);
    }
}

#[test]
fn token_greediness_variants_match_independent_oracle_on_every_valid_prefix() {
    let lazy = PATTERN.replace(r#"[^\r\n'"]+"#, r#"[^\r\n'"]+?"#);
    let inline = PATTERN.replacen("(?x)", "(?xU)", 1);
    let inline_lazy = lazy.replacen("(?x)", "(?xU)", 1);
    let lazy_quotes = PATTERN.replace(")*", ")*?");
    for haystack in [
        "",
        "abc",
        "\u{03b1}\u{03b2}\u{03b3}",
        "abc\r\nnext\nlast\r",
        r#""abc"'def'ghi"#,
        r#""a\"b"'c\\d'abc"#,
        "\"unterminated\n'closed' tail",
        "\u{03b1}\u{03b2}\"quoted \u{1f600}\"tail",
    ] {
        for end in haystack
            .char_indices()
            .map(|(at, _)| at)
            .chain(iter::once(haystack.len()))
        {
            let prefix = &haystack[..end];
            assert_variant(&LazyTokens, &lazy, false, prefix);
            assert_variant(&SwappedTokens, PATTERN, true, prefix);
            assert_variant(&SwappedLazyTokens, &lazy, true, prefix);
            assert_variant(&InlineSwappedTokens, &inline, false, prefix);
            assert_variant(&InlineSwappedLazyTokens, &inline_lazy, false, prefix);
            assert_variant(&LazyQuotedTokens, &lazy_quotes, false, prefix);
        }
    }
}
