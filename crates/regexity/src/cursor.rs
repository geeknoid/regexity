//! The forward match-enumeration core, shared by every driver that walks a
//! haystack left to right.
//!
//! Leftmost-first, non-overlapping iteration is one rule, not one rule per API.
//! It decides three things — where the next search starts, when an empty match
//! is suppressed, and when the walk cannot go on — and getting any of them
//! subtly different between the in-memory and incremental paths is a silent
//! disagreement about which matches exist. So both run [`step`].
//!
//! What genuinely differs between them is not the rule but *how much input the
//! caller has*, which is the [`Extent`] parameter. With the whole haystack in
//! hand ([`Complete`]) every match found is decided; with input still arriving
//! ([`Partial`]) it is not. `Complete` is a zero-sized type whose answer is a
//! constant, so the distinction costs the in-memory path nothing once
//! monomorphized.
//!
//! Exhaustion is deliberately *not* part of the core. Whether running out of
//! matches is permanent belongs to the driver, not to the rule: an incremental
//! window must be able to find more once more input arrives, and a counting loop
//! simply stops. Only an [`Iterator`], which may be polled after it ends, needs
//! to remember, and it does so in [`FusedCursor`]. Holding that flag in the core
//! instead made every counted match pay a load, a branch and a store — 3.8% on
//! `class/stop-1` — for a question three of the four drivers never ask.

use crate::helpers;
use crate::helpers::is_empty_match;

/// How much of the input a cursor may assume it has.
pub(crate) trait Extent {
    /// Whether a match spanning `start..end` of a `len`-byte view is decided, or
    /// could still be changed by input that has not arrived.
    fn decided(&self, start: usize, end: usize, len: usize) -> bool;
}

/// The whole haystack is present, so a match found is a match settled.
pub(crate) struct Complete;

impl Extent for Complete {
    #[inline]
    fn decided(&self, _start: usize, _end: usize, _len: usize) -> bool {
        true
    }
}

/// The view is a window onto input that is still arriving.
///
/// Both conditions are load-bearing and each alone is wrong; see
/// [`Window::scan`](crate::Window) for the patterns that prove it.
pub(crate) struct Partial {
    /// The most bytes a single match of this pattern can span.
    pub(crate) max_match: usize,
    /// Whether the caller has declared the input finished.
    pub(crate) at_end: bool,
}

impl Extent for Partial {
    #[inline]
    fn decided(&self, start: usize, end: usize, len: usize) -> bool {
        self.at_end || (end < len && start + self.max_match <= len)
    }
}

/// Where the walk has got to, in offsets local to the current view.
#[derive(Debug)]
pub(crate) struct Cursor {
    /// Offset the next search starts from.
    at: usize,
    /// End of the last reported match. An empty match here is suppressed, which
    /// is what stops `x{0,2}` over `"x"` reporting `0..1` and then `1..1`.
    last_end: Option<usize>,
    /// Whether an empty match may skip the position it ended at.
    ///
    /// True for every pattern whose reported span is the text it consumed: an
    /// empty match there means nothing was consumed, so a second attempt at the
    /// same position would find the very same empty match, and jumping straight
    /// past it saves that wasted search.
    ///
    /// False for a pattern containing `\K`, where the two come apart. `a\K`
    /// over `"aaa"` consumes an `a` and reports `1..1`; the next match starts
    /// *at* 1 and reports `2..2`, which the skip would step over. Perl and PCRE2
    /// both report all three. Suppression alone still terminates the walk — the
    /// repeated empty match at the same end is caught above — so this only ever
    /// costs one extra probe per empty match, and only for the patterns that
    /// need it.
    bump_after_empty: bool,
}

impl Default for Cursor {
    fn default() -> Self {
        Self::new(true)
    }
}

impl Cursor {
    /// A cursor at the start of the view. See
    /// [`bump_after_empty`](Self::bump_after_empty) for what the flag decides.
    pub(crate) const fn new(bump_after_empty: bool) -> Self {
        Self {
            at: 0,
            last_end: None,
            bump_after_empty,
        }
    }

    /// Rebase onto a view whose first `dropped` bytes have been discarded.
    ///
    /// `last_end` may fall before the retained bytes, leaving it at a negative
    /// offset. That is not a value to clamp: it means the suppressed position is
    /// gone and no future match can end there, which is exactly what `None` says,
    /// since it compares equal to no end.
    #[inline]
    pub(crate) fn rebase(&mut self, dropped: usize) {
        self.at = self.at.saturating_sub(dropped);
        self.last_end = self.last_end.and_then(|e| e.checked_sub(dropped));
    }

    /// The offset the next search will start from.
    #[inline]
    pub(crate) const fn at(&self) -> usize {
        self.at
    }

    /// Move the next search to `at`, used to skip input proven to hold no match
    /// start.
    #[inline]
    pub(crate) const fn seek(&mut self, at: usize) {
        self.at = at;
    }
}

/// What the enumeration rule says to do with a candidate match.
///
/// Deliberately carries no payload: the match itself never needs to move
/// through the rule, and a payload-free decision is a value the optimizer
/// threads away entirely. Carrying the item cost 3.8% on `class/stop-1`.
enum Advance {
    /// No further match is available from this view.
    Stop,
    /// This candidate is suppressed; keep looking.
    Skip,
    /// Report it.
    Report,
}

impl Cursor {
    /// Apply the enumeration rule to a candidate match and move the cursor past
    /// it. This is the single copy of that rule; [`step`] and [`walk`] differ
    /// only in what they do with the answer.
    #[inline]
    fn settle(&mut self, bytes: &[u8], utf8: bool, start: usize, end: usize, n: usize) -> Advance {
        let empty = is_empty_match(start, end);
        if empty && self.last_end == Some(end) {
            if end >= n {
                return Advance::Stop;
            }
            self.at = helpers::step_forward(bytes, end, utf8);
            return Advance::Skip;
        }
        self.last_end = Some(end);
        // An empty match at the very end leaves the cursor where it is: the next
        // probe finds it again, and the suppression above then ends the walk. A
        // non-empty match resumes at its end, which is what keeps matches
        // non-overlapping.
        if empty {
            if self.bump_after_empty && end < n {
                self.at = helpers::step_forward(bytes, end, utf8);
            } else {
                self.at = end;
            }
        } else {
            self.at = end;
        }
        Advance::Report
    }
}

/// Advance one match, or report that there is none to be had.
///
/// `probe(at)` runs the matcher from `at` and yields `(item, start, end)`.
/// `None` means the walk cannot proceed over the input currently in view;
/// whether that is permanent is the caller's to decide.
#[inline]
pub(crate) fn step<T, E: Extent>(
    bytes: &[u8],
    utf8: bool,
    cursor: &mut Cursor,
    extent: &E,
    mut probe: impl FnMut(usize) -> Option<(T, usize, usize)>,
) -> Option<T> {
    let n = bytes.len();
    loop {
        let (item, start, end) = probe(cursor.at)?;
        if !extent.decided(start, end, n) {
            return None;
        }
        match cursor.settle(bytes, utf8, start, end, n) {
            Advance::Report => return Some(item),
            Advance::Skip => continue,
            Advance::Stop => return None,
        }
    }
}

/// Walk every match this view yields, reporting each to `on_match`.
///
/// The exhaustive drivers — counting, and the incremental window — use this
/// rather than looping on [`step`] themselves. Looping on `step` makes the
/// caller re-test an `Option` that `step` has already tested, and LLVM only
/// sometimes threads that second test away: in the `memchr`-driven class scans
/// it does not, and the extra compare per match is worth 1.3% on
/// `class/stop-1`. Driving the loop here keeps it at one test per match.
#[inline]
pub(crate) fn walk<T, E: Extent>(
    bytes: &[u8],
    utf8: bool,
    cursor: &mut Cursor,
    extent: &E,
    mut probe: impl FnMut(usize) -> Option<(T, usize, usize)>,
    mut on_match: impl FnMut(T),
) {
    let n = bytes.len();
    loop {
        let Some((item, start, end)) = probe(cursor.at) else {
            return;
        };
        if !extent.decided(start, end, n) {
            return;
        }
        match cursor.settle(bytes, utf8, start, end, n) {
            Advance::Report => on_match(item),
            Advance::Skip => {}
            Advance::Stop => return,
        }
    }
}

/// A [`Cursor`] that remembers having finished, for the match iterators.
///
/// [`Iterator`] permits polling past the end, and both match iterators implement
/// [`FusedIterator`](core::iter::FusedIterator), so they must keep yielding
/// `None` cheaply. Without the latch each such poll would re-run a whole failed
/// search — one wasted scan on every `for m in re.find_iter(h)`, which always
/// polls once more than it yields.
#[derive(Debug)]
pub(crate) struct FusedCursor {
    cursor: Cursor,
    done: bool,
}

impl FusedCursor {
    /// See [`Cursor::new`].
    pub(crate) const fn new(bump_after_empty: bool) -> Self {
        Self {
            cursor: Cursor::new(bump_after_empty),
            done: false,
        }
    }

    /// Advance one match, and permanently nothing after the first `None`.
    #[inline]
    pub(crate) fn step<T>(
        &mut self,
        bytes: &[u8],
        utf8: bool,
        probe: impl FnMut(usize) -> Option<(T, usize, usize)>,
    ) -> Option<T> {
        if self.done {
            return None;
        }
        let found = step(bytes, utf8, &mut self.cursor, &Complete, probe);
        if found.is_none() {
            self.done = true;
        }
        found
    }
}

// `walk`'s undecided-extent return is exercised through `Window`, which is what
// `Partial` exists for; `step`'s is not, because every caller of `step` that
// could supply a `Partial` goes through `walk` instead. These pin the rule at
// the seam rather than through a window, so a `step` that forgot to consult the
// extent -- or consulted it after settling the cursor -- is caught here.
#[cfg(test)]
mod tests {
    use super::{Complete, Cursor, Partial, step};

    /// A probe that always reports the same match, so the only thing that can
    /// end the walk is the rule under test.
    fn fixed(start: usize, end: usize) -> impl FnMut(usize) -> Option<((), usize, usize)> {
        move |_| Some(((), start, end))
    }

    #[test]
    fn step_withholds_a_match_the_extent_has_not_decided() {
        let hay = b"abcdef";
        // `2..6` ends at the end of the view, so more input could extend it.
        // `Partial` says undecided while the caller has not declared the end.
        let undecided = Partial {
            max_match: 4,
            at_end: false,
        };
        let mut cursor = Cursor::default();
        assert_eq!(step(hay, false, &mut cursor, &undecided, fixed(2, 6)), None);
        // Withheld, not consumed: the cursor has not moved past it, so the same
        // match is still there to be reported once the input is decided.
        assert_eq!(cursor.at(), 0);

        // The same match, once the caller declares the input finished.
        let at_end = Partial {
            max_match: 4,
            at_end: true,
        };
        assert_eq!(
            step(hay, false, &mut cursor, &at_end, fixed(2, 6)),
            Some(())
        );
        assert_eq!(cursor.at(), 6);

        // And a complete view decides everything, so the same probe reports at
        // once -- the `None` above is the extent's doing and not the probe's.
        let mut cursor = Cursor::default();
        assert_eq!(
            step(hay, false, &mut cursor, &Complete, fixed(2, 6)),
            Some(())
        );
    }
}
