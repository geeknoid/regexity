//! Public scan literals contracts.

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

use regexity::{Regex, RegexSet, regex, regex_set};

regex_set!(
    ManyCiLits,
    [
        r"alpha", r"bravo", r"charlie", r"delta", r"echo", r"foxtrot", r"golf", r"hotel", r"india"
    ],
    case_insensitive
);

regex!(TwoStops, r"[ab]");

regex!(ThreeStops, r"[abc]");

#[test]
fn literal_set_fallback_and_small_stop_sets_find_all_candidates() {
    // >8 case-insensitive literals -> non-Teddy CI fallback automaton.
    assert!(ManyCiLits.is_match("see GOLF here"));
    assert!(!ManyCiLits.is_match("nothing"));
    // 2- and 3-byte stop sets -> memchr2 / memchr3.
    assert_eq!(TwoStops.find_iter("xxbxx").count(), 1);
    assert_eq!(ThreeStops.find_iter("xxcxx").count(), 1);
}
