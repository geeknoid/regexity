#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

const QUOTED: &str = r#""([^"\\]*(?:\\.[^"\\]*)*)""#;
const REASONING: &str = r"(?s)<reasoning>(.*?)</reasoning>";
const WHITESPACE_FIELDS: &str = r"\[([^\]]+)\]\s*\n\s*\(([^)]+)\)";

regex!(EscapedQuoted, r#""([^"\\]*(?:\\.[^"\\]*)*)""#, dialect = Go);
regex!(
    LazyReasoning,
    r"(?s)<reasoning>(.*?)</reasoning>",
    dialect = Go
);
regex!(
    WhitespaceFields,
    r"\[([^\]]+)\]\s*\n\s*\(([^)]+)\)",
    dialect = Go
);

#[expect(
    clippy::needless_pass_by_value,
    reason = "the fixture helper accepts owned inputs to keep matcher and builder call sites uniform"
)]
fn assert_parity<R: Regex<str>>(compiled: R, pattern: &str, haystack: &str) {
    let reference = regex::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        compiled.count(haystack),
        reference.find_iter(haystack).count(),
        "{pattern:?} on {haystack:?}"
    );
    assert_eq!(
        compiled.find(haystack).map(|matched| matched.range()),
        reference.find(haystack).map(|matched| matched.range()),
        "{pattern:?} on {haystack:?}"
    );
}

#[test]
fn escaped_quotes_preserve_escape_and_unterminated_semantics() {
    for haystack in [
        "",
        r#""""#,
        r#""plain""#,
        r#""escaped \" quote""#,
        r#""escaped \\ slash" "next""#,
        "\"line\\\nbreak\"",
        r#""unterminated \"#,
        r#"before "one" middle "two" after"#,
        &format!("{}\"valid\"", "\"unterminated \\".repeat(8_192)),
        &"\"".repeat(65_536),
    ] {
        assert_parity(EscapedQuoted, QUOTED, haystack);
    }
    let captures = EscapedQuoted
        .captures(r#""a\"b""#)
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        captures
            .get(1)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        r#"a\"b"#
    );
}

#[test]
fn lazy_dotall_uses_the_first_closer() {
    for haystack in [
        "",
        "<reasoning></reasoning>",
        "<reasoning>one</reasoning><reasoning>two</reasoning>",
        "<reasoning>line one\nline two</reasoning>",
        "<reasoning>outer <reasoning> inner</reasoning> tail</reasoning>",
        "<reasoning>unterminated",
        &format!(
            "{}<reasoning>valid</reasoning>",
            "<reasoning>unterminated ".repeat(512)
        ),
        &"<reasoning>".repeat(1_024),
    ] {
        assert_parity(LazyReasoning, REASONING, haystack);
    }
    let captures = LazyReasoning
        .captures("<reasoning>first</reasoning>later</reasoning>")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        captures
            .get(1)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "first"
    );
}

#[test]
fn whitespace_separated_fields_preserve_unicode_and_nonempty_fields() {
    for haystack in [
        "[left]\n(right)",
        "[left] \t\n \t(right)",
        "[left]\u{a0}\n\u{a0}(right)",
        "[left]\n\n(right)",
        "[left](right)",
        "[]\n(right)",
        "[left]\n()",
        "[left]\n(unterminated",
        "[unterminated\n(right)",
        "[a]\n(b)[c]\n(d)",
        &format!("{}[ok]\n(value)", "[".repeat(32_768)),
    ] {
        assert_parity(WhitespaceFields, WHITESPACE_FIELDS, haystack);
    }
}

#[test]
fn randomized_delimiter_streams_match_reference() {
    let quoted =
        regex::Regex::new(QUOTED).expect("test fixture must compile or produce the expected match");
    let reasoning = regex::Regex::new(REASONING)
        .expect("test fixture must compile or produce the expected match");
    let whitespace = regex::Regex::new(WHITESPACE_FIELDS)
        .expect("test fixture must compile or produce the expected match");
    let alphabet = [
        "\"",
        "\\",
        "[",
        "]",
        "(",
        ")",
        "<reasoning>",
        "</reasoning>",
        "\n",
        "\t",
        "\u{a0}",
        "a",
    ];
    let mut state = 0x9e37_79b9_u32;
    for _ in 0..384 {
        let mut haystack = String::new();
        for _ in 0..96 {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            haystack.push_str(alphabet[(state as usize) % alphabet.len()]);
        }
        assert_eq!(
            EscapedQuoted.count(&haystack),
            quoted.find_iter(&haystack).count()
        );
        assert_eq!(
            LazyReasoning.count(&haystack),
            reasoning.find_iter(&haystack).count()
        );
        assert_eq!(
            WhitespaceFields.count(&haystack),
            whitespace.find_iter(&haystack).count()
        );
    }
}
