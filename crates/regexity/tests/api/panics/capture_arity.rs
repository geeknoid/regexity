//! Public panics contracts.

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

regex!(NamedKv, r"(?<k>\w+)=(?<v>\w+)");

#[test]
#[should_panic(expected = "extract")]
fn extract_wrong_arity_panics() {
    let c = NamedKv
        .captures("a=1")
        .expect("test fixture must compile or produce the expected match");
    let _ = c.extract::<5>(); // only 2 explicit groups
}
