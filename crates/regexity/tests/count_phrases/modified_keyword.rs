#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

const PATTERN: &str = r"\b(?:public\s+|internal\s+|private\s+|fileprivate\s+|open\s+|final\s+|static\s+|class\s+)*\b(?:struct|class|actor|enum|protocol|extension|typealias)\s+([A-Za-z_][A-Za-z0-9_]*)";

regex!(
    SwiftDeclaration,
    r"\b(?:public\s+|internal\s+|private\s+|fileprivate\s+|open\s+|final\s+|static\s+|class\s+)*\b(?:struct|class|actor|enum|protocol|extension|typealias)\s+([A-Za-z_][A-Za-z0-9_]*)",
    dialect = Rust
);

fn assert_parity(haystack: &str) {
    let reference = regex::Regex::new(PATTERN)
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        SwiftDeclaration.count(haystack),
        reference.find_iter(haystack).count(),
        "{haystack:?}"
    );
    assert_eq!(
        SwiftDeclaration
            .find(haystack)
            .map(|matched| matched.as_str()),
        reference.find(haystack).map(|matched| matched.as_str()),
        "{haystack:?}"
    );
    assert_eq!(
        SwiftDeclaration
            .captures(haystack)
            .and_then(|captures| captures.get(1))
            .map(|matched| matched.as_str()),
        reference
            .captures(haystack)
            .and_then(|captures| captures.get(1))
            .map(|matched| matched.as_str()),
        "{haystack:?}"
    );
}

#[test]
fn modified_declarations_preserve_boundaries_and_suffixes() {
    for haystack in [
        "struct Thing",
        "public internal final struct Thing",
        "fileprivate class Example_2",
        "destruct Thing",
        "structural Thing",
        "public struct 9Bad",
        "éstruct Thing",
        "é struct Thing",
        "publicity struct Thing",
        "struct A\nprivate actor B\ntypealias C",
        "class struct class B",
        "class public final struct class C\nactor D",
    ] {
        assert_parity(haystack);
    }
}

#[test]
fn long_modifier_chains_remain_linear() {
    let mut haystack = "public ".repeat(16_384);
    haystack.push_str("final struct VeryLongDeclaration");
    assert_parity(&haystack);

    haystack.truncate(haystack.len() - "VeryLongDeclaration".len());
    haystack.push_str("9invalid");
    assert_parity(&haystack);
}
