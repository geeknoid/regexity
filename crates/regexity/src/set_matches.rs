//! [`SetMatches`]: the result of a [`RegexSet`](crate::RegexSet) query.

use core::iter::FusedIterator;

use crate::helpers::{INLINE_PATTERNS, PatternBits as Bits};

/// The set of patterns that matched a haystack, returned by
/// [`RegexSet::matches`](crate::RegexSet::matches). Mirrors the `regex` crate's `SetMatches`.
///
/// # Examples
///
/// ```
/// use regexity::{regex_set, RegexSet};
///
/// regex_set!(Kinds, [r"^\d+$", r"^[a-z]+$", r"^\w+$"]);
///
/// let m = Kinds.matches("abc");
/// assert!(m.matched_any());
/// assert_eq!(m.len(), 3);            // patterns in the set, matched or not
/// assert!(!m.matched(0));            // not all digits
/// assert!(m.matched(1) && m.matched(2));
/// assert_eq!(m.iter().collect::<Vec<_>>(), vec![1, 2]);
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SetMatches {
    matched: Bits,
    len: usize,
    any: bool,
}

impl SetMatches {
    /// Create an all-unmatched result for a set of `len` patterns. Generated code
    /// fills it in via [`set`](SetMatches::set).
    #[doc(hidden)]
    #[must_use]
    pub fn new(len: usize) -> Self {
        Self {
            matched: Bits::new(len),
            len,
            any: false,
        }
    }

    /// Record that the pattern at `index` matched. Out-of-range indices are
    /// ignored.
    #[doc(hidden)]
    pub fn set(&mut self, index: usize) {
        if index < self.len && self.matched.set(index) {
            self.any = true;
        }
    }

    /// Whether any pattern in the set matched.
    ///
    /// Cheaper than `iter().next().is_some()`: the answer is maintained as the
    /// bits are set, so it costs no scan.
    ///
    /// # Examples
    ///
    /// ```
    /// use regexity::{regex_set, RegexSet};
    ///
    /// regex_set!(Kinds, [r"^\d+$", r"^[a-z]+$"]);
    ///
    /// assert!(Kinds.matches("abc").matched_any());
    /// assert!(!Kinds.matches("a1!").matched_any());
    /// ```
    #[must_use]
    pub fn matched_any(&self) -> bool {
        self.any
    }

    /// Whether the pattern at `index` matched.
    ///
    /// `index` is the pattern's position in the list the set was declared with.
    /// Out-of-range indices report `false` rather than panicking.
    ///
    /// # Examples
    ///
    /// ```
    /// use regexity::{regex_set, RegexSet};
    ///
    /// regex_set!(Kinds, [r"^\d+$", r"^[a-z]+$"]);
    ///
    /// let m = Kinds.matches("42");
    /// assert!(m.matched(0));
    /// assert!(!m.matched(1));
    /// assert!(!m.matched(99));
    /// ```
    #[must_use]
    pub fn matched(&self, index: usize) -> bool {
        index < self.len && self.matched.get(index)
    }

    /// The total number of patterns in the set (matched or not).
    ///
    /// This is the length of the set, not the number of matches — count those
    /// with `iter().count()`.
    ///
    /// # Examples
    ///
    /// ```
    /// use regexity::{regex_set, RegexSet};
    ///
    /// regex_set!(Kinds, [r"^\d+$", r"^[a-z]+$", r"^\w+$"]);
    ///
    /// let m = Kinds.matches("abc");
    /// assert_eq!(m.len(), 3);
    /// assert_eq!(m.iter().count(), 2);
    /// assert!(!m.is_empty());
    /// ```
    #[must_use]
    pub fn len(&self) -> usize {
        self.len
    }

    /// Whether the set has no patterns.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// The indices of the patterns that matched, in ascending order.
    ///
    /// # Examples
    ///
    /// ```
    /// use regexity::{regex_set, RegexSet};
    ///
    /// regex_set!(Kinds, [r"^\d+$", r"^[a-z]+$", r"^\w+$"]);
    ///
    /// let m = Kinds.matches("abc");
    /// assert_eq!(m.iter().collect::<Vec<_>>(), vec![1, 2]);
    ///
    /// // `&SetMatches` iterates directly, too.
    /// for i in &m {
    ///     assert!(m.matched(i));
    /// }
    /// ```
    #[must_use]
    pub fn iter(&self) -> SetMatchesIter<'_> {
        self.into_iter()
    }
}

impl<'s> IntoIterator for &'s SetMatches {
    type Item = usize;
    type IntoIter = SetMatchesIter<'s>;

    fn into_iter(self) -> Self::IntoIter {
        SetMatchesIter {
            matches: self,
            word: 0,
            // The first `next` loads word 0; starting with an empty remainder
            // keeps that in one place rather than duplicating the load here.
            remaining: 0,
            loaded: 0,
        }
    }
}

/// An iterator over the indices of the patterns that matched, in ascending
/// order. Created by [`SetMatches::iter`] or by iterating a `&SetMatches`.
///
/// Walks set bits directly rather than scanning every pattern, so the cost is
/// proportional to the number of matches rather than the size of the set.
///
/// # Examples
///
/// ```
/// use regexity::{regex_set, RegexSet};
///
/// regex_set!(Routes, [r"^/api/", r"^/api/v1/", r"^/static/"]);
///
/// let hit = Routes.matches("/api/v1/items");
/// assert_eq!(hit.iter().collect::<Vec<_>>(), vec![0, 1]);
/// assert_eq!(Routes.matches("/health").iter().next(), None);
/// ```
#[derive(Clone, Debug)]
pub struct SetMatchesIter<'s> {
    matches: &'s SetMatches,
    /// Index of the word `remaining` was taken from.
    word: usize,
    /// Bits of that word not yet yielded.
    remaining: u128,
    /// How many words have been loaded, so `remaining == 0` is distinguishable
    /// from "nothing loaded yet".
    loaded: usize,
}

impl Iterator for SetMatchesIter<'_> {
    type Item = usize;

    fn next(&mut self) -> Option<usize> {
        loop {
            if self.remaining != 0 {
                let bit = self.remaining.trailing_zeros() as usize;
                self.remaining &= self.remaining - 1;
                let index = self.word * INLINE_PATTERNS + bit;
                // The tail word can hold bits above the pattern count only if a
                // caller set one, which `set` refuses; the guard is belt and
                // braces against a future change to `Bits`.
                if index < self.matches.len {
                    return Some(index);
                }
                continue;
            }
            if self.loaded >= self.matches.matched.words() {
                return None;
            }
            self.word = self.loaded;
            self.remaining = self.matches.matched.word(self.loaded);
            self.loaded += 1;
        }
    }
}

impl FusedIterator for SetMatchesIter<'_> {}

// The generated sets in the test suites are all far below the inline word size,
// so nothing there reaches the heap representation or the multi-word iteration
// path. These drive `SetMatches` directly to cover both.
#[cfg(test)]
mod tests {
    use super::{INLINE_PATTERNS, SetMatches};

    #[test]
    fn a_set_at_the_inline_boundary_stays_inline_and_round_trips() {
        // Exactly `INLINE_PATTERNS` must still fit inline, including the top bit,
        // which an off-by-one in the boundary test would either drop or spill.
        let mut m = SetMatches::new(INLINE_PATTERNS);
        assert!(matches!(m.matched, super::Bits::Inline(_)));
        m.set(0);
        m.set(INLINE_PATTERNS - 1);
        assert!(m.matched(0) && m.matched(INLINE_PATTERNS - 1));
        assert!(!m.matched(1));
        assert!(m.matched_any());
        assert_eq!(m.len(), INLINE_PATTERNS);
        assert_eq!(m.iter().collect::<Vec<_>>(), [0, INLINE_PATTERNS - 1]);
    }

    #[test]
    fn a_set_past_the_boundary_spills_and_iterates_across_words() {
        let len = INLINE_PATTERNS * 2 + 5;
        let mut m = SetMatches::new(len);
        assert!(matches!(m.matched, super::Bits::Heap(_)));
        // One index in each of the three words, including the last valid one.
        let expected = [1, INLINE_PATTERNS, INLINE_PATTERNS * 2 + 4];
        for i in expected {
            m.set(i);
        }
        assert_eq!(m.iter().collect::<Vec<_>>(), expected);
        for i in expected {
            assert!(m.matched(i), "{i} should have matched");
        }
        assert!(!m.matched(0) && !m.matched(INLINE_PATTERNS + 1));
        assert_eq!(m.len(), len);
    }

    #[test]
    fn out_of_range_and_repeated_sets_are_ignored() {
        let mut m = SetMatches::new(3);
        m.set(3);
        m.set(99);
        assert!(
            !m.matched_any(),
            "an out-of-range index must not mark the set"
        );
        assert!(!m.matched(3) && !m.matched(99));
        assert!(m.iter().next().is_none());

        m.set(1);
        m.set(1);
        assert!(m.matched_any());
        assert_eq!(m.iter().collect::<Vec<_>>(), [1]);

        let empty = SetMatches::new(0);
        assert!(empty.is_empty() && !empty.matched_any());
        assert!(empty.iter().next().is_none());
    }

    /// The iterator's own bound on the index, which `set` makes unreachable.
    ///
    /// `set` refuses an index past the pattern count, so the only way a tail
    /// word can carry a bit above it is a future change to `Bits` -- writing one
    /// directly is what that change would look like. Without the guard the
    /// iterator yields an index no caller can use: `matched` reports `false` for
    /// it, so the set would claim a pattern matched and then deny it.
    #[test]
    fn the_iterator_skips_a_bit_set_past_the_pattern_count() {
        let mut m = SetMatches::new(3);
        m.set(1);
        // Straight past `set`, which is the only reason this bit can exist.
        m.matched.set(2);
        m.matched.set(5);
        m.matched.set(INLINE_PATTERNS - 1);
        assert_eq!(m.iter().collect::<Vec<_>>(), [1, 2]);
        // ...and the skipped bits are consistently denied elsewhere, so the
        // iterator agrees with `matched` rather than merely being quieter.
        assert!(!m.matched(5) && !m.matched(INLINE_PATTERNS - 1));

        // The same, one word up, so the guard is reached from the heap
        // representation's tail as well as the inline one.
        let len = INLINE_PATTERNS + 2;
        let mut m = SetMatches::new(len);
        m.set(len - 1);
        m.matched.set(len);
        m.matched.set(INLINE_PATTERNS * 2 - 1);
        assert_eq!(m.iter().collect::<Vec<_>>(), [len - 1]);
    }
}
