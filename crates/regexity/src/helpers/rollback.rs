//! The capture values a general loop has to give back when it gives an
//! iteration back.
//!
//! A loop whose body writes no capture slot can be driven by iteration with
//! nothing but a position and a [`Trail`](super::Trail) of boundaries, or by a
//! [`Frames`](super::Frames) stack when the body branches. A body that *writes*
//! — `^(?:(abc))+$`, `^((\w|-)+):` — has one more thing to undo. The recursive
//! form got that for free: the body's capture open/close rolls its slot back
//! when *its own* continuation fails, and in the recursive form that
//! continuation is the rest of the whole match. A flat driver runs the body
//! against a terminal continuation that always succeeds, so the rollback never
//! fires, and iteration `k`'s capture would still be visible after `k` had been
//! given back.
//!
//! What the driver does instead is take the slots' values before each iteration
//! runs and put them back when that iteration is handed back, which is what this
//! is: a stack of slot values, `k` of them pushed per iteration for a body that
//! writes `k` slots, popped in reverse.
//!
//! **Why this is not fused like [`Memo`](super::Memo).** Forgetting a memoized
//! failure costs time and never correctness, so that table can decline to
//! record. Forgetting a saved slot leaves a capture from an abandoned iteration
//! visible in the reported match, which is a wrong answer. What this can do
//! instead is not reach for the heap until it has to, which is the bargain
//! [`Trail`](super::Trail) and [`Frames`](super::Frames) both make and for the
//! same reason: a loop short enough that its depth was never a problem should
//! not pay an allocation for the loops that were.

use alloc::vec::Vec;

/// Slot values held in the struct before the stack reaches for the heap.
///
/// Counted in *values* rather than in iterations, because how many values an
/// iteration saves is the body's business: a one-group body gets 32 iterations
/// inline and a four-group body gets eight. Either way the run has to be far
/// longer than anything that was ever a depth problem before a value reaches
/// the heap.
const INLINE: usize = 32;

/// One capture slot's value: the span it held, or nothing when the group had
/// not participated.
type Slot = Option<(usize, usize)>;

/// The capture slot values each of a loop's iterations found in place.
///
/// Pushed in order as the loop extends and popped in reverse as it gives
/// iterations back, so this is a stack and never anything else.
#[derive(Debug)]
pub struct Rollback {
    inline: [Slot; INLINE],
    /// How many of [`Self::inline`] are occupied; stops rising at [`INLINE`].
    filled: usize,
    /// Values past the first [`INLINE`]; empty and unallocated until then.
    spill: Vec<Slot>,
}

impl Default for Rollback {
    fn default() -> Self {
        Self::new()
    }
}

impl Rollback {
    /// An empty stack, which has not allocated.
    #[must_use]
    #[inline]
    pub const fn new() -> Self {
        Self {
            inline: [None; INLINE],
            filled: 0,
            spill: Vec::new(),
        }
    }

    /// Record the value a capture slot held before the current iteration ran.
    #[inline]
    pub fn push(&mut self, slot: Slot) {
        if self.filled < INLINE {
            self.inline[self.filled] = slot;
            self.filled += 1;
        } else {
            self.spill.push(slot);
        }
    }

    /// Take back the most recently saved value.
    ///
    /// Returns `None` only when the stack is empty. The driver never asks an
    /// empty one — it saves exactly as many values per iteration as it restores
    /// — but the fallible signature is what keeps the generated code free of an
    /// `unwrap` on an invariant the generator holds rather than the type.
    #[inline]
    pub fn pop(&mut self) -> Option<Slot> {
        if let Some(slot) = self.spill.pop() {
            return Some(slot);
        }
        self.filled = self.filled.checked_sub(1)?;
        Some(self.inline[self.filled])
    }
}

#[cfg(test)]
mod tests {
    use super::{INLINE, Rollback};

    #[test]
    fn values_come_back_in_reverse() {
        let mut r = Rollback::new();
        for k in 0..5usize {
            r.push(Some((k, k * 2)));
        }
        for k in (0..5usize).rev() {
            assert_eq!(r.pop(), Some(Some((k, k * 2))));
        }
        assert_eq!(r.pop(), None);
    }

    #[test]
    fn an_empty_stack_yields_nothing() {
        assert_eq!(Rollback::new().pop(), None);
    }

    #[test]
    fn a_non_participating_slot_round_trips_as_itself() {
        // `None` is a value a slot really holds, not an absence of one, so it
        // has to come back as `Some(None)` and not be confused with the empty
        // stack's answer.
        let mut r = Rollback::new();
        r.push(None);
        assert_eq!(r.pop(), Some(None));
        assert_eq!(r.pop(), None);
    }

    #[test]
    fn the_stack_crosses_the_inline_boundary_in_both_directions() {
        // The seam between the array and the spill is the only place the order
        // can break, so walk a run that straddles it and check every step.
        let n = INLINE * 2 + 7;
        let mut r = Rollback::new();
        for k in 0..n {
            r.push((k % 3 != 0).then_some((k, k + 1)));
        }
        for k in (0..n).rev() {
            assert_eq!(r.pop(), Some((k % 3 != 0).then_some((k, k + 1))), "at {k}");
        }
        assert_eq!(r.pop(), None);
    }

    #[test]
    fn interleaved_pushes_and_pops_stay_in_order() {
        // A walk back is not always run to completion: the continuation can
        // succeed part way, and the next extension pushes onto what is left.
        let mut r = Rollback::new();
        for k in 0..(INLINE + 5) {
            r.push(Some((k, k)));
        }
        for k in ((INLINE - 2)..(INLINE + 5)).rev() {
            assert_eq!(r.pop(), Some(Some((k, k))));
        }
        r.push(Some((1000, 1000)));
        assert_eq!(r.pop(), Some(Some((1000, 1000))));
        assert_eq!(r.pop(), Some(Some((INLINE - 3, INLINE - 3))));
    }
}
