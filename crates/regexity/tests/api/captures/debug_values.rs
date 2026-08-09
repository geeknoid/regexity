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

regex!(Word, r"\w+");

regex!(NamedKv, r"(?<k>\w+)=(?<v>\w+)");

#[test]
fn match_capture_and_location_values_implement_debug() {
    let m = Word
        .find("hello")
        .expect("test fixture must compile or produce the expected match");
    assert!(!format!("{m:?}").is_empty());
    let c = NamedKv
        .captures("a=1")
        .expect("test fixture must compile or produce the expected match");
    assert!(!format!("{c:?}").is_empty());
    let locs = NamedKv.capture_locations();
    assert!(!format!("{locs:?}").is_empty());
}
