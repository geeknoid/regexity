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

regex!(RtlDigits, r"\d+", right_to_left, dialect = DotNet);

regex!(Word, r"\w+");

#[test]
fn span_byte_sums_preserve_forward_and_reverse_matches() {
    assert_eq!(Word.count_span_bytes("one two"), 6);
    assert_eq!(RtlDigits.count_span_bytes("1 22 333"), 6);
}
