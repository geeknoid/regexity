use crate::Sink;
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
