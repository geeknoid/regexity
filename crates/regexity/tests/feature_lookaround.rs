#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::unwrap_used,
    clippy::panic,
    clippy::unreadable_literal,
    clippy::field_reassign_with_default,
    clippy::too_long_first_doc_paragraph,
    clippy::missing_panics_doc,
    reason = "test/bench/example code"
)]
//! Look-around assertions (look-ahead and look-behind, including the
//! variable-length look-behind that the `regex` crate does not support).

use regexity::{Regex, regex};

regex!(PriceDigits, r"(?<=\$)\d+", dialect = Pcre);
regex!(NotPriceDigits, r"(?<!\$)\b\d+", dialect = Pcre);
regex!(FollowedByBar, r"foo(?=bar)", dialect = Pcre);
regex!(NotFollowedByBar, r"foo(?!bar)", dialect = Pcre);
regex!(ThousandsBlock, r"\d{1,3}(?=(?:\d{3})+\b)", dialect = Pcre);
// Unbounded-width lookbehind: PCRE rejects this, .NET does not.
regex!(VarLenBehind, r"(?<=ab+)c", dialect = DotNet);
regex!(WordBeforeColon, r"\w+(?=:)", dialect = Pcre);
// A lookbehind body whose atomicity verdict *differs by direction*: forward,
// `c+` is followed by `_` and can be made atomic; backward -- the direction a
// lookbehind body actually runs -- it is followed by `(?:z|cc)`, which overlaps
// it, and making it atomic loses matches. See `backtracks_into_a_lookbehind_loop`.
regex!(
    BehindOverlappingLoop,
    r"(?<=(?:z|cc)c+_)d",
    dialect = DotNet
);

#[test]
fn positive_lookbehind() {
    assert_eq!(PriceDigits.find("$100").map(|m| m.as_str()), Some("100"));
    assert_eq!(
        PriceDigits
            .find("cost $42 now")
            .map(|m| (m.start(), m.end())),
        Some((6, 8))
    );
    assert!(!PriceDigits.is_match("100"));
}

#[test]
fn negative_lookbehind() {
    // A run of digits not immediately preceded by '$'.
    assert_eq!(NotPriceDigits.find("100").map(|m| m.as_str()), Some("100"));
    assert!(!NotPriceDigits.is_match("$100"));
}

#[test]
fn positive_lookahead() {
    assert_eq!(
        FollowedByBar.find("foobar").map(|m| m.as_str()),
        Some("foo")
    );
    assert!(!FollowedByBar.is_match("foobaz"));
    // The look-ahead is zero-width: "bar" is not consumed.
    assert_eq!(FollowedByBar.find("foobar").map(|m| m.end()), Some(3));
}

#[test]
fn negative_lookahead() {
    assert!(NotFollowedByBar.is_match("foobaz"));
    assert!(!NotFollowedByBar.is_match("foobar"));
}

#[test]
fn lookahead_for_grouping() {
    // Leading group of a thousands-separated number.
    assert_eq!(
        ThousandsBlock.find("1234567").map(|m| m.as_str()),
        Some("1")
    );
}

#[test]
fn variable_length_lookbehind() {
    assert!(VarLenBehind.is_match("abbbc"));
    assert!(VarLenBehind.is_match("abc"));
    assert!(!VarLenBehind.is_match("ac"));
}

#[test]
fn lookahead_does_not_consume() {
    let spans: Vec<&str> = WordBeforeColon
        .find_iter("key:val foo:bar")
        .map(|m| m.as_str())
        .collect();
    assert_eq!(spans, vec!["key", "foo"]);
}

/// A lookbehind body must be reduced in the direction it *runs*, not the
/// direction enclosing it.
///
/// `make_loops_atomic` reduces a lookaround body with `Dir::from(behind)`,
/// because a lookbehind body walks right-to-left however the outer match is
/// walking. Nothing used to notice when that was wrong: inverting it to
/// `Dir::from(!behind)` left all 76 workspace test targets green and the codegen
/// size baseline byte-identical, while changing the emitted code. This is the
/// test that closes that hole.
///
/// `(?:z|cc)c+_` is the discriminating body because the two directions disagree
/// about it -- `atomicity_valid` answers `true` forward and `false` backward.
/// Read backward from `_`, the greedy `c+` must give characters back so that
/// `cc` can match to its left, and an atomic `c+` never does.
///
/// On `"ccc_d"` the lookbehind succeeds only via that backtrack: `c+` takes one
/// `c`, leaving `cc` for the alternation. Under the inverted direction every
/// case here answers `None`. The expected spans are confirmed against an
/// independent engine -- JavaScript, which like .NET allows an unbounded-width
/// lookbehind -- and agree on all six.
#[test]
fn backtracks_into_a_lookbehind_loop() {
    let span = |s| BehindOverlappingLoop.find(s).map(|m| (m.start(), m.end()));

    // The three that need the loop to give characters back.
    assert_eq!(
        span("ccc_d"),
        Some((4, 5)),
        "`c+` must yield `cc` to its left"
    );
    assert_eq!(span("cccc_d"), Some((5, 6)));
    assert_eq!(span("ccccc_d"), Some((6, 7)));

    // `z` needs no backtracking, so these pass either way and are here to keep
    // the test from being satisfied by a matcher that simply never matches.
    assert_eq!(span("zc_d"), Some((3, 4)));
    assert_eq!(span("zcc_d"), Some((4, 5)));

    // And one true negative: `cc_d` leaves nothing for the alternation.
    assert_eq!(span("cc_d"), None);
}
