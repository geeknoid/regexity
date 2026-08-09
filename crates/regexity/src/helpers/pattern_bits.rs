//! One bit per pattern of a set: [`PatternBits`].

use alloc::vec::Vec;

/// The number of patterns whose bits fit in the inline word.
#[doc(hidden)]
pub const INLINE_PATTERNS: usize = u128::BITS as usize;

/// One bit per pattern, inline for sets up to [`INLINE_PATTERNS`] and on the heap
/// beyond that.
///
/// A `Vec<bool>` here meant every query allocated -- a byte per pattern, freed a
/// few nanoseconds later. `RegexSet` is a routing primitive queried at around
/// 20-40 ns, so the allocation and its matching free were a large fraction of the
/// call for sets that are almost always under a dozen patterns.
///
/// Both of a set query's per-pattern bitsets are this type: the answer
/// (`SetMatches`) and the prefilter's presence pass
/// ([`SetPrefilter::presence`](crate::helpers::SetPrefilter::presence)). They had
/// the same shape and the same cost, and only the first was fixed; sharing the
/// type is what stops that happening again.
#[doc(hidden)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PatternBits {
    /// Bits for a set of at most [`INLINE_PATTERNS`] patterns.
    Inline(u128),
    /// One word per [`INLINE_PATTERNS`] patterns, for a larger set.
    Heap(Vec<u128>),
}

impl PatternBits {
    /// An all-clear bitset for `len` patterns.
    #[must_use]
    pub fn new(len: usize) -> Self {
        if len <= INLINE_PATTERNS {
            Self::Inline(0)
        } else {
            Self::Heap(alloc::vec![0; len.div_ceil(INLINE_PATTERNS)])
        }
    }

    /// Set bit `index`, reporting whether it was previously clear. `index` is
    /// assumed in range; callers check against the pattern count first.
    pub fn set(&mut self, index: usize) -> bool {
        let (word, bit) = match self {
            Self::Inline(w) => (w, 1u128 << index),
            Self::Heap(v) => (
                &mut v[index / INLINE_PATTERNS],
                1u128 << (index % INLINE_PATTERNS),
            ),
        };
        let was_clear = *word & bit == 0;
        *word |= bit;
        was_clear
    }

    /// Whether bit `index` is set. `index` is assumed in range.
    #[inline]
    #[must_use]
    pub fn get(&self, index: usize) -> bool {
        match self {
            Self::Inline(w) => w & (1u128 << index) != 0,
            Self::Heap(v) => v[index / INLINE_PATTERNS] & (1u128 << (index % INLINE_PATTERNS)) != 0,
        }
    }

    /// Word `i` of the bitset.
    #[must_use]
    pub fn word(&self, i: usize) -> u128 {
        match self {
            Self::Inline(w) => *w,
            Self::Heap(v) => v[i],
        }
    }

    /// How many words the bitset holds.
    #[must_use]
    pub fn words(&self) -> usize {
        match self {
            Self::Inline(_) => 1,
            Self::Heap(v) => v.len(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{INLINE_PATTERNS, PatternBits};

    #[test]
    fn an_inline_bitset_reports_what_was_set() {
        let mut b = PatternBits::new(8);
        assert!(matches!(b, PatternBits::Inline(_)));
        assert!(b.set(3));
        assert!(!b.set(3), "setting a set bit reports it was not clear");
        assert!(b.get(3));
        assert!(!b.get(4));
        assert_eq!(b.words(), 1);
        assert_eq!(b.word(0), 1u128 << 3);
    }

    #[test]
    fn a_heap_bitset_addresses_the_right_word() {
        let mut b = PatternBits::new(INLINE_PATTERNS + 1);
        assert!(matches!(b, PatternBits::Heap(_)));
        assert_eq!(b.words(), 2);
        assert!(b.set(INLINE_PATTERNS));
        assert!(b.get(INLINE_PATTERNS));
        assert!(!b.get(0));
        assert_eq!(b.word(0), 0);
        assert_eq!(b.word(1), 1);
    }

    #[test]
    fn the_inline_boundary_is_the_word_width() {
        // Exactly `INLINE_PATTERNS` still fits inline; one more does not.
        assert!(matches!(
            PatternBits::new(INLINE_PATTERNS),
            PatternBits::Inline(_)
        ));
        let mut b = PatternBits::new(INLINE_PATTERNS);
        assert!(b.set(INLINE_PATTERNS - 1));
        assert!(b.get(INLINE_PATTERNS - 1));
    }
}
