//! [`Groups`]: inline-or-heap storage for capture-group spans.
//!
//! Shared by [`Captures`](crate::Captures) and
//! [`CaptureLocations`](crate::CaptureLocations). The two hold the same thing --
//! a short list of optional `(start, end)` pairs -- and `CaptureLocations`, whose
//! entire reason to exist is letting a caller reuse one buffer across searches,
//! used to be the one that always allocated.

use alloc::vec;
use alloc::vec::Vec;

/// Inline-or-heap storage for capture-group spans, avoiding a heap allocation for
/// patterns with a small number of groups (the common case). Spans are `(start,
/// end)` byte offsets; a non-participating group is `None`.
#[derive(Clone, Debug)]
pub(crate) enum Groups {
    Inline {
        buf: [Option<(usize, usize)>; INLINE_GROUPS],
        len: usize,
    },
    Heap(Vec<Option<(usize, usize)>>),
}

/// Number of capture slots (including group 0) stored inline before spilling to the
/// heap. Covers the vast majority of real patterns without allocating.
pub(crate) const INLINE_GROUPS: usize = 8;

#[inline]
const fn normalize_pair((a, b): (usize, usize)) -> (usize, usize) {
    if a <= b { (a, b) } else { (b, a) }
}

impl Groups {
    pub(crate) fn with_capacity(n: usize) -> Self {
        if n <= INLINE_GROUPS {
            Self::Inline {
                buf: [None; INLINE_GROUPS],
                len: 0,
            }
        } else {
            Self::Heap(Vec::with_capacity(n))
        }
    }

    #[cfg(test)]
    pub(crate) fn push(&mut self, m: Option<(usize, usize)>) {
        match self {
            Self::Inline { buf, len } if *len < INLINE_GROUPS => {
                buf[*len] = m;
                *len += 1;
            }
            Self::Inline { buf, len } => {
                // Spill to the heap (only when a pattern exceeds the inline cap).
                let mut v = Vec::with_capacity(*len + 1);
                v.extend_from_slice(&buf[..*len]);
                v.push(m);
                *self = Self::Heap(v);
            }
            Self::Heap(v) => v.push(m),
        }
    }

    /// Replace the contents with `first` followed by `rest`.
    ///
    /// Equivalent to `clear` then a `push` per span, but it discriminates on the
    /// representation once for the whole refill rather than once per span. That
    /// matters: this is the hot path of `captures_read`, and a per-span match
    /// cost `surface/captures-read` 17.8% in retired instructions when this was
    /// first written as a `push` loop.
    #[cfg(test)]
    pub(crate) fn refill(
        &mut self,
        first: Option<(usize, usize)>,
        rest: impl Iterator<Item = Option<(usize, usize)>>,
    ) {
        // One discrimination for the whole refill. A `let ... else` on `Inline`
        // would leave an arm the `Heap` return above has already made
        // impossible, so the two representations are separated once, here.
        let (buf, len) = match self {
            Self::Heap(v) => {
                v.clear();
                v.push(first);
                v.extend(rest);
                return;
            }
            Self::Inline { buf, len } => (buf, len),
        };

        let mut rest = rest;
        let mut spilled = None;
        buf[0] = first;
        let mut n = 1;
        for m in rest.by_ref() {
            if n == INLINE_GROUPS {
                // More spans than fit inline. Commit what we have and let
                // the `push` path spill; this cannot happen for a buffer
                // sized from its own pattern's group count.
                spilled = Some(m);
                break;
            }
            buf[n] = m;
            n += 1;
        }
        *len = n;
        if let Some(m) = spilled {
            self.push(m);
            for m in rest {
                self.push(m);
            }
        }
    }

    /// Construct directly from a fixed-size capture array, normalizing
    /// reversed `(start, end)` spans in place without iterator adapters.
    #[inline]
    pub(crate) fn from_cap_slice(
        first: Option<(usize, usize)>,
        caps: &[Option<(usize, usize)>],
        ngroups: usize,
    ) -> Self {
        let count = ngroups.min(caps.len()).max(usize::from(ngroups > 0));
        if count <= INLINE_GROUPS {
            let mut buf = [None; INLINE_GROUPS];
            if count > 0 {
                buf[0] = first;
                let mut i = 1;
                while i < count {
                    buf[i] = caps[i].map(normalize_pair);
                    i += 1;
                }
            }
            Self::Inline { buf, len: count }
        } else {
            let mut v = Vec::with_capacity(count);
            v.push(first);
            for &slot in &caps[1..count] {
                v.push(slot.map(normalize_pair));
            }
            Self::Heap(v)
        }
    }

    /// Refill in place from a fixed-size capture array, returning the number
    /// of participating groups (including group 0).
    ///
    /// Keeps existing heap length intact across calls so sparse multi-branch
    /// capture buffers skip writing unchanged `None` slots.
    #[inline]
    pub(crate) fn refill_from_cap_slice(
        &mut self,
        first: Option<(usize, usize)>,
        caps: &[Option<(usize, usize)>],
        ngroups: usize,
    ) -> usize {
        let count = ngroups.min(caps.len()).max(usize::from(ngroups > 0));
        if count <= INLINE_GROUPS
            && let Self::Inline { buf, len } = self
        {
            let mut participating = usize::from(first.is_some());
            if count > 0 {
                buf[0] = first;
                let mut i = 1;
                while i < count {
                    let norm = caps[i].map(normalize_pair);
                    participating += usize::from(norm.is_some());
                    buf[i] = norm;
                    i += 1;
                }
            }
            *len = count;
            return participating;
        }
        self.refill_heap_from_cap_slice(first, caps, count)
    }

    #[cold]
    #[inline(never)]
    fn refill_heap_from_cap_slice(
        &mut self,
        first: Option<(usize, usize)>,
        caps: &[Option<(usize, usize)>],
        count: usize,
    ) -> usize {
        let mut participating = usize::from(first.is_some());
        let v = match self {
            Self::Heap(v) => v,
            Self::Inline { .. } => {
                *self = Self::Heap(vec![None; count]);
                match self {
                    Self::Heap(v) => v,
                    Self::Inline { .. } => unreachable!(),
                }
            }
        };
        if v.len() != count {
            v.resize(count, None);
        }
        if count > 0 {
            v[0] = first;
            for (dst, &src) in v[1..count].iter_mut().zip(&caps[1..count]) {
                if let Some((a, b)) = src {
                    *dst = Some(if a <= b { (a, b) } else { (b, a) });
                    participating += 1;
                } else if dst.is_some() {
                    *dst = None;
                }
            }
        }
        participating
    }

    pub(crate) fn len(&self) -> usize {
        match self {
            Self::Inline { len, .. } => *len,
            Self::Heap(v) => v.len(),
        }
    }

    pub(crate) fn as_slice(&self) -> &[Option<(usize, usize)>] {
        match self {
            Self::Inline { buf, len } => &buf[..*len],
            Self::Heap(v) => v.as_slice(),
        }
    }

    pub(crate) fn get(&self, i: usize) -> Option<(usize, usize)> {
        match self {
            Self::Inline { buf, len } if i < *len => buf[i],
            Self::Inline { .. } => None,
            Self::Heap(v) => v.get(i).copied().flatten(),
        }
    }
}

impl PartialEq for Groups {
    fn eq(&self, other: &Self) -> bool {
        self.as_slice() == other.as_slice()
    }
}

impl Eq for Groups {}

// Direct unit tests for the inline/heap storage choice. The differential corpus
// can't distinguish these -- inline vs heap is a storage choice with identical
// spans -- so these pin the type's own contract: exactly where it spills to the
// heap, and that clearing keeps the heap capacity a caller is reusing.
#[cfg(test)]
mod tests {
    use core::iter;

    use super::{Groups, INLINE_GROUPS};

    #[test]
    fn with_capacity_picks_inline_up_to_the_cap() {
        // At or below the cap stays inline; above spills to the heap.
        assert!(matches!(Groups::with_capacity(0), Groups::Inline { .. }));
        assert!(matches!(Groups::with_capacity(2), Groups::Inline { .. }));
        assert!(matches!(
            Groups::with_capacity(INLINE_GROUPS),
            Groups::Inline { .. }
        ));
        assert!(matches!(
            Groups::with_capacity(INLINE_GROUPS + 1),
            Groups::Heap(_)
        ));
    }

    #[test]
    fn push_stays_inline_until_the_cap_then_spills() {
        let mut g = Groups::with_capacity(INLINE_GROUPS);
        // One push keeps it inline (an over-eager spill would make this `Heap`).
        g.push(Some((0, 0)));
        assert!(matches!(g, Groups::Inline { .. }));
        // Fill exactly to the inline cap.
        for i in 1..INLINE_GROUPS {
            g.push(Some((i, i)));
        }
        assert!(matches!(g, Groups::Inline { .. }));
        assert_eq!(g.len(), INLINE_GROUPS);
        // The next push spills to the heap and preserves every prior value.
        g.push(Some((INLINE_GROUPS, INLINE_GROUPS)));
        assert!(matches!(g, Groups::Heap(_)));
        assert_eq!(g.len(), INLINE_GROUPS + 1);
        for i in 0..=INLINE_GROUPS {
            assert_eq!(g.get(i), Some((i, i)));
        }
        // Further pushes keep growing on the heap.
        g.push(Some((99, 99)));
        assert_eq!(g.len(), INLINE_GROUPS + 2);
        assert_eq!(g.get(INLINE_GROUPS + 1), Some((99, 99)));
    }

    #[test]
    fn refill_replaces_the_contents_in_both_representations() {
        // Inline: a refill must overwrite, not append.
        let mut g = Groups::with_capacity(4);
        g.refill(Some((0, 1)), [Some((2, 3)), None].into_iter());
        assert_eq!(g.len(), 3);
        assert_eq!(g.get(0), Some((0, 1)));
        assert_eq!(g.get(1), Some((2, 3)));
        assert_eq!(g.get(2), None);
        g.refill(Some((9, 9)), iter::empty());
        assert_eq!(g.len(), 1);
        assert_eq!(g.get(0), Some((9, 9)));
        assert_eq!(g.get(1), None, "the stale second span must be gone");

        // Heap: same contract.
        let mut g = Groups::with_capacity(INLINE_GROUPS + 1);
        g.refill(Some((0, 1)), iter::once(Some((2, 3))));
        assert_eq!(g.len(), 2);
        g.refill(Some((5, 6)), iter::empty());
        assert_eq!(g.len(), 1);
        assert_eq!(g.get(0), Some((5, 6)));
    }

    #[test]
    fn refill_spills_when_given_more_than_fits_inline() {
        // A buffer sized from its own pattern is never overfilled, so nothing in
        // the crate reaches this path; it exists so that a future caller that
        // does is merely slow rather than wrong.
        let mut g = Groups::with_capacity(1);
        let rest = (1..=INLINE_GROUPS + 1).map(|i| Some((i, i)));
        g.refill(Some((0, 0)), rest);
        assert!(matches!(g, Groups::Heap(_)), "it must have spilled");
        assert_eq!(g.len(), INLINE_GROUPS + 2);
        for i in 0..=INLINE_GROUPS + 1 {
            assert_eq!(g.get(i), Some((i, i)), "span {i} survived the spill");
        }
    }

    #[test]
    fn refill_keeps_the_heap_allocation_it_already_has() {
        // The point of `CaptureLocations` is reusing one buffer across searches,
        // so a spilled buffer must not drop back to inline and reallocate on the
        // next search.
        let mut g = Groups::with_capacity(INLINE_GROUPS + 1);
        g.refill(Some((0, 0)), (1..=INLINE_GROUPS).map(|i| Some((i, i))));
        g.refill(Some((7, 7)), iter::empty());
        assert_eq!(g.len(), 1);
        assert!(matches!(g, Groups::Heap(_)));
    }

    #[test]
    fn cap_slice_helpers_normalize_and_clear_stale_heap_slots() {
        let caps = [None, Some((5, 2)), None, Some((7, 9))];
        let inline = Groups::from_cap_slice(Some((0, 9)), &caps, 4);
        assert!(matches!(inline, Groups::Inline { .. }));
        assert_eq!(inline.get(0), Some((0, 9)));
        assert_eq!(inline.get(1), Some((2, 5)));
        assert_eq!(inline.get(2), None);
        assert_eq!(inline.get(3), Some((7, 9)));

        let ngroups = INLINE_GROUPS + 4;
        let mut first_caps = vec![None; ngroups];
        first_caps[2] = Some((10, 4));
        first_caps[ngroups - 1] = Some((12, 15));
        let mut g = Groups::with_capacity(ngroups);
        assert_eq!(
            g.refill_from_cap_slice(Some((0, 20)), &first_caps, ngroups),
            3
        );
        assert_eq!(g.get(2), Some((4, 10)));
        assert_eq!(g.get(ngroups - 1), Some((12, 15)));

        let mut second_caps = vec![None; ngroups];
        second_caps[3] = Some((1, 2));
        assert_eq!(
            g.refill_from_cap_slice(Some((0, 3)), &second_caps, ngroups),
            2
        );
        assert_eq!(g.get(2), None, "stale slot must be cleared");
        assert_eq!(g.get(3), Some((1, 2)));
        assert_eq!(g.get(ngroups - 1), None, "stale tail slot must be cleared");
    }
}
