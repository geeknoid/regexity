//! Helpers named by generated matcher implementations.

use alloc::vec::Vec;

/// `len` copies of `value`, for generated work buffers. A zero value takes
/// zeroed memory from the allocator instead of a write per element.
#[doc(hidden)]
#[must_use]
pub fn filled_vec<T: Clone>(value: T, len: usize) -> Vec<T> {
    alloc::vec![value; len]
}

/// The name-to-index resolver for a matcher with no named capture groups.
///
/// Not part of the supported API: generated code names it through
/// [`impl_regex!`](crate::impl_regex) so that such a matcher emits no resolver of
/// its own.
#[doc(hidden)]
#[inline]
#[must_use]
pub fn no_named_groups(_name: &str) -> Option<usize> {
    None
}
