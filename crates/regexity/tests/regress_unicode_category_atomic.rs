#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::unwrap_used,
    clippy::panic,
    reason = "test code"
)]
//! Regressions for the compile-time ASCII approximation of Unicode `\p{Category}`
//! classes diverging from the exact runtime membership test:
//!
//! 1. A greedy loop over a `\p{Category}` class must not be atomicized based on a
//!    wrong "disjoint from the following token" decision. `\p{P}` reported itself
//!    disjoint from a non-ASCII punctuation literal because the compile-time test
//!    used `char::is_ascii_punctuation` (false for non-ASCII punctuation),
//!    wrongly turning `\p{P}*<punct>` into a possessive loop.
//! 2. A leading first-set SIMD scan must not skip ASCII start positions that the
//!    approximation misses. `\p{Sc}` maps `$` (an ASCII currency symbol) to
//!    `false`, so the derived ASCII scan range omitted `$` and never matched it.

use regexity::{Regex, regex};

// `¡` (U+00A1) is Unicode category Po but not ASCII punctuation.
regex!(PunctLoopThenLiteral, "\\p{P}*¡");
// Reversed direction: a literal loop followed by a `\p{P}` required class.
regex!(LiteralLoopThenPunct, "¡*\\p{P}");

#[test]
fn punct_class_loop_backtracks_over_non_ascii_literal() {
    // `\p{P}*` greedily consumes both `¡`, then must give one back to match the
    // trailing `¡`. If the loop were atomicized this would fail.
    assert!(PunctLoopThenLiteral.is_match("\u{00A1}\u{00A1}"));
}

#[test]
fn literal_loop_then_punct_class_backtracks() {
    assert!(LiteralLoopThenPunct.is_match("\u{00A1}\u{00A1}"));
}

// `\p{Sc}` (currency symbols) includes ASCII `$` (U+0024), which the compile-time
// ASCII category approximation maps to `false`. A leading first-set SIMD scan must
// not skip that ASCII start position.
regex!(Currency, "\\p{Sc}");
regex!(CurrencyThenDigit, "\\p{Sc}\\d");

#[test]
fn ascii_currency_symbol_is_found_by_first_set_scan() {
    assert!(Currency.is_match("$"));
    assert!(Currency.is_match("price: $5"));
    assert!(CurrencyThenDigit.is_match("$5"));
}
