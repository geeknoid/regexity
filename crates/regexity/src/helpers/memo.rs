//! Failure memoization, the guard that keeps an ambiguous pattern polynomial.
//!
//! A generated matcher is a chain of functions, each one matching at `pos` and
//! tail-calling its statically known continuation. So a function returning
//! `None` means "the whole remaining pattern fails here", which — for a pattern
//! with no backreferences — depends on nothing but the function and `pos`.
//! Recording those failures turns the repeated re-exploration that makes
//! backtracking exponential into a bit test.
//!
//! The emitter picks the memo points (see `emit::emitter`), so the table is a
//! dense `points x (haystack_len + 1)` bitmap. Only patterns the emitter judges
//! ambiguous carry one at all; everything else is compiled exactly as before and
//! never allocates.

use alloc::{vec, vec::Vec};

/// How many memo-point failures a search may take before it pays for a table.
///
/// The overwhelming majority of searches — every one over a haystack that is not
/// adversarial — finish in far fewer steps than this, so they never allocate and
/// pay only for a decrement. Blowing the fuse is what an actual backtracking
/// explosion looks like, and it is only then worth the memory.
const FUSE: u32 = 10_000;

/// The set of `(memo point, position)` pairs already known to fail.
///
/// Constructed once per search and shared across every start position the scan
/// tries. That sharing is what makes an unanchored search over an ambiguous
/// pattern polynomial rather than repeating the whole search at each start: a
/// suffix that failed at a position stays failed no matter which start led
/// there, because a memoized function's result is a pure function of its
/// position.
///
/// The table is allocated lazily. Recording nothing is always sound — forgetting
/// a failure costs time, never correctness — so the search runs table-free until
/// it has failed [`FUSE`] times, and only an explosion ever pays for the memory.
/// The work done before the fuse blows is bounded by [`FUSE`], so the guarantee
/// survives: total work stays polynomial.
#[derive(Debug)]
pub struct Memo {
    bits: Vec<u64>,
    /// `u64`s per memo point; zero until the table is allocated.
    stride: usize,
    points: usize,
    /// Haystack length; positions run `0..=len`.
    len: usize,
    /// Failures left before the table is allocated; `None` for a table that is
    /// never allowed to allocate.
    fuse: Option<u32>,
}

impl Memo {
    /// A table for `points` memo points over a haystack of `len` bytes.
    #[must_use]
    pub fn new(points: usize, len: usize) -> Self {
        Self {
            bits: Vec::new(),
            stride: 0,
            points,
            len,
            fuse: Some(FUSE),
        }
    }

    /// A table that records nothing, for matcher chains reached from a prefilter.
    ///
    /// Those run inside `next_start`, once per candidate position, so giving them
    /// a real table would allocate per candidate to memoize a search that is
    /// about to be thrown away.
    #[must_use]
    pub fn disabled() -> Self {
        Self {
            bits: Vec::new(),
            stride: 0,
            points: 0,
            len: 0,
            fuse: None,
        }
    }

    /// Allocate the bitmap, once the fuse says the search is worth it.
    #[cold]
    fn allocate(&mut self) {
        // Positions run from 0 to `len` inclusive: a match can end past the last
        // byte, and that end position fails just as reproducibly as any other.
        self.stride = (self.len + 1).div_ceil(64);
        self.bits = vec![0; self.stride * self.points];
    }

    /// Whether `point` is already known to fail at `pos`.
    #[inline]
    #[must_use]
    pub fn failed(&self, point: usize, pos: usize) -> bool {
        match self.bits.get(point * self.stride + pos / 64) {
            Some(w) => w >> (pos % 64) & 1 != 0,
            // Disabled table: nothing is ever known to have failed.
            None => false,
        }
    }

    /// Record that `point` fails at `pos`.
    #[inline]
    pub fn mark(&mut self, point: usize, pos: usize) {
        if self.stride == 0 {
            match self.fuse {
                Some(0) | None => return,
                Some(ref mut n) => {
                    *n -= 1;
                    if *n > 0 {
                        return;
                    }
                    self.allocate();
                }
            }
        }
        if let Some(w) = self.bits.get_mut(point * self.stride + pos / 64) {
            *w |= 1 << (pos % 64);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{FUSE, Memo};

    /// A table that has already blown its fuse, so `mark` records immediately.
    fn primed(points: usize, len: usize) -> Memo {
        let mut m = Memo::new(points, len);
        // Marking a point that does not exist cannot record anything, so this
        // burns the fuse without seeding any state the assertions could mistake
        // for a real entry.
        for _ in 0..FUSE {
            m.mark(points, len);
        }
        m
    }

    #[test]
    fn nothing_is_recorded_until_the_fuse_blows() {
        let mut m = Memo::new(1, 8);
        for _ in 0..FUSE - 1 {
            m.mark(0, 3);
            assert!(!m.failed(0, 3), "recorded before the fuse blew");
        }
        // The failure that blows the fuse is itself recorded.
        m.mark(0, 3);
        assert!(m.failed(0, 3));
    }

    /// The point of the fuse is not that recording is deferred but that the
    /// *memory* is: the doc promises an ordinary search "never allocates and
    /// pays only for a decrement". `failed` cannot see the difference between a
    /// table that is empty and one that was never allocated, so this reaches for
    /// the field.
    #[test]
    fn no_memory_is_allocated_until_the_fuse_blows() {
        let mut m = Memo::new(4, 4096);
        for _ in 0..FUSE - 1 {
            m.mark(0, 3);
            assert!(
                m.bits.is_empty(),
                "the table allocated before the fuse blew, so every ordinary \
                 search now pays for memory it will not use"
            );
        }
        m.mark(0, 3);
        assert!(
            !m.bits.is_empty(),
            "the fuse blew but no table was allocated, so an exploding search \
             memoizes nothing and the polynomial bound is gone"
        );
        // Sized for every point across every position, end position included.
        assert_eq!(m.bits.len(), (4096_usize + 1).div_ceil(64) * 4);
    }

    /// A disabled table is not a fuse set to a large number: it must never
    /// allocate however hard it is pushed, because it is constructed once per
    /// candidate position inside `next_start`.
    #[test]
    fn a_disabled_table_never_allocates() {
        let mut m = Memo::disabled();
        for _ in 0..=FUSE * 2 {
            m.mark(0, 0);
            assert!(m.bits.is_empty());
        }
    }

    #[test]
    fn marked_pairs_read_back_and_others_do_not() {
        let mut m = primed(3, 130);
        assert!(!m.failed(1, 65));
        m.mark(1, 65);
        assert!(m.failed(1, 65));

        // Neighbours in both dimensions stay clear, so the index arithmetic is
        // not aliasing distinct points onto the same bit.
        assert!(!m.failed(1, 64));
        assert!(!m.failed(1, 66));
        assert!(!m.failed(0, 65));
        assert!(!m.failed(2, 65));
    }

    #[test]
    fn the_end_position_is_addressable() {
        let mut m = primed(1, 64);
        m.mark(0, 64);
        assert!(m.failed(0, 64));
    }

    #[test]
    fn every_pair_is_independently_addressable() {
        let points = 4;
        let len = 70;
        for p in 0..points {
            for pos in 0..=len {
                let mut m = primed(points, len);
                m.mark(p, pos);
                for q in 0..points {
                    for other in 0..=len {
                        assert_eq!(
                            m.failed(q, other),
                            q == p && other == pos,
                            "point {p} pos {pos} leaked into point {q} pos {other}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn a_disabled_table_never_records_however_hard_it_is_pushed() {
        let mut m = Memo::disabled();
        for _ in 0..=FUSE {
            m.mark(0, 0);
        }
        assert!(!m.failed(0, 0));
    }
}
