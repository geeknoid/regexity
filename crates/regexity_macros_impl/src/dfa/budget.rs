//! A deterministic ceiling on the work one DFA compilation may do.
//!
//! # Why a counter rather than a size cap
//!
//! Determinization already has two size caps -- `MAX_DFA_STATES` on the states
//! it may create and `MAX_TABLE_BYTES` on the table it may emit -- and neither
//! bounds the *time* spent reaching them. A DFA state is an ordered set of NFA
//! states, and every row of the table costs one epsilon closure per byte class,
//! each proportional to how many NFA states that set holds. So the cost is
//! states x classes x set size, and only the first factor is capped: a pattern
//! whose sets hold thousands of NFA states pays thousands of times more per row
//! than one whose sets hold three, and both are "16,384 states" to the cap.
//!
//! That is exactly the shape a bounded repeat produces. `.{0,200}` expands to
//! two hundred copies of a wildcard, an unanchored search keeps a live position
//! in every copy at once, and the sets grow with the repeat while the state
//! count grows with the powerset. Such a pattern would spend minutes proving it
//! does not fit before falling back to the matcher it was always going to get.
//!
//! # Why not a timeout
//!
//! A wall-clock limit makes the compiler's *output* depend on the machine it ran
//! on: the same pattern would take the table on a fast host and the backtracker
//! on a loaded one, so a build would not be reproducible and a test could not
//! pin the decision. Counting work units instead makes the decline a pure
//! function of the pattern, which is what lets the tests assert it.

/// Work units one call to [`super::compile`] may spend before it gives up.
///
/// A unit is one NFA state reached by a closure walk, or one member of a state
/// set hashed into the interning table -- the two terms the loops actually
/// spend their time in, so the count tracks the cost rather than approximating
/// it.
///
/// Rebar's `03-date/unicode` needs 318,583,179 units for 990 folded Unicode
/// branches and 4,140,864 table entries. Known timeout shapes start at 597
/// million units. The 400-million ceiling leaves headroom for the accepted
/// pattern while declining those shapes.
///
/// A generous ceiling costs build time. A strict ceiling can select a slower
/// matcher for every later execution, so the margin favors accepted patterns.
pub(super) const MAX_DFA_WORK: u64 = 400_000_000;

/// A running total of determinization work, and the ceiling it must stay under.
///
/// One budget spans a whole [`super::compile`], so the forward and reverse
/// passes share it and the *pair* is bounded rather than each half separately.
#[derive(Clone, Debug)]
pub(super) struct Budget {
    spent: u64,
    limit: u64,
}

impl Budget {
    /// A budget with the production ceiling.
    pub(super) const fn new() -> Self {
        Self::with_limit(MAX_DFA_WORK)
    }

    /// A budget with an arbitrary ceiling, for the tests that pin the mechanism
    /// rather than the number.
    pub(super) const fn with_limit(limit: u64) -> Self {
        Self { spent: 0, limit }
    }

    /// Charge `units` of work, reporting whether the budget still holds.
    ///
    /// Saturating rather than wrapping: an overflowing counter that wrapped to
    /// zero would turn the ceiling off precisely for the pattern that needed it.
    pub(super) fn charge(&mut self, units: u64) -> bool {
        self.spent = self.spent.saturating_add(units);
        self.spent <= self.limit
    }

    /// Has the ceiling been passed?
    pub(super) const fn exhausted(&self) -> bool {
        self.spent > self.limit
    }

    /// How much has been spent so far.
    ///
    /// Only the tests read this, and they read it because a work count is the
    /// one thing about a compile-time cost that is the same on every machine.
    #[cfg(test)]
    pub(super) const fn spent(&self) -> u64 {
        self.spent
    }
}
