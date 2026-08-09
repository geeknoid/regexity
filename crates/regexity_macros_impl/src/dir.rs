//! Which way along the haystack a matcher walks.
//!
//! # Why this is a type and not a `bool`
//!
//! Three separate defects in this codebase have had the same shape: a fact
//! computed in a forward context and consumed in a backward one, with nothing
//! in the type system noticing. `7a07b46` fixed the successor side of
//! `try_make_atomic`; the body side of the very same comparison was found still
//! forward-only long afterwards. It survived the first fix because the two
//! helpers involved had indistinguishable signatures — one took a `backward:
//! bool` and one did not — so a caller mixing them read as ordinary code.
//!
//! A `bool` named `backward` gives an author three ways to be wrong that all
//! compile: pass the wrong one of two `bool`s in scope, forget to thread it
//! into a recursive call, or write a helper that quietly assumes forward. This
//! type removes the first outright, and the [`Dir::edge`], [`Dir::following`],
//! [`Dir::nth`], [`Dir::last_index`] and [`Dir::select`] helpers below remove
//! most of the third by giving each direction-sensitive operation exactly one
//! spelling, so that a helper which *needs* the direction cannot be written
//! without naming it.
//!
//! # What it does not fix
//!
//! Threading is still manual, so a recursive call that passes a literal
//! direction rather than its own is still expressible. What stops that is
//! `reduce::mirror`'s direction property: reducing a mirrored tree backward
//! must equal mirroring a tree reduced forward, which no single-direction bug
//! survives.

/// Which way along the haystack a matcher walks.
///
/// A matcher is `Backward` when it is a lookbehind body, a reverse prefix walk,
/// or a right-to-left pattern. Every direction-sensitive analysis in `reduce`
/// and `emit` takes one of these rather than a `bool`; see the module docs for
/// why.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Dir {
    /// Left to right: the first element of a concatenation runs first.
    Forward,
    /// Right to left: the *last* element of a concatenation runs first.
    Backward,
}

impl Dir {
    /// The element of a sequence that this direction reaches first.
    ///
    /// The single most common direction-sensitive operation in the codebase,
    /// and the one that used to be written out as `if backward { v.last() }
    /// else { v.first() }` at every site that needed it. Written once, it
    /// cannot be written backwards at the seventh site.
    pub(crate) fn edge<T>(self, items: &[T]) -> Option<&T> {
        match self {
            Self::Forward => items.first(),
            Self::Backward => items.last(),
        }
    }

    /// Pick between a forward value and a backward one.
    ///
    /// For the cases [`edge`](Self::edge) does not cover — the first or last
    /// `char` of a string, say — where the two arms are values rather than
    /// slice ends.
    pub(crate) fn select<T>(self, forward: T, backward: T) -> T {
        match self {
            Self::Forward => forward,
            Self::Backward => backward,
        }
    }

    /// Index `k` counted from the edge this direction reaches first.
    ///
    /// Deliberately an index rather than a reversed iterator: the callers that
    /// need it read only the first neighbour or two before returning, so
    /// materializing a reversed list would be pure waste.
    ///
    /// # Panics
    ///
    /// If `k` is not less than `len`.
    pub(crate) fn nth(self, len: usize, k: usize) -> usize {
        assert!(k < len, "index {k} is out of range for a sequence of {len}");
        match self {
            Self::Forward => k,
            Self::Backward => len - 1 - k,
        }
    }

    /// The elements of `items` that run *after* `items[i]` in this direction,
    /// returned in tree order.
    ///
    /// Backward, "after" is everything to the left. This is the comparison both
    /// atomicity passes are built on, and writing it out at each site as `if
    /// backward { &v[..i] } else { &v[i + 1..] }` is how a forward-only
    /// successor set came to be compared against a backward body edge.
    ///
    /// # Panics
    ///
    /// If `i` is not less than `items.len()`.
    pub(crate) fn following<T>(self, items: &[T], i: usize) -> &[T] {
        assert!(
            i < items.len(),
            "index {i} is out of range for a sequence of {}",
            items.len()
        );
        match self {
            Self::Forward => &items[i + 1..],
            Self::Backward => &items[..i],
        }
    }

    /// The index of the element this direction reaches *last*.
    ///
    /// Wraps on an empty sequence, exactly as the hand-written
    /// `v.len().wrapping_sub(1)` it replaces did, so that the `get`/`enumerate`
    /// that consumes it simply matches nothing.
    pub(crate) fn last_index(self, len: usize) -> usize {
        self.select(len.wrapping_sub(1), 0)
    }
}

impl From<bool> for Dir {
    /// From the `backward` flag the public API and the parser still carry.
    fn from(backward: bool) -> Self {
        if backward {
            Self::Backward
        } else {
            Self::Forward
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Dir;

    #[test]
    fn the_edge_is_the_element_reached_first() {
        let v = [1, 2, 3];
        assert_eq!(Dir::Forward.edge(&v), Some(&1));
        assert_eq!(Dir::Backward.edge(&v), Some(&3));
        assert_eq!(Dir::Forward.edge::<u8>(&[]), None);
        assert_eq!(Dir::Backward.edge::<u8>(&[]), None);
    }

    #[test]
    fn nth_counts_from_the_edge_reached_first() {
        assert_eq!(Dir::Forward.nth(3, 0), 0);
        assert_eq!(Dir::Forward.nth(3, 2), 2);
        assert_eq!(Dir::Backward.nth(3, 0), 2);
        assert_eq!(Dir::Backward.nth(3, 2), 0);
    }

    /// A one-element sequence is where a reversed index that forgot its `- 1`
    /// still looks right, so it is asserted separately.
    #[test]
    fn nth_agrees_on_a_single_element() {
        assert_eq!(Dir::Forward.nth(1, 0), 0);
        assert_eq!(Dir::Backward.nth(1, 0), 0);
    }

    #[test]
    fn following_is_what_runs_after_in_this_direction() {
        let v = [1, 2, 3, 4];
        assert_eq!(Dir::Forward.following(&v, 1), &[3, 4]);
        assert_eq!(Dir::Backward.following(&v, 1), &[1]);
        assert_eq!(Dir::Forward.following(&v, 3), &[] as &[i32]);
        assert_eq!(Dir::Backward.following(&v, 0), &[] as &[i32]);
    }

    /// The count of successors is what the atomicity pass charges its budget,
    /// so the two spellings have to agree exactly.
    #[test]
    fn the_successor_count_matches_the_slice() {
        let v = [1, 2, 3, 4, 5];
        for dir in [Dir::Forward, Dir::Backward] {
            for i in 0..v.len() {
                let want = dir.select(v.len() - 1 - i, i);
                assert_eq!(dir.following(&v, i).len(), want);
            }
        }
    }

    #[test]
    fn the_last_index_is_the_far_edge_and_wraps_when_empty() {
        assert_eq!(Dir::Forward.last_index(3), 2);
        assert_eq!(Dir::Backward.last_index(3), 0);
        assert_eq!(Dir::Forward.last_index(0), usize::MAX);
        assert_eq!(Dir::Backward.last_index(0), 0);
    }

    #[test]
    fn select_and_from_agree() {
        assert_eq!(Dir::Forward.select("f", "b"), "f");
        assert_eq!(Dir::Backward.select("f", "b"), "b");
        assert_eq!(Dir::from(true), Dir::Backward);
        assert_eq!(Dir::from(false), Dir::Forward);
    }
}
