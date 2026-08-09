//! A failing allocator, and the failure it injects.
//!
//! `regexity` is `no_std` + `alloc` by default, and the surfaces that do
//! allocate -- `replace_all`, `Captures` beyond eight groups, the prefilters'
//! automata -- had no way to be run against an allocator that says no. Nothing
//! in the workspace could distinguish "handles allocation failure" from "has
//! never met one", which is the state in which an `unwrap` on an allocating path
//! looks exactly like a correct program.
//!
//! Rust's default response to a failed allocation is `handle_alloc_error`:
//! print, then abort. That is not catchable, so it cannot be observed from
//! inside the process that suffers it -- which is why there was no seam here and
//! not, as it looked, an oversight. The observation therefore happens in a child
//! process: this binary re-executes *itself* with the budget armed from the
//! environment, and the parent reads the child's death.
//!
//! Two things make that a test rather than a ritual. The budget is measured
//! first, from the same workload in the same binary, so the failure is injected
//! at a named allocation rather than "eventually"; and the child is checked for
//! the *allocation* abort specifically, so a workload that died of something
//! else does not read as a pass.
#![cfg(unix)]
#![allow(
    missing_docs,
    reason = "test code: every item here is documented where it earns it"
)]

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::os::unix::process::ExitStatusExt as _;
use std::process::Command;

use core::ptr;
use regexity::{Regex, regex};
use std::env;

/// The environment variable that arms the child, naming the 1-based index of the
/// allocation to fail.
const ARM: &str = "REGEXITY_ALLOC_FAIL_AT";

/// The test the child is told to run. Named once so the string cannot drift out
/// of step with the function below and turn every child into a silent no-op.
const CHILD_TEST: &str = "the_workload_under_an_armed_allocator";

thread_local! {
    /// Allocations this thread may still make before one fails, or `usize::MAX`
    /// for "unlimited", which is the state every thread starts in.
    ///
    /// Thread-local rather than global for the same reason `allocation.rs`'s
    /// counter is: `cargo test` runs tests concurrently, and a global budget
    /// would be spent by whichever unrelated test happened to allocate next, so
    /// the injected failure would land somewhere different on every run.
    ///
    /// `const`-initialised so reading it cannot itself allocate and recurse.
    static BUDGET: Cell<usize> = const { Cell::new(usize::MAX) };

    /// Allocations this thread has made since [`count_allocations`] reset it.
    static COUNT: Cell<usize> = const { Cell::new(0) };
}

struct Injecting;

// SAFETY: `dealloc` and `realloc`-on-success forward to `System` with the layout
// they were given. When the budget is spent, `alloc` returns null, which is a
// legal `GlobalAlloc::alloc` result and the one that means "failed"; no pointer
// is invented and none is leaked, because nothing was allocated. The counters
// are thread-local `Cell`s with no destructor.
unsafe impl GlobalAlloc for Injecting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let _ = COUNT.try_with(|c| c.set(c.get().wrapping_add(1)));
        // `try_with` because TLS may already be destroyed during thread
        // teardown, where an allocation is still legal and must still succeed.
        let deny = BUDGET.try_with(|b| match b.get() {
            usize::MAX => false,
            0 => true,
            n => {
                b.set(n - 1);
                n == 1
            }
        });
        if deny == Ok(true) {
            // Disarm before failing. `handle_alloc_error` is about to print,
            // and if that print allocates it must not fail too -- a second
            // failure inside the failure handler would abort somewhere far less
            // legible than the message this test is looking for.
            let _ = BUDGET.try_with(|b| b.set(usize::MAX));
            return ptr::null_mut();
        }
        // SAFETY: `layout` is forwarded unchanged from our caller, who owes
        // `System` exactly what it owes us.
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: `ptr` came from `System.alloc` with this same `layout`.
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let _ = COUNT.try_with(|c| c.set(c.get().wrapping_add(1)));
        // SAFETY: `ptr`, `layout` and `new_size` are forwarded unchanged.
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static ALLOCATOR: Injecting = Injecting;

regex!(Word, r"[a-z]+");

/// The allocating workload: an owned-output replacement over the `no_std`+
/// `alloc` surface.
///
/// `replace_all` returns owned data, so it must allocate; that is what makes it
/// the honest target here. It is also the surface with the most to lose from a
/// half-handled failure, since it grows a buffer while walking matches.
fn workload() -> usize {
    let haystack = "alpha beta gamma ".repeat(64);
    Word.replace_all(&haystack, "<>").len()
}

/// Run `body` with the counter reset, and report how many times this thread
/// allocated.
///
/// A warm-up run first, for the reason `allocation.rs` gives: the first
/// allocation on a fresh thread includes one-time lazy initialisation somewhere
/// in std that belongs to neither the workload nor the caller.
fn count_allocations(mut body: impl FnMut()) -> usize {
    body();
    COUNT.with(|c| c.set(0));
    body();
    COUNT.with(Cell::get)
}

#[test]
fn the_seam_is_inert_until_it_is_armed() {
    let allocs = count_allocations(|| {
        assert!(workload() > 0);
    });
    assert!(
        allocs > 0,
        "the workload allocated nothing, so arming a budget against it would \
         prove nothing; `replace_all` returns owned data and must allocate"
    );
}

/// A budget larger than the workload needs must not perturb it.
///
/// Without this, `the_workload_dies_at_the_allocation_the_budget_names` would
/// pass just as well if the allocator failed *every* allocation once armed -- a
/// seam with no aim is not an injection point.
#[test]
fn a_budget_the_workload_fits_inside_changes_nothing() {
    let needed = count_allocations(|| {
        assert!(workload() > 0);
    });
    let unarmed = workload();

    BUDGET.with(|b| b.set(needed + 1));
    let armed = workload();
    let left = BUDGET.with(Cell::get);
    BUDGET.with(|b| b.set(usize::MAX));

    assert_eq!(
        armed, unarmed,
        "an armed but unspent budget changed the answer"
    );
    assert!(
        left < needed + 1,
        "the budget was never drawn on, so it is not counting the workload's \
         allocations at all"
    );
}

/// The workload the child runs. Ignored, because it is meant to die.
///
/// It reads its own budget from the environment rather than taking an argument,
/// because the only way the parent can reach it is through `cargo test`'s
/// command line, which passes no arguments to the test itself.
#[test]
#[ignore = "run only in the child process spawned by the test below; it aborts"]
fn the_workload_under_an_armed_allocator() {
    let at: usize = env::var(ARM)
        .expect("the child is spawned with the budget in its environment")
        .parse()
        .expect("the budget is a number");

    // Warm up outside the budget, so the failure lands in the workload and not
    // in whatever std initialises on first use.
    assert!(workload() > 0);

    BUDGET.with(|b| b.set(at));
    let n = workload();
    BUDGET.with(|b| b.set(usize::MAX));
    println!("survived with {n} bytes of output");
}

/// The seam's whole point: a named allocation fails, and the process dies of it.
#[test]
fn the_workload_dies_at_the_allocation_the_budget_names() {
    let exe = env::current_exe().expect("a test binary knows its own path");
    let out = Command::new(exe)
        .args(["--exact", CHILD_TEST, "--ignored", "--nocapture"])
        .env(ARM, "1")
        .output()
        .expect("the test binary can re-execute itself");

    let stderr = String::from_utf8_lossy(&out.stderr);
    let stdout = String::from_utf8_lossy(&out.stdout);

    assert!(
        !stdout.contains("survived with"),
        "the child completed the workload, so the first allocation did not \
         fail:\nstdout: {stdout}\nstderr: {stderr}"
    );
    assert!(
        stderr.contains("memory allocation of"),
        "the child did not die of a failed allocation:\nstdout: {stdout}\n\
         stderr: {stderr}"
    );
    assert_eq!(
        out.status.signal(),
        Some(6),
        "a failed allocation should abort (SIGABRT), got {:?}:\nstderr: {stderr}",
        out.status
    );
}

/// The same child, unarmed, must finish.
///
/// This is what stops the test above from passing on a child that cannot run at
/// all -- a renamed test, a filter that matches nothing, a binary that will not
/// re-execute. `cargo test --exact <missing>` exits 0 with "0 passed", so the
/// success case has to be checked by what the child *printed*, not by its status.
#[test]
fn the_same_child_unarmed_runs_the_workload_to_completion() {
    let exe = env::current_exe().expect("a test binary knows its own path");
    let out = Command::new(exe)
        .args(["--exact", CHILD_TEST, "--ignored", "--nocapture"])
        .env(ARM, usize::MAX.to_string())
        .output()
        .expect("the test binary can re-execute itself");

    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.contains("survived with"),
        "the unarmed child did not reach the end of the workload; the arming \
         test above is then watching a child that never ran:\nstdout: {stdout}\n\
         stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(out.status.success(), "the unarmed child failed: {stdout}");
}
