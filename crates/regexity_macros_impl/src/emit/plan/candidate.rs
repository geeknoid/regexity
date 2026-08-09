//! The backend-neutral candidate portfolio (P7) and the structured reasons a
//! backend was not selected.
//!
//! [`OperationPlan`] already names *what was chosen*: a candidate source, a
//! validator, an advance rule, a backend and its lowering. What it cannot say
//! is *what else was tried and why it lost* -- and without that, a caller
//! cannot tell a backend that was never offered a chance from one that was
//! offered and declined, nor a structural refusal (this pattern cannot use
//! this backend at all) from a cost refusal (it could, but a cheaper candidate
//! won). [`BackendPortfolio`] is that record, in the same spirit
//! [`CandidateComparison`](super::CandidateComparison) already gives the
//! required-candidate layer.
//!
//! # What is compared here
//!
//! Two portfolios are built from this vocabulary, one per selecting
//! operation. The primary matcher's family comparison ([`super::primary`],
//! lowered by `crate::emit::regex`'s `emit_primary_portfolio`) is one: every
//! family that can answer `find` -- the prefilter shapes, the literal and
//! literal-set scanners, the bit-parallel automaton, the eager table, the
//! reverse walk, and the general emitter beneath them -- offers a candidate
//! before any of them is lowered. The count operation's own family
//! comparison ([`super::count`], lowered by `crate::emit::count`) is the
//! other. Each replaced a first-present chain of independently emitted token
//! bodies. Every public operation then re-judges the shared attempts against
//! its own information need through
//! [`super::operation::OperationPortfolio`], so no operation adopts
//! another's selection.
//!
//! The refusals are kept apart at their source rather than collapsed here.
//! Forcing `Dfa` neither loses a structurally eligible pattern to the cost
//! gate (`RegexBuilder::analyze` compiles the table whenever the tier's
//! language admits it and a `Dfa` force is in effect) nor reports a cost
//! reason for a structural one: the language refusal, the table
//! construction's own refusal and the cost gate each name themselves through
//! `EmitContext::dfa_decline`, which is what
//! [`BackendDecline::NotCompetitive`] is reserved for. See
//! `RegexBuilder::force_backend`'s own doc comment and
//! [`EmitContext::forced_backend`](super::super::EmitContext).

use super::PlanScore;
use super::cost::total_ascii_rank;
use super::ir::{OperationPlan, PlanBackend, PlanSizeEstimate};
use crate::dfa::Unsupported as DfaUnsupported;

/// A structural bound on how much work a backend's execution can do, as a
/// function of the haystack it is given.
///
/// This is the one piece of a candidate's story no existing type already
/// carries: [`PlanScore`] orders candidates by expected cost, but says nothing
/// about the shape of the worst case, and that shape is exactly what P12's
/// asymptotic-complexity modelling and T2's geometric-growth gate both need a
/// name for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ComplexityBound {
    /// `O(haystack bytes)`: one table lookup or one byte-set test per byte,
    /// with no per-position retry.
    LinearBytes,
    /// `O(haystack bytes × program states)`: a bounded active-thread walk
    /// (the Pike-VM floor, P8) rather than a backtracking search.
    LinearBytesTimesStates {
        /// The program's state count, so a caller can see the constant factor
        /// this bound carries rather than only its shape.
        states: u32,
    },
    /// `O(candidate positions × validation distance)`: a per-position retry,
    /// whose two factors are named separately because neither one alone
    /// bounds the work. Declared rather than folded into [`Self::LinearBytes`],
    /// per P10's requirement that a restart factor be priced rather than
    /// hidden behind a per-position linear claim -- and, since an unrestricted
    /// restart is `O(n^2)` rather than `O(n)` (an `a*b` miss on an all-`a`
    /// haystack re-reads the whole run from every one of its positions), it
    /// only counts as a *per-byte* proof when one of the two factors is
    /// statically bounded. With neither bounded this is still a proven
    /// worst case, but a quadratic one: see
    /// [`Self::per_byte_worst_case_is_proven`] and
    /// [`Self::worst_case_is_proven`], which draw exactly that distinction.
    LinearWithRestart {
        /// A statically proven ceiling on the bytes one restart's validation
        /// may read before it reports a match or fails, or `None` when a
        /// single attempt can read to the end of the haystack. A pattern of
        /// bounded width bounds this; an unbounded one does not.
        max_validation_bytes: Option<u32>,
        /// A statically proven ceiling on how many positions a restart may be
        /// paid at, independent of haystack length, or `None` when a haystack
        /// can propose a candidate at every position.
        max_candidates: Option<u32>,
    },
    /// `O(haystack bytes)` amortized, via a bounded per-search-call
    /// transition cache that determinizes on demand (F2): a state reached
    /// again within the same search costs one lookup, exactly like
    /// [`Self::LinearBytes`]. The worst case is
    /// `O(haystack bytes × states)` -- the identical bound
    /// [`Self::LinearBytesTimesStates`] names -- reached only when the
    /// haystack drives the search through more distinct states than the
    /// cache ceiling can hold, at which point every further transition is
    /// computed but not remembered rather than growing the cache further.
    /// P12's selection must therefore price this candidate's *worst* case
    /// identically to the Pike-VM floor's, and may only credit the amortized
    /// term within a haystack-size band the cache ceiling is known to cover.
    LazyLinearBytes {
        /// The program's state count, the same constant factor
        /// [`Self::LinearBytesTimesStates`] carries, since this bound's
        /// worst case is that one.
        states: u32,
    },
    /// No static bound: the continuation-passing matcher backtracks with no
    /// provable polynomial degree -- [`crate::emit::analysis::has_ambiguous_general_loop`]'s
    /// catastrophic-backtracking shape (P14).
    Backtracking,
    /// `O(haystack bytes ^ degree)`: a continuation-passing search whose
    /// ambiguity shape is a *bounded* polynomial rather than provably
    /// unbounded (P14). `degree` is derived from
    /// [`crate::emit::analysis::unbounded_ambiguity_exponent`]: an
    /// unanchored search already costs `O(n^2)` by walking every start
    /// position, and each chained ambiguity point beyond the first compounds
    /// one more degree onto that baseline, per that function's own module
    /// docs. Unlike [`Self::Backtracking`], P13's `work_bound(max_haystack_len)`
    /// can be evaluated for this shape (see
    /// [`super::cps_bound::CpsWorkBound`]), which is what lets a
    /// haystack-size band admit CPS rather than only ever excluding it.
    PolynomialBytes {
        /// The proven polynomial degree; see the variant docs.
        degree: u32,
    },
    /// A non-regular CPS matcher guarded by a fixed whole-search step ceiling.
    ///
    /// Candidate retries share this allowance, so the total work cannot exceed
    /// `max_steps` even when the static ambiguity analysis cannot name a
    /// polynomial degree.
    BudgetedSteps {
        /// Maximum generated CPS function entries in one search.
        max_steps: u32,
    },
    /// This attempt's complexity has not yet been modeled: the backend
    /// participates in [`BackendPortfolio`] through
    /// [`BackendPortfolio::unconditional`] rather than through a
    /// `*_plan_candidate` function, which is the outstanding P7/P12
    /// migration this variant names honestly rather than defaulting to a
    /// bound (favorable or not) nothing computed.
    Unspecified,
}

impl ComplexityBound {
    /// Whether this bound proves a *per-byte* worst-case ceiling: work linear
    /// in the haystack, times at most a state count or a restart factor.
    ///
    /// This is the property a scanning operation's safety floor is stated in
    /// terms of (see [`ComplexityFloor`](super::operation::ComplexityFloor)):
    /// a plan with this property cannot be driven superlinear by any
    /// haystack, which is precisely what P12 requires selection to check
    /// before it compares costs at all.
    ///
    /// A restarting candidate qualifies only when one of its two factors is
    /// statically bounded. With a bounded validation distance the total is
    /// `n × distance`; with a bounded candidate count it is `count × n`; with
    /// neither, a haystack that proposes a candidate at every position and
    /// makes every attempt read to the end drives it to `n^2`, which is not a
    /// per-byte ceiling at all -- see [`Self::LinearWithRestart`].
    #[must_use]
    pub const fn per_byte_worst_case_is_proven(self) -> bool {
        match self {
            Self::LinearBytes
            | Self::LinearBytesTimesStates { .. }
            | Self::LazyLinearBytes { .. }
            | Self::BudgetedSteps { .. } => true,
            Self::LinearWithRestart {
                max_validation_bytes,
                max_candidates,
            } => max_validation_bytes.is_some() || max_candidates.is_some(),
            Self::Backtracking | Self::PolynomialBytes { .. } | Self::Unspecified => false,
        }
    }

    /// Whether this bound proves any worst case at all, a polynomial degree
    /// above one included.
    ///
    /// [`Self::Unspecified`] is *not* a proof: an attempt whose complexity
    /// nothing computed is treated as unbounded rather than credited with a
    /// bound it never established. An unbounded-restart
    /// [`Self::LinearWithRestart`] *is* one: retrying a linear attempt at
    /// every position is quadratic, which is a proven polynomial even though
    /// it is not a per-byte ceiling.
    #[must_use]
    pub const fn worst_case_is_proven(self) -> bool {
        self.per_byte_worst_case_is_proven()
            || matches!(
                self,
                Self::PolynomialBytes { .. } | Self::LinearWithRestart { .. }
            )
    }

    /// The polynomial degree in haystack length this bound proves, or `None`
    /// when it proves nothing.
    ///
    /// One place to ask "how badly does this grow" without re-deriving the
    /// answer from the variant at each call site: every per-byte shape is
    /// degree one, an unbounded restart is the quadratic
    /// [`Self::LinearWithRestart`] names, and
    /// [`Self::PolynomialBytes`] carries its own.
    #[must_use]
    pub const fn proven_degree(self) -> Option<u32> {
        match self {
            Self::LinearBytes
            | Self::LinearBytesTimesStates { .. }
            | Self::LazyLinearBytes { .. } => Some(1),
            Self::BudgetedSteps { .. } => Some(0),
            Self::LinearWithRestart { .. } => {
                if self.per_byte_worst_case_is_proven() {
                    Some(1)
                } else {
                    Some(2)
                }
            }
            Self::PolynomialBytes { degree } => Some(degree),
            Self::Backtracking | Self::Unspecified => None,
        }
    }
}

/// A symbolic total-work equation for one candidate, over haystack length `n`
/// (P12).
///
/// This does not carry any input [`PlanScore`]/[`ComplexityBound`] did not
/// already have; it exists so a caller gets one coherent equation rather than
/// having to recombine a scalar score and a complexity shape by hand. See
/// [`PlanCandidate::work_equation`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorkEquation {
    /// Provenance of the coefficients in this equation.
    pub calibration: WorkCalibration,
    /// Residual fitted/legacy intercept not represented by a named lowering
    /// term. This keeps existing calibrated ordering while the explicit terms
    /// explain the slope and density sensitivity.
    pub comparison_bias: u64,
    /// One-time cost of constructing and entering the candidate scanner,
    /// independent of `n`. Copied from [`PlanScore::setup_cost`].
    pub setup_cost: u32,
    /// Residual expected per-byte work not represented by the explicit scan,
    /// candidate, automaton, and publication terms below.
    pub expected_per_byte: u32,
    /// Scanner work per [`Self::density_scale`] bytes.
    pub scan_work: u32,
    /// Zero-candidate scanner work per [`Self::density_scale`] bytes.
    /// `None` preserves [`Self::scan_work`]; `Some(0)` explicitly prices
    /// a scan that short-circuits. Used only by [`Self::sparse_total`].
    pub sparse_scan_work: Option<u32>,
    /// Zero-candidate entry cost, replacing [`Self::setup_cost`] only in
    /// [`Self::sparse_total`]. `None` preserves the shared entry cost.
    /// Residual bias, capture/operation work, and credits still apply.
    pub sparse_setup_cost: Option<u32>,
    /// Scale used by the density terms below. Count-family calibration uses
    /// 1,024-byte units so sub-instruction byte slopes remain representable.
    pub density_scale: u32,
    /// Expected candidate starts per [`Self::density_scale`] bytes.
    pub expected_candidates: u32,
    /// Adversarial candidate starts per [`Self::density_scale`] bytes.
    pub adversarial_candidates: u32,
    /// Work paid for each candidate that reaches the family's verifier.
    pub verifier_work: u32,
    /// Expected bookkeeping paid when a failed candidate restarts scanning.
    pub restart_work: u32,
    /// Active automaton states touched per candidate/byte, where applicable.
    pub automaton_width: u32,
    /// Expected matches published per [`Self::density_scale`] bytes.
    pub expected_matches: u32,
    /// Adversarial matches published per [`Self::density_scale`] bytes.
    pub adversarial_matches: u32,
    /// Work to accumulate or publish one match.
    pub match_publication_cost: u32,
    /// Extra one-time work to publish captures for this operation, copied
    /// from [`PlanScore::capture_cost`].
    pub capture_cost: u32,
    /// Work to publish capture slots for one match.
    pub capture_publication_cost: u32,
    /// Operation-specific work paid per [`Self::density_scale`] haystack
    /// bytes: output copying/traversal and retained streaming state.
    pub operation_work: u32,
    /// Work the operation can avoid after its first accepted result.
    pub early_termination_credit: u32,
    /// Work avoided by a bounded replacement/split limit.
    pub limit_credit: u32,
    /// The guaranteed per-byte work ceiling this candidate's
    /// [`ComplexityBound`] proves, or `None` when the bound is
    /// [`ComplexityBound::Backtracking`], [`ComplexityBound::Unspecified`],
    /// [`ComplexityBound::PolynomialBytes`], or a
    /// [`ComplexityBound::LinearWithRestart`] with neither factor bounded (a
    /// non-linear shape this linear equation cannot represent; see
    /// `crate::emit::plan::cps_bound::CpsWorkBound` for the polynomial
    /// bound's own evaluator).
    /// `worst_case_total(n) = setup_cost + n * worst_case_per_byte +
    /// capture_cost`, when this is `Some`.
    pub worst_case_per_byte: Option<u32>,
    /// The restart factor [`ComplexityBound::LinearWithRestart`] declares, or
    /// `1` for every bound that does not retry per candidate position. Both
    /// `expected_per_byte` and `worst_case_per_byte` already have this folded
    /// in; it is surfaced separately because P13's regime dispatch prices a
    /// restart factor on its own rather than only as part of one combined
    /// number.
    pub restart_factor: u32,
}

/// How a [`WorkEquation`]'s coefficients were obtained.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorkCalibration {
    /// Coefficients were fitted from forced-family instruction measurements
    /// and checked against a disjoint held-out set.
    MeasuredHeldOut,
    /// Terms come from lowering metadata, but have not yet been fitted and
    /// certified against forced-family measurements.
    LoweringDerived,
    /// This candidate still uses the shared/default score rather than
    /// lowering-specific coefficients.
    Uncalibrated,
    /// No competing lowering exists for this operation and pattern, so there
    /// is nothing to calibrate yet.
    SoleEligible,
}

impl WorkEquation {
    const fn scaled(n: u64, rate: u32, scale: u32) -> u64 {
        let scale = if scale == 0 { 1 } else { scale } as u64;
        n.saturating_mul(rate as u64).saturating_add(scale - 1) / scale
    }

    /// This equation's expected total work at haystack length `n`.
    #[must_use]
    pub const fn expected_total(&self, n: u64) -> u64 {
        let candidates = Self::scaled(n, self.expected_candidates, self.density_scale);
        let matches = Self::scaled(n, self.expected_matches, self.density_scale);
        n.saturating_mul(self.expected_per_byte as u64)
            .saturating_add(self.comparison_bias)
            .saturating_add(Self::scaled(n, self.scan_work, self.density_scale))
            .saturating_add(
                candidates.saturating_mul(
                    self.verifier_work
                        .saturating_add(self.automaton_width)
                        .saturating_add(self.restart_work) as u64,
                ),
            )
            .saturating_add(
                matches.saturating_mul(
                    self.match_publication_cost
                        .saturating_add(self.capture_publication_cost) as u64,
                ),
            )
            .saturating_add(Self::scaled(n, self.operation_work, self.density_scale))
            .saturating_add(self.setup_cost as u64)
            .saturating_add(self.capture_cost as u64)
            .saturating_sub(self.early_termination_credit as u64)
            .saturating_sub(self.limit_credit as u64)
    }

    /// Calibrated adversarial-density work, separate from the structural
    /// complexity ceiling returned by [`Self::worst_case_total`].
    #[must_use]
    pub const fn adversarial_total(&self, n: u64) -> u64 {
        let candidates = Self::scaled(n, self.adversarial_candidates, self.density_scale);
        let matches = Self::scaled(n, self.adversarial_matches, self.density_scale);
        n.saturating_mul(self.expected_per_byte as u64)
            .saturating_add(self.comparison_bias)
            .saturating_add(Self::scaled(n, self.scan_work, self.density_scale))
            .saturating_add(
                candidates.saturating_mul(
                    self.verifier_work
                        .saturating_add(self.automaton_width)
                        .saturating_add(self.restart_work) as u64,
                ),
            )
            .saturating_add(
                matches.saturating_mul(
                    self.match_publication_cost
                        .saturating_add(self.capture_publication_cost) as u64,
                ),
            )
            .saturating_add(Self::scaled(n, self.operation_work, self.density_scale))
            .saturating_add(self.setup_cost as u64)
            .saturating_add(self.capture_cost as u64)
            .saturating_sub(self.early_termination_credit as u64)
            .saturating_sub(self.limit_credit as u64)
    }

    /// Calibrated zero-candidate work for held-out sparse haystacks.
    ///
    /// Candidate ranks describe a representative corpus, but an expression can
    /// also see a haystack containing none of its probe byte. P13 uses this
    /// third curve when deriving a density dispatch so the sparse side of a
    /// crossing is not approximated by the training corpus's non-zero floor.
    #[must_use]
    pub const fn sparse_total(&self, n: u64) -> u64 {
        let scan_work = match self.sparse_scan_work {
            Some(work) => work,
            None => self.scan_work,
        };
        let setup_cost = match self.sparse_setup_cost {
            Some(cost) => cost,
            None => self.setup_cost,
        };
        n.saturating_mul(self.expected_per_byte as u64)
            .saturating_add(self.comparison_bias)
            .saturating_add(Self::scaled(n, scan_work, self.density_scale))
            .saturating_add(Self::scaled(n, self.operation_work, self.density_scale))
            .saturating_add(setup_cost as u64)
            .saturating_add(self.capture_cost as u64)
            .saturating_sub(self.early_termination_credit as u64)
            .saturating_sub(self.limit_credit as u64)
    }

    /// This equation's proven worst-case total work at haystack length `n`,
    /// or `None` when [`Self::worst_case_per_byte`] proves nothing.
    ///
    /// This admission ceiling is not a lower bound on comparative cost.
    #[must_use]
    pub const fn worst_case_total(&self, n: u64) -> Option<u64> {
        match self.worst_case_per_byte {
            Some(per_byte) => Some(
                n.saturating_mul(per_byte as u64)
                    .saturating_add(self.setup_cost as u64)
                    .saturating_add(self.capture_cost as u64),
            ),
            None => None,
        }
    }
}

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
/// [`BackendPortfolio`] holds an `Ok` attempt for it, one portfolio per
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
                    .unwrap_or(self.cost.verification_distance.max(1))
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

/// Why a backend was not used for an operation.
///
/// Every variant is either a structural refusal (the construct is not in the
/// backend's language at all) or a cost refusal (the backend could run, but a
/// cheaper candidate was selected instead). Keeping them in one enum is what
/// lets a caller ask "was this pattern too hard for the tier, or merely not
/// worth it" without re-deriving the answer from the pattern.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BackendDecline {
    /// `\1` -- the language is not regular.
    Backreference,
    /// `(?=...)`, `(?<!...)` and friends.
    Lookaround,
    /// `(?>...)` or a possessive quantifier.
    Atomic,
    /// `(?(1)a|b)`.
    Conditional,
    /// `\G`.
    PreviousMatchAnchor,
    /// `\K`.
    MatchStartReset,
    /// `(?2)`: context-free, not regular.
    SubroutineCall,
    /// A line anchor a one-byte lookahead cannot evaluate (`\Z`, CRLF and
    /// multi-terminator line rules).
    LineAnchor,
    /// The automaton would have more states than this backend's budget.
    TooManyStates,
    /// The determinized table would be larger than it is worth emitting.
    TableTooBig,
    /// A `\b`/`\B` needs full Unicode word membership, which a byte automaton
    /// cannot decide and this backend has no runtime fallback for.
    UnicodeWordBoundary,
    /// The search runs right-to-left, which this backend is not wired for yet.
    RightToLeftUnsupported,
    /// The operation must publish capture groups, and this backend is
    /// capture-erased.
    CapturesUnsupported,
    /// This backend was available to the selected primary family, but that
    /// family did not emit a complete lowering for this operation.
    ///
    /// This is deliberately distinct from [`Self::NotCompetitive`]: no cost
    /// comparison took place, so reporting the backend as an eligible loser
    /// would invent a portfolio the generated code cannot execute.
    OperationLoweringUnavailable,
    /// [`EmitContext::heuristics`](super::super::EmitContext) is `false`: every
    /// candidate position must be attempted in order, which this backend
    /// cannot promise while still being this backend.
    HeuristicsDisabled,
    /// The backend applies, but a cheaper candidate was selected instead.
    NotCompetitive,
    /// The backend applies, but its worst case is above this operation's
    /// safety floor and a candidate that meets the floor exists (P12/P14).
    /// A plan is refused this way *before* any cost comparison, so a
    /// superlinear candidate cannot win on a favorable expected-cost proxy.
    UnboundedWorstCase,
    /// Two live alternatives would accept the same byte with no way to
    /// choose between them without trying one and seeing whether the rest of
    /// the pattern goes on to succeed -- the one-pass eligibility witness
    /// (P9). Carries the colliding byte range as the constructive proof.
    Ambiguous {
        /// The lowest byte both alternatives would accept.
        lo: u8,
        /// The highest byte both alternatives would accept.
        hi: u8,
    },
    /// A refusal not yet given its own variant. Carries a fixed description
    /// rather than an owned `String` so this stays `Copy` and embeddable in
    /// [`CodegenFacts`](crate::CodegenFacts); each call site here is a marker
    /// for a decline this module has not been extended to name precisely yet.
    Other(&'static str),
}

impl From<DfaUnsupported> for BackendDecline {
    fn from(reason: DfaUnsupported) -> Self {
        match reason {
            DfaUnsupported::Backreference => Self::Backreference,
            DfaUnsupported::Lookaround => Self::Lookaround,
            DfaUnsupported::Atomic => Self::Atomic,
            DfaUnsupported::Conditional => Self::Conditional,
            DfaUnsupported::PreviousMatchAnchor => Self::PreviousMatchAnchor,
            DfaUnsupported::TooLarge => Self::TooManyStates,
            DfaUnsupported::LineAnchor => Self::LineAnchor,
            DfaUnsupported::TableTooBig => Self::TableTooBig,
            DfaUnsupported::SubroutineCall => Self::SubroutineCall,
            DfaUnsupported::MatchStartReset => Self::MatchStartReset,
        }
    }
}

impl From<crate::dfa::OnePassUnsupported> for BackendDecline {
    fn from(reason: crate::dfa::OnePassUnsupported) -> Self {
        use crate::dfa::OnePassUnsupported;
        match reason {
            OnePassUnsupported::Nfa(e) => Self::from(e),
            OnePassUnsupported::TooLarge => Self::TooManyStates,
            OnePassUnsupported::Ambiguous { lo, hi } => Self::Ambiguous { lo, hi },
        }
    }
}

/// One backend's outcome for one operation: the score it would run at, or the
/// structured reason it did not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BackendAttempt {
    /// Which backend this attempt describes.
    pub backend: PlanBackend,
    /// The candidate's score if it was eligible, or why it was not.
    pub outcome: Result<PlanScore, BackendDecline>,
    /// This attempt's structural work bound (P12), or
    /// [`ComplexityBound::Unspecified`] where the attempt was recorded
    /// through [`BackendPortfolio::unconditional`] rather than through a
    /// `*_plan_candidate` function that computed a real one. Set
    /// independent of `outcome`: a decline still names the shape the backend
    /// would have run at, when that shape was already known before the
    /// decline was reached.
    pub complexity: ComplexityBound,
}

/// The most backend attempts [`BackendPortfolio`] records for one operation.
///
/// Enough for every backend the primary matcher compares (CPS, DFA,
/// Shift-And, the Pike-VM and one-pass floors, the reverse walk, the lazy
/// DFA), for the specialized families the primary portfolio compares beside
/// them, and for the handful of count families that apply to any one pattern
/// at once; a rare overflow sets [`BackendPortfolio::truncated`] rather than
/// growing the record, which must stay `Copy` for
/// [`CodegenFacts`](crate::CodegenFacts).
///
/// The specialized families the primary portfolio added do not widen this,
/// which is worth stating because it is not obvious. Every family that scans
/// the pattern's own required candidate is offered *through the same plan*,
/// so they share one backend between them and the record they lose against
/// is keyed by it; the only two that name their own are the eager table and
/// the reverse walk, both of which `primary_backend_portfolio` already prices
/// from their own candidates. One primary comparison therefore contributes at
/// most one entry beyond the six backends that were always recorded, and one
/// operation's projection of it at most one more.
///
/// It is a size that is paid for: [`CodegenFacts`] is `Copy` and is moved
/// along the whole emission path, so each additional slot costs roughly 72
/// bytes per record it carries. It carries three -- the primary matcher's
/// comparison, `count`'s own, and `anchored`'s where a re-lowering carried
/// one across -- because
/// [`OperationPortfolios`](super::OperationPortfolios) judges the shared
/// attempts per operation rather than storing one judged copy each.
pub(crate) const MAX_BACKEND_ATTEMPTS: usize = 8;

/// Every backend attempted for one operation, in attempt order, with the
/// selected one named directly so a caller does not have to search for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BackendPortfolio {
    /// The backend selection settled on.
    pub chosen: PlanBackend,
    /// Every attempt, chosen and declined, in the order they were tried.
    attempts: [Option<BackendAttempt>; MAX_BACKEND_ATTEMPTS],
    /// How many entries of `attempts` are populated.
    count: usize,
    /// Whether more attempts existed than the fixed record could hold.
    pub truncated: bool,
}

impl BackendPortfolio {
    /// A portfolio holding a single unconditional choice, for a decision that
    /// had exactly one candidate to make -- and the starting point every
    /// multi-candidate portfolio pushes its remaining attempts onto.
    #[must_use]
    pub(crate) fn unconditional(chosen: PlanBackend, score: PlanScore) -> Self {
        let mut portfolio = Self {
            chosen,
            attempts: [None; MAX_BACKEND_ATTEMPTS],
            count: 0,
            truncated: false,
        };
        portfolio.push(BackendAttempt {
            backend: chosen,
            outcome: Ok(score),
            complexity: ComplexityBound::Unspecified,
        });
        portfolio
    }

    /// Record one more attempt, dropping it (and setting [`Self::truncated`])
    /// once the fixed capacity is exhausted rather than growing.
    pub(crate) fn push(&mut self, attempt: BackendAttempt) {
        if self.count < MAX_BACKEND_ATTEMPTS {
            self.attempts[self.count] = Some(attempt);
            self.count += 1;
        } else {
            self.truncated = true;
        }
    }

    /// Record one more attempt, unless this backend already has one.
    ///
    /// The record is keyed by backend, and several specialized families
    /// lower through the same one (every prefilter-driven family is a `Cps`
    /// validator behind a different candidate stream). The *first* entry for
    /// a backend is the authoritative one -- the chosen entry, or the
    /// highest-ranked family that offered it -- so a later duplicate would
    /// only make [`Self::decline_reason`] answer for a candidate that is not
    /// the one it names.
    pub(crate) fn push_if_absent(&mut self, attempt: BackendAttempt) {
        if self
            .iter()
            .all(|recorded| recorded.backend != attempt.backend)
        {
            self.push(attempt);
        }
    }

    /// Record `attempt`, replacing any the record already holds for the same
    /// backend.
    ///
    /// The opposite of [`Self::push_if_absent`], for the one caller whose
    /// answer is *more* specific than whatever is already there:
    /// `force_backend` asking for a backend and being refused says something
    /// no unforced attempt for that backend does, since the unforced record
    /// describes what selection would have done with it rather than what the
    /// forced lowering did.
    pub(crate) fn replace_or_push(&mut self, attempt: BackendAttempt) {
        if let Some(existing) = self.attempts[..self.count]
            .iter_mut()
            .flatten()
            .find(|recorded| recorded.backend == attempt.backend)
        {
            *existing = attempt;
        } else {
            self.push(attempt);
        }
    }

    /// Overwrite [`Self::chosen`]'s own attempt record with `complexity`,
    /// for the case (like the CPS entry [`unconditional`](Self::unconditional)
    /// built before its real bound was known) where a caller derives the
    /// bound only after construction rather than at the point that already
    /// has the score. A no-op if the chosen entry is not the first recorded
    /// attempt, which never happens through this module's own constructors.
    pub(crate) fn set_chosen_complexity(&mut self, complexity: ComplexityBound) {
        if let Some(first) = self.attempts.first_mut().and_then(Option::as_mut)
            && first.backend == self.chosen
        {
            first.complexity = complexity;
        }
    }

    /// Iterate every recorded attempt in order.
    ///
    /// Yields attempts by value. An attempt is a small `Copy` record, and the
    /// portfolio a caller reads one out of is increasingly a temporary --
    /// [`OperationPortfolios::get`](super::OperationPortfolios::get) judges
    /// the shared attempts on demand rather than storing eight copies of the
    /// verdict -- so a borrowed item would only force every such caller to
    /// name an intermediate binding.
    pub fn iter(&self) -> impl Iterator<Item = BackendAttempt> {
        self.attempts[..self.count].iter().filter_map(|a| *a)
    }

    /// Why `backend` was not selected, or `None` if it was never attempted or
    /// was the one chosen.
    #[must_use]
    pub fn decline_reason(&self, backend: PlanBackend) -> Option<BackendDecline> {
        self.iter()
            .find(|attempt| attempt.backend == backend)
            .and_then(|attempt| attempt.outcome.err())
    }
}

#[cfg(test)]
mod tests {
    use super::super::ir::{
        AdvancePlan, AnchorPlan, CandidateSource, CapturePlan, FallbackPlan, MatchExtent,
        PlanRequirements, RequiredFact, ValidatorPlan,
    };
    use super::*;

    #[test]
    fn dfa_unsupported_reasons_map_onto_backend_decline_one_for_one() {
        let cases = [
            (DfaUnsupported::Backreference, BackendDecline::Backreference),
            (DfaUnsupported::Lookaround, BackendDecline::Lookaround),
            (DfaUnsupported::Atomic, BackendDecline::Atomic),
            (DfaUnsupported::Conditional, BackendDecline::Conditional),
            (
                DfaUnsupported::PreviousMatchAnchor,
                BackendDecline::PreviousMatchAnchor,
            ),
            (DfaUnsupported::TooLarge, BackendDecline::TooManyStates),
            (DfaUnsupported::LineAnchor, BackendDecline::LineAnchor),
            (DfaUnsupported::TableTooBig, BackendDecline::TableTooBig),
            (
                DfaUnsupported::SubroutineCall,
                BackendDecline::SubroutineCall,
            ),
            (
                DfaUnsupported::MatchStartReset,
                BackendDecline::MatchStartReset,
            ),
        ];
        for (from, want) in cases {
            assert_eq!(BackendDecline::from(from), want);
        }
    }

    #[test]
    fn portfolio_reports_the_chosen_backend_and_every_decline() {
        let mut portfolio = BackendPortfolio::unconditional(PlanBackend::Cps, PlanScore::default());
        portfolio.push(BackendAttempt {
            backend: PlanBackend::Dfa,
            outcome: Err(BackendDecline::NotCompetitive),
            complexity: ComplexityBound::Unspecified,
        });
        portfolio.push(BackendAttempt {
            backend: PlanBackend::Nfa,
            outcome: Err(BackendDecline::TooManyStates),
            complexity: ComplexityBound::Unspecified,
        });
        assert_eq!(portfolio.chosen, PlanBackend::Cps);
        assert_eq!(portfolio.iter().count(), 3);
        assert_eq!(
            portfolio.decline_reason(PlanBackend::Dfa),
            Some(BackendDecline::NotCompetitive)
        );
        assert_eq!(
            portfolio.decline_reason(PlanBackend::Nfa),
            Some(BackendDecline::TooManyStates)
        );
        assert_eq!(portfolio.decline_reason(PlanBackend::Cps), None);
        assert_eq!(portfolio.decline_reason(PlanBackend::ShiftAnd), None);
    }

    #[test]
    fn portfolio_truncates_rather_than_grows_past_its_capacity() {
        let mut portfolio = BackendPortfolio::unconditional(PlanBackend::Cps, PlanScore::default());
        for _ in 0..MAX_BACKEND_ATTEMPTS {
            portfolio.push(BackendAttempt {
                backend: PlanBackend::Dfa,
                outcome: Err(BackendDecline::NotCompetitive),
                complexity: ComplexityBound::Unspecified,
            });
        }
        assert!(portfolio.truncated);
        assert_eq!(portfolio.iter().count(), MAX_BACKEND_ATTEMPTS);
    }

    #[test]
    fn work_equation_names_a_worst_case_only_when_the_complexity_bound_proves_one() {
        let plan = OperationPlan {
            candidate: CandidateSource::EveryPosition,
            validator: ValidatorPlan::Exact,
            extent: MatchExtent::Candidate,
            advance: AdvancePlan::NonOverlappingForward,
            anchor: AnchorPlan::Unanchored,
            captures: CapturePlan::Erased,
            backend: PlanBackend::Nfa,
            lowering: PlanBackend::Nfa.lowering(),
            required: RequiredFact::UNFILTERED,
            fallback: FallbackPlan::None,
            requirements: PlanRequirements::default(),
        };
        let bounded = PlanCandidate::new(
            plan,
            ComplexityBound::LinearBytesTimesStates { states: 12 },
            PlanScore::default(),
        );
        let eq = bounded.work_equation();
        assert_eq!(eq.worst_case_per_byte, Some(13));
        assert_eq!(eq.worst_case_total(100), Some(1_428));
        assert!(eq.expected_total(100) <= eq.worst_case_total(100).unwrap());

        let unbounded =
            PlanCandidate::new(plan, ComplexityBound::Backtracking, PlanScore::default());
        assert_eq!(unbounded.work_equation().worst_case_per_byte, None);
        assert_eq!(unbounded.work_equation().worst_case_total(100), None);
    }

    #[test]
    fn structural_ceiling_does_not_floor_comparative_predictions() {
        let plan = OperationPlan {
            candidate: CandidateSource::EveryPosition,
            validator: ValidatorPlan::Exact,
            extent: MatchExtent::Candidate,
            advance: AdvancePlan::NonOverlappingForward,
            anchor: AnchorPlan::Unanchored,
            captures: CapturePlan::Erased,
            backend: PlanBackend::Nfa,
            lowering: PlanBackend::Nfa.lowering(),
            required: RequiredFact::UNFILTERED,
            fallback: FallbackPlan::None,
            requirements: PlanRequirements::default(),
        };
        let mut eq = PlanCandidate::new(
            plan,
            ComplexityBound::LinearBytesTimesStates { states: 12 },
            PlanScore::default(),
        )
        .work_equation();
        eq.expected_per_byte = 0;
        eq.scan_work = 0;
        eq.expected_candidates = 0;
        eq.adversarial_candidates = 0;
        eq.expected_matches = 0;
        eq.adversarial_matches = 0;
        for calibration in [
            WorkCalibration::LoweringDerived,
            WorkCalibration::Uncalibrated,
            WorkCalibration::SoleEligible,
            WorkCalibration::MeasuredHeldOut,
        ] {
            eq.calibration = calibration;
            for n in [0, 100, 8_192] {
                assert_eq!(eq.expected_total(n), 128);
                assert_eq!(eq.adversarial_total(n), 128);
                assert_eq!(eq.sparse_total(n), 128);
                assert_eq!(eq.worst_case_total(n), Some(128 + n * 13));
            }
        }
    }

    #[test]
    fn anchored_candidate_retains_its_proven_work_ceiling() {
        let plan = OperationPlan {
            candidate: CandidateSource::Beginning,
            validator: ValidatorPlan::Exact,
            extent: MatchExtent::FirstAccept,
            advance: AdvancePlan::SingleResult,
            anchor: AnchorPlan::Beginning,
            captures: CapturePlan::Erased,
            backend: PlanBackend::Nfa,
            lowering: PlanBackend::Nfa.lowering(),
            required: RequiredFact::UNFILTERED,
            fallback: FallbackPlan::None,
            requirements: PlanRequirements::default(),
        };
        for (complexity, per_byte) in [
            (ComplexityBound::LinearBytes, 1),
            (ComplexityBound::LinearBytesTimesStates { states: 12 }, 12),
            (ComplexityBound::BudgetedSteps { max_steps: 24 }, 24),
        ] {
            let eq = PlanCandidate::new(plan, complexity, PlanScore::default()).work_equation();
            assert_eq!(eq.scan_work, 0);
            assert_eq!(eq.worst_case_per_byte, Some(per_byte));
            assert_eq!(
                eq.worst_case_total(100),
                Some(128 + 100 * u64::from(per_byte)),
            );
        }
    }
}
