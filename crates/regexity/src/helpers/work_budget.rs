use core::cell::Cell;

/// Maximum generated CPS function entries allowed in one non-regular search.
pub const CPS_STEP_LIMIT: usize = 1_000_000;

/// Maximum recursive subroutine-call depth allowed in one non-regular search.
pub const CPS_FRAME_LIMIT: usize = 128;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Exhausted {
    Steps,
    Frames,
}

/// Shared execution budget for a generated non-regular CPS search.
#[derive(Debug)]
pub struct WorkBudget {
    steps: Cell<usize>,
    exhausted: Cell<Option<Exhausted>>,
}

impl WorkBudget {
    /// A fresh per-search budget.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            steps: Cell::new(CPS_STEP_LIMIT),
            exhausted: Cell::new(None),
        }
    }

    /// Charge one generated CPS function entry.
    #[inline]
    pub fn step(&self) -> bool {
        let remaining = self.steps.get();
        if remaining == 0 {
            self.exhausted.set(Some(Exhausted::Steps));
            false
        } else {
            self.steps.set(remaining - 1);
            true
        }
    }

    /// Record that the recursive frame ceiling was reached.
    #[inline]
    pub fn exhaust_frames(&self) {
        self.exhausted.set(Some(Exhausted::Frames));
    }

    /// Panic if matching stopped because a hard CPS limit was reached.
    #[inline]
    pub fn assert_complete(&self) {
        match self.exhausted.get() {
            None => {}
            Some(Exhausted::Steps) => panic!(
                "regexity non-regular match exceeded the {CPS_STEP_LIMIT}-step execution limit"
            ),
            Some(Exhausted::Frames) => panic!(
                "regexity non-regular match exceeded the {CPS_FRAME_LIMIT}-frame recursion limit"
            ),
        }
    }
}

impl Default for WorkBudget {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::{CPS_STEP_LIMIT, WorkBudget};

    #[test]
    fn the_step_limit_is_exact() {
        let budget = WorkBudget::new();
        for _ in 0..CPS_STEP_LIMIT {
            assert!(budget.step());
        }
        assert!(!budget.step());
    }

    #[test]
    #[should_panic(expected = "frame recursion limit")]
    fn frame_exhaustion_is_explicit() {
        let budget = WorkBudget::new();
        budget.exhaust_frames();
        budget.assert_complete();
    }
}
