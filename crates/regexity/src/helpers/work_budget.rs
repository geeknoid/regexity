use core::cell::Cell;

/// Maximum generated CPS function entries allowed in one non-regular search.
pub const CPS_STEP_LIMIT: usize = 1_000_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Exhausted {
    Steps,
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

    const fn with_limit(steps: usize) -> Self {
        Self {
            steps: Cell::new(steps),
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

    /// Run a generated search to completion with geometrically increasing
    /// per-attempt limits.
    ///
    /// An exhausted attempt has no answer: its apparent failure is discarded
    /// and the complete search is retried from clean state. Ordinary searches
    /// still pay only the fixed initial budget, while hard inputs remain
    /// answer-preserving instead of turning an internal work limit into a
    /// public panic or false negative.
    #[inline]
    pub fn run_to_completion<T>(mut search: impl FnMut(&Self) -> T) -> T {
        let mut steps = CPS_STEP_LIMIT;
        loop {
            let budget = Self::with_limit(steps);
            let result = search(&budget);
            match budget.exhausted.get() {
                None => return result,
                Some(Exhausted::Steps) => steps = steps.saturating_mul(2),
            }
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
    fn exhausted_attempts_are_retried_to_completion() {
        let mut attempts = 0;
        let result = WorkBudget::run_to_completion(|budget| {
            attempts += 1;
            for _ in 0..=CPS_STEP_LIMIT {
                if !budget.step() {
                    return None;
                }
            }
            Some(42)
        });
        assert_eq!(result, Some(42));
        assert_eq!(attempts, 2);
    }
}
