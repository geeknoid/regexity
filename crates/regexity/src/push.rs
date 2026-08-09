//! Sans-io push matching: hand the matcher blocks of input, get matches back.
//!
//! See the [Sans-io push matching](../docs/DESIGN.md) section of the design notes
//! for why the engine is never suspended and why unbounded patterns are refused.

use core::hash::{Hash, Hasher};
use core::ops::Range;

use crate::haystack::Haystack;
use crate::replacer::Replacer;
use crate::sink::Sink;

/// A match reported by a push matcher, positioned in the whole input.
///
/// Offsets are absolute: they count from the first byte ever pushed, not from
/// the start of the block the match happened to be found in, and they are
/// `u64` because the input is not bounded by memory the way a haystack is.
///
/// The fields are private and reached through the accessors, mirroring
/// [`Match`](crate::Match): `start`, `end` and `text` describe one span and
/// only agree with each other because the matcher set them together, which a
/// public field would let a caller break ([C-STRUCT-PRIVATE]).
///
/// [C-STRUCT-PRIVATE]: https://rust-lang.github.io/api-guidelines/future-proofing.html#c-struct-private
#[derive(Debug)]
pub struct PushMatch<'a, H: Haystack + ?Sized = str> {
    /// Byte offset of the match start from the beginning of the input.
    start: u64,
    /// Byte offset of the match end from the beginning of the input.
    end: u64,
    /// The matched text, borrowed from the matcher's internal window.
    text: &'a H,
}

impl<H: Haystack + ?Sized> Clone for PushMatch<'_, H> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<H: Haystack + ?Sized> Copy for PushMatch<'_, H> {}

impl<H: Haystack + ?Sized> PartialEq for PushMatch<'_, H> {
    fn eq(&self, other: &Self) -> bool {
        self.start == other.start
            && self.end == other.end
            && self.text.as_bytes() == other.text.as_bytes()
    }
}

impl<H: Haystack + ?Sized> Eq for PushMatch<'_, H> {}

impl<H: Haystack + ?Sized> Hash for PushMatch<'_, H> {
    fn hash<S: Hasher>(&self, state: &mut S) {
        self.start.hash(state);
        self.end.hash(state);
        self.text.as_bytes().hash(state);
    }
}

impl<'a, H: Haystack + ?Sized> PushMatch<'a, H> {
    /// The three fields describe one span and are only consistent because they
    /// are set together, which is why they are private and this is the only way
    /// to build one.
    pub(crate) const fn new(start: u64, end: u64, text: &'a H) -> Self {
        Self { start, end, text }
    }

    /// Byte offset of the match start, counted from the first byte pushed.
    ///
    /// # Examples
    ///
    /// ```
    /// use regexity::{regex, Push, Pushable};
    ///
    /// regex!(Word, r"[a-z]{1,16}", push);
    ///
    /// let mut p = Word::pusher();
    /// let mut starts = Vec::new();
    /// p.push("12 apples", |m| starts.push(m.start()));
    /// p.finish(|m| starts.push(m.start()));
    /// assert_eq!(starts, [3]);
    /// ```
    #[must_use]
    pub fn start(&self) -> u64 {
        self.start
    }

    /// Byte offset of the match end, counted from the first byte pushed.
    #[must_use]
    pub fn end(&self) -> u64 {
        self.end
    }

    /// The matched span as a `start..end` byte range over the whole input.
    #[must_use]
    pub fn range(&self) -> Range<u64> {
        self.start..self.end
    }

    /// The matched text, borrowed from the matcher's internal window.
    ///
    /// The borrow lasts only for the callback: the window is reused as soon as
    /// more input arrives, so anything needed afterwards must be copied out.
    #[must_use]
    pub fn as_haystack(&self) -> &'a H {
        self.text
    }

    /// The matched text as bytes, borrowed from the matcher's internal window.
    #[must_use]
    pub fn as_bytes(&self) -> &'a [u8] {
        self.text.as_bytes()
    }

    /// Number of bytes spanned.
    #[must_use]
    pub fn len(&self) -> usize {
        self.text.as_bytes().len()
    }

    /// Whether the span is empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.text.as_bytes().is_empty()
    }
}

impl<'a> PushMatch<'a, str> {
    /// The matched text, borrowed from the matcher's internal window.
    ///
    /// # Examples
    ///
    /// ```
    /// use regexity::{regex, Push, Pushable};
    ///
    /// regex!(Word, r"[a-z]{1,16}", push);
    ///
    /// let mut p = Word::pusher();
    /// let mut found = Vec::new();
    /// p.push("12 apples", |m| found.push(m.as_str().to_owned()));
    /// p.finish(|m| found.push(m.as_str().to_owned()));
    /// assert_eq!(found, ["apples"]);
    /// ```
    #[must_use]
    pub fn as_str(&self) -> &'a str {
        self.text
    }
}

/// A matcher driven by pushing blocks of input at it.
///
/// Implemented by the companion type the `push` flag generates alongside a
/// matcher. You do not name that type: reach it through
/// [`Pushable::pusher`] on the matcher you did name, as in
/// `Date::pusher()`. Bring this trait into scope with `use regexity::Push`,
/// the same way [`Regex`](crate::Regex) is brought into scope for ordinary matching.
///
/// # Sans-io
///
/// Nothing here reads, writes, waits or allocates. You do the io; when you have
/// bytes, you [`push`](Self::push) them, and matches come back through your
/// callback. That makes the same matcher usable from blocking code, from an
/// async runtime, or from an interrupt handler.
///
/// No part of pushing allocates: the window is an inline array and matches are
/// reported by reference into it.
///
/// # Chunking is not observable
///
/// Any sequence of blocks produces exactly the matches a single whole-haystack
/// search over their concatenation would produce — leftmost-first,
/// non-overlapping, in order. That is a metamorphic property rather than a
/// claim, and it is tested by enumerating every way of cutting a haystack into
/// blocks.
///
/// # Bounded memory
///
/// The window is an inline array of exactly [`WINDOW`](Self::WINDOW) bytes,
/// sized at compile time from the pattern. Memory does not grow with the input
/// however long it runs, and does not depend on how large the pushed blocks are.
///
/// # Examples
///
/// ```no_run
/// use regexity::{regex, Push, Pushable};
///
/// regex!(Date, r"\d{4}-\d{2}-\d{2}", push);
///
/// let mut p = Date::pusher();
/// p.push("on 2024-0", |m| println!("{}..{}", m.start(), m.end()));
/// p.push("1-31 ok", |m| println!("{}..{}", m.start(), m.end()));
/// p.finish(|m| println!("{}..{}", m.start(), m.end()));
/// ```
pub trait Push<H: Haystack + ?Sized = str>: Default {
    /// The most bytes a single match can span.
    const MAX_MATCH_LEN: usize;

    /// The most bytes before a match start that assertions can still read.
    ///
    /// Separate from, and additive to, [`MAX_MATCH_LEN`](Self::MAX_MATCH_LEN):
    /// `^`, `\b` and lookbehind all read to the left of the match.
    const MAX_LOOKBEHIND: usize;

    /// Input that must be retained: the match window plus its leading context.
    const RETENTION: usize;

    /// Size of the inline buffer, which is [`RETENTION`](Self::RETENTION) plus
    /// the working room that guarantees each push makes progress.
    ///
    /// This is the matcher's entire memory footprint.
    const WINDOW: usize;

    /// Offer the next block of input, reporting every match that has become
    /// certain.
    ///
    /// A match is reported once no further input could change it, so a match at
    /// the end of a block is normally reported by a *later* call. Blocks may be
    /// any size, including empty.
    fn push<F: FnMut(PushMatch<'_, H>)>(&mut self, block: &H, on_match: F);

    /// Declare the input ended, reporting any match still held back.
    ///
    /// `$`, `\z` and `\Z` can only be decided here, so a pattern anchored at the
    /// end reports nothing until this is called.
    ///
    /// **Terminal.** The matches reported here are final and cannot be
    /// retracted, so a later `push*` on the same value panics. Use
    /// [`reset`](Self::reset) to begin a new input.
    fn finish<F: FnMut(PushMatch<'_, H>)>(&mut self, on_match: F);

    /// Offer the next block of input, writing it to `out` with every settled
    /// match replaced.
    ///
    /// The streaming counterpart of
    /// [`Regex::replace_all`](crate::Regex::replace_all), and it uses the same
    /// [`Replacer`], so `"$1"` expands identically over a stream and in memory.
    ///
    /// Two differences are inherent rather than incidental. There is no borrowed
    /// fast path: `replace_all` can hand back the input untouched when nothing
    /// matched, while this has already written. And a pattern anchored with `$`,
    /// `\z` or `\Z` emits nothing until [`finish_replace`](Self::finish_replace),
    /// because until then the end has not arrived.
    fn push_replace<P: Replacer<H>, S: Sink<H> + ?Sized>(
        &mut self,
        block: &H,
        replacement: &mut P,
        out: &mut S,
    );

    /// Declare the input ended, writing the last replacements and the trailing
    /// text.
    ///
    /// **Terminal**, like [`finish`](Self::finish): a later `push*` panics.
    fn finish_replace<P: Replacer<H>, S: Sink<H> + ?Sized>(
        &mut self,
        replacement: &mut P,
        out: &mut S,
    );

    /// Offer the next block of input, writing the text between matches and
    /// ending a field at each one.
    ///
    /// The streaming counterpart of [`Regex::split`](crate::Regex::split). A
    /// field has no bounded length — it is whatever lies between two matches —
    /// so it arrives as however many chunks the blocking produced, and
    /// [`Sink::end_field`] is the only thing that says where one ends. Collect
    /// them with [`Fields`](crate::Fields), or write them to one stream to strip
    /// the delimiters.
    fn push_split<S: Sink<H> + ?Sized>(&mut self, block: &H, out: &mut S);

    /// Declare the input ended, emitting the trailing field.
    ///
    /// Always ends one final field, so splitting agrees with
    /// [`Regex::split`](crate::Regex::split) that `"a,"` over `","` is two
    /// fields and that empty input is one.
    ///
    /// **Terminal**, like [`finish`](Self::finish): a later `push*` panics.
    fn finish_split<S: Sink<H> + ?Sized>(&mut self, out: &mut S);

    /// Total bytes pushed so far.
    fn position(&self) -> u64;

    /// Discard all state and begin a fresh input.
    ///
    /// The only way out of the finished state, and the intended way to reuse
    /// one matcher across many inputs: it clears the bookkeeping without
    /// releasing the window, so reuse costs no allocation.
    fn reset(&mut self);
}

/// A matcher that can also be driven by pushing blocks of input at it.
///
/// # Examples
///
/// Implemented for the matcher type itself by `regex!(…, push)`, which is how
/// the streaming matcher is reached without the macro defining a second name in
/// your namespace:
///
/// ```no_run
/// use regexity::{regex, Push, Pushable};
///
/// regex!(Date, r"\d{4}-\d{2}-\d{2}", push);
///
/// let mut p = Date::pusher();
/// p.push("on 2024-0", |m| println!("{}..{}", m.start(), m.end()));
/// ```
///
/// [`Pusher`](Self::Pusher) names the generated type when you need to write it
/// down — in a struct field or a generic bound — as
/// `<Date as Pushable>::Pusher`.
pub trait Pushable<H: Haystack + ?Sized = str> {
    /// The streaming matcher generated for this pattern.
    type Pusher: Push<H>;

    /// Create a streaming matcher for this pattern.
    ///
    /// It starts empty and positioned at offset zero; the whole of its state is
    /// the inline window, so this allocates nothing.
    #[must_use]
    fn pusher() -> Self::Pusher {
        Self::Pusher::default()
    }
}
