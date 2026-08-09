#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

const BIBLIOGRAPHY_PATTERN: &str = r"#\s*bibliography\s*\(";
const TASK_HEADING_PATTERN: &str = r"(?i)^#{1,6}\s+(tasks|todos)\s*$";
const EXECUTE_METADATA_PATTERN: &str = r"\\ExecuteMetaData\[([^\]]+)\]\{([^}]+)\}";
const HEXAGON_PATTERN: &str = r"#define\s+(Q6_\w+)\s+__builtin_HEXAGON_(\w+)";

regex!(Bibliography, r"#\s*bibliography\s*\(");
regex!(TaskHeading, r"(?i)^#{1,6}\s+(tasks|todos)\s*$");
regex!(ExecuteMetadata, r"\\ExecuteMetaData\[([^\]]+)\]\{([^}]+)\}");
regex!(
    HexagonBuiltin,
    r"#define\s+(Q6_\w+)\s+__builtin_HEXAGON_(\w+)"
);

#[expect(
    clippy::needless_pass_by_value,
    reason = "the fixture helper accepts owned inputs to keep matcher and builder call sites uniform"
)]
fn assert_parity<R: Regex>(matcher: R, pattern: &str, haystack: &str) {
    let reference = regex::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        matcher
            .find_iter(haystack)
            .map(|matched| matched.range())
            .collect::<Vec<_>>(),
        reference
            .find_iter(haystack)
            .map(|matched| matched.range())
            .collect::<Vec<_>>(),
        "{haystack:?}"
    );
    assert_eq!(
        matcher.count(haystack),
        reference.find_iter(haystack).count(),
        "{haystack:?}"
    );
    let ours = matcher.captures(haystack);
    let theirs = reference.captures(haystack);
    for group in 0..matcher.captures_len() {
        assert_eq!(
            ours.as_ref()
                .and_then(|captures| captures.get(group))
                .map(|matched| matched.as_str()),
            theirs
                .as_ref()
                .and_then(|captures| captures.get(group))
                .map(|matched| matched.as_str()),
            "{haystack:?}, group {group}"
        );
    }
}

#[test]
fn fixed_whitespace_literal_preserves_unicode_and_adjacency() {
    for haystack in [
        "",
        "#bibliography(",
        "# bibliography (",
        "#\u{2003}bibliography\u{2003}(",
        "x# bibliography (y",
        "# bibliography",
        "## bibliography (",
        "# bibliographyy (",
        &"# bibliography (".repeat(128),
    ] {
        assert_parity(Bibliography, BIBLIOGRAPHY_PATTERN, haystack);
    }
}

#[test]
fn anchored_folded_heading_preserves_bounds_folding_and_end_anchor() {
    for haystack in [
        "",
        "# tasks",
        "###### TODOS  ",
        "###\u{2003}Tasks\u{2003}",
        "## ta\u{17f}\u{212a}\u{17f}",
        "tasks",
        "####### tasks",
        "# task",
        "# tasks\n",
        "x# tasks",
    ] {
        assert_parity(TaskHeading, TASK_HEADING_PATTERN, haystack);
    }
}

#[test]
fn two_excluded_fields_preserve_delimiters_captures_and_dense_input() {
    for haystack in [
        "",
        r"\ExecuteMetaData[a]{b}",
        r"\ExecuteMetaData[alpha beta]{gamma delta}",
        r"\ExecuteMetaData[λ]{世界}",
        r"\ExecuteMetaData[]{b}",
        r"\ExecuteMetaData[a]{}",
        r"\ExecuteMetaData[a]x{b}",
        r"\ExecuteMetaData[a]{b",
        r"\ExecuteMetaData[a]junk]{b}",
        &r"\ExecuteMetaData[a]{b}".repeat(128),
    ] {
        assert_parity(ExecuteMetadata, EXECUTE_METADATA_PATTERN, haystack);
    }
}

#[test]
fn fixed_word_record_preserves_unicode_words_and_required_whitespace() {
    for haystack in [
        "",
        "#define Q6_add __builtin_HEXAGON_add",
        "#define\u{2003}Q6_变量\u{2003}__builtin_HEXAGON_δοκιμή",
        "x#define Q6_a __builtin_HEXAGON_b",
        "#defineQ6_a __builtin_HEXAGON_b",
        "#define Q6_ __builtin_HEXAGON_b",
        "#define Q6_a__builtin_HEXAGON_b",
        "#define Q6_a __builtin_HEXAGON_",
        &"#define Q6_a __builtin_HEXAGON_b ".repeat(128),
    ] {
        assert_parity(HexagonBuiltin, HEXAGON_PATTERN, haystack);
    }
}
