//! The [`CaptureNames`] iterator returned by [`Regex::capture_names`](crate::Regex::capture_names).

use core::iter::FusedIterator;
use core::slice;

/// An iterator over the capture group names of a matcher, in group-index order.
///
/// Yields `None` for unnamed groups, and always yields `None` first for the
/// implicit whole-match group. The names borrow from the matcher (`&self`).
///
/// This is a concrete named type, so it can be stored in a struct field or named
/// in a return type, and it is [`Debug`]. Beyond plain iteration it provides:
///
/// - [`ExactSizeIterator`] — `len()` is the number of capture groups, in O(1);
/// - [`FusedIterator`] — once exhausted it keeps yielding `None`;
/// - [`Clone`] — cheap duplication, to restart enumeration;
/// - [`DoubleEndedIterator`] — enumeration from the highest group index down.
///
/// Obtained from [`Regex::capture_names`](crate::Regex::capture_names).
#[derive(Debug, Clone)]
pub struct CaptureNames<'a> {
    inner: slice::Iter<'a, Option<&'a str>>,
}

impl<'a> CaptureNames<'a> {
    /// Build an iterator over the `&[Option<&str>]` name table that generated
    /// matchers emit.
    ///
    /// Declaring the slice lifetime as `'a` (rather than `'static`) lets a
    /// generated `&'static` table coerce to any shorter `'a`, so the iterator
    /// borrows from `&self` and yields `Option<&'a str>` directly — no
    /// per-element reborrow and no allocation.
    #[must_use]
    pub fn from_slice(names: &'a [Option<&'a str>]) -> Self {
        Self {
            inner: names.iter(),
        }
    }
}

impl<'a> Iterator for CaptureNames<'a> {
    type Item = Option<&'a str>;

    fn next(&mut self) -> Option<Self::Item> {
        self.inner.next().copied()
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.inner.size_hint()
    }

    fn count(self) -> usize {
        self.inner.count()
    }

    fn nth(&mut self, n: usize) -> Option<Self::Item> {
        self.inner.nth(n).copied()
    }

    fn last(self) -> Option<Self::Item> {
        self.inner.last().copied()
    }
}

impl DoubleEndedIterator for CaptureNames<'_> {
    fn next_back(&mut self) -> Option<Self::Item> {
        self.inner.next_back().copied()
    }
}

impl ExactSizeIterator for CaptureNames<'_> {
    fn len(&self) -> usize {
        self.inner.len()
    }
}

impl FusedIterator for CaptureNames<'_> {}

/// Adapts the `&[Option<&str>]` name table emitted by generated matchers into a
/// [`CaptureNames`] iterator.
#[doc(hidden)]
#[must_use]
pub fn capture_names_from_slice<'a>(names: &'a [Option<&'a str>]) -> CaptureNames<'a> {
    CaptureNames::from_slice(names)
}
