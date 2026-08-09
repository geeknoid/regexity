//! [`SubCaptureMatches`]: iterator over a [`Captures`](crate::Captures)'s groups.

use core::iter::FusedIterator;

use crate::{Captures, Haystack, Match};

/// Iterator over the [`Match`] of every capture group in a [`Captures`], in index
/// order (`None` for groups that did not participate). Created by
/// [`Captures::iter`].
#[derive(Debug)]
pub struct SubCaptureMatches<'c, 'h, H: ?Sized + Haystack = str> {
    pub(crate) caps: &'c Captures<'h, H>,
    pub(crate) i: usize,
}

// Written out rather than derived: the unsized `H` is only ever borrowed, so a
// derived `Clone` would wrongly require `H: Clone`.
impl<H: ?Sized + Haystack> Clone for SubCaptureMatches<'_, '_, H> {
    fn clone(&self) -> Self {
        SubCaptureMatches {
            caps: self.caps,
            i: self.i,
        }
    }
}

impl<'h, H: ?Sized + Haystack> Iterator for SubCaptureMatches<'_, 'h, H> {
    type Item = Option<Match<'h, H>>;

    fn next(&mut self) -> Option<Option<Match<'h, H>>> {
        if self.i >= self.caps.len() {
            return None;
        }
        let m = self.caps.get(self.i);
        self.i += 1;
        Some(m)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let rem = self.caps.len() - self.i;
        (rem, Some(rem))
    }
}

impl<H: ?Sized + Haystack> ExactSizeIterator for SubCaptureMatches<'_, '_, H> {}
impl<H: ?Sized + Haystack> FusedIterator for SubCaptureMatches<'_, '_, H> {}
