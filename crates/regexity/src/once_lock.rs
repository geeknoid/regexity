//! A `no_std` stand-in for `std::sync::OnceLock`.
//!
//! Under `std` this module is compiled by the test build only (see `lib.rs`),
//! where nothing re-exports it -- but the items stay `pub` because the `no_std`
//! build does.
#![cfg_attr(
    feature = "std",
    expect(
        unreachable_pub,
        reason = "re-exported from lib.rs only in the no_std build"
    )
)]

use alloc::boxed::Box;
use once_cell::race::OnceBox;

/// A minimal `no_std` stand-in for `std::sync::OnceLock` with the methods the
/// generated code uses.
///
/// # The value is boxed, and that is not free
///
/// `std::sync::OnceLock<T>` stores `T` inline; [`OnceBox<T>`] stores a pointer to
/// it, so every generated access to a prefilter, literal set or range scanner pays
/// a second dereference that the `std` build does not.
///
/// This was measured rather than assumed. Building the whole runtime icount suite
/// with this shim selected under `std`, so that the only difference is the
/// indirection, regresses **34 of 106 cases by more than 1%**: `run/min-4` +15.9%,
/// `prefilter/none-hit` and `loop/bounded-small` +14.2%, `bytes/non-ascii-literal-hit`
/// +7.9%, `loop/bounded-large` +7.3%, `class/scattered-32` +5.5%, and the whole `io`
/// family around +1.8%. Adding `#[inline]` to `get_or_init` changed none of them, so
/// it is the pointer chase and not a missed inlining decision.
///
/// It is accepted anyway. Inline storage for a lock-free cell needs an
/// `UnsafeCell<MaybeUninit<T>>` behind an atomic state word, and this crate is
/// `#![deny(unsafe_code)]` everywhere outside one isolated SIMD module -- a property
/// it advertises. Trading that for a `no_std`-only speedup is a bad bargain, and the
/// alternatives are worse: `once_cell`'s inline `sync::OnceCell` needs a
/// `critical-section` implementation supplied by the downstream binary, which can
/// deadlock in an interrupt handler.
///
/// If a `no_std` user ever needs this back, the way to get it is **not** unsafe code
/// here but hoisting in the emitter: `next_start` already lifts its `OnceLock` probe
/// out of the candidate loop into a once-per-search `prep` block, and the cases that
/// regress worst above are the ones whose scanner accessor is still called per
/// iteration.
#[derive(Default)]
#[cfg_attr(
    not(feature = "std"),
    expect(
        missing_debug_implementations,
        reason = "internal no_std shim around OnceBox, which is not Debug"
    )
)]
pub struct OnceLock<T>(OnceBox<T>);

impl<T> OnceLock<T> {
    /// Creates a new, empty cell.
    #[must_use]
    pub const fn new() -> Self {
        Self(OnceBox::new())
    }

    /// Returns the contained value, initializing it with `f` on first access.
    ///
    /// # `f` may run more than once
    ///
    /// This is a **weaker guarantee than [`std::sync::OnceLock::get_or_init`]**,
    /// which runs the initializer exactly once and blocks every other caller
    /// until it returns. This shim wraps [`OnceBox`], whose `race` family lets
    /// several threads run `f` concurrently on a cold-start race, keeps the first
    /// result to be installed, and drops the rest.
    ///
    /// **Every caller must therefore pass a pure `f`**: one whose only effect is
    /// its return value, and whose discarded results are safe to drop. Under that
    /// rule a race costs a prefilter built twice and thrown away once, never a
    /// wrong answer. An initializer that registers something, counts something,
    /// or mutates anything reachable would be a real defect here and sound under
    /// `std`, so it would not be caught by a build that selects the other
    /// implementation.
    pub fn get_or_init<F: FnOnce() -> T>(&self, f: F) -> &T {
        self.0.get_or_init(|| Box::new(f()))
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Barrier};
    use std::thread;

    use super::OnceLock;

    /// The guarantee this shim *does* make, under the race it is built to
    /// tolerate: whatever happens to `f`, every caller ends up looking at one
    /// value at one address.
    ///
    /// The initializer here is deliberately impure -- it counts its own runs and
    /// returns a distinct value each time -- because that is the only way to
    /// observe which of the two contracts is in force. Production initializers
    /// must not be, which is the whole point of the doc above and of
    /// `regexity_macros_impl/tests/once_purity.rs`.
    #[test]
    fn threads_racing_the_first_use_all_see_one_value() {
        const THREADS: usize = 8;

        for _ in 0..64 {
            let cell = Arc::new(OnceLock::<usize>::new());
            let barrier = Arc::new(Barrier::new(THREADS));
            let runs = Arc::new(AtomicUsize::new(0));

            #[expect(
                clippy::needless_collect,
                reason = "every thread must be spawned before any is joined, or \
                          there is no race to observe"
            )]
            let handles: Vec<_> = (0..THREADS)
                .map(|_| {
                    let cell = Arc::clone(&cell);
                    let barrier = Arc::clone(&barrier);
                    let runs = Arc::clone(&runs);
                    thread::spawn(move || {
                        // Line every thread up on the cold cell, so the race the
                        // shim tolerates is the one actually exercised.
                        barrier.wait();
                        let got = cell.get_or_init(|| runs.fetch_add(1, Ordering::SeqCst) + 1);
                        (core::ptr::from_ref(got) as usize, *got)
                    })
                })
                .collect();

            let seen: Vec<(usize, usize)> = handles
                .into_iter()
                .map(|h| h.join().expect("no thread may panic"))
                .collect();

            let first = seen[0];
            assert!(
                seen.iter().all(|&s| s == first),
                "every caller must observe one value at one address, saw {seen:?}"
            );
            // `f` may run more than once -- that is the documented weakening --
            // but the value that wins must be one that `f` actually produced,
            // not a default or a fresh allocation per caller.
            let total = runs.load(Ordering::SeqCst);
            assert!(
                (1..=total).contains(&first.1),
                "the installed value {} is not one f produced (f ran {total} times)",
                first.1
            );
        }
    }

    /// The property `.cargo/mutants.toml` says no test can reach: that the cell
    /// *caches*. Replacing `get_or_init` with a fresh `Box::leak` every call --
    /// the mutant it excludes -- still answers correctly everywhere in the
    /// runtime, because correctness never depends on the cell being shared, only
    /// performance does. This is what notices.
    #[test]
    fn the_value_is_built_once_and_then_reused() {
        let cell = OnceLock::<usize>::new();
        let runs = AtomicUsize::new(0);
        let mut init = || {
            runs.fetch_add(1, Ordering::SeqCst);
            7
        };

        let first = core::ptr::from_ref(cell.get_or_init(&mut init));
        for _ in 0..100 {
            let again = cell.get_or_init(&mut init);
            assert_eq!(*again, 7);
            assert!(
                core::ptr::eq(core::ptr::from_ref(again), first),
                "a cached cell must hand back the same allocation, not a fresh one"
            );
        }
        assert_eq!(
            runs.load(Ordering::SeqCst),
            1,
            "uncontended, the initializer must run exactly once"
        );
    }

    /// A cell created by `Default` behaves as one created by `new`. Both are used:
    /// generated code declares statics with `new`, and the derive exists for
    /// composition.
    #[test]
    fn a_defaulted_cell_starts_empty() {
        let cell = OnceLock::<usize>::default();
        assert_eq!(*cell.get_or_init(|| 3), 3);
        assert_eq!(*cell.get_or_init(|| 4), 3, "the first value wins");
    }
}
