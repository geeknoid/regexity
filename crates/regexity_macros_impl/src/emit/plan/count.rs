//! The count operation's candidate portfolio (P7/P11).
//!
//! Counting is not searching. It needs how many matches there are, never
//! where they are and never what their groups were, so its winning algorithm
//! is routinely not the one `find` would pick -- an exact bulk count, a
//! match-span iterator and a linear machine are all plausible answers, and
//! which one wins is a property of the *operation*, not of the pattern's
//! start-position analysis.
//!
//! This module is the count operation's own selection. Every count family the
//! emitter can produce offers a [`CountCandidateSpec`] -- a typed lowering
//! descriptor ([`CountPlanSpec`]), a proven work bound, a cost curve and a
//! tie-break rank -- and [`select_count_plan`] compares the complete set
//! before anything is lowered. What replaced a first-present `if`/`else`
//! chain over pre-built token bodies is exactly this: a chain cannot say why
//! a family lost, cannot refuse a family whose worst case is unacceptable,
//! and cannot let a cheaper family overtake an earlier one.
//!
//! # Lowering-specific count work
//!
//! Literal-set families now carry equations fitted from forced Gungraun
//! measurements: scanner slope and setup, expected/adversarial candidate and
//! match density, verifier work, restart factor, and match publication. Other
//! families retain the shared score until they receive the same measured
//! treatment; exact ties still fall back to [`CountCandidateSpec::priority`].

use super::calibration::count_work;
use super::candidate::{
    BackendAttempt, BackendDecline, BackendPortfolio, ComplexityBound, PlanCandidate,
    WorkCalibration, WorkEquation,
};
use super::cost::{PlanScore, total_ascii_rank};
use super::cps_bound::CpsWorkBound;
use super::ir::{CountKernel, OperationPlan, PlanBackend, PlanRequirements, RequiredFact};
use super::operation::RegexOperation;
use super::regime::{BandCandidate, MAX_DISPATCH_ARMS, RegimeDispatch, plan_regimes};
use super::select::CountPlanSpec;

/// A measured count-lowering equation for the literal-set families whose
/// shared required-candidate score previously tied.
pub(crate) fn literal_set_work_equation(
    kernel: CountKernel,
    required: RequiredFact,
    candidate_density: u32,
    complexity: ComplexityBound,
) -> WorkEquation {
    let scale = count_work::SCALE;
    let scaled_density = |density: u32| {
        u32::try_from(
            u64::from(density.min(total_ascii_rank()))
                .saturating_mul(u64::from(scale))
                .saturating_add(u64::from(total_ascii_rank() - 1))
                / u64::from(total_ascii_rank()),
        )
        .unwrap_or(u32::MAX)
        .max(1)
    };
    let expected_candidates = scaled_density(candidate_density);
    let expected_matches = scaled_density(required.estimated_density);
    let min_bytes = match required.content {
        super::ir::RequiredContent::LiteralSet { min_bytes, .. } => min_bytes.max(1),
        _ => 1,
    };
    let literal_set_setup = count_work::COMMON_PREFIX_SETUP
        .saturating_add(count_work::LITERAL_SET_SETUP_GAP)
        .saturating_add(
            min_bytes
                .saturating_sub(count_work::LITERAL_SET_LONG_NEEDLE_START)
                .saturating_mul(count_work::LITERAL_SET_LONG_NEEDLE_SETUP),
        );
    let adversarial = scale.div_ceil(min_bytes);
    let base = PlanCandidate::new(
        CountPlanSpec::literal_validated(kernel, true)
            .operation_with_required(PlanRequirements::default(), required),
        complexity,
        PlanScore::default(),
    )
    .work_equation();
    match kernel {
        CountKernel::CommonPrefixClassSuffix => WorkEquation {
            calibration: WorkCalibration::MeasuredHeldOut,
            comparison_bias: 0,
            setup_cost: count_work::COMMON_PREFIX_SETUP,
            expected_per_byte: 0,
            scan_work: count_work::COMMON_PREFIX_SCAN,
            sparse_scan_work: None,
            sparse_setup_cost: None,
            density_scale: scale,
            expected_candidates,
            adversarial_candidates: adversarial.saturating_mul(6).div_ceil(5),
            verifier_work: count_work::COMMON_PREFIX_VERIFY,
            restart_work: 0,
            automaton_width: 0,
            expected_matches,
            adversarial_matches: adversarial,
            match_publication_cost: count_work::COMMON_PREFIX_PUBLISH,
            capture_cost: 0,
            capture_publication_cost: 0,
            operation_work: 0,
            early_termination_credit: 0,
            limit_credit: 0,
            worst_case_per_byte: base.worst_case_per_byte,
            restart_factor: base.restart_factor,
        },
        CountKernel::LiteralSet | CountKernel::FoldedLiteralProbe => WorkEquation {
            calibration: WorkCalibration::MeasuredHeldOut,
            comparison_bias: 0,
            setup_cost: literal_set_setup,
            expected_per_byte: 0,
            scan_work: count_work::LITERAL_SET_SCAN,
            sparse_scan_work: None,
            sparse_setup_cost: None,
            density_scale: scale,
            expected_candidates: 0,
            adversarial_candidates: 0,
            verifier_work: 0,
            restart_work: 0,
            automaton_width: 0,
            expected_matches,
            adversarial_matches: adversarial,
            match_publication_cost: count_work::LITERAL_SET_PUBLISH,
            capture_cost: 0,
            capture_publication_cost: 0,
            operation_work: 0,
            early_termination_credit: 0,
            limit_credit: 0,
            worst_case_per_byte: base.worst_case_per_byte,
            restart_factor: base.restart_factor,
        },
        _ => base,
    }
}

/// One count family's complete offer, before anything is lowered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct CountCandidateSpec {
    /// The typed lowering descriptor this family would lower through.
    pub(crate) spec: CountPlanSpec,
    /// The structural work bound the descriptor proves.
    pub(crate) complexity: ComplexityBound,
    /// The calibrated cost this family scans at.
    pub(crate) cost: PlanScore,
    /// This lowering family's own expected/adversarial work terms.
    pub(crate) work: WorkEquation,
    /// Byte sampled when expected and adversarial density equations cross at
    /// materially different lengths.
    pub(crate) density_probe: Option<u8>,
    /// The emitter's own offer rank; lower wins an exact cost tie.
    pub(crate) priority: u32,
    /// The P14 static work bound, for a continuation-passing family whose
    /// admission into a bounded haystack band depends on it.
    pub(crate) cps_bound: Option<CpsWorkBound>,
}

impl CountCandidateSpec {
    /// This family's plan, resolved against the authoritative required fact.
    fn plan(self, requirements: PlanRequirements, required: RequiredFact) -> OperationPlan {
        RegexOperation::Count.erase_captures(
            self.spec.operation_with_required(
                RegexOperation::Count.requirements(requirements),
                required,
            ),
        )
    }
}

/// The count operation's selection: what won, per band, and what lost.
#[derive(Clone, Debug)]
pub(crate) struct CountSelection {
    /// The index of the band-independent winner in the offered slice.
    pub(crate) winner: usize,
    /// Candidate indexes corresponding to the emitted dispatch arms.
    pub(crate) arm_winners: [usize; MAX_DISPATCH_ARMS],
    /// Alternate candidate indexes for density-sampled arms.
    pub(crate) arm_alternates: [Option<usize>; MAX_DISPATCH_ARMS],
    /// The winner's plan, reported as `CodegenFacts::plans.count`.
    pub(crate) plan: OperationPlan,
    /// The selected family's lowering-specific work equation.
    pub(crate) work: WorkEquation,
    /// Every family attempted, chosen and declined, with a structured reason.
    pub(crate) backends: BackendPortfolio,
    /// The generated size-band dispatch, single-armed unless the cost curves
    /// crossed.
    pub(crate) dispatch: RegimeDispatch,
}

/// Compare every offered count family and select the winner.
///
/// `forced` pins the selection to one backend for the test-only forcing
/// interface (P7/T1): a family that lowers through it is used regardless of
/// what cost comparison would have chosen, and a `forced` backend no offered
/// family provides is reported as a decline rather than silently ignored.
/// Forcing never bypasses a structural refusal, because a family that does
/// not apply to the pattern was never offered in the first place.
///
/// Returns `None` for an empty portfolio, which a caller that has established
/// it has at least a fallback family to offer cannot produce.
pub(crate) fn select_count_plan(
    candidates: &[CountCandidateSpec],
    requirements: PlanRequirements,
    required: RequiredFact,
    forced: Option<PlanBackend>,
) -> Option<CountSelection> {
    let floor = RegexOperation::Count.complexity_floor();
    let plans: Vec<OperationPlan> = candidates
        .iter()
        .map(|candidate| candidate.plan(requirements, required))
        .collect();
    let band_candidates: Vec<BandCandidate> = candidates
        .iter()
        .zip(&plans)
        .map(|(candidate, plan)| BandCandidate {
            backend: plan.backend,
            complexity: candidate.complexity,
            work: candidate.work,
            size: plan.size_estimate(),
            density_probe: candidate.density_probe,
            priority: candidate.priority,
            cps_bound: candidate.cps_bound,
        })
        .collect();
    let regimes = plan_regimes(&band_candidates, floor)?;
    let pinned = forced.and_then(|backend| {
        plans
            .iter()
            .position(|plan| plan.backend == backend)
            .map(|index| (backend, index))
    });
    let (winner, arm_winners, arm_alternates, dispatch) = match pinned {
        Some((backend, index)) => (
            index,
            [index; MAX_DISPATCH_ARMS],
            [None; MAX_DISPATCH_ARMS],
            RegimeDispatch::single(backend, candidates[index].complexity),
        ),
        None => (
            regimes.overall,
            regimes.arm_winners,
            regimes.arm_alternates,
            regimes.dispatch,
        ),
    };
    let mut backends =
        BackendPortfolio::unconditional(plans[winner].backend, candidates[winner].cost);
    backends.set_chosen_complexity(candidates[winner].complexity);
    let floor_met = band_candidates
        .iter()
        .any(|candidate| floor.admits(candidate.complexity));
    for (index, candidate) in candidates.iter().enumerate() {
        if index == winner || plans[index].backend == plans[winner].backend {
            continue;
        }
        let reason = if floor_met && !floor.admits(candidate.complexity) {
            BackendDecline::UnboundedWorstCase
        } else {
            BackendDecline::NotCompetitive
        };
        backends.push_if_absent(BackendAttempt {
            backend: plans[index].backend,
            outcome: Err(reason),
            complexity: candidate.complexity,
        });
    }
    if let Some(backend) = forced
        && pinned.is_none()
    {
        backends.push(BackendAttempt {
            backend,
            outcome: Err(BackendDecline::Other(
                "no count family for this pattern lowers through this backend",
            )),
            complexity: ComplexityBound::Unspecified,
        });
    }
    Some(CountSelection {
        winner,
        arm_winners,
        arm_alternates,
        plan: plans[winner],
        work: candidates[winner].work,
        backends,
        dispatch,
    })
}

#[cfg(test)]
mod tests {
    use super::super::ir::{CapturePlan, FallbackPlan};
    use super::*;

    fn candidate(spec: CountPlanSpec, priority: u32) -> CountCandidateSpec {
        CountCandidateSpec {
            spec,
            // These fixtures stand for a pattern of statically bounded width,
            // so a validated per-candidate retry has a proven per-byte
            // ceiling and the comparisons below are about cost rather than
            // about the safety floor (which the two unbounded-family tests
            // cover on their own).
            complexity: spec.complexity_bound(Some(64)),
            cost: PlanScore::default(),
            work: PlanCandidate::new(
                spec.operation(PlanRequirements::default()),
                spec.complexity_bound(Some(64)),
                PlanScore::default(),
            )
            .work_equation(),
            density_probe: None,
            priority,
            cps_bound: None,
        }
    }

    fn select(candidates: &[CountCandidateSpec]) -> CountSelection {
        select_count_plan(
            candidates,
            PlanRequirements::default(),
            RequiredFact::UNFILTERED,
            None,
        )
        .expect("a non-empty portfolio always selects")
    }

    #[test]
    fn measured_literal_set_equations_cross_instead_of_following_offer_rank() {
        let required = RequiredFact {
            content: super::super::ir::RequiredContent::LiteralSet {
                alternatives: 4,
                min_bytes: 20,
            },
            exactness: super::super::ir::RequiredExactness::Exact,
            estimated_density: 1,
            verification_cost: 4,
            ..RequiredFact::UNFILTERED
        };
        let complexity = ComplexityBound::LinearWithRestart {
            max_validation_bytes: Some(80),
            max_candidates: None,
        };
        let common_spec =
            CountPlanSpec::literal_validated(CountKernel::CommonPrefixClassSuffix, true);
        let literal_spec = CountPlanSpec::literal_validated(CountKernel::LiteralSet, true);
        let common = literal_set_work_equation(
            CountKernel::CommonPrefixClassSuffix,
            required,
            required.estimated_density,
            complexity,
        );
        let literal = literal_set_work_equation(
            CountKernel::LiteralSet,
            required,
            required.estimated_density,
            complexity,
        );
        assert!(common.expected_total(256) < literal.expected_total(256));
        assert!(common.expected_total(65_536) > literal.expected_total(65_536));
        assert!(common.adversarial_candidates > common.expected_candidates);
        assert!(literal.adversarial_matches > literal.expected_matches);

        let selection = select_count_plan(
            &[
                CountCandidateSpec {
                    spec: common_spec,
                    complexity,
                    cost: PlanScore::default(),
                    work: common,
                    density_probe: Some(b'n'),
                    priority: 9,
                    cps_bound: None,
                },
                CountCandidateSpec {
                    spec: literal_spec,
                    complexity,
                    cost: PlanScore::default(),
                    work: literal,
                    density_probe: None,
                    priority: 0,
                    cps_bound: None,
                },
            ],
            PlanRequirements::default(),
            required,
            None,
        )
        .expect("two measured candidates select");
        assert!(selection.dispatch.banded);
        assert_eq!(selection.winner, 1);
        assert_eq!(selection.arm_winners[0], 0);
        assert_eq!(selection.arm_winners[1], 0);
        assert_eq!(selection.arm_alternates[1], Some(1));
        assert_eq!(selection.arm_winners[2], 1);
    }

    #[test]
    fn an_exact_cost_tie_is_decided_by_the_offer_rank_alone() {
        // The property that makes replacing the emitter's first-present chain
        // behavior-preserving: equal-cost families are selected in offer
        // order, which is the order the chain tried them in.
        let selection = select(&[
            candidate(CountPlanSpec::anchored(CountKernel::Anchored), 0),
            candidate(CountPlanSpec::class(CountKernel::ClassRun), 1),
            candidate(CountPlanSpec::span(), 2),
        ]);
        assert_eq!(selection.winner, 0);
        assert_eq!(
            selection.plan.backend,
            PlanBackend::CountKernel(CountKernel::Anchored)
        );
        assert_eq!(selection.backends.chosen, selection.plan.backend);
        assert!(!selection.dispatch.banded);
    }

    #[test]
    fn an_unbounded_family_is_refused_while_a_bounded_family_applies() {
        let cps = CountCandidateSpec {
            spec: CountPlanSpec::cps(false),
            complexity: ComplexityBound::Backtracking,
            cost: PlanScore::default(),
            work: PlanCandidate::new(
                CountPlanSpec::cps(false).operation(PlanRequirements::default()),
                ComplexityBound::Backtracking,
                PlanScore::default(),
            )
            .work_equation(),
            density_probe: None,
            priority: 0,
            cps_bound: Some(CpsWorkBound::Unbounded),
        };
        let bounded = candidate(CountPlanSpec::literal(CountKernel::ExactLiteral, false), 9);
        let selection = select(&[cps, bounded]);
        assert_eq!(selection.winner, 1);
        assert_eq!(
            selection.backends.decline_reason(PlanBackend::Cps),
            Some(BackendDecline::UnboundedWorstCase)
        );
    }

    #[test]
    fn an_unbounded_family_still_wins_when_it_is_the_only_one_offered() {
        let cps = CountCandidateSpec {
            spec: CountPlanSpec::cps(false),
            complexity: ComplexityBound::Backtracking,
            cost: PlanScore::default(),
            work: PlanCandidate::new(
                CountPlanSpec::cps(false).operation(PlanRequirements::default()),
                ComplexityBound::Backtracking,
                PlanScore::default(),
            )
            .work_equation(),
            density_probe: None,
            priority: 0,
            cps_bound: Some(CpsWorkBound::Unbounded),
        };
        let selection = select(&[cps]);
        assert_eq!(selection.winner, 0);
        assert_eq!(selection.plan.backend, PlanBackend::Cps);
        assert_eq!(selection.backends.decline_reason(PlanBackend::Cps), None);
    }

    #[test]
    fn every_losing_family_is_reported_with_a_structured_reason() {
        let selection = select(&[
            candidate(CountPlanSpec::literal(CountKernel::ExactLiteral, false), 0),
            candidate(CountPlanSpec::class(CountKernel::ClassRun), 1),
        ]);
        assert_eq!(
            selection
                .backends
                .decline_reason(PlanBackend::CountKernel(CountKernel::ClassRun)),
            Some(BackendDecline::NotCompetitive)
        );
        assert_eq!(selection.backends.iter().count(), 2);
    }

    #[test]
    fn the_selected_count_plan_is_capture_erased() {
        // Counting publishes no groups, so no capture-bearing field may
        // survive selection -- the contamination rule P11 names, enforced
        // here rather than assumed.
        let selection = select_count_plan(
            &[candidate(CountPlanSpec::span(), 0)],
            PlanRequirements {
                capture_side_effects: true,
                ..PlanRequirements::default()
            },
            RequiredFact::UNFILTERED,
            None,
        )
        .expect("a non-empty portfolio always selects");
        assert_eq!(selection.plan.captures, CapturePlan::Erased);
        assert_eq!(selection.plan.fallback, FallbackPlan::None);
        assert!(!selection.plan.requirements.capture_side_effects);
        assert!(RegexOperation::Count.capture_layout_is_sound(selection.plan));
    }

    #[test]
    fn forcing_a_backend_selects_the_family_that_lowers_through_it() {
        let candidates = [
            candidate(CountPlanSpec::literal(CountKernel::ExactLiteral, false), 0),
            candidate(CountPlanSpec::span(), 1),
        ];
        let selection = select_count_plan(
            &candidates,
            PlanRequirements::default(),
            RequiredFact::UNFILTERED,
            Some(PlanBackend::Span),
        )
        .expect("a non-empty portfolio always selects");
        assert_eq!(selection.winner, 1);
        assert_eq!(selection.plan.backend, PlanBackend::Span);
        assert!(!selection.dispatch.banded);
    }

    #[test]
    fn forcing_a_backend_no_family_provides_is_reported_rather_than_ignored() {
        let candidates = [candidate(CountPlanSpec::span(), 0)];
        let selection = select_count_plan(
            &candidates,
            PlanRequirements::default(),
            RequiredFact::UNFILTERED,
            Some(PlanBackend::CountKernel(CountKernel::Reverse)),
        )
        .expect("a non-empty portfolio always selects");
        assert_eq!(selection.plan.backend, PlanBackend::Span);
        assert!(matches!(
            selection
                .backends
                .decline_reason(PlanBackend::CountKernel(CountKernel::Reverse)),
            Some(BackendDecline::Other(_))
        ));
    }

    #[test]
    fn an_empty_portfolio_selects_nothing() {
        assert!(
            select_count_plan(
                &[],
                PlanRequirements::default(),
                RequiredFact::UNFILTERED,
                None
            )
            .is_none()
        );
    }
}
