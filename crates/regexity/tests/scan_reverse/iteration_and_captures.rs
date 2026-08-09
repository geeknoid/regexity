//! Public scan reverse contracts.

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

regex!(RtlDigits, r"\d+", right_to_left, dialect = DotNet);

regex!(RtlPair, r"(\d)(\d)", right_to_left, dialect = DotNet);

regex!(RtlEmpty, r"\d*", right_to_left, dialect = DotNet);

#[test]
fn right_to_left_iteration_and_captures() {
    // find / find_at
    assert_eq!(RtlDigits.find("a12b34").map(|m| m.as_str()), Some("34"));
    // find_iter over an RTL matcher (covers the RTL branch of find_all). Matches
    // are returned in left-to-right text order regardless of search direction.
    let spans: Vec<&str> = RtlDigits
        .find_iter("a12 b34 c5")
        .map(|m| m.as_str())
        .collect();
    assert_eq!(spans, vec!["12", "34", "5"]);
    // captures + captures_iter (covers RTL captures_all).
    let c = RtlPair
        .captures("z89")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        (c[1].to_string(), c[2].to_string()),
        ("8".into(), "9".into())
    );
    let pairs: Vec<String> = RtlPair
        .captures_iter("12 34")
        .map(|c| c[0].to_string())
        .collect();
    assert_eq!(pairs, vec!["12", "34"]);
    // count over RTL.
    assert_eq!(RtlDigits.find_iter("1 2 3").count(), 3);
    assert!(RtlDigits.is_match("x9"));
    assert!(!RtlDigits.is_match("abc"));
}

regex!(RtlOptDigit, r"(\d)?", right_to_left, dialect = DotNet);

#[test]
fn right_to_left_empty_matches() {
    // `\d*` can match empty; RTL empty-match stepping must still terminate.
    let n = RtlEmpty.find_iter("a1b").count();
    assert!(n >= 1);
    // An all-empty haystack: RTL stepping walks left to position 0 and stops.
    assert!(RtlEmpty.find_iter("ab").count() >= 1);
    assert!(RtlEmpty.find_iter("").count() >= 1);
    assert!(RtlEmpty.find_iter("a").count() >= 1);
    assert!(RtlOptDigit.captures_iter("").count() >= 1);
    assert!(RtlOptDigit.captures_iter("a").count() >= 1);
    // captures over an empty-capable RTL matcher (covers captures_all RTL empties).
    let caps: Vec<_> = RtlOptDigit.captures_iter("a1b").collect();
    assert!(!caps.is_empty());
    assert!(RtlOptDigit.captures_iter("xy").count() >= 1);
    // replace over RTL.
    assert_eq!(RtlDigits.replace_all("a1b2", "#"), "a#b#");
}

#[test]
fn right_to_left_empty_after_nonempty_is_deduplicated() {
    // `\d*` RTL over "12" matches "12" (0..2) then an empty match at start 0;
    // the empty match coinciding with the previous start is deduplicated.
    assert_eq!(RtlEmpty.find_iter("12").count(), 1);
    // Same dedup logic in `captures_all`: "2","1" then a deduplicated empty at 0.
    assert_eq!(RtlOptDigit.captures_iter("12").count(), 2);
    // `captures_all` dedup with a non-zero start: `\d*` RTL over "a12" matches
    // "12" (1..3), skips a coincident empty at start 1, then an empty at 0.
    assert_eq!(RtlEmpty.captures_iter("a12").count(), 2);
    // Exact counts for fully-empty / mixed haystacks.
    assert_eq!(RtlEmpty.find_iter("ab").count(), 3);
    assert_eq!(RtlEmpty.find_iter("a1b").count(), 3);
}

#[test]
fn captures_read_starts_from_the_end_for_rtl_matchers() {
    // `captures_read` picks its start position from `RIGHT_TO_LEFT`; for an RTL
    // matcher that is `haystack.len()`, not 0.
    let mut locs = RtlPair.capture_locations();
    let m = RtlPair
        .captures_read(&mut locs, "12 34")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!((m.start(), m.end()), (3, 5));
    assert_eq!(locs.get(1), Some((3, 4)));
    assert_eq!(locs.get(2), Some((4, 5)));
}
