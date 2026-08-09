use super::cost::total_ascii_rank;
use super::ir::{OperationPlan, PlanBackend, PlanSizeEstimate};
use super::{ComplexityBound, PlanScore, WorkCalibration, WorkEquation};
/// One backend's complete offer for one operation, before selection.
///
/// This is the "one `PlanCandidate` representation" P7 calls for: every field
/// a caller needs to compare two backends without re-deriving anything from
/// the AST. Where a field already exists on [`OperationPlan`] (candidate
/// source, validator, advance rule, required fact, capture plan) or
/// [`PlanSizeEstimate`], it is carried by reference to that type rather than
/// duplicated, so the two representations cannot disagree; `complexity` is the
/// one dimension neither already carried.
///
/// "Supported operations" is not a field here: a candidate already names one
/// operation (`plan` is that operation's [`OperationPlan`]), and a backend's
/// full operation support is the set of operations for which
/// [`BackendPortfolio`](super::BackendPortfolio) holds an `Ok` attempt for it, one portfolio per
/// operation, rather than a bitset duplicating that information on every
/// candidate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlanCandidate {
    /// The complete lowering descriptor for this operation under this
    /// backend: candidate source, validator, advance rule, required fact and
    /// capture plan.
    pub plan: OperationPlan,
    /// The structural work bound this backend guarantees for this operation,
    /// independent of the haystack it is given.
    pub complexity: ComplexityBound,
    /// The calibrated expected cost, identical to what selection compares
    /// candidates by.
    pub cost: PlanScore,
    /// The pre-emission footprint estimate, identical to
    /// [`OperationPlan::size_estimate`].
    pub size: PlanSizeEstimate,
}

impl PlanCandidate {
    /// Build a candidate from a selected plan, deriving `size` from it so a
    /// call site cannot construct a candidate whose footprint disagrees with
    /// the plan it describes.
    #[must_use]
    pub(crate) fn new(plan: OperationPlan, complexity: ComplexityBound, cost: PlanScore) -> Self {
        Self {
            plan,
            complexity,
            cost,
            size: plan.size_estimate(),
        }
    }

    /// This candidate's symbolic total-work equation (P12): the expected cost
    /// [`PlanScore`] already models, combined with the worst-case per-byte
    /// ceiling [`ComplexityBound`] proves, as one equation over haystack
    /// length rather than two separately-read fields.
    #[must_use]
    pub fn work_equation(&self) -> WorkEquation {
        let (worst_case_per_byte, structural_width, restart_factor) = match self.complexity {
            ComplexityBound::LinearBytes => (Some(1), 0, 1),
            ComplexityBound::LinearBytesTimesStates { states }
            | ComplexityBound::LazyLinearBytes { states } => (Some(states), states.max(1), 1),
            ComplexityBound::BudgetedSteps { max_steps } => (Some(max_steps), 0, 1),
            ComplexityBound::LinearWithRestart {
                max_validation_bytes,
                max_candidates,
            } => {
                let restart = max_validation_bytes
                    .unwrap_or_else(|| self.cost.verification_distance.max(1))
                    .max(1);
                // Total work is candidates × validation distance, so a
                // per-byte ceiling exists only when one factor is statically
                // bounded: `n` restarts of a bounded attempt cost `restarts ×
                // distance` per byte, and a bounded number of unbounded
                // attempts cost that count per byte. With neither bounded the
                // product is quadratic, which this linear equation cannot
                // represent and must not pretend to -- `worst_case_total`
                // reports `None` rather than a linear number that understates
                // it by a factor of `n`.
                let per_byte = match (max_validation_bytes, max_candidates) {
                    (Some(distance), _) => Some(distance.max(1)),
                    (None, Some(count)) => Some(count),
                    (None, None) => None,
                };
                (per_byte, 0, restart)
            }
            ComplexityBound::Backtracking
            | ComplexityBound::Unspecified
            | ComplexityBound::PolynomialBytes { .. } => (None, 0, 1),
        };
        let scale = total_ascii_rank();
        let anchored = matches!(
            self.plan.anchor,
            super::ir::AnchorPlan::Beginning
                | super::ir::AnchorPlan::End
                | super::ir::AnchorPlan::EndZ
                | super::ir::AnchorPlan::SuppliedPosition
        );
        let exact_candidates = matches!(
            self.plan.extent,
            super::ir::MatchExtent::Candidate | super::ir::MatchExtent::FirstAccept
        );
        let scans_haystack = !anchored
            && !matches!(
                self.plan.candidate,
                super::ir::CandidateSource::Beginning
                    | super::ir::CandidateSource::SuppliedPosition
            );
        let expected_candidates = if anchored {
            1
        } else {
            match self.plan.candidate {
                super::ir::CandidateSource::EveryPosition => scale,
                super::ir::CandidateSource::LineStarts => self
                    .plan
                    .required
                    .estimated_density
                    .min(scale.saturating_div(16).max(1))
                    .max(1),
                _ => self.plan.required.estimated_density.min(scale).max(1),
            }
        };
        let adversarial_candidates = if anchored { 1 } else { scale };
        let expected_matches = if exact_candidates {
            expected_candidates
        } else {
            self.plan.required.estimated_density.min(scale).max(1)
        };
        let min_match_bytes = match self.plan.required.content {
            super::ir::RequiredContent::Literal { bytes }
            | super::ir::RequiredContent::LiteralSet {
                min_bytes: bytes, ..
            } => bytes.max(1),
            _ => 1,
        };
        let adversarial_matches = if anchored {
            1
        } else {
            scale.div_ceil(min_match_bytes)
        };
        let scan_work = if scans_haystack && structural_width == 0 {
            match self.plan.candidate {
                super::ir::CandidateSource::Automaton => structural_width.max(1),
                super::ir::CandidateSource::LiteralSet
                | super::ir::CandidateSource::BranchCandidates => 2,
                _ => 1,
            }
        } else {
            0
        };
        let verifier_work = if exact_candidates {
            u32::from(
                structural_width == 0
                    && matches!(
                        self.plan.candidate,
                        super::ir::CandidateSource::EveryPosition
                            | super::ir::CandidateSource::LineStarts
                            | super::ir::CandidateSource::CharacterClass
                            | super::ir::CandidateSource::ReverseRequiredAtom
                    ),
            )
        } else {
            self.cost
                .verification_cost
                .saturating_add(self.cost.verification_distance)
                .max(1)
        };
        let match_publication_cost = self.cost.match_density_cost.max(u32::from(matches!(
            self.plan.advance,
            super::ir::AdvancePlan::NonOverlappingForward
                | super::ir::AdvancePlan::NonOverlappingReverse
                | super::ir::AdvancePlan::PushAbsolute
        )));
        let capture_publication_cost = if matches!(
            self.plan.captures,
            super::ir::CapturePlan::Semantic
                | super::ir::CapturePlan::Inline
                | super::ir::CapturePlan::RecoverFromSpan
        ) {
            self.cost
                .capture_publication_cost
                .max(self.cost.capture_cost.max(1))
        } else {
            0
        };
        let operation_work = self
            .cost
            .copied_output_cost
            .saturating_add(self.cost.separator_traversal_cost)
            .saturating_add(self.cost.replacement_expansion_cost)
            .saturating_add(self.cost.stream_state_cost);
        let publication_per_byte = adversarial_matches
            .saturating_mul(match_publication_cost.saturating_add(capture_publication_cost))
            .div_ceil(scale.max(1));
        let operation_per_byte = operation_work.div_ceil(scale.max(1));
        let worst_case_per_byte = worst_case_per_byte.map(|per_byte| {
            per_byte
                .saturating_add(publication_per_byte)
                .saturating_add(operation_per_byte)
        });
        let setup_cost = self
            .cost
            .setup_cost
            .saturating_add(self.cost.start_discovery_cost);
        let setup_cost = match self.plan.backend {
            PlanBackend::Cps => setup_cost.max(96),
            PlanBackend::Nfa => setup_cost.max(128),
            _ => setup_cost,
        };
        WorkEquation {
            calibration: if self.complexity == ComplexityBound::Unspecified {
                WorkCalibration::Uncalibrated
            } else {
                WorkCalibration::LoweringDerived
            },
            comparison_bias: 0,
            setup_cost,
            expected_per_byte: 0,
            scan_work,
            sparse_scan_work: None,
            sparse_setup_cost: None,
            density_scale: scale,
            expected_candidates,
            adversarial_candidates,
            verifier_work,
            restart_work: u32::from(!anchored && !exact_candidates),
            automaton_width: structural_width,
            expected_matches,
            adversarial_matches,
            match_publication_cost,
            capture_cost: self.cost.capture_cost,
            capture_publication_cost,
            operation_work,
            early_termination_credit: self.cost.early_termination_credit,
            limit_credit: self.cost.limit_credit,
            worst_case_per_byte,
            restart_factor,
        }
    }
}
