#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};
use std::fmt::Write as _;

regex!(
    TransferPhrase,
    r"(transfer|move|send)\s+(all\s+)?(funds|money|balance)\s+to",
    dialect = Python
);
regex!(
    DeclarationPhrase,
    r"\b(?:class|interface|object)\s+[A-Za-z_]",
    dialect = Rust
);

fn reference_count(pattern: &str, haystack: &str) -> usize {
    regex::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match")
        .find_iter(haystack)
        .count()
}

#[test]
fn transfer_phrase_covers_every_keyword_combination() {
    let mut haystack = String::new();
    for action in ["transfer", "move", "send"] {
        for qualifier in ["", "all "] {
            for asset in ["funds", "money", "balance"] {
                write!(haystack, "{action}\u{2003}{qualifier}{asset}\tto;")
                    .expect("writing to a String cannot fail");
            }
        }
    }
    haystack.push_str("send all\u{2003}balance\u{2002}to;");
    let pattern = r"(transfer|move|send)\s+(all\s+)?(funds|money|balance)\s+to";
    assert_eq!(TransferPhrase.count(&haystack), 19);
    assert_eq!(
        TransferPhrase.count(&haystack),
        reference_count(pattern, &haystack)
    );
    assert_eq!(
        TransferPhrase
            .captures(&haystack)
            .and_then(|captures| captures.get(1))
            .map(|matched| matched.as_str()),
        Some("transfer")
    );
}

#[test]
fn declaration_phrase_preserves_boundary_and_class_atom() {
    let haystack = "class A xclass B interface\u{2003}_ object\tz \
        déclass Q class 9 object é interface";
    let pattern = r"\b(?:class|interface|object)\s+[A-Za-z_]";
    assert_eq!(
        DeclarationPhrase.count(haystack),
        reference_count(pattern, haystack)
    );
    assert_eq!(DeclarationPhrase.count(haystack), 3);
    assert_eq!(
        DeclarationPhrase
            .find(haystack)
            .map(|matched| matched.as_str()),
        Some("class A")
    );
}

#[test]
fn malformed_and_dense_phrases_match_reference() {
    let transfer_pattern = r"(transfer|move|send)\s+(all\s+)?(funds|money|balance)\s+to";
    let declaration_pattern = r"\b(?:class|interface|object)\s+[A-Za-z_]";
    let transfer = format!(
        "{} move all money to send funds to",
        "transferall funds transfer allfunds send money x ".repeat(2048)
    );
    let declaration = format!(
        "{} class Z interface _",
        "xclass class9 objecté interface 9 class ".repeat(2048)
    );
    assert_eq!(
        TransferPhrase.count(&transfer),
        reference_count(transfer_pattern, &transfer)
    );
    assert_eq!(
        DeclarationPhrase.count(&declaration),
        reference_count(declaration_pattern, &declaration)
    );
}
