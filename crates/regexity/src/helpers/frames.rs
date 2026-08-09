//! The choice points a general loop with a branching body has to keep alive.
//!
//! A loop whose body has no second answer can be driven by iteration with
//! nothing but a position and a [`Trail`](super::Trail) of boundaries, because
//! giving an iteration back has only one thing to undo. A body that *branches* —
//! `(?:ab|abc)+`, where both branches can match at the same place — has more:
//! iteration `k` chose one branch, and giving `k` back means resuming it at the
//! next branch rather than abandoning it. That resumption point is the frame the
//! recursion used to hold, and holding it here instead is what stops the native
//! stack from being as deep as the haystack is long.
//!
//! Each frame is the position the iteration began at and the index of the branch
//! to try next there, which together are enough to reconstruct exactly what the
//! recursive form would have done on re-entry: the branches are tried in source
//! order, so an index names a suffix of them.
//!
//! **Why this is not fused like [`Memo`](super::Memo).** Forgetting a memoized
//! failure costs time and never correctness, so that table can decline to record.
//! Forgetting a frame loses a branch that was still owed a try, which loses
//! matches. What this can do instead is not reach for the heap until it has to,
//! which is the same bargain [`Trail`](super::Trail) makes and for the same
//! reason: a loop short enough that its depth was never a problem should not pay
//! an allocation for the loops that were.

use alloc::vec::Vec;

/// Frames held in the struct before the stack reaches for the heap.
///
/// Sized to match [`Trail`](super::Trail): a run of 32 iterations is nowhere
/// near the tens of thousands it takes to overflow a stack, so anything this
/// short would be paying for the heap without getting anything for it.
const INLINE: usize = 32;

/// Where an iteration began, and which branch to try there next.
type Frame = (usize, u32);

/// The resumption points of a branching loop body's iterations.
///
/// Pushed as the loop extends and popped as it gives iterations back, so this is
/// a stack and never anything else.
#[derive(Debug)]
pub struct Frames {
    inline: [Frame; INLINE],
    /// How many of [`Self::inline`] are occupied; stops rising at [`INLINE`].
    filled: usize,
    /// Frames past the first [`INLINE`]; empty and unallocated until then.
    spill: Vec<Frame>,
}

impl Default for Frames {
    fn default() -> Self {
        Self::new()
    }
}

impl Frames {
    /// An empty stack, which has not allocated.
    #[must_use]
    #[inline]
    pub const fn new() -> Self {
        Self {
            inline: [(0, 0); INLINE],
            filled: 0,
            spill: Vec::new(),
        }
    }

    /// Record that an iteration began at `pos` with `arm` branches still untried.
    #[inline]
    pub fn push(&mut self, pos: usize, arm: u32) {
        if self.filled < INLINE {
            self.inline[self.filled] = (pos, arm);
            self.filled += 1;
        } else {
            self.spill.push((pos, arm));
        }
    }

    /// Take back the most recent frame.
    ///
    /// Returns `None` only when the stack is empty, which is how the loop driver
    /// learns it has given back every iteration it took and has nothing left to
    /// try. The fallible signature is therefore load-bearing rather than
    /// defensive.
    #[inline]
    pub fn pop(&mut self) -> Option<Frame> {
        if let Some(frame) = self.spill.pop() {
            return Some(frame);
        }
        self.filled = self.filled.checked_sub(1)?;
        Some(self.inline[self.filled])
    }
}

#[cfg(test)]
mod tests {
    use super::{Frames, INLINE};

    #[test]
    fn frames_come_back_in_reverse() {
        let mut f = Frames::new();
        for k in 0..5u32 {
            f.push(k as usize * 2, k);
        }
        for k in (0..5u32).rev() {
            assert_eq!(f.pop(), Some((k as usize * 2, k)));
        }
        assert_eq!(f.pop(), None);
    }

    #[test]
    fn an_empty_stack_yields_nothing() {
        assert_eq!(Frames::new().pop(), None);
    }

    #[test]
    fn the_stack_crosses_the_inline_boundary_in_both_directions() {
        // The seam between the array and the spill is the only place the order
        // can break, so walk a run that straddles it and check every step.
        let n = INLINE * 2 + 7;
        let mut f = Frames::new();
        for k in 0..n {
            f.push(k * 3, k as u32 % 4);
        }
        for k in (0..n).rev() {
            assert_eq!(f.pop(), Some((k * 3, k as u32 % 4)), "at {k}");
        }
        assert_eq!(f.pop(), None);
    }

    #[test]
    fn interleaved_pushes_and_pops_stay_in_order() {
        // A walk back is not always run to completion: the continuation can
        // succeed part way, and the next extension pushes onto what is left.
        let mut f = Frames::new();
        for k in 0..(INLINE + 5) {
            f.push(k, 1);
        }
        for k in ((INLINE - 2)..(INLINE + 5)).rev() {
            assert_eq!(f.pop(), Some((k, 1)));
        }
        f.push(1000, 3);
        assert_eq!(f.pop(), Some((1000, 3)));
        assert_eq!(f.pop(), Some((INLINE - 3, 1)));
    }
}
