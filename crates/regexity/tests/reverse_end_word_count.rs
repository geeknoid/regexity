#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

const KEYWORD_PATTERN: &str = r"\b(?:in|of|from|within|to|on|for|by)\s*$";
const TABLESPACE_PATTERN: &str = r"(?i)TABLESPACE\s+(\w+)\s*$";

regex!(
    TrailingKeyword,
    r"\b(?:in|of|from|within|to|on|for|by)\s*$",
    dialect = Rust
);
regex!(
    TablespaceName,
    r"(?i)TABLESPACE\s+(\w+)\s*$",
    dialect = Rust
);

fn assert_parity(matcher: &impl Regex, pattern: &str, haystack: &str) {
    let reference = regex::Regex::new(pattern).unwrap();
    assert_eq!(
        matcher.count(haystack),
        reference.find_iter(haystack).count(),
        "{haystack:?}"
    );
    assert_eq!(
        matcher.find(haystack).map(|matched| matched.as_str()),
        reference.find(haystack).map(|matched| matched.as_str()),
        "{haystack:?}"
    );
}

#[test]
fn reverse_keyword_set_preserves_boundaries_and_unicode_whitespace() {
    for haystack in [
        "",
        "in",
        "prefix from",
        "prefix within\u{2003}\u{00a0}",
        "prefix by\n",
        "éin",
        "begin",
        "fromage",
        "prefix onto",
        "prefix FROM",
        "prefix for trailing",
    ] {
        assert_parity(&TrailingKeyword, KEYWORD_PATTERN, haystack);
    }
}

#[test]
fn reverse_folded_literal_word_preserves_unicode_and_captures() {
    for haystack in [
        "",
        "TABLESPACE name",
        "tablespace mixed_Case9",
        "prefix TABLESPACE Δοκιμή\u{2003}",
        "TABLESPACE 变量",
        "TABLESPACE name\n",
        "XTABLESPACE name",
        "TABLESPAC name",
        "TABLESPACE",
        "TABLESPACE ",
        "TABLESPACE name!",
        "TABLESPACE two words",
    ] {
        assert_parity(&TablespaceName, TABLESPACE_PATTERN, haystack);
    }

    assert_eq!(
        TablespaceName
            .captures("prefix TABLESPACE Δοκιμή")
            .and_then(|captures| captures.get(1))
            .map(|matched| matched.as_str()),
        Some("Δοκιμή")
    );
}
