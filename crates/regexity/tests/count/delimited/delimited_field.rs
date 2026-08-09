#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

regex!(AdjacentFields, r"\[([^\]]+)\]\(([^)]+)\)");
regex!(NestedBracket, r"\[((?:\[.*\])|.+)\]");
regex!(BacktickField, r"`(?:[^`\n]|\\.)*`");
regex!(QuotedNonspace, r"'(\S+)'");
regex!(OpenedConstant, r"(?:`)([A-Z_]+)");
regex!(CommentConstant, r"/\*([A-Z_]+)\*/");
regex!(BracedIdentifier, r"\{[a-zA-Z_][a-zA-Z0-9_]*\}");
regex!(LibcLiteral, r"\{libc\}");

#[expect(
    clippy::needless_pass_by_value,
    reason = "the fixture helper accepts owned inputs to keep matcher and builder call sites uniform"
)]
fn assert_parity<R: Regex>(compiled: R, pattern: &str, haystacks: &[&str]) {
    let reference = regex::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match");
    for haystack in haystacks {
        assert_eq!(
            compiled.count(haystack),
            reference.find_iter(haystack).count(),
            "{pattern:?} on {haystack:?}"
        );
        assert_eq!(
            compiled
                .find_iter(haystack)
                .map(|matched| matched.as_str())
                .collect::<Vec<_>>(),
            reference
                .find_iter(haystack)
                .map(|matched| matched.as_str())
                .collect::<Vec<_>>(),
            "{pattern:?} on {haystack:?}"
        );
        let ours = compiled.captures(haystack);
        let theirs = reference.captures(haystack);
        for group in 0..compiled.captures_len() {
            assert_eq!(
                ours.as_ref()
                    .and_then(|captures| captures.get(group))
                    .map(|matched| matched.as_str()),
                theirs
                    .as_ref()
                    .and_then(|captures| captures.get(group))
                    .map(|matched| matched.as_str()),
                "{pattern:?} on {haystack:?}, group {group}"
            );
        }
    }
}

#[test]
fn adjacent_and_nested_fields_preserve_greedy_endpoints() {
    assert_parity(
        AdjacentFields,
        r"\[([^\]]+)\]\(([^)]+)\)",
        &[
            "",
            "[a](b)",
            "[](b)",
            "[a]()",
            "[a](b)c)",
            "[a](β) [c](δ)",
            "[a]x(b)",
            "[a](b\nc)",
        ],
    );
    assert_parity(
        NestedBracket,
        r"\[((?:\[.*\])|.+)\]",
        &[
            "",
            "[]",
            "[a]",
            "[a]x]",
            "[[a]]",
            "[[a]x]",
            "[[a]] [b]",
            "[a\nb]",
            "[α] [β]",
        ],
    );
}

#[test]
fn quoted_fields_preserve_unicode_and_escape_priority() {
    assert_parity(
        QuotedNonspace,
        r"'(\S+)'",
        &[
            "",
            "''",
            "'a'",
            "'a'b'",
            "'αβ'",
            "'a b'",
            "'a' 'b'",
            "'a'\u{2003}'b'",
        ],
    );
    assert_parity(
        BacktickField,
        r"`(?:[^`\n]|\\.)*`",
        &[
            "",
            "``",
            "`abc`",
            r"`a\`b`",
            "`a\nb`",
            r"`a\\b` `c`",
            "`αβ`",
        ],
    );
}

#[test]
fn identifier_delimiters_preserve_bounds_and_classes() {
    assert_parity(
        OpenedConstant,
        r"(?:`)([A-Z_]+)",
        &["", "`", "`A", "`A_B", "`abc", "x`A y`B"],
    );
    assert_parity(
        CommentConstant,
        r"/\*([A-Z_]+)\*/",
        &["", "/**/", "/*A*/", "/*A_B*/", "/*a*/", "/*A*//*B*/"],
    );
    assert_parity(
        BracedIdentifier,
        r"\{[a-zA-Z_][a-zA-Z0-9_]*\}",
        &["", "{}", "{a}", "{_a0}", "{0a}", "{a-b}", "{α}", "{a}{b}"],
    );
    assert_parity(
        LibcLiteral,
        r"\{libc\}",
        &["", "{libc}", "{{libc}}", "{lib}", "{libc}{libc}"],
    );
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "the pseudo-random test sampler deliberately uses the low pointer-width bits"
)]
#[test]
fn randomized_delimiter_noise_preserves_parity() {
    let alphabet = b"[](){}'`/*\\_ABCabc019 \n";
    let mut state = 0x8f31_2d47_9b5a_c6e1u64;
    let mut cases = Vec::new();
    for _ in 0..256 {
        let len = (state as usize % 192) + 1;
        let mut value = String::with_capacity(len);
        for _ in 0..len {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            value.push(alphabet[(state >> 32) as usize % alphabet.len()] as char);
        }
        cases.push(value);
    }
    let refs = cases.iter().map(String::as_str).collect::<Vec<_>>();
    assert_parity(AdjacentFields, r"\[([^\]]+)\]\(([^)]+)\)", &refs);
    assert_parity(NestedBracket, r"\[((?:\[.*\])|.+)\]", &refs);
    assert_parity(QuotedNonspace, r"'(\S+)'", &refs);
    assert_parity(OpenedConstant, r"(?:`)([A-Z_]+)", &refs);
    assert_parity(CommentConstant, r"/\*([A-Z_]+)\*/", &refs);
    assert_parity(BracedIdentifier, r"\{[a-zA-Z_][a-zA-Z0-9_]*\}", &refs);
}
