#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

const PATTERN: &str = r#"^[\[\]{}&*!|>%@`#'"-]|:\s|:$|\s#|^\s|\s$"#;

regex!(
    EdgePairs,
    r#"^[\[\]{}&*!|>%@`#'"-]|:\s|:$|\s#|^\s|\s$"#,
    dialect = Rust
);

fn assert_parity(haystack: &str) {
    let reference = regex::Regex::new(PATTERN)
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        EdgePairs.count(haystack),
        reference.find_iter(haystack).count(),
        "{haystack:?}"
    );
    assert_eq!(
        EdgePairs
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
fn every_edge_and_pair_branch_preserves_priority() {
    for haystack in [
        "",
        "[text",
        "]text",
        "{text",
        "&text",
        "!text",
        "|text",
        ">text",
        "%text",
        "@text",
        "`text",
        "#text",
        "'text",
        "\"text",
        "-text",
        ": ",
        ":\t",
        ":\u{2003}",
        "text:",
        "text #",
        " #",
        " text",
        "text ",
        ":\n",
        " \n",
        "#\n",
    ] {
        assert_parity(haystack);
    }
}

#[test]
fn unicode_whitespace_and_end_z_newlines_are_exact() {
    for haystack in [
        "x:\u{00a0}y",
        "x\u{2003}#y",
        "\u{2003}#",
        "x\u{202f}",
        "x:\n",
        "x \n",
        "x:\n\n",
        "x\u{2003}#:\u{2009}",
        "é:\u{3000}世界",
    ] {
        assert_parity(haystack);
    }
}

#[test]
fn dense_false_and_punctuation_inputs_remain_linear() {
    let prose = "ordinary alpha numeric prose without candidate punctuation ".repeat(2048);
    assert_parity(&prose);

    let punctuation = ":# \t".repeat(16_384);
    assert_parity(&punctuation);

    let letters = "a".repeat(65_536);
    assert_parity(&letters);
}
