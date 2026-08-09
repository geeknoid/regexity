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
//! Atomic groups `(?>…)` and possessive quantifiers (`a++`, `a*+`, `a?+`) —
//! both prevent backtracking into the matched span. The `regex` crate has
//! neither, so expectations are pinned explicitly.

use regexity::{Regex, regex};

regex!(Atomic, r"(?>a+)ab", dialect = Pcre);
regex!(AtomicOk, r"(?>a+)b", dialect = Pcre);
regex!(Possessive, r"a++ab", dialect = Pcre);
regex!(PossessiveOk, r"a++b", dialect = Pcre);
regex!(AtomicAlt, r"(?>foo|foob)ar", dialect = Pcre);
regex!(StarPossessive, r"\w*+;", dialect = Pcre);

#[test]
fn atomic_group_blocks_backtracking() {
    // (?>a+) greedily takes every 'a' and never gives one back, so "…ab" cannot
    // match after the atomic group consumed all the a's.
    assert!(!Atomic.is_match("aaab"));
    assert!(AtomicOk.is_match("aaab"));
}

#[test]
fn possessive_blocks_backtracking() {
    assert!(!Possessive.is_match("aaab"));
    assert!(PossessiveOk.is_match("aaab"));
}

#[test]
fn atomic_alternation_commits() {
    // The atomic group commits to "foo"; "…ar" then needs to follow immediately.
    assert!(AtomicAlt.is_match("fooar"));
    assert!(!AtomicAlt.is_match("foobar"));
}

#[test]
fn possessive_star_then_literal() {
    assert!(StarPossessive.is_match("abc;"));
    assert!(StarPossessive.is_match(";"));
    // The possessive `\w*+` swallows the trailing word chars and won't yield ';'.
    assert!(!StarPossessive.is_match("abc"));
}
