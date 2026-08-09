//! Haystack-size bands and the regime dispatch generated across them (P13).
//!
//! The best algorithm for an expression can depend on the haystack even when
//! every expression fact is known at build time: a candidate with a large
//! setup cost and a small per-byte cost loses to a cheap direct matcher on a
//! short haystack and beats it on a long one. [`WorkEquation`] already states
//! that trade-off symbolically -- `setup + n * per_byte + captures` -- so the
//! crossing point is a compile-time consequence of the cost model rather than
//! a new measurement, and this module is where it is taken.
//!
//! Three things keep this from becoming a runtime compiler, which P13 forbids:
//! two complete admissible candidates derive their threshold at compile time
//! from the first `n` where their measured equations cross; bounded CPS
//! admission alone retains the fixed 256/4,096 proof bands; and every dispatch
//! is capped by [`MAX_DISPATCH_ARMS`], the structural footprint budgets below,
//! and [`DISPATCH_ARM_COST`]. A crossing that does not repay its branch at
//! geometric probes on both sides is not emitted.
//!
//! # The one-way dependency
//!
//! P14 exposes [`CpsWorkBound::work_bound`], a static ceiling for a
//! continuation-passing candidate over a *maximum* haystack length. This
//! module supplies that maximum -- each band's upper bound -- and consumes the
//! answer in [`BandCandidate::admitted_into`]. The dependency runs in that
//! direction only: nothing in [`super::cps_bound`] knows a band exists, and a
//! CPS candidate's bound is identical whether or not any dispatch is
//! generated.

use super::calibration::dispatch_work;
use super::candidate::{ComplexityBound, WorkEquation};
use super::cps_bound::CpsWorkBound;
use super::ir::{PlanBackend, PlanSizeEstimate};
use super::operation::ComplexityFloor;

/// The inclusive upper bound, in haystack bytes, of the short band.
///
/// The smallest of the three corpus regimes P13 names (256/4,096/65,536), so
/// a generated threshold and a measured cell describe the same boundary
/// rather than two boundaries that happen to be near each other.
pub const SHORT_BAND_MAX_LEN: u64 = 256;

/// The inclusive upper bound, in haystack bytes, of the medium band.
pub const MEDIUM_BAND_MAX_LEN: u64 = 4_096;

/// The haystack length the long band's cost curves are evaluated at.
///
/// The band itself is unbounded; this is the point the model is sampled at,
/// and it is the largest corpus regime for the same reason the two thresholds
/// above are the smaller two.
pub const LONG_BAND_PROBE_LEN: u64 = 65_536;

/// The most arms a generated dispatch may have.
///
/// One per band and no more: P13 caps arms and branch depth so that dispatch
/// stays a bounded compare-and-jump rather than an open-ended strategy table.
pub const MAX_DISPATCH_ARMS: usize = 3;
/// Maximum nested runtime decisions along any generated dispatch path.
pub const MAX_DISPATCH_BRANCH_DEPTH: usize = 3;

/// Predicted work charged to every arm of a generated dispatch.
///
/// The length load and the compares that reach an arm, in the same units
/// [`WorkEquation`] is expressed in. Charged against the winner's margin so a
/// crossing narrower than the dispatch that exploits it is not emitted.
pub const DISPATCH_ARM_COST: u64 = dispatch_work::BRANCH_INSTRUCTIONS;
/// Additional modeled work for the four-position density probe used only
/// between distinct sparse and dense crossover thresholds.
pub(crate) const DENSITY_DISPATCH_COST: u64 = 0;

/// Maximum aggregate pre-emission footprint of an expression-specific
/// crossover dispatch.
///
/// The two complete candidates plus the public wrapper may name at most three
/// functions. Descriptor-backed arms may share their runtime state, but their
/// expression descriptors are still charged independently.
pub(crate) const MAX_DISPATCH_EMITTED_FUNCTIONS: u32 = 3;
/// Maximum generated work units retained across all crossover arms.
pub(crate) const MAX_DISPATCH_GENERATED_UNITS: u32 = 512;
/// Maximum descriptor bytes retained across all crossover arms.
pub(crate) const MAX_DISPATCH_DESCRIPTOR_BYTES: u32 = 4_096;
/// Maximum measured generated-source overhead retained by one dispatch.
pub(crate) const MAX_DISPATCH_SOURCE_BYTES: u32 = 1_536;
/// Maximum measured linked `.text + .data` overhead retained by one dispatch.
pub(crate) const MAX_DISPATCH_BINARY_BYTES: u32 = 4_096;
/// Maximum measured macro-implementation work spent constructing one dispatch.
pub(crate) const MAX_DISPATCH_MACRO_INSTRUCTIONS: u64 = 190_000;

/// Why regime planning did or did not retain runtime dispatch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DispatchDecision {
    /// Only one complete candidate was available to this planning path.
    SingleCandidate,
    /// The candidates never exchanged winners over the modeled range.
    NoCrossover,
    /// Expected, sparse and adversarial curves did not share one stable
    /// long-run winner.
    UnstableCrossover,
    /// A crossover existed but did not repay the measured runtime branch.
    RuntimeSavingsTooSmall,
    /// Retaining both candidates exceeded an arm, depth, state or measured
    /// source/binary/compile budget.
    FootprintBudgetExceeded,
    /// Runtime savings did not repay macro compilation and linked-size cost
    /// over the documented lifetime policy.
    NotAmortized,
    /// The measured costs were repaid and dispatch was emitted.
    Accepted,
}

/// Calibrated cost record attached to every dispatch decision.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DispatchCost {
    /// Functions retained across the candidate arms plus the dispatch wrapper.
    pub emitted_functions: u32,
    /// Candidate-generated control-flow units retained across all arms.
    pub generated_units: u32,
    /// Runtime descriptor bytes retained across all arms.
    pub descriptor_bytes: u32,
    /// Measured generated Rust bytes charged to the dispatch.
    pub source_bytes: u32,
    /// Measured linked `.text + .data` bytes charged to the dispatch.
    pub binary_bytes: u32,
    /// Measured macro-implementation retired instructions charged up front.
    pub macro_instructions: u64,
    /// Runtime instructions charged on each selected dispatch path.
    pub branch_instructions: u64,
    /// First proposed crossover threshold, including rejected dispatches.
    pub proposed_low_threshold: u64,
    /// Last proposed crossover threshold, including rejected dispatches.
    pub proposed_high_threshold: u64,
    /// Predicted saving over the best single candidate across the nine-cell
    /// sparse/expected/dense amortization portfolio.
    pub predicted_portfolio_savings: u64,
    /// Expected lifetime portfolio executions used by the admission policy.
    pub amortization_calls: u32,
}

/// One monotonic haystack-size band.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SizeBand {
    /// `len <= SHORT_BAND_MAX_LEN`: setup cost dominates.
    Short,
    /// `SHORT_BAND_MAX_LEN < len <= MEDIUM_BAND_MAX_LEN`: a prefilter has
    /// begun to pay for itself.
    Medium,
    /// `len > MEDIUM_BAND_MAX_LEN`: per-byte work dominates everything else.
    Long,
}

impl SizeBand {
    /// Every band, from shortest to longest.
    pub const ALL: [Self; MAX_DISPATCH_ARMS] = [Self::Short, Self::Medium, Self::Long];

    /// This band's inclusive upper bound in bytes, or `None` for the
    /// unbounded top band.
    #[must_use]
    pub const fn max_len(self) -> Option<u64> {
        match self {
            Self::Short => Some(SHORT_BAND_MAX_LEN),
            Self::Medium => Some(MEDIUM_BAND_MAX_LEN),
            Self::Long => None,
        }
    }

    /// The haystack length this band's cost curves are evaluated at.
    #[must_use]
    pub const fn probe_len(self) -> u64 {
        match self {
            Self::Short => SHORT_BAND_MAX_LEN,
            Self::Medium => MEDIUM_BAND_MAX_LEN,
            Self::Long => LONG_BAND_PROBE_LEN,
        }
    }

    /// The maximum haystack length a candidate admitted into this band must
    /// be bounded over.
    ///
    /// The unbounded top band has no such maximum, which is exactly why a
    /// candidate whose bound is only finite over a finite length cannot enter
    /// it -- see [`BandCandidate::admitted_into`].
    #[must_use]
    pub const fn bound_len(self) -> Option<u64> {
        self.max_len()
    }
}

/// One candidate as the band planner sees it: a cost curve, a proven bound,
/// and the tie-break rank its own portfolio gave it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct BandCandidate {
    /// The backend this candidate would lower to, for reporting.
    pub(crate) backend: PlanBackend,
    /// The structural work bound this candidate proves.
    pub(crate) complexity: ComplexityBound,
    /// The symbolic cost curve evaluated per band.
    pub(crate) work: WorkEquation,
    /// This candidate's pre-emission code-size estimate.
    pub(crate) size: PlanSizeEstimate,
    /// A byte whose sampled occurrence distinguishes expected from
    /// adversarial candidate density for this expression.
    pub(crate) density_probe: Option<u8>,
    /// Lower wins; used only to break an exact cost tie.
    pub(crate) priority: u32,
    /// This candidate's P14 work bound, when it is a continuation-passing
    /// candidate whose admission is decided by a static ceiling over a
    /// bounded haystack rather than by a per-byte guarantee.
    pub(crate) cps_bound: Option<CpsWorkBound>,
}

impl BandCandidate {
    /// Whether this candidate may run in `band` at all.
    ///
    /// A candidate whose bound already satisfies `floor` is admitted
    /// everywhere. A continuation-passing candidate that does not may still
    /// enter a *bounded* band, and only when P14's static ceiling over that
    /// band's maximum length is no worse than `linear_ceiling`, the best
    /// proven alternative's worst case at the same length. That is the whole
    /// of P13's "a branch may choose CPS only when P14 proves that branch's
    /// maximum haystack length bounds its total work below the linear
    /// alternative".
    fn admitted_into(
        self,
        band: SizeBand,
        floor: ComplexityFloor,
        linear_ceiling: Option<u64>,
    ) -> bool {
        if floor.admits(self.complexity) {
            return true;
        }
        let (Some(bound), Some(max_len), Some(ceiling)) =
            (self.cps_bound, band.bound_len(), linear_ceiling)
        else {
            return false;
        };
        bound
            .work_bound(max_len)
            .is_some_and(|work| work <= ceiling)
    }

    /// This candidate's predicted total work at `band`'s probe length.
    fn predicted_work(self, band: SizeBand) -> u64 {
        self.predicted_work_at(band.probe_len())
    }

    fn predicted_work_at(self, len: u64) -> u64 {
        self.work.expected_total(len)
    }

    /// This candidate's proven worst-case total work at `band`'s probe
    /// length, when its bound proves one.
    fn worst_case(self, band: SizeBand) -> Option<u64> {
        self.work.worst_case_total(band.probe_len())
    }
}

/// One emitted dispatch arm.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RegimeArm {
    /// The band this arm answers.
    pub band: SizeBand,
    /// The inclusive haystack-length bound that reaches this arm, or `None`
    /// for the final unbounded arm.
    pub max_len: Option<u64>,
    /// The backend this arm lowers to.
    pub backend: PlanBackend,
    /// Alternate backend selected by the density probe inside this length arm.
    pub alternate_backend: Option<PlanBackend>,
    /// That backend's proven work bound.
    pub complexity: ComplexityBound,
    /// The predicted total work that made this arm win its band.
    pub predicted_work: u64,
}

/// The size-band dispatch selected for one operation.
///
/// A single-armed dispatch is the ordinary case and emits no branch at all:
/// [`Self::banded`] is what distinguishes "one algorithm wins everywhere"
/// from "the curves cross and a threshold was generated".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RegimeDispatch {
    arms: [Option<RegimeArm>; MAX_DISPATCH_ARMS],
    count: usize,
    /// Whether more than one arm is generated, so a caller can ask the
    /// question without walking the arms.
    pub banded: bool,
    /// Expression-specific byte sampled inside a crossover dead band.
    pub density_probe: Option<u8>,
    /// Why the planner retained or rejected dispatch.
    pub decision: DispatchDecision,
    /// Calibrated runtime, compile and size costs used by that decision.
    pub cost: DispatchCost,
}

impl RegimeDispatch {
    /// A dispatch with one arm covering every haystack length.
    #[must_use]
    pub(crate) fn single(backend: PlanBackend, complexity: ComplexityBound) -> Self {
        Self {
            arms: [
                Some(RegimeArm {
                    band: SizeBand::Long,
                    max_len: None,
                    backend,
                    alternate_backend: None,
                    complexity,
                    predicted_work: 0,
                }),
                None,
                None,
            ],
            count: 1,
            banded: false,
            density_probe: None,
            decision: DispatchDecision::SingleCandidate,
            cost: DispatchCost::default(),
        }
    }

    /// A measured two-arm length crossover whose long arm may switch back to
    /// the short backend when a sampled byte indicates the dense regime.
    pub(crate) fn measured_density_crossover(
        short_backend: PlanBackend,
        short_complexity: ComplexityBound,
        long_backend: PlanBackend,
        long_complexity: ComplexityBound,
        threshold: u64,
        density_probe: u8,
    ) -> Self {
        Self {
            arms: [
                Some(RegimeArm {
                    band: SizeBand::Short,
                    max_len: Some(threshold),
                    backend: short_backend,
                    alternate_backend: None,
                    complexity: short_complexity,
                    predicted_work: 0,
                }),
                Some(RegimeArm {
                    band: SizeBand::Long,
                    max_len: None,
                    backend: long_backend,
                    alternate_backend: Some(short_backend),
                    complexity: long_complexity,
                    predicted_work: 0,
                }),
                None,
            ],
            count: 2,
            banded: true,
            density_probe: Some(density_probe),
            decision: DispatchDecision::Accepted,
            cost: DispatchCost::default(),
        }
    }

    fn rejected(
        backend: PlanBackend,
        complexity: ComplexityBound,
        decision: DispatchDecision,
        cost: DispatchCost,
    ) -> Self {
        Self {
            decision,
            cost,
            ..Self::single(backend, complexity)
        }
    }

    /// Every generated arm, shortest band first.
    pub fn iter(&self) -> impl Iterator<Item = &RegimeArm> {
        self.arms[..self.count].iter().filter_map(Option::as_ref)
    }

    /// How many arms this dispatch generates.
    #[must_use]
    pub fn arm_count(&self) -> usize {
        self.count
    }

    /// The compile-time thresholds this dispatch branches on, shortest first.
    ///
    /// One fewer than [`Self::arm_count`]: the final arm is whatever is left.
    pub fn thresholds(&self) -> impl Iterator<Item = u64> + '_ {
        self.iter().filter_map(|arm| arm.max_len)
    }

    #[cfg(test)]
    pub(crate) fn test(arms: &[(SizeBand, Option<u64>)]) -> Self {
        let mut dispatch = Self {
            arms: [None; MAX_DISPATCH_ARMS],
            count: arms.len(),
            banded: arms.len() > 1,
            density_probe: None,
            decision: if arms.len() > 1 {
                DispatchDecision::Accepted
            } else {
                DispatchDecision::SingleCandidate
            },
            cost: DispatchCost::default(),
        };
        for (slot, &(band, max_len)) in arms.iter().enumerate() {
            dispatch.arms[slot] = Some(RegimeArm {
                band,
                max_len,
                backend: PlanBackend::Cps,
                alternate_backend: None,
                complexity: ComplexityBound::LinearBytes,
                predicted_work: 0,
            });
        }
        dispatch
    }
}

/// Which candidate wins each band, and the dispatch that describes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct RegimePlan {
    /// The winning candidate index per band, in [`SizeBand::ALL`] order.
    pub(crate) winners: [usize; MAX_DISPATCH_ARMS],
    /// Candidate indexes corresponding to [`RegimeDispatch::iter`].
    pub(crate) arm_winners: [usize; MAX_DISPATCH_ARMS],
    /// Alternate candidate indexes for density-sampled arms.
    pub(crate) arm_alternates: [Option<usize>; MAX_DISPATCH_ARMS],
    /// The band-independent winner: what is lowered when no dispatch is
    /// generated, and the plan reported for the operation either way.
    pub(crate) overall: usize,
    /// The dispatch record for [`CodegenFacts`](crate::CodegenFacts).
    pub(crate) dispatch: RegimeDispatch,
}

/// Choose a winner for every band, and decide whether the crossing is worth a
/// generated branch.
///
/// Returns `None` for an empty candidate set, which a caller that has already
/// established it has something to lower cannot produce.
pub(crate) fn plan_regimes(
    candidates: &[BandCandidate],
    floor: ComplexityFloor,
) -> Option<RegimePlan> {
    if candidates.is_empty() {
        return None;
    }
    let complete_pair = candidates.len() == 2
        && candidates
            .iter()
            .all(|candidate| floor.admits(candidate.complexity));
    if complete_pair {
        let overall = band_winner(candidates, floor, SizeBand::Long);
        match expression_crossover(candidates, floor) {
            Ok(plan) => return Some(plan),
            Err((decision, cost)) => {
                return Some(RegimePlan {
                    winners: [overall; MAX_DISPATCH_ARMS],
                    arm_winners: [overall; MAX_DISPATCH_ARMS],
                    arm_alternates: [None; MAX_DISPATCH_ARMS],
                    overall,
                    dispatch: RegimeDispatch::rejected(
                        candidates[overall].backend,
                        candidates[overall].complexity,
                        decision,
                        cost,
                    ),
                });
            }
        }
    }
    let mut winners = [0usize; MAX_DISPATCH_ARMS];
    for (slot, band) in SizeBand::ALL.into_iter().enumerate() {
        winners[slot] = band_winner(candidates, floor, band);
    }
    // The unbounded band is the band-independent answer: it is the only one
    // whose upper length is not capped, so a plan that wins there is the one
    // that cannot be defeated by a longer haystack.
    let overall = winners[MAX_DISPATCH_ARMS - 1];
    let crossing = winners.iter().any(|&winner| winner != overall);
    let worth_it = crossing
        && SizeBand::ALL.into_iter().enumerate().any(|(slot, band)| {
            let winner = candidates[winners[slot]].predicted_work(band);
            let baseline = candidates[overall].predicted_work(band);
            winner.saturating_add(DISPATCH_ARM_COST) < baseline
        });
    let (dispatch, arm_winners) = if worth_it {
        banded_dispatch(candidates, &winners)
    } else {
        winners = [overall; MAX_DISPATCH_ARMS];
        (
            RegimeDispatch::single(candidates[overall].backend, candidates[overall].complexity),
            [overall; MAX_DISPATCH_ARMS],
        )
    };
    Some(RegimePlan {
        winners,
        arm_winners,
        arm_alternates: [None; MAX_DISPATCH_ARMS],
        overall,
        dispatch,
    })
}

/// Density curve evaluated while deriving and validating one crossover.
#[derive(Clone, Copy)]
enum DensityCase {
    Sparse,
    Expected,
    Adversarial,
}

impl DensityCase {
    const ALL: [Self; 3] = [Self::Sparse, Self::Expected, Self::Adversarial];
}

/// Derive a two-candidate threshold directly from the complete candidates'
/// calibrated equations.
///
/// Fixed corpus lengths remain probes and bounded-CPS admission limits; they
/// are not runtime thresholds for two fully admissible algorithms. The first
/// byte length at which the long-run winner overtakes the setup winner is
/// found independently for sparse, representative and adversarial density.
/// Dispatch is retained only when the measured runtime, generated-source,
/// linked-size and macro-compilation charges amortize under the policy in
/// [`dispatch_work`].
fn expression_crossover(
    candidates: &[BandCandidate],
    floor: ComplexityFloor,
) -> Result<RegimePlan, (DispatchDecision, DispatchCost)> {
    let provisional_cost = dispatch_cost(candidates, 0, 0, 0);
    if candidates.len() != 2
        || candidates
            .iter()
            .any(|candidate| !floor.admits(candidate.complexity))
    {
        return Err((DispatchDecision::SingleCandidate, provisional_cost));
    }
    let mut crossings = [(0usize, 0usize, 0u64); 3];
    for (slot, density) in DensityCase::ALL.into_iter().enumerate() {
        let Some(crossing) = crossover(candidates, density) else {
            return Err((DispatchDecision::NoCrossover, provisional_cost));
        };
        crossings[slot] = crossing;
    }
    let (short, long, _) = crossings[1];
    if crossings
        .iter()
        .any(|&(candidate_short, candidate_long, _)| {
            candidate_short != short || candidate_long != long
        })
    {
        return Err((DispatchDecision::UnstableCrossover, provisional_cost));
    }
    let low_threshold = crossings
        .iter()
        .map(|&(_, _, threshold)| threshold)
        .min()
        .unwrap_or(0);
    let high_threshold = crossings
        .iter()
        .map(|&(_, _, threshold)| threshold)
        .max()
        .unwrap_or(0);
    let provisional_cost = dispatch_cost(candidates, low_threshold, high_threshold, 0);
    if !within_dispatch_size_budget(candidates) {
        return Err((DispatchDecision::FootprintBudgetExceeded, provisional_cost));
    }
    let density_probe = (low_threshold != high_threshold)
        .then(|| {
            candidates
                .iter()
                .find_map(|candidate| candidate.density_probe)
        })
        .flatten();
    let sampled = density_probe.is_some();
    if low_threshold != high_threshold && !sampled {
        return Err((DispatchDecision::UnstableCrossover, provisional_cost));
    }
    let threshold = if sampled {
        high_threshold
    } else {
        crossings[1].2
    };
    if threshold == 0 {
        return Err((DispatchDecision::NoCrossover, provisional_cost));
    }
    let short_probe = low_threshold.div_ceil(2);
    let long_probe = threshold.saturating_add(1).saturating_mul(2);
    let short_margin = candidates[long]
        .predicted_work_at(short_probe)
        .saturating_sub(candidates[short].predicted_work_at(short_probe));
    let long_margin = candidates[short]
        .work
        .sparse_total(long_probe)
        .saturating_sub(candidates[long].work.sparse_total(long_probe));
    if short_margin <= DISPATCH_ARM_COST || long_margin <= DISPATCH_ARM_COST {
        return Err((DispatchDecision::RuntimeSavingsTooSmall, provisional_cost));
    }
    if winner_at(candidates, long_probe, DensityCase::Sparse) != long
        || winner_at(
            candidates,
            long_probe.saturating_mul(2),
            DensityCase::Sparse,
        ) != long
    {
        return Err((DispatchDecision::UnstableCrossover, provisional_cost));
    }

    let mut arms = [None; MAX_DISPATCH_ARMS];
    arms[0] = Some(RegimeArm {
        band: SizeBand::Short,
        max_len: Some(if sampled { low_threshold } else { threshold }),
        backend: candidates[short].backend,
        alternate_backend: None,
        complexity: candidates[short].complexity,
        predicted_work: candidates[short]
            .predicted_work_at(short_probe)
            .saturating_add(DISPATCH_ARM_COST),
    });
    let (arm_winners, arm_alternates, count): (_, _, usize) = if sampled {
        let middle_probe = low_threshold + (high_threshold - low_threshold) / 2;
        arms[1] = Some(RegimeArm {
            band: SizeBand::Medium,
            max_len: Some(high_threshold),
            backend: candidates[short].backend,
            alternate_backend: Some(candidates[long].backend),
            complexity: candidates[short].complexity,
            predicted_work: candidates[short]
                .work
                .sparse_total(middle_probe)
                .saturating_add(DISPATCH_ARM_COST)
                .saturating_add(DENSITY_DISPATCH_COST),
        });
        arms[2] = Some(RegimeArm {
            band: SizeBand::Long,
            max_len: None,
            backend: candidates[long].backend,
            alternate_backend: None,
            complexity: candidates[long].complexity,
            predicted_work: candidates[long]
                .work
                .sparse_total(long_probe)
                .saturating_add(DISPATCH_ARM_COST),
        });
        ([short, short, long], [None, Some(long), None], 3)
    } else {
        arms[1] = Some(RegimeArm {
            band: SizeBand::Long,
            max_len: None,
            backend: candidates[long].backend,
            alternate_backend: None,
            complexity: candidates[long].complexity,
            predicted_work: candidates[long]
                .predicted_work_at(long_probe)
                .saturating_add(DISPATCH_ARM_COST),
        });
        ([short, long, long], [None; MAX_DISPATCH_ARMS], 2)
    };
    let branch_depth = count.saturating_sub(1) + usize::from(sampled);
    if count > MAX_DISPATCH_ARMS || branch_depth > MAX_DISPATCH_BRANCH_DEPTH {
        return Err((
            DispatchDecision::FootprintBudgetExceeded,
            dispatch_cost(candidates, low_threshold, high_threshold, 0),
        ));
    }
    let predicted_savings =
        predicted_portfolio_savings(candidates, short, long, low_threshold, high_threshold);
    let cost = dispatch_cost(candidates, low_threshold, high_threshold, predicted_savings);
    if !amortizes(cost) {
        return Err((DispatchDecision::NotAmortized, cost));
    }
    let mut winners = [short; MAX_DISPATCH_ARMS];
    for (slot, band) in SizeBand::ALL.into_iter().enumerate() {
        winners[slot] = winner_at(candidates, band.probe_len(), DensityCase::Expected);
    }
    Ok(RegimePlan {
        winners,
        arm_winners,
        arm_alternates,
        overall: long,
        dispatch: RegimeDispatch {
            arms,
            count,
            banded: true,
            density_probe,
            decision: DispatchDecision::Accepted,
            cost,
        },
    })
}

fn crossover(candidates: &[BandCandidate], density: DensityCase) -> Option<(usize, usize, u64)> {
    let short = winner_at(candidates, 0, density);
    let mut hi = 1u64;
    while winner_at(candidates, hi, density) == short {
        let next = hi.checked_mul(2)?;
        if next > u32::MAX as u64 {
            return None;
        }
        hi = next;
    }
    let long = winner_at(candidates, hi, density);
    let mut lo = hi / 2;
    while lo + 1 < hi {
        let mid = lo + (hi - lo) / 2;
        if winner_at(candidates, mid, density) == short {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    Some((short, long, hi.saturating_sub(1)))
}

fn winner_at(candidates: &[BandCandidate], n: u64, density: DensityCase) -> usize {
    candidates
        .iter()
        .enumerate()
        .min_by_key(|(index, candidate)| {
            let work = match density {
                DensityCase::Sparse => candidate.work.sparse_total(n),
                DensityCase::Expected => candidate.predicted_work_at(n),
                DensityCase::Adversarial => candidate.work.adversarial_total(n),
            };
            (work, candidate.priority, *index)
        })
        .map_or(0, |(index, _)| index)
}

fn predicted_portfolio_savings(
    candidates: &[BandCandidate],
    short: usize,
    long: usize,
    low_threshold: u64,
    high_threshold: u64,
) -> u64 {
    let probes = [
        low_threshold.div_ceil(2),
        low_threshold + (high_threshold - low_threshold) / 2,
        high_threshold.saturating_add(1).saturating_mul(2),
    ];
    let mut singles = [0u64; 2];
    let mut dispatch = 0u64;
    for (probe_slot, probe) in probes.into_iter().enumerate() {
        for density in DensityCase::ALL {
            for (candidate_slot, candidate) in candidates.iter().enumerate() {
                let work = match density {
                    DensityCase::Sparse => candidate.work.sparse_total(probe),
                    DensityCase::Expected => candidate.predicted_work_at(probe),
                    DensityCase::Adversarial => candidate.work.adversarial_total(probe),
                };
                singles[candidate_slot] = singles[candidate_slot].saturating_add(work);
            }
            let winner = match probe_slot {
                0 => short,
                1 => match density {
                    DensityCase::Sparse => short,
                    DensityCase::Expected => winner_at(candidates, probe, density),
                    DensityCase::Adversarial => long,
                },
                _ => long,
            };
            let selected = match density {
                DensityCase::Sparse => candidates[winner].work.sparse_total(probe),
                DensityCase::Expected => candidates[winner].predicted_work_at(probe),
                DensityCase::Adversarial => candidates[winner].work.adversarial_total(probe),
            };
            dispatch = dispatch
                .saturating_add(selected)
                .saturating_add(DISPATCH_ARM_COST)
                .saturating_add(if probe_slot == 1 {
                    DENSITY_DISPATCH_COST
                } else {
                    0
                });
        }
    }
    singles
        .into_iter()
        .min()
        .unwrap_or(0)
        .saturating_sub(dispatch)
}

fn amortizes(cost: DispatchCost) -> bool {
    let upfront = cost
        .macro_instructions
        .saturating_add(u64::from(cost.binary_bytes));
    cost.predicted_portfolio_savings
        .saturating_mul(u64::from(cost.amortization_calls))
        >= upfront
}

fn dispatch_cost(
    candidates: &[BandCandidate],
    proposed_low_threshold: u64,
    proposed_high_threshold: u64,
    predicted_portfolio_savings: u64,
) -> DispatchCost {
    let retained = dispatch_size(candidates);
    DispatchCost {
        emitted_functions: retained.emitted_functions.saturating_add(1),
        generated_units: retained.generated_units,
        descriptor_bytes: retained.descriptor_bytes,
        source_bytes: dispatch_work::SOURCE_BYTES.saturating_add(retained.descriptor_bytes),
        binary_bytes: dispatch_work::BINARY_BYTES,
        macro_instructions: dispatch_work::MACRO_INSTRUCTIONS,
        branch_instructions: DISPATCH_ARM_COST,
        proposed_low_threshold,
        proposed_high_threshold,
        predicted_portfolio_savings,
        amortization_calls: dispatch_work::AMORTIZATION_CALLS,
    }
}

fn dispatch_size(candidates: &[BandCandidate]) -> PlanSizeEstimate {
    candidates
        .iter()
        .fold(PlanSizeEstimate::default(), |total, candidate| {
            PlanSizeEstimate {
                emitted_functions: total
                    .emitted_functions
                    .saturating_add(candidate.size.emitted_functions),
                generated_units: total
                    .generated_units
                    .saturating_add(candidate.size.generated_units),
                descriptor_bytes: total
                    .descriptor_bytes
                    .saturating_add(candidate.size.descriptor_bytes),
            }
        })
}

fn within_dispatch_size_budget(candidates: &[BandCandidate]) -> bool {
    let total = dispatch_size(candidates);
    total.emitted_functions.saturating_add(1) <= MAX_DISPATCH_EMITTED_FUNCTIONS
        && total.generated_units <= MAX_DISPATCH_GENERATED_UNITS
        && total.descriptor_bytes <= MAX_DISPATCH_DESCRIPTOR_BYTES
        && dispatch_work::SOURCE_BYTES.saturating_add(total.descriptor_bytes)
            <= MAX_DISPATCH_SOURCE_BYTES
        && dispatch_work::BINARY_BYTES <= MAX_DISPATCH_BINARY_BYTES
        && dispatch_work::MACRO_INSTRUCTIONS <= MAX_DISPATCH_MACRO_INSTRUCTIONS
}

/// The best candidate for one band: admissible first, then predicted work,
/// then the portfolio's own tie-break rank.
fn band_winner(candidates: &[BandCandidate], floor: ComplexityFloor, band: SizeBand) -> usize {
    // The ceiling a continuation-passing candidate must beat to enter this
    // band is the best proven worst case among the candidates that need no
    // such permission -- computed before admission so that the two decisions
    // cannot be circular.
    let linear_ceiling = candidates
        .iter()
        .filter(|candidate| floor.admits(candidate.complexity))
        .filter_map(|candidate| candidate.worst_case(band))
        .min();
    let admitted = |candidate: &BandCandidate| candidate.admitted_into(band, floor, linear_ceiling);
    let any_admitted = candidates.iter().any(admitted);
    candidates
        .iter()
        .enumerate()
        .filter(|(_, candidate)| !any_admitted || admitted(candidate))
        .min_by_key(|(index, candidate)| {
            (candidate.predicted_work(band), candidate.priority, *index)
        })
        .map_or(0, |(index, _)| index)
}

fn banded_dispatch(
    candidates: &[BandCandidate],
    winners: &[usize; MAX_DISPATCH_ARMS],
) -> (RegimeDispatch, [usize; MAX_DISPATCH_ARMS]) {
    let mut arms: [Option<RegimeArm>; MAX_DISPATCH_ARMS] = [None; MAX_DISPATCH_ARMS];
    let mut arm_winners = [winners[MAX_DISPATCH_ARMS - 1]; MAX_DISPATCH_ARMS];
    let mut previous_winner: Option<usize> = None;
    let mut count = 0usize;
    for (slot, band) in SizeBand::ALL.into_iter().enumerate() {
        let winner = winners[slot];
        let candidate = candidates[winner];
        // Adjacent bands that chose the same candidate are one arm, not two:
        // the threshold between them would branch to the same place.
        if previous_winner == Some(winner)
            && let Some(previous) = count.checked_sub(1usize)
        {
            arms[previous] = arms[previous].map(|arm| RegimeArm {
                band,
                max_len: band.max_len(),
                ..arm
            });
            continue;
        }
        arms[count] = Some(RegimeArm {
            band,
            max_len: band.max_len(),
            backend: candidate.backend,
            alternate_backend: None,
            complexity: candidate.complexity,
            predicted_work: candidate.predicted_work(band),
        });
        arm_winners[count] = winner;
        previous_winner = Some(winner);
        count += 1;
    }
    (
        RegimeDispatch {
            arms,
            count,
            banded: count > 1,
            density_probe: None,
            decision: if count > 1 {
                DispatchDecision::Accepted
            } else {
                DispatchDecision::SingleCandidate
            },
            cost: DispatchCost::default(),
        },
        arm_winners,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn curve(setup: u32, per_byte: u32, worst: Option<u32>) -> WorkEquation {
        WorkEquation {
            calibration: super::super::WorkCalibration::LoweringDerived,
            comparison_bias: 0,
            setup_cost: setup,
            expected_per_byte: per_byte,
            scan_work: 0,
            sparse_scan_work: None,
            sparse_setup_cost: None,
            density_scale: 1,
            expected_candidates: 0,
            adversarial_candidates: 0,
            verifier_work: 0,
            restart_work: 0,
            automaton_width: 0,
            expected_matches: 0,
            adversarial_matches: 0,
            match_publication_cost: 0,
            capture_cost: 0,
            capture_publication_cost: 0,
            operation_work: 0,
            early_termination_credit: 0,
            limit_credit: 0,
            worst_case_per_byte: worst,
            restart_factor: 1,
        }
    }

    #[test]
    fn measured_miss_curves_do_not_change_match_curves_or_admission_bounds() {
        let mut work = curve(128, 0, Some(6));
        work.density_scale = 16;
        work.expected_candidates = 1;
        work.adversarial_candidates = 2;
        work.verifier_work = 1;
        // Six-cell affine fits from the NFA and exact-literal miss fixtures,
        // each with a selected and forced-CPS measurement.
        for (setup, scan, measured) in [
            (
                1_382,
                2_032,
                [33_894, 66_406, 131_430, 261_478, 521_574, 1_041_766],
            ),
            (1_239, 272, [5_591, 9_943, 18_647, 36_055, 70_871, 140_503]),
            (1_984, 5, [2_064, 2_144, 2_304, 2_624, 3_264, 4_544]),
            (1_204, 288, [5_812, 10_420, 19_636, 38_068, 74_932, 148_660]),
        ] {
            let mut calibrated = work;
            calibrated.sparse_setup_cost = Some(setup);
            calibrated.sparse_scan_work = Some(scan);
            for (n, instructions) in [256, 512, 1_024, 2_048, 4_096, 8_192]
                .into_iter()
                .zip(measured)
            {
                assert_eq!(calibrated.sparse_total(n), instructions);
                assert_eq!(calibrated.expected_total(n), work.expected_total(n));
                assert_eq!(calibrated.adversarial_total(n), work.adversarial_total(n));
                assert_eq!(calibrated.worst_case_total(n), work.worst_case_total(n));
            }
        }
    }

    #[test]
    fn sparse_overrides_distinguish_unset_from_explicit_zero() {
        let mut work = curve(128, 0, Some(6));
        work.density_scale = 16;
        work.scan_work = 32;
        assert_eq!(work.sparse_total(256), 640);
        work.sparse_scan_work = Some(0);
        assert_eq!(work.sparse_total(256), 128);
        work.sparse_setup_cost = Some(0);
        assert_eq!(work.sparse_total(256), 0);
        work.sparse_scan_work = None;
        assert_eq!(work.sparse_total(256), 512);
        work.sparse_setup_cost = None;
        assert_eq!(work.sparse_total(256), 640);
    }

    #[test]
    fn sparse_overrides_retain_common_work_credits_and_rounding() {
        let mut work = curve(128, 2, Some(6));
        work.density_scale = 4;
        work.comparison_bias = 7;
        work.capture_cost = 11;
        work.operation_work = 5;
        work.early_termination_credit = 3;
        work.limit_credit = 2;
        work.sparse_scan_work = Some(0);
        work.sparse_setup_cost = Some(50);
        assert_eq!(work.sparse_total(0), 63);
        assert_eq!(work.sparse_total(3), 73);
        work.sparse_scan_work = Some(5);
        assert_eq!(work.sparse_total(3), 77);
        work.density_scale = 0;
        assert_eq!(work.sparse_total(3), 99);
        work.limit_credit = u32::MAX;
        assert_eq!(work.sparse_total(3), 0);
        work.early_termination_credit = 0;
        work.limit_credit = 0;
        assert_eq!(work.sparse_total(u64::MAX), u64::MAX);
    }

    fn linear(backend: PlanBackend, setup: u32, per_byte: u32, priority: u32) -> BandCandidate {
        BandCandidate {
            backend,
            complexity: ComplexityBound::LinearBytes,
            work: curve(setup, per_byte, Some(per_byte)),
            size: PlanSizeEstimate {
                emitted_functions: 1,
                generated_units: 0,
                descriptor_bytes: 0,
            },
            density_probe: None,
            priority,
            cps_bound: None,
        }
    }

    #[test]
    fn one_winner_everywhere_emits_no_branch() {
        let candidates = [
            linear(PlanBackend::Literal, 0, 1, 0),
            linear(PlanBackend::Dfa, 0, 4, 1),
        ];
        let plan = plan_regimes(&candidates, ComplexityFloor::ProvenPerByte).expect("non-empty");
        assert!(!plan.dispatch.banded);
        assert_eq!(plan.dispatch.arm_count(), 1);
        assert_eq!(plan.overall, 0);
        assert_eq!(plan.winners, [0, 0, 0]);
    }

    #[test]
    fn a_setup_heavy_candidate_wins_only_the_long_band() {
        // Cheap to enter, expensive per byte, versus the reverse: the curves
        // cross between the short and long probes, which is exactly the
        // shape P13 exists for.
        let candidates = [
            linear(PlanBackend::Cps, 0, 8, 0),
            linear(PlanBackend::Dfa, 100_000, 1, 1),
        ];
        let plan = plan_regimes(&candidates, ComplexityFloor::ProvenPerByte).expect("non-empty");
        assert!(plan.dispatch.banded);
        assert_eq!(plan.dispatch.decision, DispatchDecision::Accepted);
        assert!(plan.dispatch.cost.predicted_portfolio_savings > 0);
        assert_eq!(
            plan.dispatch.cost.branch_instructions,
            dispatch_work::BRANCH_INSTRUCTIONS
        );
        assert_eq!(plan.overall, 1);
        assert_eq!(plan.winners[0], 0);
        assert_eq!(plan.winners[MAX_DISPATCH_ARMS - 1], 1);
        let arms: Vec<_> = plan.dispatch.iter().copied().collect();
        assert!(arms.len() >= 2);
        assert_eq!(arms[0].backend, PlanBackend::Cps);
        assert_eq!(arms[0].max_len, Some(14_285));
        assert_eq!(arms[arms.len() - 1].backend, PlanBackend::Dfa);
        assert_eq!(arms[arms.len() - 1].max_len, None);
        assert!(plan.dispatch.thresholds().count() >= 1);
    }

    #[test]
    fn arms_never_exceed_the_cap_and_thresholds_stay_monotonic() {
        let candidates = [
            linear(PlanBackend::Cps, 0, 64, 0),
            linear(PlanBackend::Literal, 10_000, 8, 1),
            linear(PlanBackend::Dfa, 1_000_000, 1, 2),
        ];
        let plan = plan_regimes(&candidates, ComplexityFloor::ProvenPerByte).expect("non-empty");
        assert!(plan.dispatch.arm_count() <= MAX_DISPATCH_ARMS);
        let thresholds: Vec<_> = plan.dispatch.thresholds().collect();
        assert!(thresholds.windows(2).all(|pair| pair[0] < pair[1]));
    }

    #[test]
    fn a_crossover_over_the_code_size_budget_stays_single_armed() {
        let mut small = linear(PlanBackend::Cps, 0, 8, 0);
        let mut large = linear(PlanBackend::Dfa, 100_000, 1, 1);
        small.size.generated_units = MAX_DISPATCH_GENERATED_UNITS;
        large.size.generated_units = 1;
        let plan =
            plan_regimes(&[small, large], ComplexityFloor::ProvenPerByte).expect("non-empty");
        assert!(!plan.dispatch.banded);
        assert_eq!(plan.overall, 1);
        assert_eq!(
            plan.dispatch.decision,
            DispatchDecision::FootprintBudgetExceeded
        );
        assert!(plan.dispatch.cost.generated_units > MAX_DISPATCH_GENERATED_UNITS);
    }

    #[test]
    fn a_narrow_crossover_that_cannot_amortize_stays_single_armed() {
        let candidates = [
            linear(PlanBackend::Cps, 0, 2, 0),
            linear(PlanBackend::Dfa, 1, 1, 1),
        ];
        let plan = plan_regimes(&candidates, ComplexityFloor::ProvenPerByte).expect("non-empty");
        assert!(!plan.dispatch.banded);
        assert!(matches!(
            plan.dispatch.decision,
            DispatchDecision::RuntimeSavingsTooSmall | DispatchDecision::NotAmortized
        ));
    }

    #[test]
    fn an_unbounded_backtracker_is_refused_while_a_bounded_candidate_exists() {
        let cps = BandCandidate {
            backend: PlanBackend::Cps,
            complexity: ComplexityBound::Backtracking,
            work: curve(0, 1, None),
            size: PlanSizeEstimate::default(),
            density_probe: None,
            priority: 0,
            cps_bound: Some(CpsWorkBound::Unbounded),
        };
        let bounded = linear(PlanBackend::Dfa, 10_000, 2, 1);
        let plan =
            plan_regimes(&[cps, bounded], ComplexityFloor::ProvenPerByte).expect("non-empty");
        assert_eq!(plan.winners, [1, 1, 1]);
        assert_eq!(plan.overall, 1);
    }

    #[test]
    fn a_polynomial_cps_candidate_enters_only_a_band_its_static_bound_covers() {
        // `work_bound(256) = 65_536` fits under the linear alternative's
        // worst case at the same probe; `work_bound(4096) = 16_777_216` does
        // not, and the unbounded band has no maximum to bound at all.
        let cps = BandCandidate {
            backend: PlanBackend::Cps,
            complexity: ComplexityBound::PolynomialBytes { degree: 2 },
            work: curve(0, 1, None),
            size: PlanSizeEstimate::default(),
            density_probe: None,
            priority: 0,
            cps_bound: Some(CpsWorkBound::Polynomial { degree: 2 }),
        };
        let bounded = linear(PlanBackend::Dfa, 0, 1_000, 1);
        let candidates = [cps, bounded];
        assert!(candidates[0].admitted_into(
            SizeBand::Short,
            ComplexityFloor::ProvenPerByte,
            candidates[1].worst_case(SizeBand::Short)
        ));
        assert!(!candidates[0].admitted_into(
            SizeBand::Medium,
            ComplexityFloor::ProvenPerByte,
            candidates[1].worst_case(SizeBand::Medium)
        ));
        assert!(!candidates[0].admitted_into(
            SizeBand::Long,
            ComplexityFloor::ProvenPerByte,
            candidates[1].worst_case(SizeBand::Long)
        ));
    }

    #[test]
    fn an_equal_cost_tie_is_broken_by_priority_alone() {
        let candidates = [
            linear(PlanBackend::Dfa, 7, 3, 9),
            linear(PlanBackend::Literal, 7, 3, 2),
        ];
        let plan = plan_regimes(&candidates, ComplexityFloor::ProvenPerByte).expect("non-empty");
        assert_eq!(plan.overall, 1);
        assert!(!plan.dispatch.banded);
    }

    #[test]
    fn an_empty_portfolio_has_no_plan() {
        assert!(plan_regimes(&[], ComplexityFloor::ProvenPerByte).is_none());
    }
}
