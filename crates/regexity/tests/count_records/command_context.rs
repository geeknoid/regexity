#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

const PATTERN: &str = r"(?:^|[;&|]\s*|\n)\s*npm\s+publish(?:\s|$)";

regex!(
    PublishCommand,
    r"(?:^|[;&|]\s*|\n)\s*npm\s+publish(?:\s|$)",
    dialect = Rust
);

fn assert_parity(haystack: &str) {
    let reference = regex::Regex::new(PATTERN)
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        PublishCommand.count(haystack),
        reference.find_iter(haystack).count(),
        "{haystack:?}"
    );
    assert_eq!(
        PublishCommand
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
fn command_context_count_preserves_context_whitespace_and_end_conditions() {
    for haystack in [
        "",
        "npm publish",
        " npm   publish ",
        "\u{2003}npm\u{2002}publish\u{2009}",
        ";npm publish ",
        "& \t npm \n publish\n",
        "| \u{2003} npm \u{2002} publish ",
        "prefix npm publish suffix",
        "x;npm publish\ntext",
        "npmish publish npm publishx",
        "\nnpm publish ",
        ";\n \tnpm publish ",
        "npm publish\nnpm publish",
        "npm publish\n\nnpm publish",
        ";npm publish ;npm publish ",
        "é;npm\u{2003}publish 世界",
    ] {
        assert_parity(haystack);
    }
}

#[test]
fn command_context_count_skips_embedded_false_candidates() {
    let haystack = format!(
        "{}\n npm publish {}",
        "xnpm publishx ".repeat(8_192),
        "npm-no publish ".repeat(8_192),
    );
    assert_parity(&haystack);

    let dense_contexts = format!(
        "{}; \u{2003} npm \u{2002} publish ",
        ";&|\t\n npmish publishx ; npm-no publish ".repeat(8_192)
    );
    assert_parity(&dense_contexts);
}
