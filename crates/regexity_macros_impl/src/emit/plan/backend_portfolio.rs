//! The backend-neutral candidate portfolio (P7) and the structured reasons a
//! backend was not selected.
//!
//! [`super::OperationPlan`] already names *what was chosen*: a candidate source, a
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
//! comparison ([`super::count`], lowered by `crate::emit::count_portfolio`) is the
//! other. Every public operation then re-judges the shared attempts against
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
use super::ir::PlanBackend;
use crate::dfa::Unsupported as DfaUnsupported;

/// Why a backend was not used for an operation.
///
/// Every variant is either a structural refusal (the construct is not in the
/// backend's language at all) or a cost refusal (the backend could run, but a
/// cheaper candidate was selected instead). Keeping them in one enum is what
/// lets a caller ask "was this pattern too hard for the tier, or merely not
/// worth it" without re-deriving the answer from the pattern.
#[non_exhaustive]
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

pub use super::complexity_bound::ComplexityBound;
pub use super::plan_candidate::PlanCandidate;
pub use super::work_equation::{WorkCalibration, WorkEquation};

#[cfg(test)]
mod tests {
    use super::super::ir::{
        AdvancePlan, AnchorPlan, CandidateSource, CapturePlan, FallbackPlan, MatchExtent,
        OperationPlan, PlanRequirements, RequiredFact, ValidatorPlan,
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
