//! Minimal public-contract witnesses that also compile on the original baseline.

use regexity::{Regex, regex};

regex!(
    TextCiOffset,
    r"(?i:alpha!|ALPHA\?|alphabet|sk!|sk\?)",
    dialect = Rust
);
regex!(
    ByteCiOffset,
    r"(?i:alpha!|ALPHA\?|alphabet|sk!|sk\?)",
    bytes,
    dialect = Rust
);
regex!(
    Utf8LiteralBytes,
    "(\u{e9}x|\u{e8}|x\u{e9}|\u{1f642}!)",
    bytes,
    dialect = Rust
);

#[test]
fn text_ci_find_maximum_offset_is_past_end_not_an_overflow() {
    assert!(TextCiOffset.find_at("SK!", usize::MAX).is_none());
}

#[test]
fn byte_ci_find_maximum_offset_is_past_end_not_an_overflow() {
    assert!(ByteCiOffset.find_at(b"SK!", usize::MAX).is_none());
}

#[test]
fn byte_literal_unicode_source_matches_its_documented_utf8_encoding() {
    let bytes = "\u{e8}\u{e9}xx\u{e9}\u{1f642}!".as_bytes();
    assert_eq!(Utf8LiteralBytes.count(bytes), 4);
}

#[test]
fn byte_literal_unicode_find_and_captures_keep_byte_spans() {
    let bytes = b"\xff\xc3\xa9x";
    assert_eq!(Utf8LiteralBytes.find(bytes).map(|m| m.range()), Some(1..4));
    let captures = Utf8LiteralBytes
        .captures(bytes)
        .expect("UTF-8 literal in raw bytes");
    assert_eq!(captures.get(0).map(|m| m.range()), Some(1..4));
    assert_eq!(captures.get(1).map(|m| m.range()), Some(1..4));
}
