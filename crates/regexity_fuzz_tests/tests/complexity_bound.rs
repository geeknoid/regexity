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

#![allow(missing_docs, clippy::panic, clippy::unwrap_used, reason = "test code")]

use std::time::{Duration, Instant};

use regexity_fuzz_tests::{BACKEND_GROWTH_CASES, GrowthCase, watchdog};
use regexity_macros_impl::dialect::Dialect;
use regexity_macros_impl::{CompileErrorKind, PlanBackend, RegexBuilder};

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
/// `tools/expression-bench/calibrate_plans.py`'s own
/// `BOUNDED_COMPLEXITY_MARKERS` applies the same rule to the `--backends`
/// dump, which is text and has no flag to read.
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
        .filter(|c| c.is_ascii_alphanumeric())
        .take(4)
        .collect();
    let sample = if sample.is_empty() {
        "a".to_owned()
    } else {
        sample
    };
    let mut text = String::with_capacity(len);
    while text.len() + sample.len() + 1 <= len {
        text.push_str(&sample);
        text.push(FILLER);
    }
    while text.len() < len {
        text.push(FILLER);
    }
    text
}

/// Time one evaluation, guarded by the watchdog as T2's emergency ceiling.
fn time_one(case: &GrowthCase, text: &str) -> Duration {
    let _guard = watchdog::Guard::enter(|| {
        format!(
            "T2 growth probe: backend={} complexity={} {}",
            case.forced_backend, case.complexity_bound, case.pattern,
        )
    });
    std::hint::black_box((case.eval)(std::hint::black_box(text)));
    let start = Instant::now();
    let mut repetitions = 0u32;
    loop {
        std::hint::black_box((case.eval)(std::hint::black_box(text)));
        repetitions += 1;
        let elapsed = start.elapsed();
        if elapsed >= Duration::from_millis(1) || repetitions == 1_000_000 {
            return elapsed / repetitions;
        }
    }
}

/// Growth exponent implied by two `(size, duration)` samples: `log(t1/t0) /
/// log(n1/n0)`. `SIZES`'s fixed 16x ratio between adjacent points means this
/// is always well-conditioned (never a near-1.0 ratio dividing by
/// near-zero).
fn pairwise_exponent(n0: usize, t0: Duration, n1: usize, t1: Duration) -> f64 {
    let ratio_n = (n1 as f64 / n0 as f64).ln();
    let ratio_t = (t1.as_secs_f64().max(1e-9) / t0.as_secs_f64().max(1e-9)).ln();
    ratio_t / ratio_n
}

/// The declared-bound-implied exponent a linear (or linear-times-a-constant)
/// backend should show: `O(n)` work over an `O(n)`-sized haystack is
/// exponent 1, regardless of the constant the "times states" part of the
/// bound contributes (a constant factor does not change the *growth rate*).
const LINEAR_EXPONENT: f64 = 1.0;

#[test]
fn every_bounded_forced_case_grows_within_its_declared_bound() {
    let mut checked = 0usize;
    let mut findings = Vec::new();

    for case in BACKEND_GROWTH_CASES {
        if !is_bounded(case) {
            continue; // Handled by `an_unbounded_forced_case_stays_within_its_declared_maximum_size`.
        }
        for dense in [false, true] {
            let mut samples = Vec::new();
            for &len in &SIZES {
                let text = haystack(case, len, dense);
                samples.push((len, time_one(case, &text)));
            }
            checked += 1;
            for window in samples.windows(2) {
                let &[(n0, t0), (n1, t1)] = window else {
                    unreachable!("windows(2) always yields two elements")
                };
                let exponent = pairwise_exponent(n0, t0, n1, t1);
                if exceeds_declared_growth(exponent) {
                    findings.push(format!(
                        "{} ({}, {}, dense={dense}): {n0}B took {t0:?}, {n1}B took {t1:?}, \
                         implied exponent {exponent:.2} exceeds linear ({LINEAR_EXPONENT}) + \
                         tolerance ({GROWTH_TOLERANCE})",
                        case.pattern, case.forced_backend, case.complexity_bound,
                    ));
                }
            }
        }
    }

    assert!(checked > 0, "no bounded forced case was available to check");
    assert!(
        findings.is_empty(),
        "{} case(s) grew faster than their declared bound allows:\n\n{}",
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
            // The watchdog inside `time_one` is the whole check here: T2
            // asks only that a declared-unbounded arm survive its declared
            // maximum size, not that it grow at any particular rate.
            let _ = time_one(case, &text);
        }
    }
    assert!(
        checked > 0,
        "no unbounded forced case was available to check"
    );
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
/// (`tools/expression-bench/timeout_cases.txt`), not a re-derivation of why
/// each one times out -- that is P14/B5's job. What this pins is coverage:
/// every corpus expression the ten-second-budget sweep found still
/// pathological must fall into at least one of the families this
/// module (and its sibling instruments) actually exercises, so a new,
/// differently-shaped timeout cannot silently fall outside every gate that
/// exists to catch one. An empty fixture has no confirmed witnesses to classify;
/// the growth gate is still exercised by its synthetic and measured tests.
#[test]
fn every_persistent_timeout_expression_maps_to_a_covered_family() {
    let fixture = include_str!("../../../tools/expression-bench/timeout_cases.txt");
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
    let fixture = include_str!("../../../tools/expression-bench/timeout_cases.txt");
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
