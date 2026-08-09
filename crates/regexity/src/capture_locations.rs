//! [`CaptureLocations`]: a reusable capture-span buffer.

use crate::groups::Groups;

/// A reusable buffer of capture-group spans.
///
/// Filled by [`Regex::captures_read`](crate::Regex::captures_read) /
/// [`Regex::captures_read_at`](crate::Regex::captures_read_at) to amortize the
/// capture allocation across many searches. Mirrors `regex::CaptureLocations`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CaptureLocations {
    slots: Groups,
    participating: usize,
}

impl CaptureLocations {
    /// A buffer sized for a matcher with `ngroups` capture slots (including group 0).
    pub(crate) fn new(ngroups: usize) -> Self {
        Self {
            slots: Groups::with_capacity(ngroups),
            participating: 0,
        }
    }

    /// Refill in place from a fixed-size capture array: group 0 is `(s, e)`,
    /// followed by each participating capture slot (normalized so `start <= end`).
    /// Called by generated `captures_read_at`.
    #[inline]
    pub(crate) fn fill_slice(
        &mut self,
        s: usize,
        e: usize,
        caps: &[Option<(usize, usize)>],
        ngroups: usize,
    ) {
        self.participating = self
            .slots
            .refill_from_cap_slice(Some((s, e)), caps, ngroups);
    }

    #[cfg(test)]
    pub(crate) fn fill(
        &mut self,
        s: usize,
        e: usize,
        slots: impl Iterator<Item = Option<(usize, usize)>>,
    ) {
        let mut participating = 1;
        self.slots.refill(
            Some((s, e)),
            slots.inspect(|slot| participating += usize::from(slot.is_some())),
        );
        self.participating = participating;
    }

    /// The `(start, end)` byte span of capture group `i`, if it participated.
    #[must_use]
    pub fn get(&self, i: usize) -> Option<(usize, usize)> {
        self.slots.get(i)
    }

    /// Number of capture groups that participated in the last successful read,
    /// including the whole-match group.
    #[inline]
    #[must_use]
    pub fn participating_len(&self) -> usize {
        self.participating
    }

    /// The number of capture-group slots (including group 0).
    #[must_use]
    pub fn len(&self) -> usize {
        self.slots.len()
    }

    /// Whether there are no group slots (never true after a successful read).
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.slots.len() == 0
    }
}
