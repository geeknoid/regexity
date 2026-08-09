//! [`Match`]: a single matched byte span.

use crate::Haystack;
use core::fmt;
use core::hash::{Hash, Hasher};
use core::ops::Range;

/// A single match of a [`Regex`](crate::Regex) in a haystack: a half-open `start..end` byte
/// span plus a borrow of the haystack it matched against.
///
/// `start`/`end` are **byte** offsets, reachable through the
/// [`start`](Match::start), [`end`](Match::end), [`range`](Match::range) and
/// [`as_str`](Match::as_str) accessors, which mirror `regex::Match`.
///
/// The fields themselves are private. They are not independent data: the
/// accessors slice `haystack` with them, so they carry an invariant — valid,
/// ordered, character-aligned positions into *that* haystack — that a public
/// field would let a caller break, turning a total-looking `as_str()` into a
/// panic ([C-STRUCT-PRIVATE]).
///
/// [C-STRUCT-PRIVATE]: https://rust-lang.github.io/api-guidelines/future-proofing.html#c-struct-private
///
/// `H` is the haystack kind and defaults to [`str`]; a matcher compiled with the
/// `bytes` option produces `Match<'h, [u8]>`, aliased as
/// [`bytes::Match`](crate::bytes::Match).
pub struct Match<'h, H: ?Sized + Haystack = str> {
    haystack: &'h H,
    /// Start byte offset (inclusive).
    start: usize,
    /// End byte offset (exclusive).
    end: usize,
}

// Written out rather than derived: `derive` would demand `H: Clone`/`H: PartialEq`,
// but `H` is the unsized haystack type and only the borrow of it is stored.
impl<H: ?Sized + Haystack> Clone for Match<'_, H> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<H: ?Sized + Haystack> Copy for Match<'_, H> {}

impl<H: ?Sized + Haystack> PartialEq for Match<'_, H> {
    /// Two matches are equal when they have the same span in equal haystacks.
    /// Haystacks are compared by *contents*, not by address.
    fn eq(&self, other: &Self) -> bool {
        self.start == other.start
            && self.end == other.end
            && self.haystack.as_bytes() == other.haystack.as_bytes()
    }
}

impl<H: ?Sized + Haystack> Eq for Match<'_, H> {}

impl<H: ?Sized + Haystack> Hash for Match<'_, H> {
    fn hash<S: Hasher>(&self, state: &mut S) {
        self.start.hash(state);
        self.end.hash(state);
        self.haystack.as_bytes().hash(state);
    }
}

impl<'h, H: ?Sized + Haystack> Match<'h, H> {
    /// Construct a match span borrowing `haystack`.
    #[must_use]
    pub fn new(haystack: &'h H, start: usize, end: usize) -> Self {
        Match {
            haystack,
            start,
            end,
        }
    }

    /// The start byte offset (inclusive).
    ///
    /// # Examples
    ///
    /// ```
    /// use regexity::{regex, Regex};
    ///
    /// regex!(Word, r"[a-z]+");
    ///
    /// let m = Word.find("12 apples").unwrap();
    /// assert_eq!(m.start(), 3);
    /// ```
    #[must_use]
    pub fn start(&self) -> usize {
        self.start
    }

    /// The end byte offset (exclusive).
    ///
    /// # Examples
    ///
    /// ```
    /// use regexity::{regex, Regex};
    ///
    /// regex!(Word, r"[a-z]+");
    ///
    /// let m = Word.find("12 apples").unwrap();
    /// assert_eq!(m.end(), 9);
    /// assert_eq!(&"12 apples"[m.start()..m.end()], "apples");
    /// ```
    #[must_use]
    pub fn end(&self) -> usize {
        self.end
    }

    /// The matched span as a `start..end` byte range.
    #[must_use]
    pub fn range(&self) -> Range<usize> {
        self.start..self.end
    }

    /// The matched text, borrowed from the haystack.
    #[must_use]
    pub fn as_haystack(&self) -> &'h H {
        self.haystack.slice(self.start, self.end)
    }

    /// The matched text as bytes, borrowed from the haystack.
    #[must_use]
    pub fn as_bytes(&self) -> &'h [u8] {
        self.as_haystack().as_bytes()
    }

    /// Number of bytes spanned.
    #[must_use]
    pub fn len(&self) -> usize {
        self.end - self.start
    }

    /// Whether the span is empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.start == self.end
    }
}

impl<'h> Match<'h, str> {
    /// The matched text, borrowed from the haystack.
    ///
    /// The result borrows from the haystack rather than the [`Match`], so it
    /// outlives the match itself.
    ///
    /// # Examples
    ///
    /// ```
    /// use regexity::{regex, Regex};
    ///
    /// regex!(Word, r"[a-z]+");
    ///
    /// let haystack = String::from("12 apples");
    /// let text = Word.find(&haystack).unwrap().as_str();
    /// assert_eq!(text, "apples");
    /// ```
    #[must_use]
    pub fn as_str(&self) -> &'h str {
        self.as_haystack()
    }
}

impl<H: ?Sized + Haystack + fmt::Debug> fmt::Debug for Match<'_, H> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Match")
            .field("start", &self.start)
            .field("end", &self.end)
            .field(H::DEBUG_FIELD, &self.as_haystack())
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use core::hash::{Hash, Hasher};

    use alloc::string::String;

    use crate::{CaptureLocations, Fields, Match, PushMatch, SetMatches, Sink};

    struct SimpleHasher(u64);

    impl Hasher for SimpleHasher {
        fn finish(&self) -> u64 {
            self.0
        }

        fn write(&mut self, bytes: &[u8]) {
            for &b in bytes {
                self.0 = self
                    .0
                    .wrapping_mul(1_099_511_628_211)
                    .wrapping_add(u64::from(b));
            }
        }
    }

    fn hash_of<T: Hash>(value: &T) -> u64 {
        let mut h = SimpleHasher(14_695_981_039_346_656_037);
        value.hash(&mut h);
        h.finish()
    }

    #[test]
    fn value_types_implement_standard_equality_copy_clone_and_hash() {
        let h1 = String::from("12 apples");
        let h2 = String::from("12 apples");
        let m1 = Match::new(h1.as_str(), 3, 9);
        let m2 = Match::new(h2.as_str(), 3, 9);
        let m_diff = Match::new(h1.as_str(), 0, 2);
        let m_copy: Match<'_, str> = m1;
        assert_eq!(m1, m2);
        assert_eq!(m1, m_copy);
        assert_eq!(hash_of(&m1), hash_of(&m2));
        assert_ne!(m1, m_diff);

        let p1 = PushMatch::new(3, 9, "apples");
        let p2 = PushMatch::new(3, 9, h2[3..9].as_ref());
        let p_copy: PushMatch<'_, str> = p1;
        assert_eq!(p1, p2);
        assert_eq!(p1, p_copy);
        assert_eq!(hash_of(&p1), hash_of(&p2));
        assert_ne!(p1, PushMatch::new(4, 9, "apples"));

        let mut s1 = SetMatches::new(3);
        s1.set(1);
        let mut s2 = SetMatches::new(3);
        s2.set(1);
        assert_eq!(s1, s2);
        s2.set(2);
        assert_ne!(s1, s2);

        let mut c1 = CaptureLocations::new(3);
        c1.fill(1, 4, [Some((1, 2)), None].into_iter());
        let mut c2 = CaptureLocations::new(16); // Heap representation vs Inline
        c2.fill(1, 4, [Some((1, 2)), None].into_iter());
        assert_eq!(c1, c2);

        let mut f1 = Fields::<str>::new();
        f1.write("ab");
        f1.end_field();
        f1.write("cd");
        let f2 = f1.clone();
        assert_eq!(f1, f2);
        f1.end_field();
        assert_ne!(f1, f2);
    }
}
