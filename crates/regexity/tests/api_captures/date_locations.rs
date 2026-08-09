//! Public captures contracts.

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

use regexity::{Regex, regex};

regex!(Date, r"(?<y>\d{4})-(?<m>\d{2})-(?<d>\d{2})");

#[test]
fn reusable_capture_locations() {
    let mut locs = Date.capture_locations();
    let m = Date.captures_read(&mut locs, "2024-01-31");
    assert!(m.is_some());
    assert_eq!(locs.get(0), Some((0, 10)));
    assert_eq!(locs.get(1), Some((0, 4))); // year
    assert_eq!(locs.get(3), Some((8, 10))); // day
}
