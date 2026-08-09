//! Searches the pattern pool for super-polynomial backtracking.
//!
//! The differential drivers in [`crate`] ask whether a matcher gives the *right*
//! answer. This asks whether it gives one *in time*, which is a different
//! failure and needs a different search: a blowup is a property of a
//! (pattern, haystack) pair, and the pair is found by growing the haystack
//! rather than by comparing against an oracle.
//!
//! # Why growth rate and not a duration
//!
//! A threshold on wall time measures the machine as much as the matcher — it
//! fires on a loaded runner and passes on a fast one, so it is either flaky or
//! useless. The *order* of growth does not have that problem. Doubling the input
//! multiplies a quadratic by 4 and a quartic by 16, and no amount of scheduler
//! noise turns one into the other. So this fits an exponent and thresholds on
//! that, and every constant factor — machine, build profile, contention —
//! cancels out of the fit.
//!
//! # Why wall time and not a step counter
//!
//! Counting backtracking steps directly would be better still, and there is
//! nowhere to count them. `regexity` compiles a pattern to straight-line Rust
//! with no interpreter loop and no central dispatch point, so a counter would
//! have to be emitted into every generated function. That changes the generated
//! code this instrument exists to measure, and moves the code-size gate. Timing
//! is the available proxy, and taking an exponent from it recovers most of what
//! a step count would have given.
//!
//! # Why `O(n^2)` is the floor
//!
//! An unanchored search tries every starting position, and each start can cost
//! `O(n)` even when every loop in the pattern is atomic. Quadratic is therefore
//! the price of admission and not a defect; [`EXPONENT_LIMIT`] sits above it
//! with enough margin that a noisy fit cannot cross on its own.
//!
//! # Why haystacks are searched and not just lengths
//!
//! This is the lesson of the pattern that motivated COR1. At the same pattern
//! and the same 130-byte length it took 307 µs on `"aaa…"` and about 5 s on a
//! run of `b` — four orders of magnitude apart, with the length held constant.
//! Growing one arbitrary haystack would have found nothing. So the seed is
//! searched first, over an alphabet taken from the pattern's own text, and only
//! the worst seed found is grown.

use std::hint;

use std::fmt::Write as _;
use std::time::{Duration, Instant};

use crate::{Case, watchdog};

/// Growth exponent at which a case is reported.
///
/// Quadratic is the floor (see the module docs), so this allows a full extra
/// order of margin before calling anything a defect. The blowups found so far
/// are not close to the line: the COR1 pattern fitted near 4, and an exponential
/// fits arbitrarily high because it is not a polynomial at all.
pub const EXPONENT_LIMIT: f64 = 3.0;

/// Shortest haystack in the growth schedule.
///
/// Long enough that a matcher's fixed overhead is not most of the measurement,
/// short enough that a quartic at the top of the schedule is still bearable.
/// Note that each sample is a whole [`crate::Snap`] -- `find_iter` and captures,
/// not just `is_match` -- so it costs several times what a bare match probe
/// would, and the schedule has to be sized for that.
///
/// Sixteen rather than thirty-two because the *number of points the schedule can
/// afford* is what limits this instrument's resolution, and a slow build cannot
/// afford many. Separating `n^3` from `n^4` over a single doubling means telling
/// 8x from 16x -- a factor of two, which contention on a shared runner eats. Over
/// two doublings it is 64x against 256x, which nothing eats. Starting one
/// doubling lower buys that second interval for a quarter of the cost of adding
/// one at the top, and a quartic in a debug build cannot pay for the top.
const BASE_LEN: usize = 16;

/// Number of doublings measured from [`BASE_LEN`].
///
/// Four points is the least that distinguishes a fit from a straight line
/// through noise, and each additional one costs `2^exponent` times the last.
/// Five, with [`BASE_LEN`] halved, keeps the top of the schedule where it was
/// (256 bytes) while adding the cheap point at the bottom.
const DOUBLINGS: usize = 5;

/// Length at which candidate seeds are screened against each other.
///
/// Deliberately far below the bottom of the growth schedule: screening runs once
/// per seed, so it is the pass most exposed to a pathological pattern, and at a
/// quartic 32 bytes costs 1/256th of 128. `(?:([ab]+)\1)+c` is the case that set
/// it — 4.9 ms at 32 bytes and 395 *seconds* at 64. Left at 32 when [`BASE_LEN`]
/// dropped to 16: seeds are ranked against each other, and the ranking wants the
/// longest haystack the screen can afford, not the cheapest.
const SCREEN_LEN: usize = 32;

/// How much of the growth [`EXPONENT_LIMIT`] permits a sample may exceed before
/// the schedule stops.
///
/// # Why a ratio and not a duration
///
/// The module docs open by rejecting wall-clock thresholds outright, and the
/// exponent fit honours that because every constant factor cancels out of a
/// slope. The two ceilings this replaces did not: they compared a duration
/// against a fixed 250 ms and 750 ms, so a debug build crossed them on cases that
/// are perfectly healthy and stayed under them on cases that are not.
/// `cargo test -p regexity_fuzz_tests --test growth` therefore passed in release and
/// failed in debug on a clean checkout, with `ci.yml` running it in debug.
///
/// Calibrating against some *other* healthy matcher does not fix it, because
/// debug penalties differ materially by code path. The case's own base
/// measurement has no such problem: it measures the same work on the same path,
/// only shorter. A threshold on that ratio is therefore stable across profiles,
/// which is exactly the property the module docs claim.
///
/// # Why the allowance grows with the haystack
///
/// A flat ratio would have to sit above the *total* growth an acceptable case
/// shows across the whole schedule (a linear matcher spends 16x more at the top
/// than at the bottom) and below the growth a bad one shows across a *single*
/// doubling. Those two do not leave room. Scaling the allowance by
/// `(len / BASE_LEN)^EXPONENT_LIMIT` removes the conflict: it asks the same
/// question at every length -- has this case already outgrown the exponent the
/// fit would report it for? -- so a linear matcher at the top of the schedule
/// sits 64x under the line instead of just over it.
const CAP_SLACK: f64 = 2.0;

/// Measurements below this are mostly timer resolution and scheduler noise, and
/// including them in the fit produces meaningless exponents.
///
/// It also floors the unit the allowance multiplies, so a base measurement that
/// is itself pure noise cannot produce a ceiling made of noise.
///
/// Unlike the allowance this *is* absolute, and correctly so: it is a property
/// of the clock rather than of the matcher, and an optimised build does not make
/// `Instant::now` more precise.
const NOISE_FLOOR: Duration = Duration::from_micros(20);

/// Hang guard: a sample this slow stops the schedule whatever its growth says.
///
/// This is not a verdict and [`probe`] never reports on it -- that is
/// [`outgrew_the_cap`]'s job. It exists only because a ratio ceiling bounds the
/// *shape* of the schedule and not its cost: it stops the run one sample after
/// growth turns bad, and if the base measurement is already large that one
/// sample can be enormous. Without it a quartic case can reach a sample that
/// trips the watchdog, aborting the process instead of reporting a finding.
///
/// Half the watchdog's own budget, expressed in terms of it so that raising one
/// raises the other. Half rather than a smaller fraction because [`projection`]
/// already keeps the schedule from *taking* a sample it expects to be
/// expensive: this only has to absorb the error in that estimate, and the
/// watchdog scopes its guard per evaluation, so a sample landing at twice its
/// projection still finishes inside the budget.
///
/// Set to a fifth it was too tight in the other direction -- the quartic anchor
/// in `tests/growth.rs` stopped after two points in a debug build, too few for a
/// fit, and had to be reported on the allowance alone at a ratio of 17.5 against
/// a line at 16. That is a coin toss, and it flipped about one run in twelve.
fn safety_cap() -> Duration {
    Duration::from_millis(watchdog::case_timeout_ms() / 2)
}

/// What the next doubling would cost, extrapolated from the last one.
///
/// A ceiling on the sample just taken is a ceiling applied one sample too late:
/// it stops the schedule *after* the expensive measurement, and on a quartic the
/// measurement after the one that trips it costs sixteen times as much. In a
/// debug build that is the difference between a finding and a watchdog abort,
/// which kills the process and reports nothing.
///
/// Extrapolating the observed ratio forward moves the decision in front of the
/// cost. It is deliberately naive -- one ratio, no fit -- because it guards
/// against a cost and not a verdict, and because the ratio it uses is the one
/// quantity here that a slow machine does not distort.
///
/// [`Duration::ZERO`] before there are two points to extrapolate from, so the
/// schedule always takes its second sample.
fn projection(samples: &[(usize, f64)]) -> Duration {
    let [.., (_, prev), (_, last)] = samples else {
        return Duration::ZERO;
    };
    let prev = prev.max(NOISE_FLOOR.as_secs_f64());
    Duration::try_from_secs_f64(last * (last / prev)).unwrap_or(Duration::MAX)
}

/// The unit the allowance is measured in: the case's own base measurement,
/// floored at [`NOISE_FLOOR`].
fn unit(samples: &[(usize, f64)]) -> f64 {
    samples
        .first()
        .map_or(0.0, |&(_, s)| s)
        .max(NOISE_FLOOR.as_secs_f64())
}

/// Whether the last measurement has already outgrown what [`EXPONENT_LIMIT`]
/// permits at its length, with [`CAP_SLACK`] to spare.
fn outgrew_the_cap(samples: &[(usize, f64)]) -> bool {
    let u = unit(samples);
    samples.len() > 1
        && samples.last().is_some_and(|&(n, s)| {
            let doublings = f64::from(u32::try_from((n / BASE_LEN).max(1)).unwrap_or(u32::MAX));
            #[expect(
                clippy::suboptimal_flops,
                reason = "EXPONENT_LIMIT is a tunable f64, not a fixed integer power"
            )]
            let allowance = u * doublings.powf(EXPONENT_LIMIT) * CAP_SLACK;
            s > allowance
        })
}

/// Distinct characters taken from a pattern, capped so the screening pass stays
/// bounded on a pattern with a large literal alphabet.
const MAX_ALPHABET: usize = 10;

/// A case whose cost grows faster than [`EXPONENT_LIMIT`] allows.
#[derive(Debug)]
pub struct Finding {
    /// The pattern text, as compiled.
    pub pattern: &'static str,
    /// The repeating unit whose growth was measured. The haystack at length `n`
    /// is this repeated until it reaches `n` bytes.
    pub seed: String,
    /// Least-squares slope of `ln(time)` against `ln(length)`.
    ///
    /// `None` when the case was reported for outgrowing its allowance outright
    /// and stopped before enough points cleared the noise floor to fit one.
    pub exponent: Option<f64>,
    /// The `(length, seconds)` pairs the fit was taken over.
    pub samples: Vec<(usize, f64)>,
}

impl Finding {
    /// A report naming the pattern, the seed, and the measurements behind it.
    ///
    /// Everything needed to reproduce it by hand, because a growth finding is
    /// useless without the haystack that provoked it.
    #[must_use]
    pub fn describe(&self) -> String {
        let growth = self.exponent.map_or_else(
            || "grows too fast to fit an exponent".to_string(),
            |e| format!("grows as ~n^{e:.1}"),
        );
        let mut s = format!(
            "pattern {:?} {growth} on haystacks of {:?} repeated \
             (the ceiling is n^{EXPONENT_LIMIT:.1}; an unanchored search already costs n^2)\n",
            self.pattern, self.seed
        );
        for (n, secs) in &self.samples {
            let _ = writeln!(s, "  n={n:<6} {:>10.3} ms", secs * 1e3);
        }
        s
    }
}

/// Characters worth building a haystack out of, taken from the pattern's text.
///
/// Crude on purpose: it reads the pattern as text rather than parsing it, so a
/// class like `[a-c]` contributes `a` and `c` but not `b`. Precision is not what
/// makes this work — a blowup needs a haystack the pattern's loops *overlap* on,
/// and any character the pattern mentions is a candidate for that. Missing `b`
/// costs nothing as long as some overlapping character is found, and adding
/// characters the pattern cannot match only wastes a screening measurement.
#[must_use]
pub(crate) fn alphabet(pattern: &str) -> Vec<char> {
    let mut out: Vec<char> = Vec::new();
    let mut chars = pattern.chars();
    while let Some(c) = chars.next() {
        // An escape's payload is a class name (`\d`) or an escaped literal
        // (`\.`) far more often than something worth repeating, and the class
        // names are covered by the generic seeds appended below.
        if c == '\\' {
            let _ = chars.next();
            continue;
        }
        if !c.is_alphanumeric() && c != '_' {
            continue;
        }
        if !out.contains(&c) {
            out.push(c);
        }
        if out.len() == MAX_ALPHABET {
            break;
        }
    }
    // Generic fallbacks, so a pattern written entirely in classes and escapes
    // (`\d+\w*\s`) still gets plausible haystacks. Each covers one of the common
    // class families.
    for c in ['a', '0', ' ', '_'] {
        if out.len() < MAX_ALPHABET + 4 && !out.contains(&c) {
            out.push(c);
        }
    }
    out
}

/// The repeating units to try for a pattern.
///
/// Singles first, then pairs. Pairs matter because some patterns only become
/// ambiguous on an alternating input — a body that can match either character
/// has more ways to divide `"abab…"` than `"aaaa…"` — and they are drawn from
/// the first few characters only, since the pair count is quadratic.
#[must_use]
pub fn seeds(pattern: &str) -> Vec<String> {
    let alpha = alphabet(pattern);
    let mut out: Vec<String> = alpha.iter().map(ToString::to_string).collect();
    for a in alpha.iter().take(4) {
        for b in alpha.iter().take(4) {
            if a != b {
                out.push(format!("{a}{b}"));
            }
        }
    }
    out
}

/// A haystack of `seed` repeated to at least `n` bytes, truncated on a character
/// boundary.
fn haystack(seed: &str, n: usize) -> String {
    let mut s = seed.repeat(n / seed.len().max(1) + 1);
    let cut = (0..=n.min(s.len()))
        .rev()
        .find(|&i| s.is_char_boundary(i))
        .unwrap_or(0);
    s.truncate(cut);
    s
}

/// Time one evaluation, taking the fastest of `reps`.
///
/// The minimum rather than the mean: every source of error here is additive and
/// one-sided (preemption, cache eviction, frequency scaling), so the fastest run
/// is the least contaminated. A mean would drag the whole schedule toward
/// whatever else the machine was doing.
///
/// The watchdog guard is entered per *evaluation* rather than around the
/// schedule, because a single un-interruptible call is the only thing it can
/// help with. Scoped any wider it would fire on a case that is merely slow at
/// several lengths -- which is the normal way this instrument finds something,
/// not a malfunction.
fn time(eval: fn(&str) -> crate::Snap, h: &str, reps: usize, label: &str) -> Duration {
    let mut best = Duration::MAX;
    for _ in 0..reps.max(1) {
        let _guard =
            watchdog::Guard::enter(|| format!("growth probe of {label:?} on {} bytes", h.len()));
        let started = Instant::now();
        let snap = eval(h);
        let took = started.elapsed();
        // Keep the result observable so nothing here can be optimized away.
        hint::black_box(&snap);
        best = best.min(took);
    }
    best
}

/// Least-squares slope of `ln(secs)` against `ln(len)`.
///
/// Returns `None` when fewer than three points clear the noise floor, because a
/// slope through two points is not evidence of anything.
#[expect(
    clippy::cast_precision_loss,
    reason = "haystack lengths and sample counts are in the hundreds; every cast here is exact"
)]
fn fit_exponent(samples: &[(usize, f64)]) -> Option<f64> {
    let pts: Vec<(f64, f64)> = samples
        .iter()
        .filter(|&&(_, s)| s > NOISE_FLOOR.as_secs_f64())
        .map(|&(n, s)| ((n as f64).ln(), s.ln()))
        .collect();
    if pts.len() < 3 {
        return None;
    }
    let n = pts.len() as f64;
    let mean_x = pts.iter().map(|p| p.0).sum::<f64>() / n;
    let mean_y = pts.iter().map(|p| p.1).sum::<f64>() / n;
    let num: f64 = pts.iter().map(|p| (p.0 - mean_x) * (p.1 - mean_y)).sum();
    let den: f64 = pts.iter().map(|p| (p.0 - mean_x).powi(2)).sum();
    (den > 0.0).then(|| num / den)
}

/// Grow one seed and fit its exponent.
fn measure(
    eval: fn(&str) -> crate::Snap,
    seed: &str,
    reps: usize,
    label: &str,
) -> (Vec<(usize, f64)>, Option<f64>) {
    let mut samples = Vec::new();
    for k in 0..DOUBLINGS {
        let n = BASE_LEN << k;
        let took = time(eval, &haystack(seed, n), reps, label);
        samples.push((n, took.as_secs_f64()));
        // Stopping here is not giving up: a case this slow has already shown
        // whatever it is going to show, and the next point costs 2^exponent
        // times as much.
        if outgrew_the_cap(&samples) || took > safety_cap() || projection(&samples) > safety_cap() {
            break;
        }
    }
    let e = fit_exponent(&samples);
    (samples, e)
}

/// Search one case for super-polynomial growth.
///
/// Screens every seed at [`SCREEN_LEN`], grows the slowest, and — only if that
/// crosses [`EXPONENT_LIMIT`] — re-measures it with more repetitions before
/// reporting. The confirmation pass is what keeps a one-off scheduling hiccup in
/// the first fit from reaching the caller.
#[must_use]
pub fn probe(case: &Case) -> Option<Finding> {
    // A genuinely exponential pattern cannot be measured out of, because a
    // single `eval` is one un-interruptible call: `(?:([ab]+)\1)+c` answers in
    // 4.9 ms at 32 bytes and takes 395 seconds at 64, so no schedule and no
    // budget can step around it. `time` enters a watchdog guard for exactly that
    // case; it is the only thing that can end one.
    let seeds = seeds(case.pattern);
    let worst = seeds
        .iter()
        .max_by_key(|s| time(case.eval, &haystack(s, SCREEN_LEN), 1, case.pattern))?;

    let (samples, exponent) = measure(case.eval, worst, 2, case.pattern);
    // Outgrowing the cap is a finding on its own. The fit may well
    // be `None` here -- the schedule stops at the cap, often with too few points
    // -- and reporting only what fits would silently drop the worst cases there
    // are.
    let slow = outgrew_the_cap(&samples);
    if !slow && exponent.is_none_or(|e| e <= EXPONENT_LIMIT) {
        return None;
    }

    let (samples2, exponent2) = measure(case.eval, worst, usize::from(!slow) * 2 + 1, case.pattern);
    let slow2 = outgrew_the_cap(&samples2);
    if !slow2 && exponent2.is_none_or(|e| e <= EXPONENT_LIMIT) {
        return None;
    }
    // Report whichever pass measured further, so the evidence in the report is
    // the strongest available rather than merely the most recent.
    let (samples, exponent) = if samples2.len() >= samples.len() {
        (samples2, exponent2)
    } else {
        (samples, exponent)
    };
    Some(Finding {
        pattern: case.pattern,
        seed: worst.clone(),
        // No exponent when the schedule stopped at the cap before three points
        // cleared the noise floor. That is not a missing verdict: it means the
        // growth outran the instrument, which is worse than any number here.
        exponent,
        samples,
    })
}

#[cfg(test)]
mod tests {
    use super::{BASE_LEN, alphabet, fit_exponent, haystack, seeds};

    #[test]
    fn the_alphabet_skips_metacharacters_and_escape_payloads() {
        let a = alphabet(r"[abc]+(b*?\d+)_");
        assert!(a.contains(&'a') && a.contains(&'b') && a.contains(&'c'));
        assert!(!a.contains(&'d'), "`\\d` is an escape, not a literal `d`");
        // Appended unconditionally so a class-only pattern still gets seeds.
        assert!(a.contains(&'0') && a.contains(&' '));
    }

    #[test]
    fn seeds_cover_singles_and_alternating_pairs() {
        let s = seeds("ab");
        assert!(s.contains(&"a".to_string()));
        assert!(s.contains(&"ab".to_string()));
        assert!(!s.contains(&"aa".to_string()), "a pair must alternate");
    }

    #[test]
    fn a_haystack_is_the_seed_repeated_to_length() {
        assert_eq!(haystack("ab", 5), "ababa");
        assert_eq!(haystack("b", 3), "bbb");
        // Multi-byte seeds truncate on a character boundary rather than panic.
        assert!(haystack("é", 5).len() <= 5);
    }

    /// The fit is the whole instrument, so pin it on series whose exponents are
    /// known exactly rather than trusting it on measured data.
    #[test]
    #[expect(
        clippy::cast_precision_loss,
        reason = "the lengths are powers of two in the hundreds; the cast is exact"
    )]
    fn the_fit_recovers_a_known_exponent() {
        for exp in [2.0_f64, 4.0] {
            let samples: Vec<(usize, f64)> = (0..4)
                .map(|k| {
                    let n = 64usize << k;
                    // Normalized so the shortest point is 1 ms, well clear of the
                    // noise floor; the fit depends on the ratios, not the scale.
                    (n, (n as f64 / BASE_LEN as f64).powf(exp) * 1e-3)
                })
                .collect();
            let got = fit_exponent(&samples).expect("four points clear the floor");
            assert!(
                (got - exp).abs() < 1e-6,
                "fitted n^{got} for a series that is exactly n^{exp}"
            );
        }
    }

    #[test]
    fn a_fit_needs_three_points_above_the_noise_floor() {
        // Two real points and two lost in the timer: not enough to call a slope.
        let samples = vec![(64, 1e-9), (128, 2e-9), (256, 1.0), (512, 4.0)];
        assert!(fit_exponent(&samples).is_none());
    }
}
