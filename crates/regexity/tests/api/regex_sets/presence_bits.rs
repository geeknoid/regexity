//! Public regex sets contracts.

#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::unwrap_used,
    clippy::panic,
    reason = "test/bench/example code"
)]

use regexity::SetMatches;

#[test]
fn set_matches_set_is_idempotent_and_ignores_out_of_range_indices() {
    let mut m = SetMatches::new(2);
    assert!(!m.matched_any());
    // An index past the end is ignored rather than panicking or widening.
    m.set(2);
    assert!(!m.matched_any());
    m.set(0);
    assert!(m.matched_any());
    // Setting the same slot again is a no-op.
    m.set(0);
    assert_eq!(m.iter().collect::<Vec<_>>(), vec![0]);
}
