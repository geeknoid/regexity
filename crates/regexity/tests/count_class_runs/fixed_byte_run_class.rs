#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

const PATTERN: &str = r"(\})\\(\\*)([$#@])";

regex!(EscapedDirective, r"(\})\\(\\*)([$#@])", dialect = Python);

fn assert_parity(haystack: &str) {
    let reference = regex::Regex::new(PATTERN)
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        EscapedDirective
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
        EscapedDirective.count(haystack),
        reference.find_iter(haystack).count(),
        "{haystack:?}"
    );
    let ours = EscapedDirective.captures(haystack);
    let theirs = reference.captures(haystack);
    for group in 0..EscapedDirective.captures_len() {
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
fn required_opener_greedy_run_and_final_class_match_reference() {
    for haystack in [
        "",
        r"}\$",
        r"}\\#",
        r"}\\\\@",
        r"}\\x",
        r"}$",
        r"x}\$",
        r"}\$}\#",
        r"}\\\\$ tail }\@",
        &format!("{}{}{}", r"}\x ", "\\".repeat(32 * 1024), r"}\$"),
    ] {
        assert_parity(haystack);
    }
}

#[test]
fn captures_preserve_the_fixed_and_repeated_backslash_split() {
    let captures = EscapedDirective
        .captures(r"}\\\\@")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        captures
            .get(1)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "}"
    );
    assert_eq!(
        captures
            .get(2)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "\\\\\\"
    );
    assert_eq!(
        captures
            .get(3)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "@"
    );
}
