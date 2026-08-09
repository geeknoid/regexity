#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

regex!(
    ScopedCaseModifierSuffix,
    r"(?i)((?-i:c{3}|\B\p{Lu})|(?:a)+)b",
    dialect = Python
);

#[test]
fn folded_reverse_literal_does_not_add_an_exact_byte_guard() {
    for haystack in ["aB", "aBc", "ab", "cccB"] {
        assert!(
            ScopedCaseModifierSuffix.is_match(haystack),
            "{haystack:?} should match"
        );
    }
}
