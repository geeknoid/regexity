//! Public replace split contracts.

#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::unwrap_used,
    clippy::panic,
    clippy::unreadable_literal,
    clippy::field_reassign_with_default,
    clippy::needless_collect,
    clippy::too_long_first_doc_paragraph,
    clippy::missing_panics_doc,
    reason = "test/bench/example code"
)]

use regexity::{Regex, regex};

regex!(Word, r"\w+");

#[test]
fn owned_and_borrowed_string_replacers_preserve_limits() {
    // Passing an owned `String` (not `&str`/`&String`) exercises
    // `impl Replacer for String`.
    assert_eq!(Word.replace_all("a b", String::from("X")), "X X");
    assert_eq!(Word.replace("a b", String::from("Y")), "Y b");

    {
        let rep = String::from("X");
        assert_eq!(Word.replace_all("a b", &rep), "X X");
        assert_eq!(Word.replacen("a b c", 0, "X"), "a b c");
    }
}
