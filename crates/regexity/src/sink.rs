//! [`Sink`]: where replacement and splitting put their output.
//!
//! Incremental replacement cannot return a value the way [`Regex::replace_all`]
//! does, because it has already emitted bytes by the time the input ends. So the
//! output goes somewhere the caller chooses, and this is the smallest trait that
//! says where.
//!
//! It is deliberately not `io::Write`. That type does not exist in `no_std`, and
//! it is fallible, which would make the matching core fallible for a reason that
//! has nothing to do with matching. Writing here cannot fail; a sink over real
//! io holds onto the first error and hands it back at the end, which is what
//! [`IoSink`](crate::IoSink) does.
//!
//! [`Regex::replace_all`]: crate::Regex::replace_all

use alloc::string::String;
use alloc::vec::Vec;
use core::mem::replace;

use crate::Haystack;

/// Somewhere to put text: a growing buffer, a collector, or a wrapped writer.
///
/// `H` is the haystack kind and defaults to [`str`], so a byte matcher writes
/// `[u8]` chunks and a `str` matcher writes `str` chunks.
///
/// # Chunking is not observable
///
/// A sink is handed text in whatever pieces the matcher happens to settle, which
/// depends on how the input was blocked. Only the concatenation is meaningful:
/// two runs that split the input differently write the same bytes in the same
/// order, but not necessarily in the same number of calls, and one logical piece
/// of output may arrive as several chunks.
///
/// # Fields
///
/// Splitting produces a *sequence* of outputs rather than one, and marks the
/// boundaries with [`end_field`](Self::end_field). It defaults to doing nothing,
/// which is the right answer for a sink that is one stream — writing split
/// fields to a file concatenates them, dropping the separators, which is exactly
/// what a caller stripping delimiters wants. A sink that wants the pieces kept
/// apart implements it; [`Fields`] is the ready-made one.
///
/// # Examples
///
/// `String` and `Vec<u8>` implement it already, so the common case needs
/// nothing:
///
/// ```
/// use regexity::{regex, Pushable, Push};
///
/// regex!(Digits, r"\d{1,9}", push);
///
/// let mut out = String::new();
/// let mut p = Digits::pusher();
/// p.push_replace("a1b", &mut "#", &mut out);
/// p.push_replace("22c", &mut "#", &mut out);
/// p.finish_replace(&mut "#", &mut out);
/// assert_eq!(out, "a#b#c");
/// ```
///
/// A custom sink sees the output as it settles, without buffering it:
///
/// ```
/// use regexity::{regex, Pushable, Push, Sink};
///
/// regex!(Digits, r"\d{1,9}", push);
///
/// struct Counter(usize);
/// impl Sink<str> for Counter {
///     fn write(&mut self, chunk: &str) {
///         self.0 += chunk.len();
///     }
/// }
///
/// let mut n = Counter(0);
/// let mut p = Digits::pusher();
/// p.push_replace("a1b22c", &mut "", &mut n);
/// p.finish_replace(&mut "", &mut n);
/// assert_eq!(n.0, 3); // "a", "b", "c" -- the digits were replaced away
/// ```
pub trait Sink<H: ?Sized = str> {
    /// Append `chunk` to the output.
    fn write(&mut self, chunk: &H);

    /// Mark the end of a field. Called by splitting only, once per field
    /// including the last.
    fn end_field(&mut self) {}
}

impl Sink<str> for String {
    fn write(&mut self, chunk: &str) {
        self.push_str(chunk);
    }
}

impl Sink<[u8]> for Vec<u8> {
    fn write(&mut self, chunk: &[u8]) {
        self.extend_from_slice(chunk);
    }
}

/// So a sink can be lent to a driver and used again afterwards, which is what
/// lets one buffer receive several pushes.
impl<H: ?Sized, S: Sink<H> + ?Sized> Sink<H> for &mut S {
    fn write(&mut self, chunk: &H) {
        (**self).write(chunk);
    }

    fn end_field(&mut self) {
        (**self).end_field();
    }
}

/// A sink that keeps split fields apart, accumulating each one before starting
/// the next.
///
/// This is what [`Regex::split`](crate::Regex::split) returns, expressed as a
/// sink: use it when the pieces matter individually rather than as a stream.
/// Unlike the rest of the incremental path it does allocate, because holding a
/// field means holding it — a field is the text *between* matches and has no
/// bound, which is precisely why splitting streams its output rather than
/// returning it.
///
/// # Examples
///
/// ```
/// use regexity::{regex, Fields, Pushable, Push};
///
/// regex!(Comma, r",", push);
///
/// let mut fields = Fields::<str>::new();
/// let mut p = Comma::pusher();
/// p.push_split("a,bb", &mut fields);
/// p.push_split("b,c", &mut fields);
/// p.finish_split(&mut fields);
/// assert_eq!(fields.into_vec(), vec!["a", "bbb", "c"]);
/// ```
#[derive(Debug)]
pub struct Fields<H: Haystack + ?Sized = str> {
    done: Vec<H::Owned>,
    current: H::Owned,
}

impl<H: Haystack + ?Sized> Default for Fields<H> {
    fn default() -> Self {
        Self {
            done: Vec::new(),
            current: H::empty_owned(),
        }
    }
}

impl<H: Haystack + ?Sized> Fields<H> {
    /// An empty collector.
    ///
    /// # Examples
    ///
    /// ```
    /// use regexity::Fields;
    ///
    /// let fields = Fields::<str>::new();
    /// assert!(fields.as_slice().is_empty());
    /// ```
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The fields completed so far.
    ///
    /// A field is completed by the match that ends it, and the trailing field by
    /// `finish`, so this holds every field only once the input has been declared
    /// finished.
    ///
    /// # Examples
    ///
    /// ```
    /// use regexity::{regex, Fields, Pushable, Push};
    ///
    /// regex!(Comma, r",", push);
    ///
    /// let mut fields = Fields::<str>::new();
    /// let mut p = Comma::pusher();
    /// p.push_split("a,b,c", &mut fields);
    /// // Only fields whose terminating match is already settled are here: the
    /// // trailing `c` has no comma after it yet, and might still grow.
    /// assert_eq!(fields.as_slice(), ["a", "b"]);
    ///
    /// p.finish_split(&mut fields);
    /// assert_eq!(fields.as_slice(), ["a", "b", "c"]);
    /// ```
    #[must_use]
    pub fn as_slice(&self) -> &[H::Owned] {
        &self.done
    }

    /// Take the completed fields.
    ///
    /// # Examples
    ///
    /// ```
    /// use regexity::{regex, Fields, Pushable, Push};
    ///
    /// regex!(Comma, r",", push);
    ///
    /// let mut fields = Fields::<str>::new();
    /// let mut p = Comma::pusher();
    /// p.push_split("a,b", &mut fields);
    /// p.finish_split(&mut fields);
    /// assert_eq!(fields.into_vec(), vec!["a".to_string(), "b".to_string()]);
    /// ```
    #[must_use]
    pub fn into_vec(self) -> Vec<H::Owned> {
        self.done
    }
}

impl<H: Haystack + ?Sized> Sink<H> for Fields<H> {
    fn write(&mut self, chunk: &H) {
        chunk.push_to(&mut self.current);
    }

    fn end_field(&mut self) {
        self.done.push(replace(&mut self.current, H::empty_owned()));
    }
}

/// A [`Sink`] built from a closure, by [`from_fn`].
///
/// # Examples
///
/// ```
/// use regexity::{regex, from_fn, Pushable, Push};
///
/// regex!(Comma, r",", push);
///
/// let mut pieces = Vec::new();
/// let mut out = from_fn(|chunk: &str| pieces.push(chunk.to_owned()));
/// let mut p = Comma::pusher();
/// p.push_split("a,b", &mut out);
/// p.finish_split(&mut out);
/// assert_eq!(pieces.concat(), "ab");
/// ```
#[derive(Debug)]
pub struct FromFn<F>(F);

impl<H: ?Sized, F: FnMut(&H)> Sink<H> for FromFn<F> {
    fn write(&mut self, chunk: &H) {
        (self.0)(chunk);
    }
}

/// Use a closure as a [`Sink`].
///
/// A wrapper rather than a blanket `impl Sink for F: FnMut(&H)`, which would
/// collide with the impls for [`String`] and [`Vec`]: nothing tells the compiler
/// those are not also closures.
///
/// # Examples
///
/// ```
/// use regexity::{regex, from_fn, Pushable, Push};
///
/// regex!(Digits, r"\d{1,9}", push);
///
/// let mut written = String::new();
/// let mut out = from_fn(|chunk: &str| written.push_str(chunk));
/// let mut p = Digits::pusher();
/// p.push_replace("a1b22c", &mut "#", &mut out);
/// p.finish_replace(&mut "#", &mut out);
/// assert_eq!(written, "a#b#c");
/// ```
pub fn from_fn<H: ?Sized, F: FnMut(&H)>(f: F) -> FromFn<F> {
    FromFn(f)
}

/// A sink that throws everything away.
///
/// Plain search has no output, but it slides the same window and must keep the
/// same flush bookkeeping, so it drives the shared [`trim`] with this rather
/// than with a second copy of `trim` that has no sink in it.
///
/// [`trim`]: crate::Window
pub(crate) struct Discard;

impl<H: ?Sized> Sink<H> for Discard {
    fn write(&mut self, _chunk: &H) {}
}
