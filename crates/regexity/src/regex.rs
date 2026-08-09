//! The core [`Regex`] trait implemented by every generated matcher.

use core::iter;

use alloc::borrow::Cow;
use alloc::vec::Vec;

use crate::replacer::Template;
use crate::{
    CaptureLocations, CaptureMatches, CaptureNames, Captures, Haystack, Match, Matches, Replacer,
    Split,
};

/// The interface implemented by every generated matcher type.
///
/// Produced by [`regex!`](crate::regex) or `RegexBuilder`, this mirrors the
/// query/replace/split surface of the `regex` crate's `Regex`. It lets you write
/// code generic over any matcher, e.g.
/// `fn any(r: &impl Regex, s: &str) -> bool { r.is_match(s) }`.
///
/// Generated matcher types are zero-sized, so the matcher value is just the unit
/// value of the type (e.g. `Email.is_match(s)`); the `&self` receiver costs nothing.
/// Taking `&self` (rather than associated functions) lets other backends — such as
/// one wrapping the `regex` crate around a runtime-compiled pattern — implement the
/// same trait while carrying state.
///
/// Most methods have default implementations built on a few required primitives
/// ([`find_at`](Self::find_at), [`captures_at`](Self::captures_at),
/// [`count`](Self::count), [`replacen`](Self::replacen), [`splitn`](Self::splitn))
/// that the generated code supplies; the shared iteration logic lives in this
/// crate, not in each generated matcher.
///
/// `H` is the haystack kind and defaults to [`str`]. A matcher compiled with the
/// `bytes` option implements `Regex<[u8]>` instead, so it searches data that need
/// not be valid UTF-8 — see [`crate::bytes`]. A matcher implements exactly one of
/// the two, so `Email.is_match(x)` is never ambiguous.
///
/// Right-to-left matchers (`RIGHT_TO_LEFT == true`) enumerate matches right-to-left
/// (resuming before each match's start) but emit `replace`/`split` results and
/// `find_iter`/`captures_iter` in normal left-to-right text order, matching .NET's
/// `RightToLeft` semantics.
///
/// Generated matchers that use non-regular continuation-passing features have
/// a fixed per-search execution budget. Every candidate retry in that search
/// shares the same initial budget. If an attempt exceeds its 1,000,000-step
/// limit, the generated matcher retries from clean state with a larger bounded
/// attempt rather than returning a false negative or exposing an internal limit
/// as a panic. Recursive PCRE subroutine calls use a heap-backed trampoline.
pub trait Regex<H: ?Sized + Haystack = str> {
    /// Whether this matcher scans right-to-left.
    const RIGHT_TO_LEFT: bool = false;

    /// Whether the pattern contains a `\K`, so that a match's reported start
    /// may sit *after* the text it consumed.
    ///
    /// The enumeration rule is written on the reported span, and everywhere
    /// else the two are the same thing: a match reported empty consumed
    /// nothing, so the walk may skip straight past the position it ended at.
    /// `\K` breaks that equivalence — `a\K` over `"aaa"` consumes an `a` and
    /// reports `1..1`, and the next match reports `2..2`, which the skip would
    /// step over — so a matcher that sets this asks the walk to try that
    /// position instead of assuming the answer.
    const MATCH_START_RESET: bool = false;

    // --- Required primitives (supplied by generated code) ---

    /// The original pattern string this matcher was compiled from.
    fn as_str(&self) -> &str;

    /// The number of capture groups, including the implicit whole-match group 0.
    fn captures_len(&self) -> usize;

    /// The number of capture groups that take part in **every** match, including
    /// the implicit whole-match group 0, or `None` if that count varies.
    ///
    /// Mirrors `regex::Regex::static_captures_len`: a group is counted only when
    /// it is guaranteed to participate, so it is known at build time and costs
    /// nothing at run time.
    ///
    /// ```text
    /// a             -> Some(1)   // just the whole match
    /// (a)           -> Some(2)
    /// (a)|(b)       -> Some(2)   // one group either way
    /// (a)(b)|(c)(d) -> Some(3)
    /// (b)+          -> Some(2)   // at least one iteration is guaranteed
    /// (a)|b         -> None      // group 1 participates only on one branch
    /// (b)*          -> None      // the body may never run
    /// ```
    ///
    /// This is useful for callers that want to `unwrap` a fixed set of groups
    /// without checking each one, having asserted the count up front.
    fn static_captures_len(&self) -> Option<usize>;

    /// The capture-group names indexed by group number, yielded in order (`None`
    /// for unnamed groups; the first item is the whole match and is always `None`).
    ///
    /// [`CaptureNames`] is a concrete named type, so it can be stored in a
    /// struct field or named in a return type. It is [`ExactSizeIterator`] +
    /// [`FusedIterator`](core::iter::FusedIterator) + [`DoubleEndedIterator`] +
    /// [`Clone`] + [`Debug`](core::fmt::Debug), so callers can take its `len()`,
    /// clone it to restart, etc. Names borrow from `&self`.
    fn capture_names(&self) -> CaptureNames<'_>;

    /// The leftmost match at or after byte offset `start` (for right-to-left
    /// matchers, the rightmost match ending at or before `start`). The returned
    /// [`Match`] borrows `haystack`.
    ///
    /// A `start` beyond the end of `haystack` simply yields `None`.
    ///
    /// # Panics
    ///
    /// Over `str`, panics if `start` is not a UTF-8 character boundary. Starting
    /// mid-character would otherwise produce a span that cannot be sliced.
    fn find_at<'h>(&self, haystack: &'h H, start: usize) -> Option<Match<'h, H>>;

    /// Like [`find_at`](Self::find_at) but also returns the capture groups.
    ///
    /// # Panics
    ///
    /// Over `str`, panics if `start` is not a UTF-8 character boundary.
    fn captures_at<'h>(&self, haystack: &'h H, start: usize) -> Option<Captures<'h, H>>;

    /// Like [`captures_at`](Self::captures_at), but writes the group spans into the
    /// reusable `locs` buffer instead of allocating a fresh [`Captures`], and
    /// returns the overall [`Match`]. Lets a caller amortize the capture allocation
    /// across many searches (see [`Regex::capture_locations`]).
    ///
    /// # Panics
    ///
    /// Over `str`, panics if `start` is not a UTF-8 character boundary.
    fn captures_read_at<'h>(
        &self,
        locs: &mut CaptureLocations,
        haystack: &'h H,
        start: usize,
    ) -> Option<Match<'h, H>>;

    /// Counts non-overlapping matches.
    fn count(&self, haystack: impl AsRef<H>) -> usize;

    // --- Default methods (shared logic) ---

    /// Sums the byte lengths of all non-overlapping matches.
    fn count_span_bytes(&self, haystack: impl AsRef<H>) -> usize {
        self.find_iter(haystack.as_ref())
            .map(|matched| matched.len())
            .sum()
    }

    /// Returns true if the pattern matches anywhere in `haystack`.
    ///
    /// # Examples
    ///
    /// ```
    /// use regexity::{regex, Regex};
    ///
    /// regex!(Digits, r"\d+");
    ///
    /// assert!(Digits.is_match("abc 42"));
    /// assert!(!Digits.is_match("no numbers here"));
    /// ```
    fn is_match(&self, haystack: impl AsRef<H>) -> bool {
        self.find(haystack.as_ref()).is_some()
    }

    /// Returns true if the pattern matches at or after byte offset `start`.
    ///
    /// # Panics
    ///
    /// Over `str`, panics if `start` is not a UTF-8 character boundary.
    fn is_match_at(&self, haystack: impl AsRef<H>, start: usize) -> bool {
        self.find_at(haystack.as_ref(), start).is_some()
    }

    /// Returns the byte span of the leftmost (or, for RTL, rightmost) match.
    ///
    /// # Examples
    ///
    /// ```
    /// use regexity::{regex, Regex};
    ///
    /// regex!(Word, r"[a-z]+");
    ///
    /// let m = Word.find("12 apples").unwrap();
    /// assert_eq!(m.as_str(), "apples");
    /// assert_eq!(m.range(), 3..9);
    ///
    /// assert!(Word.find("123").is_none());
    /// ```
    fn find<'h>(&self, haystack: &'h H) -> Option<Match<'h, H>> {
        let start = if Self::RIGHT_TO_LEFT {
            haystack.as_bytes().len()
        } else {
            0
        };
        self.find_at(haystack, start)
    }

    /// Returns the capture groups of the leftmost (or, for RTL, rightmost) match.
    ///
    /// # Examples
    ///
    /// ```
    /// use regexity::{regex, Regex};
    ///
    /// regex!(Date, r"(?<y>\d{4})-(?<m>\d{2})");
    ///
    /// let caps = Date.captures("on 2024-06-01").unwrap();
    /// assert_eq!(caps.name("y").unwrap().as_str(), "2024");
    /// assert_eq!(caps.get(2).unwrap().as_str(), "06");
    /// assert_eq!(caps.overall().as_str(), "2024-06");
    /// ```
    fn captures<'h>(&self, haystack: &'h H) -> Option<Captures<'h, H>> {
        let start = if Self::RIGHT_TO_LEFT {
            haystack.as_bytes().len()
        } else {
            0
        };
        self.captures_at(haystack, start)
    }

    /// Creates an empty [`CaptureLocations`] buffer sized for this matcher, for use
    /// with [`captures_read`](Self::captures_read) /
    /// [`captures_read_at`](Self::captures_read_at).
    fn capture_locations(&self) -> CaptureLocations {
        CaptureLocations::new(self.captures_len())
    }

    /// Like [`captures`](Self::captures) but reuses `locs` instead of allocating
    /// (see [`captures_read_at`](Self::captures_read_at)).
    fn captures_read<'h>(
        &self,
        locs: &mut CaptureLocations,
        haystack: &'h H,
    ) -> Option<Match<'h, H>> {
        let start = if Self::RIGHT_TO_LEFT {
            haystack.as_bytes().len()
        } else {
            0
        };
        self.captures_read_at(locs, haystack, start)
    }

    /// An iterator over the non-overlapping matches in `haystack` (left-to-right
    /// text order).
    fn find_iter<'r, 'h>(&'r self, haystack: &'h H) -> Matches<'r, 'h, Self, H> {
        Matches::new(self, haystack)
    }

    /// An iterator over the capture groups of each non-overlapping match
    /// (left-to-right text order).
    fn captures_iter<'r, 'h>(&'r self, haystack: &'h H) -> CaptureMatches<'r, 'h, Self, H> {
        CaptureMatches::new(self, haystack)
    }

    /// Replaces the first match with `replacement` (a text template with
    /// `$N`/`$name`/`${name}`/`$$` expansion, or a `FnMut(&Captures) -> String` closure).
    fn replace<'h>(&self, haystack: &'h H, replacement: impl Replacer<H>) -> Cow<'h, H> {
        self.replacen(haystack, 1, replacement)
    }

    /// Replaces all non-overlapping matches with `replacement`.
    ///
    /// # Examples
    ///
    /// ```
    /// use regexity::{regex, Regex};
    ///
    /// regex!(Kv, r"(?<key>\w+)=(?<val>\d+)");
    ///
    /// // A template, with `$name` / `${name}` / `$N` expansion.
    /// assert_eq!(Kv.replace_all("a=1, b=2", "$val:$key"), "1:a, 2:b");
    ///
    /// // Or a closure, for anything a template cannot express.
    /// let doubled = Kv.replace_all("a=1, b=2", |c: &regexity::Captures<'_, str>| {
    ///     format!("{}={}", &c.name("key").unwrap().as_str(),
    ///                      c.name("val").unwrap().as_str().parse::<i32>().unwrap() * 2)
    /// });
    /// assert_eq!(doubled, "a=2, b=4");
    /// ```
    fn replace_all<'h>(&self, haystack: &'h H, replacement: impl Replacer<H>) -> Cow<'h, H> {
        self.replacen(haystack, usize::MAX, replacement)
    }

    #[expect(
        clippy::too_many_lines,
        reason = "one lowering or scanner keeps its mutually dependent grammar branches together"
    )]
    /// Replaces up to `limit` non-overlapping matches with `replacement`, returning
    /// a borrowed `Cow` when nothing was replaced.
    fn replacen<'h>(
        &self,
        haystack: &'h H,
        limit: usize,
        mut replacement: impl Replacer<H>,
    ) -> Cow<'h, H> {
        if limit == 0 {
            return Cow::Borrowed(haystack);
        }
        let end = haystack.as_bytes().len();

        // Right-to-left replacement collects matches to select the rightmost limit.
        // Forward replacement peeks once to choose borrowed or owned output,
        // then streams matches. A generic writer keeps template and closure calls
        // direct rather than dynamically dispatched.
        fn fill<'h, H, I, F>(
            haystack: &'h H,
            end: usize,
            matches: I,
            out: &mut H::Owned,
            mut write: F,
        ) where
            H: ?Sized + Haystack,
            I: Iterator<Item = Captures<'h, H>>,
            F: FnMut(&Captures<'h, H>, &mut H::Owned),
        {
            let mut last = 0usize;
            for caps in matches {
                let m = caps.overall();
                haystack.slice(last, m.start()).push_to(out);
                write(&caps, out);
                last = m.end();
            }
            haystack.slice(last, end).push_to(out);
        }

        fn fill_literal<'h, H, I>(
            haystack: &'h H,
            end: usize,
            matches: I,
            out: &mut H::Owned,
            replacement: &H,
        ) where
            H: ?Sized + Haystack,
            I: Iterator<Item = Match<'h, H>>,
        {
            let mut last = 0usize;
            for m in matches {
                haystack.slice(last, m.start()).push_to(out);
                replacement.push_to(out);
                last = m.end();
            }
            haystack.slice(last, end).push_to(out);
        }

        if let Some(literal) = replacement
            .as_template()
            .filter(|text| !text.as_bytes().contains(&b'$'))
        {
            if Self::RIGHT_TO_LEFT {
                let mut all: Vec<Match<'h, H>> = self.find_iter(haystack).collect();
                let drop = all.len().saturating_sub(limit);
                if all.len() == drop {
                    return Cow::Borrowed(haystack);
                }
                let mut out = H::owned_with_capacity(end);
                let kept = all.split_off(drop);
                fill_literal(haystack, end, kept.into_iter(), &mut out, literal);
                return Cow::Owned(out);
            }

            let mut matches = self.find_iter(haystack).take(limit);
            let Some(first) = matches.next() else {
                return Cow::Borrowed(haystack);
            };
            let mut out = H::owned_with_capacity(end);
            fill_literal(
                haystack,
                end,
                iter::once(first).chain(matches),
                &mut out,
                literal,
            );
            return Cow::Owned(out);
        }

        if Self::RIGHT_TO_LEFT {
            let mut all: Vec<Captures<'h, H>> = self.captures_iter(haystack).collect();
            let drop = all.len().saturating_sub(limit);
            if all.len() == drop {
                return Cow::Borrowed(haystack);
            }
            let mut out = H::owned_with_capacity(end);
            let kept = all.split_off(drop);
            // The template is the same for every match, so it is walked once
            // here rather than once inside each `replace_append`.
            if let Some(text) = replacement.as_template() {
                let template = Template::compile(text);
                fill(haystack, end, kept.into_iter(), &mut out, |c, o| {
                    template.expand(c, o);
                });
            } else {
                fill(haystack, end, kept.into_iter(), &mut out, |c, o| {
                    replacement.replace_append(c, o);
                });
            }
            all.clear();
            return Cow::Owned(out);
        }

        let mut matches = self.captures_iter(haystack).take(limit);
        let Some(first) = matches.next() else {
            return Cow::Borrowed(haystack);
        };

        // Reserved against the haystack length rather than grown from zero. The
        // output is bounded below by the unreplaced parts of the input, so this
        // is proportionate; growing from `empty_owned` walked a 500 KB haystack
        // through roughly sixteen reallocate-and-copy cycles.
        let mut out = H::owned_with_capacity(end);
        let first_m = first.overall();
        haystack.slice(0, first_m.start()).push_to(&mut out);
        if let Some(text) = replacement.as_template() {
            let template = Template::compile(text);
            template.expand(&first, &mut out);
            let mut last = first_m.end();
            for caps in matches {
                let m = caps.overall();
                haystack.slice(last, m.start()).push_to(&mut out);
                template.expand(&caps, &mut out);
                last = m.end();
            }
            haystack.slice(last, end).push_to(&mut out);
        } else {
            replacement.replace_append(&first, &mut out);
            let mut last = first_m.end();
            for caps in matches {
                let m = caps.overall();
                haystack.slice(last, m.start()).push_to(&mut out);
                replacement.replace_append(&caps, &mut out);
                last = m.end();
            }
            haystack.slice(last, end).push_to(&mut out);
        }
        Cow::Owned(out)
    }

    /// Splits `haystack` around all non-overlapping matches.
    ///
    /// # Examples
    ///
    /// ```
    /// use regexity::{regex, Regex};
    ///
    /// regex!(Ws, r"\s+");
    ///
    /// assert_eq!(Ws.split("one two\tthree").collect::<Vec<_>>(), ["one", "two", "three"]);
    ///
    /// // A match at either end yields an empty leading/trailing piece.
    /// assert_eq!(Ws.split(" a ").collect::<Vec<_>>(), ["", "a", ""]);
    /// ```
    fn split<'r, 'h>(&'r self, haystack: &'h H) -> Split<'r, 'h, Self, H> {
        Split::new(self, haystack, usize::MAX)
    }

    /// Splits `haystack` around at most `limit - 1` matches, yielding at most
    /// `limit` substrings (a `limit` of `usize::MAX` is unlimited).
    fn splitn<'r, 'h>(&'r self, haystack: &'h H, limit: usize) -> Split<'r, 'h, Self, H> {
        Split::new(self, haystack, limit)
    }
}
