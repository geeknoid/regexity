use core::cell::Cell;

/// Initial generated CPS function entries allowed in one non-regular search attempt.
pub const CPS_STEP_LIMIT: usize = 1_000_000;

/// Maximum per-attempt CPS function entries before `WorkBudget::run_to_completion`
/// stops retrying and returns the bounded attempt's result.
pub const CPS_MAX_STEP_LIMIT: usize = 64 * CPS_STEP_LIMIT;

/// Maximum nested PCRE subroutine recursion depth allowed on the heap trampoline.
pub const CPS_MAX_SUBROUTINE_DEPTH: usize = 16_384;

/// Maximum live frame count allowed on a generated `run_cps` trampoline stack.
pub const CPS_MAX_TRAMPOLINE_FRAMES: usize = 65_536;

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

    /// Run a generated search with geometrically increasing per-attempt limits
    /// up to [`CPS_MAX_STEP_LIMIT`].
    ///
    /// An exhausted attempt below the ceiling is discarded and retried from
    /// clean state with a doubled step limit. Once an attempt at
    /// [`CPS_MAX_STEP_LIMIT`] still exhausts its budget, retrying stops and
    /// that bounded attempt's result is returned rather than spinning without
    /// bound on adversarial haystacks.
    #[inline]
    pub fn run_to_completion<T>(search: impl FnMut(&Self) -> T) -> T {
        Self::run_with_limits(CPS_STEP_LIMIT, CPS_MAX_STEP_LIMIT, search)
    }

    #[inline]
    fn run_with_limits<T>(
        initial_steps: usize,
        max_steps: usize,
        mut search: impl FnMut(&Self) -> T,
    ) -> T {
        let mut steps = initial_steps.min(max_steps);
        loop {
            let budget = Self::with_limit(steps);
            let result = search(&budget);
            match budget.exhausted.get() {
                None => return result,
                Some(Exhausted::Steps) if steps >= max_steps => return result,
                Some(Exhausted::Steps) => steps = steps.saturating_mul(2).min(max_steps),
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

    #[test]
    fn retries_stop_at_the_configured_step_ceiling() {
        let mut attempts = 0;
        let result: Option<usize> = WorkBudget::run_with_limits(4, 16, |budget| {
            attempts += 1;
            while budget.step() {}
            None
        });
        assert_eq!(result, None);
        // Attempts use limits 4, 8, 16 and stop once 16 is exhausted.
        assert_eq!(attempts, 3);
    }
}
