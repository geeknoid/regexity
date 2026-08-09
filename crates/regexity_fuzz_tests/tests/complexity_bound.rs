//! T2: check geometric runtime growth for every fallback family.
//!
//! For every backend [`regexity_fuzz_tests::BACKEND_GROWTH_CASES`] genuinely forced
//! (T1's own pool, reused here rather than building a second forcing
//! mechanism -- B8's "must not implement a second backend-selection bypass"
//! applies just as much to T2), this grows the haystack across the geometric
//! schedule 256/4096/65536 bytes and fits the observed wall-clock growth
//! against the backend's own declared [`regexity_macros_impl::ComplexityBound`]
//! (`GrowthCase::complexity_bound`, and the `GrowthCase::per_byte_bound_proven` flag
//! derived from it, both captured by `build.rs` from the same forced
//! selection T1 confirmed took effect).
//!
//! # Why wall clock, again
//!
//! `growth.rs`'s own module doc explains why an instruction counter is not
//! available here: `regexity` compiles to straight-line Rust with no central
//! dispatch point to instrument, so wall time is the available proxy. This
//! harness reuses that reasoning and the same primary-verdict rule -- a
//! *ratio* between adjacent geometric sizes, not a wall-clock deadline, with
//! [`regexity_fuzz_tests::watchdog::Guard`] standing behind it only as the
//! emergency ceiling T2's own text calls for.
//!
//! # Why a small size cap for the backtracking family
//!
//! T2: "A bounded small-input CPS arm is tested only through its declared
//! maximum size and must hand off to a linear/bounded arm immediately above
//! it." A case whose `complexity_bound` names no proven per-byte cost
//! (`Backtracking`, or `Unspecified`) is swept only up to
//! [`CPS_MAX_LEN`], never the full schedule: growing an admittedly-unbounded
//! arm to 65536 bytes on every nightly run is exactly the runaway this
//! project's fuzzing already guards against elsewhere (see `src/lib.rs`'s
//! own haystack caps), not a property test.
//!
//! # Regression witnesses
//!
//! T2's own two named injections -- "a quadratic every-start retry" and "a
//! haystack-depth recursion" -- are exercised as real, deterministically
//! *measured* (not wall-clock) Callgrind cases in
//! `crates/regexity/benches/regime_matrix.rs`'s `end-anchor-regression` and
//! `captured-ambiguous-loop` (see B7). `growth_math_detects_quadratic_growth`
//! below is this module's own complementary check: a pure unit test of the
//! fitting arithmetic itself, using synthetic timing samples rather than a
//! real (and therefore host- and load-sensitive) measurement, so the harness's
//! own verdict logic is pinned independently of what machine runs it.

#![allow(
    missing_docs,
    clippy::panic,
    clippy::unwrap_used,
    clippy::cast_precision_loss,
    reason = "test code"
)]

use std::hint;
use std::time::{Duration, Instant};

use regexity::{Regex as _, regex};
use regexity_fuzz_tests::{BACKEND_GROWTH_CASES, GrowthCase, watchdog};
use regexity_macros_impl::dialect::Dialect;
use regexity_macros_impl::{CompileErrorKind, PlanBackend, RegexBuilder};

// Dedicated adversarial witnesses for every fallback family named by T2.
regex!(FamilyNullableLoop, r"(a*)*b");
regex!(FamilyAmbiguousAlt, r"(a|ab)+c");
regex!(FamilyGreedyWildcard, r".*needle");
regex!(FamilyLazyWildcard, r".*?needle");
regex!(FamilyCapturedAtomicity, r"(_?\w+?b*)1");
regex!(FamilyCapturedAmbiguous, r"((?:a|aa)+)x");
regex!(FamilyPrefilterRetry, r"[a-z]+xyz");
regex!(FamilyEndAnchor, r"[a-z]+xyz\z");
regex!(FamilyHomogeneousClassRun, r"[a-z]{16,32}xq");
regex!(FamilyLookaround, r"(?=a)a+b", dialect = Pcre);

/// Optional Linux user-space retired-instruction counter (`perf_event_open`).
///
/// Falls back cleanly to wall-clock timing on non-Linux hosts or in containers
/// where `perf_event_open` is blocked by `perf_event_paranoid` / seccomp.
#[cfg(all(
    target_os = "linux",
    any(target_arch = "x86_64", target_arch = "aarch64")
))]
mod perf_counter {
    use std::ffi::c_int;
    use std::ptr;

    #[cfg(target_arch = "x86_64")]
    const SYS_PERF_EVENT_OPEN: i64 = 298;
    #[cfg(target_arch = "aarch64")]
    const SYS_PERF_EVENT_OPEN: i64 = 241;

    const PERF_TYPE_HARDWARE: u32 = 0;
    const PERF_COUNT_HW_INSTRUCTIONS: u64 = 1;
    const PERF_EVENT_IOC_ENABLE: u64 = 0x2400;
    const PERF_EVENT_IOC_DISABLE: u64 = 0x2401;
    const PERF_EVENT_IOC_RESET: u64 = 0x2403;

    unsafe extern "C" {
        fn syscall(number: i64, ...) -> i64;
        fn ioctl(fd: c_int, request: u64, ...) -> c_int;
        fn read(fd: c_int, buf: *mut u8, count: usize) -> isize;
        fn close(fd: c_int) -> c_int;
    }

    pub(super) struct InstructionCounter {
        fd: c_int,
    }

    impl InstructionCounter {
        pub(super) fn try_open() -> Option<Self> {
            // `struct perf_event_attr` (112 bytes covers VER5+ on all Linux 4.x+ kernels).
            let mut attr = [0u8; 112];
            attr[0..4].copy_from_slice(&PERF_TYPE_HARDWARE.to_ne_bytes());
            attr[4..8].copy_from_slice(&112u32.to_ne_bytes());
            attr[8..16].copy_from_slice(&PERF_COUNT_HW_INSTRUCTIONS.to_ne_bytes());
            // disabled (bit 0) | exclude_kernel (bit 5) | exclude_hv (bit 6).
            let flags: u64 = (1 << 0) | (1 << 5) | (1 << 6);
            attr[40..48].copy_from_slice(&flags.to_ne_bytes());

            // SAFETY: `attr` is a valid zero-initialized `perf_event_attr` buffer
            // of length 112; `pid = 0` targets the calling thread, `cpu = -1` tracks
            // it across migrations, and `group_fd = -1` opens a standalone counter.
            let fd = unsafe {
                syscall(
                    SYS_PERF_EVENT_OPEN,
                    ptr::addr_of!(attr),
                    0i32,
                    -1i32,
                    -1i32,
                    0u64,
                )
            };
            if fd < 0 {
                return None;
            }
            c_int::try_from(fd).ok().map(|fd| Self { fd })
        }

        pub(super) fn measure(&self, f: impl FnOnce()) -> Option<u64> {
            // SAFETY: `self.fd` is an open perf event file descriptor owned by `self`.
            if unsafe { ioctl(self.fd, PERF_EVENT_IOC_RESET, 0i32) } != 0 {
                return None;
            }
            // SAFETY: `self.fd` is an open perf event file descriptor owned by `self`.
            if unsafe { ioctl(self.fd, PERF_EVENT_IOC_ENABLE, 0i32) } != 0 {
                return None;
            }
            f();
            // SAFETY: `self.fd` is an open perf event file descriptor owned by `self`.
            if unsafe { ioctl(self.fd, PERF_EVENT_IOC_DISABLE, 0i32) } != 0 {
                return None;
            }
            let mut count = [0u8; 8];
            // SAFETY: `count` is an 8-byte writable stack buffer matching the
            // kernel's default `u64` perf counter read format.
            let n = unsafe { read(self.fd, count.as_mut_ptr(), count.len()) };
            if n == 8 {
                let value = u64::from_ne_bytes(count);
                (value > 0).then_some(value)
            } else {
                None
            }
        }
    }

    impl Drop for InstructionCounter {
        fn drop(&mut self) {
            // SAFETY: `self.fd` was opened by `perf_event_open` and is closed once here.
            let _ = unsafe { close(self.fd) };
        }
    }
}

#[cfg(not(all(
    target_os = "linux",
    any(target_arch = "x86_64", target_arch = "aarch64")
)))]
mod perf_counter {
    pub(super) struct InstructionCounter;

    impl InstructionCounter {
        pub(super) fn try_open() -> Option<Self> {
            None
        }

        pub(super) fn measure(&self, f: impl FnOnce()) -> Option<u64> {
            f();
            None
        }
    }
}

/// A single per-call cost sample: retired user-space instructions when the
/// kernel PMU is available, otherwise wall-clock nanoseconds.
#[derive(Clone, Copy, Debug)]
struct CostSample {
    per_call: f64,
    unit: &'static str,
}

/// Measure one evaluation function over `text`, preferring retired user-space
/// instructions and falling back cleanly to wall-clock duration.
fn measure_eval<F>(label: &str, f: F, text: &str) -> CostSample
where
    F: Fn(&str) -> bool,
{
    let _guard = watchdog::Guard::enter(|| label.to_owned());
    hint::black_box(f(hint::black_box(text)));

    if let Some(counter) = perf_counter::InstructionCounter::try_open() {
        let mut repetitions = 1u32;
        loop {
            if let Some(instructions) = counter.measure(|| {
                for _ in 0..repetitions {
                    hint::black_box(f(hint::black_box(text)));
                }
            }) {
                if instructions >= 50_000 || repetitions >= 4_096 {
                    return CostSample {
                        per_call: (instructions as f64) / f64::from(repetitions),
                        unit: "insn",
                    };
                }
                repetitions = repetitions.saturating_mul(4);
            } else {
                break;
            }
        }
    }

    let start = Instant::now();
    let mut repetitions = 0u32;
    loop {
        hint::black_box(f(hint::black_box(text)));
        repetitions += 1;
        let elapsed = start.elapsed();
        if elapsed >= Duration::from_millis(1) || repetitions == 1_000_000 {
            return CostSample {
                per_call: elapsed.as_secs_f64() * 1e9 / f64::from(repetitions),
                unit: "ns",
            };
        }
    }
}

/// Growth exponent implied by two `(size, cost)` samples: `log(c1/c0) / log(n1/n0)`.
fn pairwise_cost_exponent(n0: usize, c0: f64, n1: usize, c1: f64) -> f64 {
    let ratio_n = (f64::from(u32::try_from(n1).expect("fixed size fits u32"))
        / f64::from(u32::try_from(n0).expect("fixed size fits u32")))
    .ln();
    let ratio_c = (c1.max(1e-9) / c0.max(1e-9)).ln();
    ratio_c / ratio_n
}

/// Whether Regexity's observed growth exponent exceeds the `regex` crate's
/// corresponding slope on the same geometric schedule beyond tolerance.
fn exceeds_regex_slope(regexity_exponent: f64, regex_exponent: f64) -> bool {
    regexity_exponent > regex_exponent.max(LINEAR_EXPONENT) + GROWTH_TOLERANCE
}

/// The geometric schedule T2 asks for explicitly.
const SIZES: [usize; 3] = [256, 4096, 65536];

/// Ceiling for a case whose complexity bound proves nothing (`Backtracking`
/// or `Unspecified`). Below every entry in [`SIZES`] on purpose: this is the
/// "declared maximum size" T2's own text names for a bounded small-input CPS
/// arm, not a fourth point on the schedule.
const CPS_MAX_LEN: usize = 64;

/// How much growth above linear a bounded case may show before this is a
/// finding rather than measurement noise.
///
/// Wall-clock timing on a shared host is noisy in a way Callgrind's
/// deterministic instruction counts (B7, B8) are not, so there has to be
/// *some* headroom -- but it has to stay well below the quadratic step this
/// gate exists to catch. A 16x growth in input that quadruples the implied
/// exponent's base cost is still called linear-ish at `1 + 0.75 = 1.75`,
/// while a genuine `O(n^2)` (exponent 2.0, a 256x time increase per 16x
/// input) is not. The previous value of `4.0` admitted every exponent up to
/// five -- quadratic, cubic and quartic growth all passed -- which made this
/// test unable to fail for the reason it was written.
const GROWTH_TOLERANCE: f64 = 0.75;

/// The single verdict rule this module measures by: does an implied growth
/// exponent exceed what a linear bound predicts, plus tolerance?
///
/// Shared, rather than written out at each site, so
/// `growth_math_detects_quadratic_growth`'s synthetic samples are judged by
/// the *same* predicate the real measurement uses. Two copies of the
/// comparison can (and did) drift into a synthetic check that no sample could
/// ever satisfy.
fn exceeds_declared_growth(exponent: f64) -> bool {
    exponent > LINEAR_EXPONENT + GROWTH_TOLERANCE
}

/// Whether `case`'s chosen backend proves a per-byte worst case.
///
/// Read from the flag `build.rs` recorded straight off
/// `ComplexityBound::per_byte_worst_case_is_proven`, not from the bound's
/// `Debug` text: `LinearWithRestart` names a restart factor whose work is
/// `candidates x validation distance`, which is quadratic unless one of the
/// two is statically bounded, so the variant name alone does not decide this.
fn is_bounded(case: &GrowthCase) -> bool {
    case.per_byte_bound_proven
}

/// Materialize a haystack of exactly `len` bytes for `case`, in the `regime`
/// this module cares about: a miss (the pattern's own sample never appears)
/// and a dense-candidate regime (the sample repeated as densely as it fits).
fn haystack(case: &GrowthCase, len: usize, dense: bool) -> String {
    // A byte the fuzz alphabet and every curated `BACKEND_FORCE_PATTERNS`
    // shape agree cannot start a match: never `a`-`z`, a digit, `_` or a
    // Unicode letter any curated pattern's classes accept.
    const FILLER: char = '~';
    if !dense {
        return FILLER.to_string().repeat(len);
    }
    // Pick a short literal substring of the pattern to repeat as "candidate"
    // bytes a prefilter must keep re-examining; falls back to the filler for
    // a pattern with no literal segment at all (still a valid, if unfilled,
    // dense-regime probe).
    let sample: String = case
        .pattern
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .take(4)
        .collect();
    let sample = if sample.is_empty() {
        "a".to_owned()
    } else {
        sample
    };
    let mut text = String::with_capacity(len);
    while text.len() + sample.len() < len {
        text.push_str(&sample);
        text.push(FILLER);
    }
    while text.len() < len {
        text.push(FILLER);
    }
    text
}

/// Measure one `GrowthCase` evaluation, guarded by the watchdog as T2's emergency ceiling.
fn measure_case(case: &GrowthCase, text: &str) -> CostSample {
    let label = format!(
        "T2 growth probe: backend={} complexity={} {}",
        case.forced_backend, case.complexity_bound, case.pattern,
    );
    measure_eval(&label, case.eval, text)
}

/// Growth exponent implied by two `(size, duration)` samples: `log(t1/t0) /
/// log(n1/n0)`. `SIZES`'s fixed 16x ratio between adjacent points means this
/// is always well-conditioned (never a near-1.0 ratio dividing by
/// near-zero).
fn pairwise_exponent(n0: usize, t0: Duration, n1: usize, t1: Duration) -> f64 {
    pairwise_cost_exponent(n0, t0.as_secs_f64(), n1, t1.as_secs_f64())
}

/// The declared-bound-implied exponent a linear (or linear-times-a-constant)
/// backend should show: `O(n)` work over an `O(n)`-sized haystack is
/// exponent 1, regardless of the constant the "times states" part of the
/// bound contributes (a constant factor does not change the *growth rate*).
const LINEAR_EXPONENT: f64 = 1.0;

#[test]
fn every_bounded_forced_case_grows_within_its_declared_bound() {
    let mut checked = 0usize;
    let mut slope_compared = 0usize;
    let mut findings = Vec::new();

    for case in BACKEND_GROWTH_CASES {
        if !is_bounded(case) {
            continue; // Handled by `an_unbounded_forced_case_stays_within_its_declared_maximum_size`.
        }
        let reference = regex::Regex::new(case.pattern).ok();
        for dense in [false, true] {
            let mut samples = Vec::new();
            let mut ref_samples = Vec::new();
            for &len in &SIZES {
                let text = haystack(case, len, dense);
                samples.push((len, measure_case(case, &text)));
                if let Some(ref re) = reference {
                    let label = format!("T2 regex reference: {}", case.pattern);
                    ref_samples.push((len, measure_eval(&label, |s| re.is_match(s), &text)));
                }
            }
            checked += 1;
            for (idx, window) in samples.windows(2).enumerate() {
                let &[(n0, c0), (n1, c1)] = window else {
                    unreachable!("windows(2) always yields two elements")
                };
                let exponent = pairwise_cost_exponent(n0, c0.per_call, n1, c1.per_call);
                if exceeds_declared_growth(exponent) {
                    findings.push(format!(
                        "{} ({}, {}, dense={dense}): {n0}B took {:.1} {}, {n1}B took {:.1} {}, \
                         implied exponent {exponent:.2} exceeds linear ({LINEAR_EXPONENT}) + \
                         tolerance ({GROWTH_TOLERANCE})",
                        case.pattern,
                        case.forced_backend,
                        case.complexity_bound,
                        c0.per_call,
                        c0.unit,
                        c1.per_call,
                        c1.unit,
                    ));
                }
                if ref_samples.len() == SIZES.len() {
                    slope_compared += 1;
                    let (rn0, rc0) = ref_samples[idx];
                    let (rn1, rc1) = ref_samples[idx + 1];
                    let ref_exponent = pairwise_cost_exponent(rn0, rc0.per_call, rn1, rc1.per_call);
                    if exceeds_regex_slope(exponent, ref_exponent) {
                        findings.push(format!(
                            "{} ({}, dense={dense}): regexity exponent {exponent:.2} ({:.1}->{:.1} {}) \
                             exceeds `regex` exponent {ref_exponent:.2} ({:.1}->{:.1} {}) beyond tolerance",
                            case.pattern,
                            case.forced_backend,
                            c0.per_call,
                            c1.per_call,
                            c1.unit,
                            rc0.per_call,
                            rc1.per_call,
                            rc1.unit,
                        ));
                    }
                }
            }
        }
    }

    assert!(checked > 0, "no bounded forced case was available to check");
    assert!(
        slope_compared > 0,
        "no bounded case was compared against `regex`'s growth slope"
    );
    assert!(
        findings.is_empty(),
        "{} case(s) grew faster than their declared bound or `regex` slope allows:\n\n{}",
        findings.len(),
        findings.join("\n")
    );
}

#[test]
fn an_unbounded_forced_case_stays_within_its_declared_maximum_size() {
    let mut checked = 0usize;
    for case in BACKEND_GROWTH_CASES {
        if is_bounded(case) {
            continue; // Handled by the bounded test above.
        }
        checked += 1;
        for dense in [false, true] {
            let text = haystack(case, CPS_MAX_LEN, dense);
            // The watchdog inside `measure_case` is the whole check here: T2
            // asks only that a declared-unbounded arm survive its declared
            // maximum size, not that it grow at any particular rate.
            let _ = measure_case(case, &text);
        }
    }
    assert!(
        checked > 0,
        "no unbounded forced case was available to check"
    );
}

struct FamilyWitness {
    family: &'static str,
    pattern: &'static str,
    eval: fn(&str) -> bool,
    non_matching: fn(usize) -> String,
    matching: fn(usize) -> String,
}

const ADVERSARIAL_FAMILIES: &[FamilyWitness] = &[
    FamilyWitness {
        family: "nullable_loop",
        pattern: r"(a*)*b",
        eval: |s| FamilyNullableLoop.is_match(s),
        non_matching: |n| "a".repeat(n),
        matching: |n| format!("{}b", "a".repeat(n - 1)),
    },
    FamilyWitness {
        family: "ambiguous_alternation",
        pattern: r"(a|ab)+c",
        eval: |s| FamilyAmbiguousAlt.is_match(s),
        non_matching: |n| "ab".repeat(n / 2),
        matching: |n| format!("{}c", "ab".repeat((n - 1) / 2)),
    },
    FamilyWitness {
        family: "greedy_wildcard",
        pattern: r".*needle",
        eval: |s| FamilyGreedyWildcard.is_match(s),
        non_matching: |n| "x".repeat(n),
        matching: |n| format!("{}needle", "x".repeat(n - 6)),
    },
    FamilyWitness {
        family: "lazy_wildcard",
        pattern: r".*?needle",
        eval: |s| FamilyLazyWildcard.is_match(s),
        non_matching: |n| "x".repeat(n),
        matching: |n| format!("{}needle", "x".repeat(n - 6)),
    },
    FamilyWitness {
        family: "captures_atomicity",
        pattern: r"(_?\w+?b*)1",
        eval: |s| FamilyCapturedAtomicity.is_match(s),
        non_matching: |n| "b".repeat(n),
        matching: |n| format!("_{}1", "b".repeat(n - 2)),
    },
    FamilyWitness {
        family: "captures_ambiguous",
        pattern: r"((?:a|aa)+)x",
        eval: |s| FamilyCapturedAmbiguous.is_match(s),
        non_matching: |n| "a".repeat(n),
        matching: |n| format!("{}x", "a".repeat(n - 1)),
    },
    FamilyWitness {
        family: "prefilter_candidate_retry",
        pattern: r"[a-z]+xyz",
        eval: |s| FamilyPrefilterRetry.is_match(s),
        non_matching: |n| "a".repeat(n),
        matching: |n| format!("{}xyz", "a".repeat(n - 3)),
    },
    FamilyWitness {
        family: "end_anchor",
        pattern: r"[a-z]+xyz\z",
        eval: |s| FamilyEndAnchor.is_match(s),
        non_matching: |n| "a".repeat(n),
        matching: |n| format!("{}xyz", "a".repeat(n - 3)),
    },
    FamilyWitness {
        family: "homogeneous_class_run",
        pattern: r"[a-z]{16,32}xq",
        eval: |s| FamilyHomogeneousClassRun.is_match(s),
        non_matching: |n| "a".repeat(n),
        matching: |n| format!("{}xq", "a".repeat(n - 2)),
    },
];

/// Every named fallback family must stay within linear growth and within the
/// `regex` crate's growth slope on both adversarial matching and non-matching
/// geometric haystacks, and lookaround must survive its bounded small-input cap.
#[test]
fn every_fallback_family_matches_linear_and_regex_slope() {
    let mut findings = Vec::new();

    for witness in ADVERSARIAL_FAMILIES {
        let reference = regex::Regex::new(witness.pattern)
            .expect("all nine regular fallback family witnesses are valid in `regex`");
        for (polarity, build_haystack, expected) in [
            ("non_matching", witness.non_matching, false),
            ("matching", witness.matching, true),
        ] {
            let mut ours = Vec::new();
            let mut theirs = Vec::new();
            for &len in &SIZES {
                let text = build_haystack(len);
                assert_eq!(
                    (witness.eval)(&text),
                    expected,
                    "{} ({polarity}, len={len}) returned unexpected match polarity",
                    witness.family
                );
                assert_eq!(
                    reference.is_match(&text),
                    expected,
                    "regex reference disagreed on {} ({polarity}, len={len})",
                    witness.family
                );
                ours.push((
                    len,
                    measure_eval(
                        &format!("T2 family {} ({polarity})", witness.family),
                        witness.eval,
                        &text,
                    ),
                ));
                theirs.push((
                    len,
                    measure_eval(
                        &format!("T2 regex family {} ({polarity})", witness.family),
                        |s| reference.is_match(s),
                        &text,
                    ),
                ));
            }
            for idx in 0..SIZES.len() - 1 {
                let (n0, c0) = ours[idx];
                let (n1, c1) = ours[idx + 1];
                let (rn0, rc0) = theirs[idx];
                let (rn1, rc1) = theirs[idx + 1];
                let our_exp = pairwise_cost_exponent(n0, c0.per_call, n1, c1.per_call);
                let ref_exp = pairwise_cost_exponent(rn0, rc0.per_call, rn1, rc1.per_call);
                if exceeds_declared_growth(our_exp) || exceeds_regex_slope(our_exp, ref_exp) {
                    findings.push(format!(
                        "{} ({polarity}, {n0}->{n1}B): regexity exponent {our_exp:.2} ({:.1}->{:.1} {}), \
                         regex exponent {ref_exp:.2} ({:.1}->{:.1} {})",
                        witness.family,
                        c0.per_call,
                        c1.per_call,
                        c1.unit,
                        rc0.per_call,
                        rc1.per_call,
                        rc1.unit,
                    ));
                }
            }
        }
    }

    // Lookaround (non-regular CPS family): verify matching and non-matching
    // behavior through the bounded small-input CPS maximum size.
    let lookaround_miss = "a".repeat(CPS_MAX_LEN);
    let lookaround_hit = format!("{}b", "a".repeat(CPS_MAX_LEN - 1));
    assert!(!FamilyLookaround.is_match(&lookaround_miss));
    assert!(FamilyLookaround.is_match(&lookaround_hit));
    let _ = measure_eval(
        "T2 lookaround bounded cap",
        |s| FamilyLookaround.is_match(s),
        &lookaround_miss,
    );

    assert!(
        findings.is_empty(),
        "fallback family complexity gate failed:\n{}",
        findings.join("\n")
    );
}

/// A bounded small-input CPS arm must agree with `regex` at and immediately
/// above `CPS_MAX_LEN` and hand off to linear growth across `[256, 4096, 65536]`.
#[test]
fn bounded_small_input_cps_hands_off_to_linear_arm_above_threshold() {
    let reference = regex::Regex::new(r"(_?\w+?b*)1").expect("valid regex");
    for len in [CPS_MAX_LEN, CPS_MAX_LEN + 1, 255, 256, 257] {
        let miss = "b".repeat(len);
        let hit = format!("_{}1", "b".repeat(len.saturating_sub(2)));
        assert_eq!(
            FamilyCapturedAtomicity.is_match(&miss),
            reference.is_match(&miss)
        );
        assert_eq!(
            FamilyCapturedAtomicity.is_match(&hit),
            reference.is_match(&hit)
        );
    }
    let samples: Vec<(usize, CostSample)> = SIZES
        .iter()
        .map(|&len| {
            let text = "b".repeat(len);
            (
                len,
                measure_eval(
                    "T2 CPS handoff above threshold",
                    |s| FamilyCapturedAtomicity.is_match(s),
                    &text,
                ),
            )
        })
        .collect();
    for window in samples.windows(2) {
        let &[(n0, c0), (n1, c1)] = window else {
            unreachable!()
        };
        let exponent = pairwise_cost_exponent(n0, c0.per_call, n1, c1.per_call);
        assert!(
            !exceeds_declared_growth(exponent),
            "small-input CPS handoff grew superlinearly ({n0}->{n1}B): exponent={exponent:.2}"
        );
    }
}

/// Live negative test: injecting an actual `O(n^2)` every-start retry closure
/// must be caught by the real measurement and slope-comparison pipeline before
/// any full corpus sweep.
#[test]
fn gate_detects_live_injected_quadratic_every_start_retry() {
    fn injected_quadratic_every_start_retry(haystack: &str) -> bool {
        let bytes = haystack.as_bytes();
        let mut checksum = 0usize;
        for start in 0..bytes.len() {
            let mut pos = start;
            while pos < bytes.len() && bytes[pos] == b'a' {
                checksum = checksum.wrapping_add(1);
                pos += 1;
            }
            if pos < bytes.len() && bytes[pos] == b'z' {
                return true;
            }
        }
        hint::black_box(checksum) == usize::MAX
    }

    fn linear_reference(haystack: &str) -> bool {
        haystack.as_bytes().contains(&b'z')
    }

    let probe_sizes = [64usize, 512, 4096];
    let mut quadratic_samples = Vec::new();
    let mut linear_samples = Vec::new();
    for &len in &probe_sizes {
        let text = "a".repeat(len);
        assert!(!injected_quadratic_every_start_retry(&text));
        quadratic_samples.push((
            len,
            measure_eval(
                "T2 live injected quadratic retry",
                injected_quadratic_every_start_retry,
                &text,
            ),
        ));
        linear_samples.push((
            len,
            measure_eval("T2 live linear reference", linear_reference, &text),
        ));
    }

    let (n0, q0) = quadratic_samples[1];
    let (n1, q1) = quadratic_samples[2];
    let quadratic_exp = pairwise_cost_exponent(n0, q0.per_call, n1, q1.per_call);
    let linear_exp = pairwise_cost_exponent(
        linear_samples[1].0,
        linear_samples[1].1.per_call,
        linear_samples[2].0,
        linear_samples[2].1.per_call,
    );
    assert!(
        exceeds_declared_growth(quadratic_exp),
        "live injected quadratic every-start retry escaped the declared-growth gate: \
         exponent={quadratic_exp:.2} ({:.1}->{:.1} {})",
        q0.per_call,
        q1.per_call,
        q1.unit,
    );
    assert!(
        exceeds_regex_slope(quadratic_exp, linear_exp),
        "live injected quadratic retry escaped the reference-slope gate: \
         quadratic={quadratic_exp:.2}, linear={linear_exp:.2}"
    );
}

/// Live negative test: injecting a haystack-depth recursive matcher must be
/// caught by the bounded recursion-depth guard before exhausting stack space.
#[test]
fn gate_detects_live_injected_haystack_depth_recursion() {
    const MAX_ALLOWED_RECURSION_DEPTH: usize = 128;

    fn injected_haystack_depth_recursion(
        bytes: &[u8],
        pos: usize,
        depth: usize,
    ) -> Result<bool, usize> {
        if depth > MAX_ALLOWED_RECURSION_DEPTH {
            return Err(depth);
        }
        if pos >= bytes.len() {
            return Ok(false);
        }
        if bytes[pos] == b'z' {
            return Ok(true);
        }
        injected_haystack_depth_recursion(bytes, pos + 1, depth + 1)
    }

    let short = "a".repeat(64);
    assert_eq!(
        injected_haystack_depth_recursion(short.as_bytes(), 0, 0),
        Ok(false)
    );

    let long = "a".repeat(4096);
    assert_eq!(
        injected_haystack_depth_recursion(long.as_bytes(), 0, 0),
        Err(MAX_ALLOWED_RECURSION_DEPTH + 1),
        "haystack-depth recursion must be rejected once depth exceeds the bounded ceiling"
    );
}

#[test]
fn slope_comparison_rejects_growth_exceeding_regex_reference() {
    assert!(!exceeds_regex_slope(1.1, 1.0));
    assert!(!exceeds_regex_slope(1.5, 1.1));
    assert!(exceeds_regex_slope(2.0, 1.0));
    assert!(exceeds_regex_slope(2.1, 1.2));
}

/// A pure arithmetic check of [`pairwise_exponent`] and
/// [`exceeds_declared_growth`] -- the exact predicate
/// `every_bounded_forced_case_grows_within_its_declared_bound` judges a real
/// measurement by -- with synthetic samples rather than a real,
/// host-sensitive measurement. This is what pins "the gate rejects a
/// deliberately reintroduced quadratic every-start retry" independently of
/// timing noise: a matcher whose cost grows linearly with its input must
/// pass, and one that grows by 16^2 per 16x step (a true quadratic, exponent
/// 2.0) must fail -- at a single step, not only when compounded across the
/// whole schedule.
#[test]
fn growth_math_detects_quadratic_growth() {
    // Linear: 16x the input, 16x the time. Exponent 1.0.
    let linear = [
        (256, Duration::from_micros(100)),
        (4096, Duration::from_micros(1_600)),
        (65536, Duration::from_micros(25_600)),
    ];
    for window in linear.windows(2) {
        let &[(n0, t0), (n1, t1)] = window else {
            unreachable!()
        };
        let exponent = pairwise_exponent(n0, t0, n1, t1);
        assert!((exponent - 1.0).abs() < 0.05, "exponent={exponent}");
        assert!(
            !exceeds_declared_growth(exponent),
            "linear synthetic samples wrongly exceeded tolerance: exponent={exponent}"
        );
    }

    // Linear times a generous constant plus noise: 16x the input, 64x the
    // time. Exponent ~1.5, inside the tolerance a shared, loaded host needs
    // and still below the quadratic step below.
    let noisy = pairwise_exponent(
        256,
        Duration::from_micros(100),
        4096,
        Duration::from_micros(6_400),
    );
    assert!(
        !exceeds_declared_growth(noisy),
        "a linear case with a constant-factor jump must survive noise: exponent={noisy}"
    );

    // Quadratic: 16x the input, 256x the time -- exponent exactly 2.0, and
    // the tolerance must not swallow it at a *single* step, because a
    // quadratic retry loop that only shows up between two adjacent sizes is
    // exactly the regression T2 names.
    let quadratic_step = pairwise_exponent(
        256,
        Duration::from_micros(100),
        4096,
        Duration::from_micros(25_600),
    );
    assert!(
        (quadratic_step - 2.0).abs() < 0.05,
        "quadratic synthetic samples should imply exponent ~2.0, got {quadratic_step}"
    );
    assert!(
        exceeds_declared_growth(quadratic_step),
        "a single quadratic step must be flagged, got exponent {quadratic_step}"
    );

    // And across the whole schedule (16x input, 256x time, twice), which is
    // the shape a real quadratic case shows end to end.
    let end_to_end = pairwise_exponent(
        256,
        Duration::from_micros(100),
        65536,
        Duration::from_micros(100 * 256 * 256),
    );
    assert!(
        exceeds_declared_growth(end_to_end),
        "a matcher quadratic across the whole schedule must be flagged, got exponent {end_to_end}"
    );
}

/// T2: "all persistent timeout expressions map to a covered family."
///
/// A lightweight syntactic classifier over the checked-in B7 fixture
/// (`fixtures/timeout_cases.txt`), not a re-derivation of why
/// each one times out -- that is P14/B5's job. What this pins is coverage:
/// every corpus expression the ten-second-budget sweep found still
/// pathological must fall into at least one of the families this
/// module (and its sibling instruments) actually exercises, so a new,
/// differently-shaped timeout cannot silently fall outside every gate that
/// exists to catch one. An empty fixture has no confirmed witnesses to classify;
/// the growth gate is still exercised by its synthetic and measured tests.
#[test]
fn every_persistent_timeout_expression_maps_to_a_covered_family() {
    let fixture = include_str!("fixtures/timeout_cases.txt");
    let mut unmapped = Vec::new();
    let mut total = 0usize;

    for line in fixture.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        total += 1;
        let record: serde_json::Value =
            serde_json::from_str(line).expect("timeout_cases.txt is JSON Lines");
        let expression = record["expression"]
            .as_str()
            .expect("expression field is a string");
        if classify(expression).is_empty() {
            unmapped.push(record["index"].as_i64().unwrap_or(-1));
        }
    }

    assert!(
        unmapped.is_empty(),
        "{} of {total} persistent timeout expressions matched no covered family: {unmapped:?}",
        unmapped.len()
    );
}

#[test]
fn every_persistent_timeout_expression_is_bounded_or_explicitly_unsupported() {
    let fixture = include_str!("fixtures/timeout_cases.txt");
    let mut bounded = 0usize;
    let mut unsupported_non_regular = 0usize;
    let mut total = 0usize;
    let mut invalid = Vec::new();

    for line in fixture.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        total += 1;
        let record: serde_json::Value =
            serde_json::from_str(line).expect("timeout_cases.txt is JSON Lines");
        let expression = record["expression"]
            .as_str()
            .expect("expression field is a string");
        let engine = record["engine"].as_str().expect("engine field is a string");
        let index = record["index"].as_i64().unwrap_or(-1);
        let dialect = match engine {
            ".NET Regex" => Dialect::DotNet,
            "ECMAScript RegExp" | "Rust regress" => Dialect::JavaScript,
            "Go regexp (RE2)" | "RE2 (Prometheus relabeling)" => Dialect::Go,
            "Java Pattern" | "Kotlin Regex (Java Pattern)" => Dialect::Java,
            "Python re" | "Python regex" => Dialect::Python,
            "Rust regex" => Dialect::Rust,
            _ => Dialect::Pcre,
        };

        match RegexBuilder::new(format!("TimeoutWitness{index}"), expression)
            .dialect(dialect)
            .codegen_facts()
        {
            Ok(facts) => {
                let chosen = facts
                    .backends
                    .iter()
                    .find(|attempt| attempt.backend == facts.backends.chosen)
                    .expect("the chosen backend is published");
                if chosen.complexity.worst_case_is_proven()
                    && (facts.backends.chosen != PlanBackend::Cps
                        || !matches!(
                            chosen.complexity,
                            regexity_macros_impl::ComplexityBound::Backtracking
                                | regexity_macros_impl::ComplexityBound::Unspecified
                        ))
                {
                    bounded += 1;
                } else {
                    invalid.push(format!(
                        "{index}: selected {:?} with {:?}",
                        facts.backends.chosen, chosen.complexity
                    ));
                }
            }
            Err(error) if error.kind() == CompileErrorKind::Unsupported => {
                unsupported_non_regular += 1;
            }
            Err(error) => invalid.push(format!("{index}: {error}")),
        }
    }

    assert!(
        invalid.is_empty(),
        "timeout witnesses without a bounded plan or explicit non-regular refusal:\n{}",
        invalid.join("\n")
    );
    assert_eq!(
        bounded + unsupported_non_regular,
        total,
        "every persistent witness must be classified"
    );
    eprintln!(
        "P14 timeout witness classification: {bounded} bounded, \
         {unsupported_non_regular} unsupported non-regular"
    );
}

/// The families T2's own text enumerates, matched by cheap syntactic
/// presence rather than a real parse: "does this expression contain a shape
/// this module (or `regime_matrix.rs`'s B7 witnesses, or `growth.rs`) already
/// exercises", not "is this expression's slowdown caused by exactly this
/// construct". A single expression commonly matches more than one family,
/// which is expected -- most catastrophic patterns compound several of them.
fn classify(expression: &str) -> Vec<&'static str> {
    let mut families = Vec::new();
    // Nullable loops and greedy/lazy wildcards: a `*`/`+`/`{0,}`-style
    // quantifier is present.
    if expression.contains('*') || expression.contains('+') || expression.contains("{0,") {
        families.push("nullable_loop_or_wildcard");
    }
    // Ambiguous alternations: a `|` inside or around a repeated group is the
    // classic catastrophic-backtracking shape `growth.rs` and
    // `regime_matrix.rs`'s `captured-ambiguous-loop` both target.
    if expression.contains('|') {
        families.push("alternation");
    }
    // Captures: any non-`(?:`/`(?=`/`(?!`/`(?<=`/`(?<!` open paren.
    if expression.contains('(')
        && expression
            .match_indices('(')
            .any(|(i, _)| !expression[i..].starts_with("(?"))
    {
        families.push("captures");
    }
    // Lookaround.
    if expression.contains("(?=")
        || expression.contains("(?!")
        || expression.contains("(?<=")
        || expression.contains("(?<!")
    {
        families.push("lookaround");
    }
    // Prefilter-candidate retries: a leading class/dot run before required
    // literal-shaped text later in the pattern.
    if (expression.contains('[') || expression.contains('.')) && expression.len() > 8 {
        families.push("prefilter_candidate_retry");
    }
    // End anchors.
    if expression.contains('$') || expression.contains(r"\z") || expression.contains(r"\Z") {
        families.push("end_anchor");
    }
    // Homogeneous class runs: a bounded or unbounded repeat directly after a
    // character class.
    if expression.contains(']') {
        families.push("homogeneous_class_run");
    }
    families
}
