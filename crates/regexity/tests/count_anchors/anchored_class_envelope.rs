#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

regex!(
    BraceIdentifier,
    r"^\{[A-Za-z][A-Za-z0-9:._+-]*\}",
    dialect = Go
);
regex!(
    EndedBraceIdentifier,
    r"^\{[A-Za-z][A-Za-z0-9:._+-]*\}$",
    dialect = Rust
);
regex!(
    StrictBraceIdentifier,
    r"^\{[A-Za-z][A-Za-z0-9:._+-]*\}\z",
    dialect = Rust
);

fn assert_parity<R: Regex>(compiled: &R, pattern: &str, haystack: &str) {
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
fn literal_first_class_tail_class_and_suffix_match_reference() {
    const PATTERN: &str = r"^\{[A-Za-z][A-Za-z0-9:._+-]*\}";
    for haystack in [
        "",
        "{}",
        "{a}",
        "{Z0:._+-}",
        "{a} trailing",
        "{a}{b}",
        "{0}",
        "{é}",
        "{a/b}",
        "{a",
        "x{a}",
        &format!("{{a{}}} trailing", "Z0:._+-".repeat(8_192)),
    ] {
        assert_parity(&BraceIdentifier, PATTERN, haystack);
    }
}

#[test]
fn optional_end_anchor_preserves_end_and_end_z() {
    for haystack in ["{a}", "{a}\n", "{a}x", "{a}\r\n", "{a-b_1}", "{a/b}"] {
        assert_parity(
            &EndedBraceIdentifier,
            r"^\{[A-Za-z][A-Za-z0-9:._+-]*\}$",
            haystack,
        );
        assert_parity(
            &StrictBraceIdentifier,
            r"^\{[A-Za-z][A-Za-z0-9:._+-]*\}\z",
            haystack,
        );
    }
}
