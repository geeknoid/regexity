//! [`Matches`]: iterator over non-overlapping matches.

use crate::cursor::FusedCursor;
use alloc::vec;
use core::iter::FusedIterator;

use crate::helpers;
use crate::{Haystack, Match, Regex};

/// Iterator over the non-overlapping matches of a [`Regex`] in a haystack
/// (left-to-right text order). Created by [`Regex::find_iter`].
///
/// Implements [`FusedIterator`]: once it has yielded `None` it keeps doing so,
/// without re-running the failed search that produced it.
#[derive(Debug)]
pub struct Matches<'r, 'h, R: ?Sized, H: ?Sized + Haystack = str> {
    re: &'r R,
    haystack: &'h H,
    cursor: MatchCursor<'h, H>,
}

#[derive(Debug)]
enum MatchCursor<'h, H: ?Sized + Haystack> {
    Forward(FusedCursor),
    Rtl(vec::IntoIter<Match<'h, H>>),
}

impl<'r, 'h, R: Regex<H> + ?Sized, H: ?Sized + Haystack> Matches<'r, 'h, R, H> {
    pub(crate) fn new(re: &'r R, haystack: &'h H) -> Self {
        let cursor = if R::RIGHT_TO_LEFT {
            MatchCursor::Rtl(helpers::find_all(re, haystack).into_iter())
        } else {
            MatchCursor::Forward(FusedCursor::new(!R::MATCH_START_RESET))
        };
        Matches {
            re,
            haystack,
            cursor,
        }
    }
}

impl<'h, R: Regex<H> + ?Sized, H: ?Sized + Haystack> Iterator for Matches<'_, 'h, R, H> {
    type Item = Match<'h, H>;

    fn next(&mut self) -> Option<Match<'h, H>> {
        let Matches {
            re,
            haystack,
            cursor,
        } = self;
        match cursor {
            MatchCursor::Rtl(it) => it.next(),
            MatchCursor::Forward(state) => state.step(haystack.as_bytes(), H::UTF8, |a| {
                re.find_at(haystack, a).map(|m| (m, m.start(), m.end()))
            }),
        }
    }
}

/// Polling past the end is free rather than a repeated whole-haystack search:
/// the forward arm latches in [`FusedCursor`], and the right-to-left arm is a
/// [`vec::IntoIter`], which is itself fused.
impl<H: ?Sized + Haystack, R: Regex<H> + ?Sized> FusedIterator for Matches<'_, '_, R, H> {}
