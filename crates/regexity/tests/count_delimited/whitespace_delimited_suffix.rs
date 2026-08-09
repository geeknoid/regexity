#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

const PATTERN: &str = "\\s+\"(.*?)\" \\{\\n";

regex!(
    WhitespaceDelimitedSuffix,
    "\\s+\"(.*?)\" \\{\\n",
    dialect = Go
);

fn assert_parity(haystack: &str) {
    let reference = regex::Regex::new(PATTERN)
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        WhitespaceDelimitedSuffix.count(haystack),
        reference.find_iter(haystack).count(),
        "{haystack:?}"
    );
    assert_eq!(
        WhitespaceDelimitedSuffix
            .find_iter(haystack)
            .map(|matched| matched.as_str())
            .collect::<Vec<_>>(),
        reference
            .find_iter(haystack)
            .map(|matched| matched.as_str())
            .collect::<Vec<_>>(),
        "{haystack:?}"
    );
}

#[test]
fn whitespace_quotes_and_terminators_match_reference() {
    for haystack in [
        "",
        " \"body\" {\n",
        "\u{2003}\"Unicode whitespace\" {\n",
        "\t \u{2009}\"mixed\" {\n",
        "prefix \"first\" noise \"closing\" {\n",
        " \"a\" \"b\" {\n",
        " \"embedded \\\" quote\" {\n",
        " \"missing suffix\"",
        " \"wrong\" {\r\n",
        " \"body\ntext\" {\n",
        " \"\" {\n",
        " \"one\" {\n \"two\" {\n",
        " \"one\" {\n\t\"two\" {\n",
        "noise \"bad\" noise \u{2003}\"good\" {\ntrailing",
    ] {
        assert_parity(haystack);
    }
}

#[test]
fn dense_quotes_whitespace_and_prose_remain_linear() {
    assert_parity(&format!("{}end", " \" ".repeat(32 * 1024)));
    assert_parity(&format!("{} \"match\" {{\n", "\"noise".repeat(32 * 1024)));
    assert_parity(&"ordinary prose without candidate delimiters. ".repeat(16 * 1024));
    assert_parity(&format!("{}\"body\" {{\n", "\u{2003}".repeat(64 * 1024)));
}

#[test]
fn randomized_delimited_spans_match_reference() {
    let whitespace = [" ", "\t", "\n", "\u{2003}", " \u{2009}"];
    let bodies = ["", "a", "a\"b", "世界", "a\nb"];
    let endings = ["\" {\n", "\" {", "\"  {\n", "\" {\r\n"];
    let mut state = 0x9e37_79b9u32;

    for _ in 0..512 {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let pick = |len: usize, shift: u32| ((state >> shift) as usize) % len;
        let haystack = format!(
            "noise{}\"{}{}tail",
            whitespace[pick(whitespace.len(), 0)],
            bodies[pick(bodies.len(), 5)],
            endings[pick(endings.len(), 10)]
        );
        assert_parity(&haystack);
    }
}

#[test]
fn captures_remain_on_generic_matcher() {
    let haystack = "prefix \u{2003}\"first \\\" body\" {\n";
    let reference = regex::Regex::new(PATTERN)
        .expect("test fixture must compile or produce the expected match");
    let ours = WhitespaceDelimitedSuffix
        .captures(haystack)
        .expect("test fixture must compile or produce the expected match");
    let theirs = reference
        .captures(haystack)
        .expect("test fixture must compile or produce the expected match");
    for group in 0..WhitespaceDelimitedSuffix.captures_len() {
        assert_eq!(
            ours.get(group).map(|matched| matched.as_str()),
            theirs.get(group).map(|matched| matched.as_str()),
            "group {group}"
        );
    }
}
