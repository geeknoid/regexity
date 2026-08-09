//! The iteration boundaries a greedy loop needs to walk back through.
//!
//! A general loop is driven by iteration rather than recursion when its body has
//! no second answer to offer (see `emit::emitter::loops`). Greedy order then
//! means running the body as far as it will go and offering each iteration
//! boundary to the continuation on the way back, longest first — so the driver
//! has to be able to name the position iteration `k` started at.
//!
//! When the body has a fixed byte width that is arithmetic: the iteration that
//! ended at `p` began at `p - width`, and nothing needs remembering. A body that
//! can match more than one width has no such rule. `(?:a|bb)+` reaches position
//! 4 as `a a a a`, `a bb a`, `bb bb` and two more besides, and which boundaries
//! lie behind it depends on the text. The driver has to record them as it goes,
//! which is what this is.
//!
//! **Why this is not fused like [`Memo`](super::Memo).** Forgetting a memoized
//! failure costs time and never correctness, so that table can run the search
//! without allocating and only pay when an explosion proves it worthwhile.
//! Forgetting a boundary loses the match outright, so a trail cannot decline to
//! record. What it can do is not reach for the heap until it has to: the first
//! [`INLINE`] boundaries live in the struct, which covers every loop short
//! enough that its depth was never the problem, and only a run past that
//! allocates. A pattern with no variable-width iterative loop never constructs
//! one at all.
//!
//! The memory is one `usize` per iteration and iterations are bounded by the
//! haystack, so a trail is O(n) against a haystack the caller is already
//! holding — which is the trade this exists to make, since the alternative is
//! O(n) *native stack*, and that aborts the process rather than growing.

use alloc::vec::Vec;

/// Boundaries held in the struct before the trail reaches for the heap.
///
/// Sized so that the loops which never had a depth problem also never allocate:
/// a run of 32 iterations is nowhere near the tens of thousands it takes to
/// overflow a stack, so anything this short is paying for the heap without
/// getting anything for it.
const INLINE: usize = 32;

/// The positions at which each of a greedy loop's iterations began.
///
/// Pushed in order as the loop extends and popped in reverse as it walks back,
/// so this is a stack and never anything else.
#[derive(Debug)]
pub struct Trail {
    inline: [usize; INLINE],
    /// How many of [`Self::inline`] are occupied; stops rising at [`INLINE`].
    filled: usize,
    /// Boundaries past the first [`INLINE`]; empty and unallocated until then.
    spill: Vec<usize>,
}

impl Default for Trail {
    fn default() -> Self {
        Self::new()
    }
}

impl Trail {
    /// An empty trail, which has not allocated.
    #[must_use]
    #[inline]
    pub const fn new() -> Self {
        Self {
            inline: [0; INLINE],
            filled: 0,
            spill: Vec::new(),
        }
    }

    /// Record that an iteration began at `pos`.
    #[inline]
    pub fn push(&mut self, pos: usize) {
        if self.filled < INLINE {
            self.inline[self.filled] = pos;
            self.filled += 1;
        } else {
            self.spill.push(pos);
        }
    }

    /// Take back the most recent boundary.
    ///
    /// Returns `None` only when the trail is empty. The loop driver never asks
    /// an empty trail — it pops exactly once per iteration it gives back, and it
    /// pushed exactly once per iteration it took — but the fallible signature is
    /// what keeps the generated code free of an `unwrap` on an invariant the
    /// generator is holding rather than the type.
    #[inline]
    pub fn pop(&mut self) -> Option<usize> {
        if let Some(pos) = self.spill.pop() {
            return Some(pos);
        }
        self.filled = self.filled.checked_sub(1)?;
        Some(self.inline[self.filled])
    }
}

#[cfg(test)]
mod tests {
    use super::{INLINE, Trail};

    #[test]
    fn a_trail_gives_boundaries_back_in_reverse() {
        let mut t = Trail::new();
        for p in 0..5 {
            t.push(p);
        }
        for p in (0..5).rev() {
            assert_eq!(t.pop(), Some(p));
        }
        assert_eq!(t.pop(), None);
    }

    #[test]
    fn an_empty_trail_yields_nothing() {
        assert_eq!(Trail::new().pop(), None);
    }

    #[test]
    fn a_trail_crosses_the_inline_boundary_in_both_directions() {
        // The seam between the array and the spill is the only place the order
        // can break, so walk a run that straddles it and check every step.
        let n = INLINE * 2 + 7;
        let mut t = Trail::new();
        for p in 0..n {
            t.push(p * 3);
        }
        for p in (0..n).rev() {
            assert_eq!(t.pop(), Some(p * 3), "at {p}");
        }
        assert_eq!(t.pop(), None);
    }

    #[test]
    fn interleaved_pushes_and_pops_stay_in_order() {
        // A walk back is not always run to completion: the continuation can
        // succeed part way, and the next start position pushes onto what is
        // left. This is that shape.
        let mut t = Trail::new();
        for p in 0..(INLINE + 5) {
            t.push(p);
        }
        for p in ((INLINE - 2)..(INLINE + 5)).rev() {
            assert_eq!(t.pop(), Some(p));
        }
        t.push(1000);
        assert_eq!(t.pop(), Some(1000));
        assert_eq!(t.pop(), Some(INLINE - 3));
    }
}
