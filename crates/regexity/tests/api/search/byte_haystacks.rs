//! Public search contracts.

#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::unwrap_used,
    clippy::panic,
    reason = "test/bench/example code"
)]

use regexity::Haystack;

/// `[u8]` must remain a usable haystack kind or `regexity::bytes`'s aliases stop
/// meaning anything. The bound is checked when this compiles.
#[test]
fn byte_slices_are_a_haystack_kind() {
    fn assert_haystack<H: ?Sized + Haystack>() {}
    assert_haystack::<[u8]>();
}
