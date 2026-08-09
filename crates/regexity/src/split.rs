//! [`Split`]: iterator over substrings between matches.

use crate::{Haystack, Matches, Regex};

/// Iterator over the substrings of a haystack between non-overlapping matches of a
/// [`Regex`]. Created by [`Regex::split`] / [`Regex::splitn`].
///
/// # Examples
///
/// The pieces borrow from the haystack, so nothing is copied. As with
/// `str::split`, a match at either end yields an empty piece:
///
/// ```
/// use regexity::{regex, Regex};
///
/// regex!(Sep, r"\s*,\s*");
///
/// let fields: Vec<&str> = Sep.split("a, b ,c").collect();
/// assert_eq!(fields, ["a", "b", "c"]);
///
/// // A trailing delimiter leaves an empty final field.
/// assert_eq!(Sep.split("a,").collect::<Vec<_>>(), ["a", ""]);
///
/// // `splitn` stops splitting after `n - 1` cuts and yields the remainder whole.
/// assert_eq!(Sep.splitn("a,b,c", 2).collect::<Vec<_>>(), ["a", "b,c"]);
/// ```
#[derive(Debug)]
pub struct Split<'r, 'h, R: ?Sized, H: ?Sized + Haystack = str> {
    matches: Matches<'r, 'h, R, H>,
    haystack: &'h H,
    last: usize,
    limit: usize,
    count: usize,
    done: bool,
}

impl<'r, 'h, R: Regex<H> + ?Sized, H: ?Sized + Haystack> Split<'r, 'h, R, H> {
    pub(crate) fn new(re: &'r R, haystack: &'h H, limit: usize) -> Self {
        Split {
            matches: Matches::new(re, haystack),
            haystack,
            last: 0,
            limit,
            count: 0,
            done: limit == 0,
        }
    }
}

impl<'h, R: Regex<H> + ?Sized, H: ?Sized + Haystack> Iterator for Split<'_, 'h, R, H> {
    type Item = &'h H;

    fn next(&mut self) -> Option<&'h H> {
        if self.done {
            return None;
        }
        let end = self.haystack.as_bytes().len();
        // One substring slot left: emit the remainder and stop.
        if self.limit != usize::MAX && self.count + 1 >= self.limit {
            self.done = true;
            return Some(self.haystack.slice(self.last, end));
        }
        if let Some(m) = self.matches.next() {
            let piece = self.haystack.slice(self.last, m.start());
            self.last = m.end();
            self.count += 1;
            Some(piece)
        } else {
            self.done = true;
            Some(self.haystack.slice(self.last, end))
        }
    }
}
