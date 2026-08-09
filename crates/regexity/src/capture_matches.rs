//! [`CaptureMatches`]: iterator over per-match capture groups.

use crate::cursor::FusedCursor;
use alloc::vec;
use core::iter::FusedIterator;

use crate::helpers;
use crate::{Captures, Haystack, Regex};

/// Iterator over the capture groups of each non-overlapping match of a [`Regex`]
/// (left-to-right text order). Created by [`Regex::captures_iter`].
///
/// Implements [`FusedIterator`]: once it has yielded `None` it keeps doing so,
/// without re-running the failed search that produced it.
#[derive(Debug)]
pub struct CaptureMatches<'r, 'h, R: ?Sized, H: ?Sized + Haystack = str> {
    re: &'r R,
    haystack: &'h H,
    cursor: CapCursor<'h, H>,
}

#[derive(Debug)]
enum CapCursor<'h, H: ?Sized + Haystack> {
    Forward(FusedCursor),
    Rtl(vec::IntoIter<Captures<'h, H>>),
}

impl<'r, 'h, R: Regex<H> + ?Sized, H: ?Sized + Haystack> CaptureMatches<'r, 'h, R, H> {
    pub(crate) fn new(re: &'r R, haystack: &'h H) -> Self {
        let cursor = if R::RIGHT_TO_LEFT {
            CapCursor::Rtl(helpers::captures_all(re, haystack).into_iter())
        } else {
            CapCursor::Forward(FusedCursor::new(!R::MATCH_START_RESET))
        };
        CaptureMatches {
            re,
            haystack,
            cursor,
        }
    }
}

impl<'h, R: Regex<H> + ?Sized, H: ?Sized + Haystack> Iterator for CaptureMatches<'_, 'h, R, H> {
    type Item = Captures<'h, H>;

    fn next(&mut self) -> Option<Captures<'h, H>> {
        let CaptureMatches {
            re,
            haystack,
            cursor,
        } = self;
        match cursor {
            CapCursor::Rtl(it) => it.next(),
            CapCursor::Forward(state) => state.step(haystack.as_bytes(), H::UTF8, |a| {
                re.captures_at(haystack, a).map(|c| {
                    let m = c.overall();
                    (c, m.start(), m.end())
                })
            }),
        }
    }
}

/// Polling past the end is free rather than a repeated whole-haystack search:
/// the forward arm latches in [`FusedCursor`], and the right-to-left arm is a
/// [`vec::IntoIter`], which is itself fused.
impl<H: ?Sized + Haystack, R: Regex<H> + ?Sized> FusedIterator for CaptureMatches<'_, '_, R, H> {}
