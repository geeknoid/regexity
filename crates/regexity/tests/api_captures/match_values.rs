//! Public captures contracts.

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

regex!(FewGroups, r"(\w)(\w)");

regex!(Word, r"\w+");

regex!(DigitsStar, r"\d*");

#[test]
fn match_len_and_is_empty() {
    // Non-empty match not anchored at 0: len = end - start.
    let m = Word
        .find(" ab")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(m.start(), 1);
    assert_eq!(m.end(), 3);
    assert_eq!(m.len(), 2);
    assert!(!m.is_empty());
    // Empty match: `\d*` over "xyz" matches empty at 0.
    let e = DigitsStar
        .find("xyz")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(e.len(), 0);
    assert!(e.is_empty());
}

#[test]
fn match_clone_and_eq_compare_span_and_contents() {
    let a = FewGroups
        .find("ab")
        .expect("test fixture must compile or produce the expected match");
    #[expect(clippy::clone_on_copy, reason = "exercising the explicit Clone impl")]
    let b = a.clone();
    assert_eq!(a, b);
    // Equal spans over separately-allocated but equal haystacks are equal:
    // the impl compares haystack *contents*, not addresses.
    let owned = String::from("ab");
    let c = FewGroups
        .find(owned.as_str())
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(a, c);
    // Differing contents at the same span are not equal.
    assert_ne!(
        a,
        FewGroups
            .find("cd")
            .expect("test fixture must compile or produce the expected match")
    );
    // Differing spans are not equal.
    let longer = FewGroups
        .find("xxab")
        .expect("test fixture must compile or produce the expected match");
    assert_ne!(a, longer);
}
