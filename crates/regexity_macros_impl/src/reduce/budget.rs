//! The optimizer's work allowance.

/// How much work `reduce` may do before it stops optimizing.
///
/// The unit is "one node inspected", so the ceiling is a bound on total node
/// visits across every pass, not a wall-clock timeout -- compile times must be
/// reproducible, and a time-based cap would make generated code depend on how
/// loaded the build machine was.
///
/// A budget is needed because the passes are not linear. The auto-atomicity
/// pass is the worst: for a concatenation of `k` children it examines, for each
/// child, every node that executes after it, which is O(k²). Measured on a
/// concatenation of `k` loops, `reduce` scales at roughly O(k^1.7) -- 16k loops
/// cost ~107 ms, and the trend is toward quadratic. Nothing in the pipeline
/// stopped that from becoming minutes on a pathological pattern, and it would
/// have been spent inside the user's `rustc`.
///
/// The value is set well above any realistic pattern: the entire hand-written
/// corpus, the parity corpus and the generated fuzz pools all reduce inside a
/// small fraction of it, so in practice this only ever fires on input that was
/// going to be a problem anyway.
pub(super) const MAX_REDUCE_WORK: u32 = 2_000_000;

/// Maximum native-stack depth used by recursive reducer passes.
///
/// The parser enforces the same ceiling before a tree reaches reduction, but
/// reductions can re-enter newly formed nodes. Keeping an independent guard at
/// this boundary makes that invariant explicit and remains effective with
/// `panic=abort`.
pub(super) const MAX_REDUCE_DEPTH: u32 = 128;

/// The optimizer's remaining work allowance.
///
/// Exhaustion is not an error. Every pass here is individually
/// semantics-preserving, so stopping between any two of them leaves a correct
/// tree that is merely less optimized -- the matcher still matches, it just
/// backtracks more. That is the right failure mode for a build-time optimizer:
/// a pathological pattern should cost the user some run-time speed, not an
/// unbounded build.
///
/// That claim is not merely argued: building the whole workspace with
/// `MAX_REDUCE_WORK` set to 1, so that `reduce` performs no rewrite at all,
/// leaves every behavioral test in `regexity` passing -- all 294 of them,
/// including the parity corpus. The only failures are the shape assertions in
/// this file and in `parser_tests`, which exist precisely to assert that an
/// optimization *did* happen.
pub(super) struct Budget {
    pub(super) remaining: u32,
    pub(super) depth: u32,
    /// Removing a dead branch must not delete a callable capture definition.
    pub(super) allow_anchor_contradictions: bool,
}

impl Budget {
    pub(super) fn new() -> Self {
        Self {
            remaining: MAX_REDUCE_WORK,
            depth: 0,
            allow_anchor_contradictions: true,
        }
    }

    #[cfg(test)]
    pub(super) const fn with_remaining(remaining: u32) -> Self {
        Self {
            remaining,
            depth: 0,
            allow_anchor_contradictions: true,
        }
    }

    /// Enter one recursive reducer frame, or decline the optimization when the
    /// explicit stack-depth budget is exhausted.
    pub(super) fn enter(&mut self) -> bool {
        if self.depth >= MAX_REDUCE_DEPTH {
            return false;
        }
        self.depth += 1;
        true
    }

    /// Leave a reducer frame previously admitted by [`Self::enter`].
    pub(super) fn leave(&mut self) {
        self.depth -= 1;
    }

    /// Charge `units` of work, reporting whether the caller may proceed.
    ///
    /// Saturating rather than checked: once spent the budget stays spent, and
    /// every later `spend` returns `false`, so exhaustion is sticky and the
    /// remaining passes wind down instead of resuming on a cheaper subtree.
    pub(super) fn spend(&mut self, units: u32) -> bool {
        self.remaining = self.remaining.saturating_sub(units);
        self.remaining > 0
    }
}
