#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

const PATTERN: &str = r"(?P<dir>[a-zA-Z_]\w*)[ \t]*(?:[ \t]+(?P<param>[^ \t].*))?$";

regex!(
    IdentifierParam,
    r"(?P<dir>[a-zA-Z_]\w*)[ \t]*(?:[ \t]+(?P<param>[^ \t].*))?$",
    dialect = Rust
);

fn assert_parity(haystack: &str) {
    let reference = regex::Regex::new(PATTERN)
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        IdentifierParam.count(haystack),
        reference.find_iter(haystack).count(),
        "{haystack:?}"
    );
    assert_eq!(
        IdentifierParam
            .find(haystack)
            .map(|matched| matched.as_str()),
        reference.find(haystack).map(|matched| matched.as_str()),
        "{haystack:?}"
    );
    let ours = IdentifierParam.captures(haystack);
    let theirs = reference.captures(haystack);
    for group in 0..=2 {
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
fn identifier_only_and_horizontal_spacing_preserve_captures() {
    for haystack in [
        "",
        "name",
        "_name123",
        "prefix name",
        "name ",
        "name\t\t",
        "123name",
        "éname",
        "变量name",
        "a变量_9",
        "123",
        "---",
        " \t ",
    ] {
        assert_parity(haystack);
    }
}

#[test]
fn parameter_tails_preserve_greediness_and_ascii_separators() {
    for haystack in [
        "name value",
        "name\tvalue with spaces",
        "prefix name  value\tand more",
        "name \t value",
        "name\t=value",
        "name\u{2003}value",
        "name \n123",
        "name \nvalue",
        "first value\nsecond parameter",
        "name value\n",
        "name\t\n",
    ] {
        assert_parity(haystack);
    }
}

#[test]
fn long_words_and_dense_tails_remain_linear() {
    let long_identifier = "a".repeat(65_536);
    assert_parity(&long_identifier);

    let long_parameter = format!("name {}", "a".repeat(65_536));
    assert_parity(&long_parameter);

    let dense = "abc-def ghi=jkl ".repeat(4096);
    assert_parity(&dense);
}
