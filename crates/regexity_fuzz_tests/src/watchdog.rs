//! A wall-clock and memory watchdog that turns a runaway fuzz case into a clean,
//! diagnosable abort instead of an unkillable process that eats the machine.
//!
//! # Why this exists
//!
//! A previous version of this harness had no limits. A generated pattern with
//! nested quantifiers drove the backtracking oracle to **36 GB RSS on a 47 GB
//! machine**, which took the whole box down and destroyed the session that was
//! running it. Two properties of the problem make ordinary test tooling
//! insufficient:
//!
//! * **The stuck thread cannot be interrupted.** It is inside a tight matching
//!   loop with no yield point and no cancellation token, so nothing can unwind
//!   it cooperatively. Only whole-process termination is reliable.
//! * **`cargo test` has no timeout and no memory cap.** libFuzzer's `-timeout`
//!   and `-rss_limit_mb` only apply under `cargo bolero`, so relying on them
//!   would leave the common `cargo test --workspace` path unprotected.
//!
//! So a separate thread polls, and on breach prints the offending case and calls
//! [`std::process::abort`]. Aborting is deliberate: it is the only action
//! guaranteed to work regardless of what the stuck thread is doing, and it
//! produces a non-zero exit that CI will notice.
//!
//! This is a *backstop*. The generator bounds and the haystack cap in
//! `src/lib.rs` are the primary defences; the watchdog exists for the cases
//! those bounds fail to anticipate.

use std::collections::HashMap;
use std::env;
use std::fs::read_to_string;
use std::io::Write as _;
use std::io::stderr;
use std::process::abort;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, Once, OnceLock, PoisonError};
use std::thread::{self, ThreadId, sleep};
use std::time::{Duration, Instant};

/// Wall-clock budget for a single case, in milliseconds.
///
/// Generously above the microseconds a healthy case takes, so this only fires on
/// genuine pathology.
///
/// Public because the breach banner quotes it and `fuzz.rs`'s subprocess
/// self-test reads it back out of the child's stderr to prove which branch of
/// [`case_timeout_ms`] the child took. Asserting the branch any other way means
/// asserting it in a process whose environment may say otherwise.
pub const DEFAULT_CASE_TIMEOUT_MS: u64 = if cfg!(debug_assertions) {
    15_000
} else {
    5_000
};

/// [`DEFAULT_CASE_TIMEOUT_MS`] as a [`Duration`].
const CASE_TIMEOUT: Duration = Duration::from_millis(DEFAULT_CASE_TIMEOUT_MS);

/// How long a case may run before it is *reported* as slow, in milliseconds.
///
/// The budget above is the point at which a case is presumed never to finish
/// and the process is killed. This is the much lower point at which it is
/// presumed to have escaped the generator's bounds — a healthy case takes
/// microseconds, so a case taking seconds is worth a reader's attention whether
/// or not it eventually returns.
///
/// Separating the two is what lets a slow case cost one result instead of the
/// whole run. Before, a case that was merely slow was killed at five seconds,
/// which took every test that had not yet run with it; the growth sweep was
/// suppressed that way by a case later measured at well under the limit in
/// release.
///
/// It is **profile-aware**, on the same 3:1 ratio as the abort budget and for
/// the same reason: a debug build backtracks an order of magnitude slower, so a
/// fixed threshold means one thing in release and another in debug. The first
/// run with a fixed 5 s threshold reported six cases on seed 20260818, none of
/// them a blowup — `long_haystack_sweep` drives 200-character haystacks and a
/// debug build takes seconds over them as a matter of course. A threshold that
/// fires routinely is a threshold nobody reads.
///
/// It must stay strictly below [`DEFAULT_CASE_TIMEOUT_MS`] in *both* profiles,
/// or a slow case is killed before it is ever reported and the split buys
/// nothing. `a_case_is_reported_before_it_is_killed` pins that.
pub const SLOW_CASE_MS: u64 = if cfg!(debug_assertions) {
    10_000
} else {
    3_000
};

/// RSS ceiling for the whole test process, in bytes.
///
/// Chosen to be far below any plausible machine size so the breach is caught
/// while the system is still healthy and responsive.
const RSS_LIMIT: u64 = 2 * 1024 * 1024 * 1024;

/// The effective case budget in milliseconds, overridable with
/// `REGEXITY_FUZZ_CASE_TIMEOUT_MS`.
///
/// The limit is **wall-clock**, so it measures contention as well as pathology:
/// a healthy case starved of CPU by a parallel `cargo test --workspace` can
/// exceed a budget that a runaway case would blow through in the same time. On a
/// loaded or small shared runner that turns the backstop into a flake generator,
/// and a flaky gate gets switched off — which would cost far more than the
/// looser limit does, since the 36 GB case this exists for overran by orders of
/// magnitude, not by a factor of two.
///
/// The default is **profile-aware**, because the thing being bounded is
/// backtracking work and a debug build does an order of magnitude less of it
/// per second. A single budget for both means either a release limit so loose
/// it never fires or a debug limit that kills healthy cases; the fixed 5 s that
/// used to serve both fired twice on debug cases that were not pathological at
/// all — one of them measured at about `n^1.3` in release.
///
/// The release value is unchanged, so this loosens rather than moves the gate.
/// It is deliberately modest headroom rather than the order of magnitude the
/// ratio would suggest: the real remedy for a merely-slow case is
/// [`SLOW_CASE_MS`], which reports it without killing the run, so this budget
/// only has to be past the point where a case is presumed never to finish. A
/// larger value would buy nothing and would slow
/// `the_watchdog_aborts_and_names_the_case`, which waits out the full budget on
/// purpose.
///
/// Read once: the watchdog polls ten times a second and must not touch the
/// environment on a schedule (`set_var` is `unsafe` precisely because another
/// thread may be reading).
pub(crate) fn case_timeout_ms() -> u64 {
    static VALUE: OnceLock<u64> = OnceLock::new();
    *VALUE.get_or_init(|| {
        env::var("REGEXITY_FUZZ_CASE_TIMEOUT_MS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or_else(|| CASE_TIMEOUT.as_millis() as u64)
    })
}

/// The effective RSS ceiling in bytes, overridable with
/// `REGEXITY_FUZZ_RSS_LIMIT_MB`. Read once, for the same reason as
/// [`case_timeout_ms`].
fn rss_limit_bytes() -> u64 {
    static VALUE: OnceLock<u64> = OnceLock::new();
    *VALUE.get_or_init(|| {
        env::var("REGEXITY_FUZZ_RSS_LIMIT_MB")
            .ok()
            .and_then(|v| v.parse::<u64>().ok())
            .map_or(RSS_LIMIT, |mb| mb.saturating_mul(1024 * 1024))
    })
}

/// How long a case starting at `started_ms` has been running at `now_ms`.
///
/// Saturating: the two are read at different moments under a lock that is not
/// held across both, so `now` can in principle be the older sample. A case that
/// appears to start in the future is reported as having run for no time at all,
/// which is the only answer that cannot cause a spurious abort.
fn elapsed_ms(now_ms: u64, started_ms: u64) -> u64 {
    now_ms.saturating_sub(started_ms)
}

/// Whether a case has exceeded its budget. Strict, so a case sitting exactly on
/// the limit is not yet a breach.
fn is_overdue(now_ms: u64, started_ms: u64, limit_ms: u64) -> bool {
    elapsed_ms(now_ms, started_ms) > limit_ms
}

/// The cases that have just crossed [`SLOW_CASE_MS`], marking them so they are
/// reported once rather than on every poll.
///
/// Separated from the polling thread for the same reason [`is_overdue`] is: the
/// thread itself cannot be driven from a test, so anything decided inside it is
/// unexercised. The "once rather than on every poll" half in particular has no
/// other way to be checked — the watchdog polls ten times a second, so a bug
/// there turns one slow case into a list of fifty identical entries.
fn take_newly_slow(now_ms: u64, cases: &mut HashMap<ThreadId, InFlight>) -> Vec<SlowCase> {
    let mut out = Vec::new();
    for c in cases.values_mut() {
        if !c.recorded_slow && is_overdue(now_ms, c.started_ms, SLOW_CASE_MS) {
            c.recorded_slow = true;
            out.push(SlowCase {
                description: c.description.clone(),
                elapsed_ms: elapsed_ms(now_ms, c.started_ms),
            });
        }
    }
    out
}

/// Whether resident memory has exceeded its ceiling. Strict, to match
/// [`is_overdue`].
fn exceeds_rss(rss: u64, limit: u64) -> bool {
    rss > limit
}

/// How often the watchdog samples. Fine enough to catch a breach promptly,
/// coarse enough to cost nothing measurable.
const POLL: Duration = Duration::from_millis(100);

/// Set once a breach is being reported, so concurrent workers do not interleave
/// their diagnostics with ours.
static REPORTING: AtomicBool = AtomicBool::new(false);

static EPOCH: OnceLock<Instant> = OnceLock::new();
static INIT: Once = Once::new();

/// A case currently being run by some thread.
struct InFlight {
    /// Millis since process start at which the case began.
    started_ms: u64,
    /// Whether this case has already been added to the slow list, so a case
    /// that stays slow for many polls is reported once rather than fifty times.
    recorded_slow: bool,
    /// What the case is, so the watchdog can name the culprit. Built once by
    /// [`Guard::enter`], so the formatting cost is paid per case and not per poll.
    description: String,
}

/// The in-flight case on every thread that has one.
///
/// Keyed by thread because `cargo test` runs the sweeps in parallel by default,
/// and a single global slot cannot represent that: a fast case finishing on one
/// thread would clear the timestamp of a case still stuck on another, and the
/// poll would then see an idle process and never fire. Keeping the description
/// beside its own timestamp also means a breach reports the case that actually
/// tripped it rather than whichever case happened to be publishing when the
/// watchdog looked.
fn in_flight() -> &'static Mutex<HashMap<ThreadId, InFlight>> {
    static IN_FLIGHT: OnceLock<Mutex<HashMap<ThreadId, InFlight>>> = OnceLock::new();
    IN_FLIGHT.get_or_init(|| Mutex::new(HashMap::new()))
}

/// A case that ran past [`SLOW_CASE_MS`] without being killed.
#[derive(Clone, Debug)]
pub struct SlowCase {
    /// The case, in the same form the abort banner prints.
    pub description: String,
    /// How long it had been running when it was first noticed.
    pub elapsed_ms: u64,
}

/// Every slow case seen so far, in the order they were noticed.
///
/// Kept for the whole process rather than reset per test: the sweeps run in
/// parallel, so "reset at the start" has no meaning, and callers take a
/// [`mark`] instead.
fn slow() -> &'static Mutex<Vec<SlowCase>> {
    static SLOW: OnceLock<Mutex<Vec<SlowCase>>> = OnceLock::new();
    SLOW.get_or_init(|| Mutex::new(Vec::new()))
}

fn lock_slow() -> MutexGuard<'static, Vec<SlowCase>> {
    slow().lock().unwrap_or_else(PoisonError::into_inner)
}

/// How many slow cases have been recorded, for use as a [`slow_since`] mark.
pub fn mark() -> usize {
    lock_slow().len()
}

/// The slow cases recorded since `mark`.
///
/// Because the list is process-wide and the sweeps run in parallel, this can
/// attribute a slow case to a sweep that did not cause it. That is the right
/// trade: the report names the pattern and the pool, so a reader is never
/// misled about *which case* was slow, only about which sweep noticed — and the
/// alternative, per-test attribution, needs the sweeps to run serially.
pub fn slow_since(mark: usize) -> Vec<SlowCase> {
    lock_slow().get(mark..).unwrap_or_default().to_vec()
}

/// Lock the table, ignoring poisoning.
///
/// A panicking test poisons the mutex, and refusing to look after that would
/// disable the watchdog exactly when a case has already misbehaved.
fn lock_in_flight() -> MutexGuard<'static, HashMap<ThreadId, InFlight>> {
    in_flight().lock().unwrap_or_else(PoisonError::into_inner)
}

fn now_ms() -> u64 {
    let epoch = EPOCH.get_or_init(Instant::now);
    // Saturates rather than wraps; a fuzz run will not last 500 million years.
    u64::try_from(epoch.elapsed().as_millis()).unwrap_or(u64::MAX)
}

/// Current resident set size in bytes, or `None` where `/proc` is unavailable.
///
/// `/proc/self/statm` is read rather than an allocator hook because the growth
/// we care about happens inside the oracle's own recursion, which we do not
/// control.
fn rss_bytes() -> Option<u64> {
    let statm = read_to_string("/proc/self/statm").ok()?;
    // Fields are page counts: size, resident, shared, ...
    let resident: u64 = statm.split_whitespace().nth(1)?.parse().ok()?;
    Some(resident.saturating_mul(4096))
}

/// Report a breach and terminate.
///
/// `cases` is the snapshot of what was running, taken by the caller *before* it
/// decided there was a breach, so the report describes the state that tripped
/// the limit rather than the state a moment later.
fn breach(kind: &str, detail: &str, cases: &[String]) -> ! {
    // First breach wins; any other thread that trips simultaneously just parks
    // so the output stays readable.
    if REPORTING.swap(true, Ordering::SeqCst) {
        sleep(Duration::from_secs(60));
    }

    let mut err = stderr().lock();
    let _ = writeln!(err, "\n=== regexity_fuzz_tests watchdog: {kind} ===");
    let _ = writeln!(err, "{detail}");
    if cases.is_empty() {
        let _ = writeln!(err, "in-flight case: <none>");
    } else {
        // Plural because the sweeps run in parallel: on an RSS breach any of the
        // cases below may be the one responsible, and naming only one would send
        // the reader after the wrong pattern.
        let _ = writeln!(err, "in-flight cases ({}):", cases.len());
        for case in cases {
            let _ = writeln!(err, "  - {case}");
        }
    }
    // Printed unconditionally: an abort with no in-flight case still has to say
    // which pool it was drawn from, or it cannot be reproduced.
    let _ = writeln!(
        err,
        "pool: REGEXITY_FUZZ_SEED={} REGEXITY_FUZZ_PATTERNS={}",
        crate::POOL_SEED,
        crate::POOL_PATTERNS
    );
    let _ = writeln!(
        err,
        "\nThis means a case escaped the generator's bounds. Reproduce with the\n\
         pattern above, then either tighten the bounds in gen.rs or file the\n\
         pathological pattern as a performance bug.\n"
    );
    let _ = err.flush();

    // The runaway thread cannot be unwound, so terminate the process outright.
    abort()
}

/// Start the watchdog thread. Idempotent and cheap; every [`Guard::enter`] calls
/// it so no test needs to remember to.
///
/// # Panics
///
/// Panics if the watchdog thread cannot be spawned, which would leave the
/// runaway protection silently absent — a fuzz run without it is not worth
/// having, so failing loudly is the point.
pub fn init() {
    INIT.call_once(|| {
        EPOCH.get_or_init(Instant::now);
        // Detached on purpose: it must outlive individual tests and needs no
        // join, since the process exits when the test binary finishes.
        thread::Builder::new()
            .name("regexity-fuzz-watchdog".into())
            .spawn(|| {
                loop {
                    sleep(POLL);

                    let rss_limit = rss_limit_bytes();
                    if let Some(rss) = rss_bytes()
                        && exceeds_rss(rss, rss_limit)
                    {
                        let cases = lock_in_flight()
                            .values()
                            .map(|c| c.description.clone())
                            .collect::<Vec<_>>();
                        breach(
                            "memory limit exceeded",
                            &format!(
                                "RSS {} MiB exceeds the {} MiB limit.",
                                rss / (1024 * 1024),
                                rss_limit / (1024 * 1024)
                            ),
                            &cases,
                        );
                    }

                    // The oldest in-flight case is the one at risk of the
                    // timeout, and it is judged on its own start time — so a
                    // case that finishes quickly on another thread can no
                    // longer make a stuck one look idle.
                    let now = now_ms();
                    let limit = case_timeout_ms();
                    let overdue = {
                        let mut cases = lock_in_flight();
                        // Note every case past the reporting threshold before
                        // looking for one past the kill threshold, so a case
                        // that is about to be aborted is also on the slow list.
                        let newly_slow = take_newly_slow(now, &mut cases);
                        if !newly_slow.is_empty() {
                            lock_slow().extend(newly_slow);
                        }
                        cases
                            .values()
                            .filter(|c| is_overdue(now, c.started_ms, limit))
                            .max_by_key(|c| elapsed_ms(now, c.started_ms))
                            .map(|c| (elapsed_ms(now, c.started_ms), c.description.clone()))
                    };
                    if let Some((elapsed, description)) = overdue {
                        breach(
                            "case timeout",
                            &format!(
                                "A single case ran for {elapsed} ms, exceeding the {limit} ms limit."
                            ),
                            &[description],
                        );
                    }
                }
            })
            .expect("spawning the watchdog thread should succeed");
    });
}

/// Marks a case as in-flight on the current thread for as long as it is alive.
///
/// Uses RAII so the case is cleared on every exit path, including a panic
/// unwinding out of the matcher. Guards are not nested: entering a second on the
/// same thread replaces the first, and dropping either clears the thread's slot.
pub struct Guard;

impl Guard {
    /// Begin timing a case on this thread. `describe` is called once to build
    /// the diagnostic string the watchdog prints on breach.
    pub fn enter(describe: impl FnOnce() -> String) -> Self {
        init();
        let entry = InFlight {
            started_ms: now_ms(),
            recorded_slow: false,
            description: describe(),
        };
        let _ = lock_in_flight().insert(thread::current().id(), entry);
        Self
    }
}

impl Drop for Guard {
    fn drop(&mut self) {
        let _ = lock_in_flight().remove(&thread::current().id());
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc::channel;
    use std::time::Duration;
    use std::{env, thread};

    use super::{
        CASE_TIMEOUT, Guard, RSS_LIMIT, case_timeout_ms, elapsed_ms, exceeds_rss, is_overdue,
        lock_in_flight, now_ms, rss_bytes, rss_limit_bytes,
    };

    /// The memory guard is only as good as its `/proc` parsing, and a silent
    /// failure there would disable it entirely without any test going red — so
    /// assert the reading is present and plausible rather than trusting it.
    ///
    /// On Linux the reading is *required*. `rss_bytes` returning `None` there
    /// means the parse broke, and the old form of this test — an early return on
    /// `None` — passed cleanly in exactly that case, which is the failure it
    /// exists to catch. Everywhere else `/proc` genuinely does not exist, so the
    /// memory limb is absent by construction; that is said out loud on stderr
    /// rather than passed over in silence, because a developer machine with half
    /// a watchdog should know it.
    #[test]
    fn rss_reading_is_plausible() {
        let reading = rss_bytes();

        #[cfg(target_os = "linux")]
        assert!(
            reading.is_some(),
            "/proc/self/statm is readable on Linux, so a None here is a parsing \
             defect that silently disables the memory guard"
        );

        let Some(rss) = reading else {
            eprintln!(
                "watchdog: no /proc on this platform, so the memory limb is \
                 inactive; only the time-based guard applies"
            );
            return;
        };
        assert!(
            rss > 1024 * 1024,
            "RSS of {rss} B is impossibly small; /proc/self/statm parsing is wrong"
        );
        assert!(
            rss < RSS_LIMIT,
            "the test process is already over the fuzzing RSS limit at {rss} B"
        );
    }

    /// The defect this replaced: one thread finishing a case cleared the global
    /// slot, so a case still stuck on another thread looked idle and the timeout
    /// never fired. `cargo test` runs the sweeps in parallel by default, so this
    /// was the normal case rather than a rare interleaving.
    #[test]
    fn a_case_finishing_on_one_thread_does_not_clear_another_thread_still_running() {
        let (started, wait_for_start) = channel();
        let (release, wait_for_release) = channel();

        let stuck = thread::spawn(move || {
            let _guard = Guard::enter(|| "the case that is still running".to_owned());
            started
                .send(thread::current().id())
                .expect("receiver lives");
            // Hold the guard until the other thread has come and gone.
            wait_for_release.recv().expect("sender lives");
        });

        let stuck_id = wait_for_start.recv().expect("sender lives");

        // A second case that starts and finishes while the first is in flight.
        {
            let _quick = Guard::enter(|| "the case that finishes immediately".to_owned());
        }

        let still_tracked = {
            let cases = lock_in_flight();
            cases.get(&stuck_id).map(|c| c.description.clone())
        };
        release.send(()).expect("receiver lives");
        stuck.join().expect("the stuck thread should not panic");

        assert_eq!(
            still_tracked.as_deref(),
            Some("the case that is still running"),
            "a completed case on one thread erased the in-flight case on another"
        );
    }

    /// Timestamps are per case, so the watchdog can tell which one is overdue.
    /// Sharing one timestamp would make every thread appear as old as the newest
    /// case to start, which is the other half of the same defect.
    #[test]
    fn each_thread_is_timed_from_its_own_start() {
        let (started, wait_for_start) = channel();
        let (release, wait_for_release) = channel();

        let old = thread::spawn(move || {
            let _guard = Guard::enter(|| "old".to_owned());
            started
                .send(thread::current().id())
                .expect("receiver lives");
            wait_for_release.recv().expect("sender lives");
        });
        let old_id = wait_for_start.recv().expect("sender lives");

        // Enough of a gap that the two starts cannot round to the same millisecond.
        thread::sleep(Duration::from_millis(20));
        let _new = Guard::enter(|| "new".to_owned());

        let (old_start, new_start) = {
            let cases = lock_in_flight();
            (
                cases.get(&old_id).map(|c| c.started_ms),
                cases.get(&thread::current().id()).map(|c| c.started_ms),
            )
        };
        release.send(()).expect("receiver lives");
        old.join().expect("the other thread should not panic");

        let old_start = old_start.expect("the older case should still be tracked");
        let new_start = new_start.expect("the newer case should be tracked");
        assert!(
            old_start < new_start,
            "the older case ({old_start} ms) should have an earlier start than the \
             newer one ({new_start} ms); a shared timestamp would make them equal"
        );
        assert!(now_ms() >= new_start, "starts must not be in the future");
    }

    /// A guard adds exactly its own thread's entry and removes it again on drop.
    ///
    /// Every assertion here is scoped to the current thread's key. The table is
    /// process-wide and the other tests in this module run concurrently, so its
    /// length is not a quantity this test can assert anything about; that it
    /// leaves *other* threads alone is covered deterministically by
    /// [`a_case_finishing_on_one_thread_does_not_clear_another_thread_still_running`],
    /// which synchronizes the two threads explicitly.
    #[test]
    fn dropping_a_guard_clears_its_own_thread() {
        let me = thread::current().id();
        assert!(
            !lock_in_flight().contains_key(&me),
            "this thread should start with no case in flight"
        );
        {
            let _guard = Guard::enter(|| "transient".to_owned());
            assert!(
                lock_in_flight().contains_key(&me),
                "a live guard should be visible to the watchdog"
            );
        }
        assert!(
            !lock_in_flight().contains_key(&me),
            "a dropped guard should leave nothing behind"
        );
    }

    /// The timeout decision at, and either side of, the threshold.
    ///
    /// The comparison is strict, so a case sitting exactly on the limit is not
    /// yet a breach: the watchdog aborts the process, and the one-poll-interval
    /// difference costs nothing next to a false positive.
    #[test]
    fn the_timeout_decision_is_strict_at_the_threshold() {
        const LIMIT: u64 = 5_000;
        let started = 1_000;

        assert!(!is_overdue(started + LIMIT - 1, started, LIMIT), "under");
        assert!(!is_overdue(started + LIMIT, started, LIMIT), "exactly at");
        assert!(is_overdue(started + LIMIT + 1, started, LIMIT), "over");

        // A limit of zero still needs some elapsed time to breach, so it cannot
        // abort a case that has only just been entered.
        assert!(!is_overdue(started, started, 0));
        assert!(is_overdue(started + 1, started, 0));
    }

    /// A case that appears to start in the future must read as zero elapsed
    /// rather than wrapping to a huge one, which would abort the process
    /// immediately. `now` and `started` are sampled at different moments, so the
    /// ordering is not guaranteed.
    #[test]
    fn a_start_in_the_future_cannot_trip_the_timeout() {
        assert_eq!(elapsed_ms(10, 100), 0);
        assert!(!is_overdue(10, 100, 0));
    }

    /// The RSS decision at, and either side of, the threshold.
    #[test]
    fn the_rss_decision_is_strict_at_the_threshold() {
        assert!(!exceeds_rss(RSS_LIMIT - 1, RSS_LIMIT));
        assert!(!exceeds_rss(RSS_LIMIT, RSS_LIMIT));
        assert!(exceeds_rss(RSS_LIMIT + 1, RSS_LIMIT));
    }

    /// The effective limits are the compiled-in defaults, or the environment
    /// override when one is set.
    ///
    /// The test reads the environment rather than setting it: both limits are
    /// cached in a `OnceLock`, and `set_var` is `unsafe` in a process with other
    /// threads running, so setting one here would be racy *and* would fix the
    /// value for every other test in this binary. Instead both branches are
    /// covered from outside.
    ///
    /// The override branch is this test, in a run that sets the variable —
    /// `ci.yml` and `nightly.yml` both do. The default branch is *not* covered by
    /// a second CI run, whatever an earlier version of this comment claimed: the
    /// only job that builds this crate sets the override. It is covered instead
    /// by the child process `the_watchdog_aborts_and_names_the_case` spawns with
    /// the variable removed, which reaches the default through
    /// [`DEFAULT_CASE_TIMEOUT_MS`] and proves it by the limit quoted in the
    /// breach banner.
    #[test]
    fn the_effective_limits_match_the_environment() {
        match env::var("REGEXITY_FUZZ_CASE_TIMEOUT_MS") {
            Ok(v) => assert_eq!(
                case_timeout_ms(),
                v.parse::<u64>().expect("the override should be a number"),
                "the case-timeout override was ignored"
            ),
            Err(_) => assert_eq!(case_timeout_ms(), CASE_TIMEOUT.as_millis() as u64),
        }
        match env::var("REGEXITY_FUZZ_RSS_LIMIT_MB") {
            Ok(v) => assert_eq!(
                rss_limit_bytes(),
                v.parse::<u64>().expect("the override should be a number") * 1024 * 1024,
                "the RSS override was ignored"
            ),
            Err(_) => assert_eq!(rss_limit_bytes(), RSS_LIMIT),
        }
    }
}

#[cfg(test)]
mod slow_tests {
    use std::collections::HashMap;
    use std::thread;

    use super::{DEFAULT_CASE_TIMEOUT_MS, InFlight, SLOW_CASE_MS, take_newly_slow};

    fn one(started_ms: u64) -> HashMap<std::thread::ThreadId, InFlight> {
        let mut m = HashMap::new();
        m.insert(
            thread::current().id(),
            InFlight {
                started_ms,
                recorded_slow: false,
                description: "the case".into(),
            },
        );
        m
    }

    /// The whole point of the split: a case is *reported* before it is killed,
    /// so there is a band in which a slow case costs one result rather than the
    /// whole run. If these two ever crossed, the abort would come first and the
    /// slow list would never have anything in it.
    /// Both profiles, not just the one this test was built in. A test build has
    /// `debug_assertions` on, so a plain comparison of the two live constants
    /// proves nothing about the release pair — and the release pair is the one
    /// CI's `--release` fuzz job runs under.
    ///
    /// The literals are duplicated here on purpose: they are the specification,
    /// and a change to either constant that forgets the ordering rule has to
    /// walk past this test to land.
    #[test]
    fn a_case_is_reported_before_it_is_killed() {
        const DEBUG: (u64, u64) = (10_000, 15_000);
        const RELEASE: (u64, u64) = (3_000, 5_000);

        for (profile, (slow, kill)) in [("debug", DEBUG), ("release", RELEASE)] {
            assert!(
                slow < kill,
                "the {profile} reporting threshold must sit below the {profile} kill budget"
            );
        }

        let want = if cfg!(debug_assertions) {
            DEBUG
        } else {
            RELEASE
        };
        assert_eq!(
            (SLOW_CASE_MS, DEFAULT_CASE_TIMEOUT_MS),
            want,
            "a budget moved without this test moving with it"
        );
    }

    #[test]
    fn a_case_under_the_threshold_is_not_reported() {
        let mut cases = one(0);
        assert!(take_newly_slow(SLOW_CASE_MS, &mut cases).is_empty());
    }

    /// Reported once, not once per poll. The watchdog polls ten times a second,
    /// so a case sitting slow for ten seconds would otherwise produce a hundred
    /// identical entries and bury the report it exists to make.
    #[test]
    fn a_slow_case_is_reported_exactly_once() {
        let mut cases = one(0);
        let first = take_newly_slow(SLOW_CASE_MS + 1, &mut cases);
        assert_eq!(first.len(), 1);
        assert_eq!(first[0].description, "the case");
        assert_eq!(first[0].elapsed_ms, SLOW_CASE_MS + 1);
        assert!(
            take_newly_slow(SLOW_CASE_MS + 5_000, &mut cases).is_empty(),
            "a case already on the list must not be added again"
        );
    }
}
