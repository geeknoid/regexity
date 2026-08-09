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

#[cfg(test)]
mod split_mutation_guards {
    use crate::{CaptureLocations, CaptureNames, Captures, Match, Regex};

    // A minimal forward matcher that finds single-byte `,` matches. `Regex::split`
    // only drives `find_at` (via `Matches`/`Cursor`); the other required
    // methods are never reached here. The whole `impl` is skipped so cargo-mutants
    // does not mutate this test scaffolding.
    struct CommaMatcher;

    #[mutants::skip]
    impl Regex for CommaMatcher {
        fn as_str(&self) -> &'static str {
            ","
        }
        fn captures_len(&self) -> usize {
            1
        }
        fn static_captures_len(&self) -> Option<usize> {
            Some(1)
        }
        fn capture_names(&self) -> CaptureNames<'_> {
            CaptureNames::from_slice(&[])
        }
        fn find_at<'h>(&self, haystack: &'h str, start: usize) -> Option<Match<'h>> {
            haystack[start..].find(',').map(|off| {
                let at = start + off;
                Match::new(haystack, at, at + 1)
            })
        }
        fn captures_at<'h>(&self, _haystack: &'h str, _start: usize) -> Option<Captures<'h>> {
            unimplemented!("not exercised by split")
        }
        fn captures_read_at<'h>(
            &self,
            _locs: &mut CaptureLocations,
            _haystack: &'h str,
            _start: usize,
        ) -> Option<Match<'h>> {
            unimplemented!("not exercised by split")
        }
        fn count(&self, _haystack: impl AsRef<str>) -> usize {
            unimplemented!("not exercised by split")
        }
    }

    // Pins the concrete sequence produced by `Split::next`. The
    // `next -> Some("")` / `Some("xyzzy")` return-replacement mutants make the
    // first item `""` / `"xyzzy"` instead of `"a"`, so this assertion fails
    // immediately instead of hanging a collecting consumer -- turning two timeout
    // mutants into fast kills without suppressing the function's real mutations.
    #[test]
    fn split_next_returns_concrete_pieces() {
        let re = CommaMatcher;
        let mut it = re.split("a,b,c");
        assert_eq!(it.next(), Some("a"));
        assert_eq!(it.next(), Some("b"));
        assert_eq!(it.next(), Some("c"));
        assert_eq!(it.next(), None);
    }
}
