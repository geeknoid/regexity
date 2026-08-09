//! Public search contracts.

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

regex!(NoMatch, r"zzz");

regex!(NamedKv, r"(?<k>\w+)=(?<v>\w+)");

#[test]
fn iterator_full_exhaustion() {
    // Drive find_iter and captures_iter to completion (covers the `done` paths).
    let v: Vec<_> = Word.find_iter("a bb ccc").collect();
    assert_eq!(v.len(), 3);
    let cv: Vec<_> = NamedKv.captures_iter("a=1 b=2").collect();
    assert_eq!(cv.len(), 2);
    // Empty haystack.
    assert_eq!(Word.find_iter("").count(), 0);
}

regex!(DigitsStar, r"\d*");

#[test]
fn forward_iter_empty_match_stepping_exact_spans() {
    // `\d*` over "a12b": empty at 0, "12" at 1..3, empty at 4.
    let spans: Vec<(usize, usize)> = DigitsStar
        .find_iter("a12b")
        .map(|m| (m.start(), m.end()))
        .collect();
    assert_eq!(spans, vec![(0, 0), (1, 3), (4, 4)]);
    // With a 2-byte 'é' on both ends: empty at 0, "1" at 2..3, empty at 5,
    // exercising the multi-byte advance.
    let spans2: Vec<(usize, usize)> = DigitsStar
        .find_iter("é1é")
        .map(|m| (m.start(), m.end()))
        .collect();
    assert_eq!(spans2, vec![(0, 0), (2, 3), (5, 5)]);
    // `count` drives `helpers::count_matches`, whose empty-match dedup skips the
    // empty match coinciding with the previous match's end (the `(3,3)` between
    // "12" and the trailing empty).
    assert_eq!(DigitsStar.count("a12b"), 3);
    assert_eq!(DigitsStar.count("ab"), 3);
    // Empty matches over multi-byte chars (each α is 2 bytes): empties at
    // 0,2,4,6, exercising the multi-byte advance between empty matches.
    assert_eq!(DigitsStar.find_iter("ααα").count(), 4);
    // `count` (via `helpers::count_matches`) must use the same multi-byte advance
    // between consecutive empty matches: 4 empties over "ααα" (offsets 0,2,4,6).
    // Pins the `e + decode_char(..).len` cursor step in the empty-match branch.
    assert_eq!(DigitsStar.count("ααα"), 4);
}

#[test]
fn is_match_at_respects_start() {
    assert!(Word.is_match_at("  ab", 0));
    // Starting at the end (or past the only match) yields no match.
    assert!(!Word.is_match_at("ab", 2));
    assert!(!NoMatch.is_match_at("ab", 0));
}
