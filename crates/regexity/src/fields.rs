use crate::{Haystack, Sink};
use alloc::vec::Vec;
use core::mem::replace;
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

impl<H: Haystack + ?Sized> Clone for Fields<H>
where
    H::Owned: Clone,
{
    fn clone(&self) -> Self {
        Self {
            done: self.done.clone(),
            current: self.current.clone(),
        }
    }
}

impl<H: Haystack + ?Sized> PartialEq for Fields<H>
where
    H::Owned: PartialEq,
{
    fn eq(&self, other: &Self) -> bool {
        self.done == other.done && self.current == other.current
    }
}

impl<H: Haystack + ?Sized> Eq for Fields<H> where H::Owned: Eq {}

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
