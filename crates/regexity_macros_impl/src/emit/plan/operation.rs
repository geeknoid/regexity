//! The public operations selection plans for, and what each one needs (P11).
//!
//! [`OperationPlans`](super::OperationPlans) already names *which plan* each
//! public operation runs. What it cannot say is what that operation needed in
//! the first place -- and without that, one operation's selection is free to
//! become another's: a search-oriented decision ends up controlling a counting
//! workload, and a capture requirement leaks into an operation that erases
//! captures entirely.
//!
//! [`RegexOperation`] is the planning unit that stops both. Every operation
//! declares its own [`OperationInformation`] (what it must learn from a
//! search), its own [`PlanRequirements`] projection (which semantic
//! constraints it actually carries), and its own [`ComplexityFloor`] (the
//! worst case it may run at while a bounded alternative exists). Operations
//! may share *facts* -- the required candidate, the pattern analysis, the
//! generated subprograms -- but never another operation's selection result.
//!
//! The capture rule is the sharp one, and it is enforced structurally rather
//! than by convention: [`RegexOperation::erase_captures`] is applied to every
//! capture-erased operation's plan after selection, so a plan that came from a
//! capture-publishing route cannot arrive at `is_match`, `find`, `count` or
//! `split` still carrying [`CapturePlan::Semantic`], a capture validator, a
//! capture-replay fallback, or a capture-side-effect requirement. See
//! [`OperationPortfolios::new`], which is the only constructor, and
//! [`OperationPortfolios::get`], which applies the second half of the same
//! rule to the backends an operation is reported to have weighed.

use core::fmt::Debug;
use core::fmt::Formatter;

use super::candidate::{
    BackendAttempt, BackendDecline, BackendPortfolio, ComplexityBound, PlanCandidate,
    WorkCalibration, WorkEquation,
};
use super::cost::PlanScore;
use super::ir::{CapturePlan, FallbackPlan, OperationPlan, PlanBackend, PlanRequirements};
use super::regime::RegimeDispatch;
use core::fmt;

/// One operation-specific lowering offered before any candidate is emitted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct OperationCandidateSpec {
    /// The complete lowering descriptor for this operation.
    pub(crate) plan: OperationPlan,
    /// The structural work bound the lowering proves.
    pub(crate) complexity: ComplexityBound,
    /// The calibrated operation-specific cost.
    pub(crate) cost: PlanScore,
    /// Lowering-specific total-work equation used for comparison.
    pub(crate) work: WorkEquation,
    /// Stable tie-break rank; lower wins an exact cost tie.
    pub(crate) priority: u32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct CompactOperationPortfolio {
    chosen: PlanBackend,
    attempts: [Option<BackendAttempt>; 3],
    count: u8,
    truncated: bool,
}

impl CompactOperationPortfolio {
    #[expect(
        clippy::large_types_passed_by_value,
        reason = "the owned fixed-size plan is transferred into the selected lowering without heap allocation"
    )]
    fn from_full(portfolio: BackendPortfolio) -> Self {
        let mut compact = Self {
            chosen: portfolio.chosen,
            attempts: [None; 3],
            count: 0,
            truncated: portfolio.truncated,
        };
        for attempt in portfolio.iter() {
            let index = usize::from(compact.count);
            if index == compact.attempts.len() {
                compact.truncated = true;
                break;
            }
            compact.attempts[index] = Some(attempt);
            compact.count += 1;
        }
        compact
    }

    fn materialize(self) -> BackendPortfolio {
        let first = self.attempts[0].expect("operation portfolio has a chosen attempt");
        let mut portfolio =
            BackendPortfolio::unconditional(self.chosen, first.outcome.ok().unwrap_or_default());
        portfolio.set_chosen_complexity(first.complexity);
        for attempt in self.attempts[1..usize::from(self.count)].iter().flatten() {
            portfolio.push(*attempt);
        }
        portfolio.truncated |= self.truncated;
        portfolio
    }
}

/// The winner and complete attempt record for one operation.
#[derive(Clone, Copy, Debug)]
pub(crate) struct OperationSelection {
    /// The winner's operation-specific lowering descriptor.
    pub(crate) plan: OperationPlan,
    /// Every eligible candidate and structured decline.
    pub(crate) backends: BackendPortfolio,
    /// The selected lowering's work equation.
    pub(crate) work: WorkEquation,
}

/// Select one public operation from its own eligible lowering descriptors.
///
/// The complexity floor is applied before cost: an unbounded candidate may
/// remain the answer only when no bounded candidate exists. Candidates are
/// then ordered by their operation-specific cost and stable offer rank.
pub(crate) fn select_operation_plan(
    operation: RegexOperation,
    candidates: &[OperationCandidateSpec],
    forced: Option<PlanBackend>,
) -> Option<OperationSelection> {
    let floor = operation.complexity_floor();
    let floor_met = candidates
        .iter()
        .any(|candidate| floor.admits(candidate.complexity));
    let pinned = forced.and_then(|backend| {
        candidates
            .iter()
            .position(|candidate| candidate.plan.backend == backend)
    });
    let winner = pinned.or_else(|| {
        candidates
            .iter()
            .enumerate()
            .filter(|(_, candidate)| !floor_met || floor.admits(candidate.complexity))
            .min_by_key(|(_, candidate)| {
                (
                    candidate
                        .work
                        .expected_total(super::regime::LONG_BAND_PROBE_LEN),
                    candidate.priority,
                )
            })
            .map(|(index, _)| index)
    })?;
    let plan = operation.erase_captures(candidates[winner].plan);
    let mut backends = BackendPortfolio::unconditional(
        plan.backend,
        price_operation(candidates[winner].cost, operation, plan),
    );
    backends.set_chosen_complexity(candidates[winner].complexity);
    for (index, candidate) in candidates.iter().enumerate() {
        if index == winner || candidate.plan.backend == plan.backend {
            continue;
        }
        backends.push_if_absent(BackendAttempt {
            backend: candidate.plan.backend,
            outcome: Err(
                if pinned.is_none() && floor_met && !floor.admits(candidate.complexity) {
                    BackendDecline::UnboundedWorstCase
                } else {
                    BackendDecline::NotCompetitive
                },
            ),
            complexity: candidate.complexity,
        });
    }
    Some(OperationSelection {
        plan,
        backends,
        work: candidates[winner].work,
    })
}

/// One public operation planning selects independently.
///
/// The set is the public `Regex` surface that has a *choice* to make, not
/// every method: `find_iter` and `replace_all` are the repeated forms of
/// [`Self::Find`] and [`Self::Replacement`] and plan identically, while
/// `as_str` and friends do no searching at all.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RegexOperation {
    /// Boolean existence test: may stop at the first accepting state and never
    /// needs a span.
    IsMatch,
    /// Leftmost-first span search.
    Find,
    /// Match at an explicitly supplied position, with no search loop.
    Anchored,
    /// Span search that publishes capture groups.
    Captures,
    /// Repeated non-overlapping match count: needs how many, not where.
    Count,
    /// Replacement and replacement-into: prices capture publication and
    /// output traversal.
    Replacement,
    /// Splitting on match spans: capture-erased, but traverses output.
    Split,
    /// Streaming match enumeration.
    PushFind,
    /// Streaming replacement.
    PushReplacement,
    /// Streaming splitting.
    PushSplit,
}

impl RegexOperation {
    /// Every operation, in reporting order.
    pub const ALL: [Self; 10] = [
        Self::IsMatch,
        Self::Find,
        Self::Anchored,
        Self::Captures,
        Self::Count,
        Self::Replacement,
        Self::Split,
        Self::PushFind,
        Self::PushReplacement,
        Self::PushSplit,
    ];

    /// This operation's position in [`Self::ALL`].
    ///
    /// Written as a match rather than as an `as usize` cast so that the
    /// declaration order of the variants and the reporting order of
    /// [`Self::ALL`] cannot drift apart behind a silent discriminant.
    #[must_use]
    pub const fn index(self) -> usize {
        match self {
            Self::IsMatch => 0,
            Self::Find => 1,
            Self::Anchored => 2,
            Self::Captures => 3,
            Self::Count => 4,
            Self::Replacement => 5,
            Self::Split => 6,
            Self::PushFind => 7,
            Self::PushReplacement => 8,
            Self::PushSplit => 9,
        }
    }

    /// What this operation must learn from a search.
    #[must_use]
    pub const fn information(self) -> OperationInformation {
        match self {
            Self::IsMatch => OperationInformation {
                span: false,
                captures: false,
                all_matches: false,
                output: false,
            },
            Self::Find => OperationInformation {
                span: true,
                captures: false,
                all_matches: false,
                output: false,
            },
            Self::Anchored | Self::Captures => OperationInformation {
                span: true,
                captures: true,
                all_matches: false,
                output: false,
            },
            Self::Count => OperationInformation {
                span: false,
                captures: false,
                all_matches: true,
                output: false,
            },
            Self::Replacement | Self::PushReplacement => OperationInformation {
                span: true,
                captures: true,
                all_matches: true,
                output: true,
            },
            Self::Split | Self::PushSplit => OperationInformation {
                span: true,
                captures: false,
                all_matches: true,
                output: true,
            },
            Self::PushFind => OperationInformation {
                span: true,
                captures: false,
                all_matches: true,
                output: false,
            },
        }
    }

    /// Whether this operation publishes capture groups to its caller.
    ///
    /// The inverse is the property that matters: a capture-*erased* operation
    /// may be answered by a backend that cannot represent groups at all, and
    /// must never inherit a capture-publishing operation's plan. See
    /// [`Self::erase_captures`].
    #[must_use]
    pub const fn publishes_captures(self) -> bool {
        self.information().captures
    }

    /// The worst case this operation may run at while a bounded alternative
    /// exists.
    ///
    /// Counting and splitting walk the whole haystack by construction, so an
    /// unbounded backtracker costs them the most and is refused hardest.
    /// [`Self::Anchored`] attempts exactly one position, so a bound that is
    /// stated per candidate position is already the whole bound for it.
    #[must_use]
    pub const fn complexity_floor(self) -> ComplexityFloor {
        match self {
            Self::Anchored => ComplexityFloor::ProvenPolynomial,
            Self::IsMatch
            | Self::Find
            | Self::Captures
            | Self::Count
            | Self::Replacement
            | Self::Split
            | Self::PushFind
            | Self::PushReplacement
            | Self::PushSplit => ComplexityFloor::ProvenPerByte,
        }
    }

    /// `base` narrowed to the constraints this operation actually carries.
    ///
    /// [`PlanRequirements::capture_side_effects`] is the one that must not
    /// survive: it is a statement about publishing group state, and an
    /// operation that publishes none cannot be constrained by it. Pricing it
    /// anyway is exactly the contamination P11 names -- a capture requirement
    /// controlling a capture-erased operation's choice.
    #[must_use]
    pub const fn requirements(self, base: PlanRequirements) -> PlanRequirements {
        PlanRequirements {
            capture_side_effects: base.capture_side_effects && self.publishes_captures(),
            ..base
        }
    }

    /// `plan` with every capture-bearing field removed when this operation
    /// erases captures, and unchanged when it publishes them.
    ///
    /// This is the structural half of P11's contamination rule. A plan
    /// selected for [`Self::Captures`] can legitimately reach this function --
    /// operations share facts and subprograms -- but what arrives at a
    /// capture-erased operation is stripped of the capture layout, the
    /// capture-replay fallback and the capture-side-effect requirement, so no
    /// later reader can mistake one for the other.
    ///
    /// [`ValidatorPlan::SpanThenCaptures`] is deliberately *not* stripped: it
    /// names a capture-erased span matcher that recovers groups only if they
    /// are asked for, so it is already the erased shape rather than a capture
    /// obligation. What must not survive is a plan that has committed to
    /// publishing.
    #[must_use]
    pub const fn erase_captures(self, plan: OperationPlan) -> OperationPlan {
        if self.publishes_captures() {
            return OperationPlan {
                requirements: self.requirements(plan.requirements),
                ..plan
            };
        }
        OperationPlan {
            captures: CapturePlan::Erased,
            fallback: match plan.fallback {
                FallbackPlan::CaptureReplay => FallbackPlan::None,
                other => other,
            },
            requirements: self.requirements(plan.requirements),
            ..plan
        }
    }

    /// Whether `plan` is free of every capture-bearing field this operation
    /// erases.
    ///
    /// The postcondition of [`Self::erase_captures`], stated separately so it
    /// can be asserted at the reporting boundary rather than only trusted.
    #[must_use]
    pub const fn capture_layout_is_sound(self, plan: OperationPlan) -> bool {
        if self.publishes_captures() {
            return true;
        }
        matches!(plan.captures, CapturePlan::Erased)
            && !matches!(plan.fallback, FallbackPlan::CaptureReplay)
            && !plan.requirements.capture_side_effects
    }
}

#[expect(
    clippy::struct_excessive_bools,
    reason = "these independent semantic switches cannot be represented as exclusive states"
)]
/// What one operation must learn from a search, independent of which backend
/// answers it.
///
/// This is the "different information requirements" half of P11: two
/// operations with different information needs have different winning
/// algorithms, and pricing them from one shared record is what lets the wrong
/// one win.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperationInformation {
    /// The match's start and end are reported to the caller.
    pub span: bool,
    /// Capture-group spans are reported to the caller.
    pub captures: bool,
    /// Every non-overlapping match is visited, not just the first.
    pub all_matches: bool,
    /// Output is produced or traversed per match (replacement, split, push).
    pub output: bool,
}

/// The worst case an operation may run at while a bounded alternative exists.
///
/// Selection rejects candidates above the floor *only when* a candidate at or
/// below it exists: a pattern whose only implementation is an unbounded
/// backtracker still compiles, and still reports that bound honestly, rather
/// than failing to select anything at all.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ComplexityFloor {
    /// A proven per-byte worst case: linear in the haystack, possibly times a
    /// state count or a restart factor, but never a polynomial degree above
    /// one and never unbounded.
    ProvenPerByte,
    /// A proven polynomial degree is admissible; only an unbounded
    /// backtracker, or a bound nothing computed, is refused.
    ProvenPolynomial,
}

impl ComplexityFloor {
    /// Whether `bound` is at or below this floor.
    #[must_use]
    pub const fn admits(self, bound: ComplexityBound) -> bool {
        match self {
            Self::ProvenPerByte => bound.per_byte_worst_case_is_proven(),
            Self::ProvenPolynomial => bound.worst_case_is_proven(),
        }
    }
}

/// Which backends can publish capture groups directly.
///
/// The capture-erased tiers -- the eager and lazy table walks, the span
/// matcher -- find a span and nothing else. A capture-publishing operation
/// must therefore decline them rather than report them as alternatives it
/// could have taken, which is the reporting half of P11's contamination rule.
///
/// The Pike-VM floor and the reverse walk are *not* among them, since P8's
/// tagged program and P10's forward confirmation respectively: a pattern with
/// groups reaches either backend through a lowering that writes the slots, and
/// a pattern without groups has nothing for the distinction to be about.
const fn publishes_captures(backend: PlanBackend) -> bool {
    !matches!(
        backend,
        PlanBackend::Dfa | PlanBackend::LazyDfa | PlanBackend::Span
    )
}

/// The shared attempts, re-judged against one operation's own requirements.
///
/// The attempts are shared facts -- which backends compiled, at what score,
/// with what proven bound -- and re-deriving them per operation would be a
/// second implementation of the same eligibility question. The *judgement* is
/// not shared: an operation that publishes captures declines every
/// capture-erased tier here even though the primary matcher was free to use
/// one, and the chosen entry is this operation's own plan rather than the
/// primary's.
fn projected_backends(
    publishing: bool,
    backend: PlanBackend,
    shared: &BackendPortfolio,
    complexity: ComplexityBound,
    score: PlanScore,
) -> BackendPortfolio {
    // An operation that judges every attempt exactly as the primary matcher
    // did, on the primary matcher's own backend, re-derives the record it
    // already has: `unconditional` places the chosen entry first, which is
    // where `shared` already carries it, at the same score and the same
    // bound. Rebuilding it entry by entry writes the same bytes for more
    // work.
    if backend == shared.chosen
        && (!publishing || shared.iter().all(|a| publishes_captures(a.backend)))
        && shared
            .iter()
            .next()
            .is_some_and(|first| first.backend == backend && first.complexity == complexity)
    {
        return *shared;
    }
    let chosen_score = shared
        .iter()
        .find(|attempt| attempt.backend == backend)
        .and_then(|attempt| attempt.outcome.ok())
        .unwrap_or(score);
    let mut portfolio = BackendPortfolio::unconditional(backend, chosen_score);
    portfolio.set_chosen_complexity(complexity);
    for attempt in shared.iter() {
        if attempt.backend == backend {
            continue;
        }
        let outcome = if publishing && !publishes_captures(attempt.backend) {
            Err(BackendDecline::CapturesUnsupported)
        } else {
            attempt.outcome
        };
        portfolio.push(BackendAttempt {
            backend: attempt.backend,
            outcome,
            complexity: attempt.complexity,
        });
    }
    portfolio
}

/// One operation's complete selection record: what it needed, what it chose,
/// and what it rejected.
///
/// Produced by [`OperationPortfolios::get`] rather than stored: `backends` is
/// this operation's own judgement of the shared analysis attempts, and the
/// judgement is cheaper to apply than storing a full record per operation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperationPortfolio {
    /// Which operation this record describes.
    pub operation: RegexOperation,
    /// The plan this operation was lowered from, with the capture layout its
    /// own information need permits and no other.
    pub plan: OperationPlan,
    /// Every backend attempted for this operation, chosen and declined.
    pub backends: BackendPortfolio,
    /// What this operation had to learn from the search.
    pub information: OperationInformation,
    /// The worst case this operation refused to exceed.
    pub floor: ComplexityFloor,
    /// How this operation obtained its selection.
    pub selection: OperationSelectionKind,
    /// The size-band dispatch selected for this operation (P13), or
    /// [`RegimeDispatch::single`] where one arm covers every haystack.
    pub dispatch: RegimeDispatch,
    /// The selected lowering's total-work equation and calibration provenance.
    pub work: WorkEquation,
}

/// Whether an operation compared complete alternatives, had exactly one
/// complete lowering, or delegates to another operation under an additive
/// cost transformation that cannot change the winner.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperationSelectionKind {
    /// The matcher was not built with this optional public surface.
    NotGenerated,
    /// Complete independently lowerable candidates were compared.
    IndependentCandidates {
        /// Number of semantically eligible candidates in the comparison.
        eligible: u8,
    },
    /// Exactly one complete lowering exists for this generated matcher.
    SingleEligible {
        /// Why no second complete lowering was offered.
        reason: SingleEligibility,
    },
    /// This operation calls another generated operation. Its extra work is
    /// backend-independent, so the delegated operation's ordering is an
    /// explicit equal-cost proof rather than an inherited primary decision.
    Delegated {
        /// Operation whose selected lowering is invoked.
        operation: RegexOperation,
    },
}

/// Why an operation has exactly one semantically eligible lowering.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SingleEligibility {
    /// The selected primary family emits one complete body for this operation;
    /// other analyzed backends were not emitted as operation-callable bodies.
    SelectedPrimaryFamilyOnly,
    /// The supplied-position operation is the generated `entry` body. Search
    /// backends are not substitutes because they perform start discovery.
    SuppliedPositionEntryOnly,
    /// Only one count family was semantically eligible for this pattern.
    CountFamilyOnly,
}

/// What one operation decided, without the record that decision produces.
///
/// The stored half of [`OperationPortfolio`]: the plan this operation was
/// lowered from, the bound that plan runs at, and the size-band dispatch it
/// generated. Everything else an [`OperationPortfolio`] reports is either a
/// constant of the operation ([`RegexOperation::information`],
/// [`RegexOperation::complexity_floor`]) or the judgement
/// [`projected_backends`] applies to the shared attempts, so none of it is
/// worth ten copies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct OperationRecord {
    plan: OperationPlan,
    complexity: ComplexityBound,
    score: PlanScore,
    selection: OperationSelectionKind,
    dispatch: RegimeDispatch,
    work: WorkEquation,
}

/// Every public operation's independent selection record.
///
/// One portfolio per operation, per P11: `is_match` may stop at the first
/// accepting state, `count` may bulk-count without ever forming a span, and
/// `captures` may need a one-pass machine none of the others would pay for.
/// They share the facts they were derived from, never the selection.
///
/// # Why the attempts are stored once
///
/// "Share the facts, never the selection" is a statement about *derivation*,
/// and it used to be implemented by deriving a record for every operation.
/// The attempts a record is derived from are one set of at most eight
/// [`BackendAttempt`]s, so storing the unchanged diagnostics repeatedly would
/// duplicate the largest part of the record. [`CodegenFacts`](crate::CodegenFacts) is `Copy` and is
/// moved along the whole emission path, so that duplication was paid on every
/// emitted matcher, not only on the ones a caller inspects.
///
/// What is stored here instead is the shared attempts, the two records that
/// are *not* a judgement of them, and one small [`OperationRecord`] per
/// operation. [`Self::get`] applies the judgement, so every operation still
/// reports its own complete portfolio and no two operations can silently
/// become one.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct OperationPortfolios {
    /// The cross-backend attempts every operation re-judges: which backends
    /// compiled, at what score, and with what proven bound.
    shared: BackendPortfolio,
    /// The pattern's selected-candidate score, which a re-judged record falls
    /// back to for an operation whose own backend the shared attempts never
    /// priced.
    score: PlanScore,
    /// `count`'s own compared portfolio, where the count operation ran a real
    /// family comparison (P11) instead of re-judging the shared attempts.
    count: Option<BackendPortfolio>,
    /// `anchored`'s portfolio, where a re-lowering carried its record across
    /// unchanged.
    ///
    /// [`RegexOperation::Anchored`] is never answered by the primary route --
    /// it is always the generated `entry()` chain -- so a re-lowering that
    /// only re-judged that route leaves `anchored`'s record alone rather than
    /// re-deriving it from attempts that describe a different matcher. See
    /// [`Self::set_anchored`].
    anchored: Option<CompactOperationPortfolio>,
    /// Independently compared portfolios for the operation families migrated
    /// off the primary matcher's committed selection.
    independent: [Option<CompactOperationPortfolio>; 3],
    independent_work: [Option<WorkEquation>; 3],
    /// The already-selected lowering descriptors shared with `CodegenFacts`.
    plans: super::ir::OperationPlans,
    primary_complexity: ComplexityBound,
    primary_work: Option<WorkEquation>,
    primary_dispatch: Option<RegimeDispatch>,
    count_dispatch: Option<RegimeDispatch>,
    count_work: Option<WorkEquation>,
}

impl OperationPortfolios {
    #[expect(
        clippy::large_types_passed_by_value,
        reason = "the owned fixed-size plan is transferred into the selected lowering without heap allocation"
    )]
    /// Build every operation's record over one set of shared attempts.
    ///
    /// `select` states what one operation decided: the plan it was lowered
    /// from, the bound that plan runs at, and the size-band dispatch it
    /// generated. The capture layout is enforced here rather than trusted, so
    /// a plan that came from a capture-publishing route cannot arrive at a
    /// capture-erased operation still carrying it.
    #[must_use]
    pub(crate) fn new(
        shared: &BackendPortfolio,
        score: PlanScore,
        count: Option<&BackendPortfolio>,
        plans: super::ir::OperationPlans,
        primary_dispatch: Option<RegimeDispatch>,
        count_dispatch: Option<RegimeDispatch>,
        count_work: Option<WorkEquation>,
    ) -> Self {
        Self {
            shared: *shared,
            score,
            count: count.copied(),
            anchored: None,
            independent: [None; 3],
            independent_work: [None; 3],
            plans,
            primary_complexity: chosen_complexity(shared),
            primary_work: None,
            primary_dispatch,
            count_dispatch,
            count_work,
        }
    }

    /// Preserve the exact family equation selected before lowering instead of
    /// reconstructing a backend-level approximation for sole-primary
    /// operations.
    pub(crate) fn set_primary_model(&mut self, complexity: ComplexityBound, work: WorkEquation) {
        self.shared.set_chosen_complexity(complexity);
        self.primary_complexity = complexity;
        self.primary_work = Some(work);
    }

    fn record(&self, operation: RegexOperation) -> OperationRecord {
        let plan = operation.erase_captures(self.plans.get(operation));
        debug_assert!(operation.capture_layout_is_sound(plan));
        if let Some(compact) = match operation {
            RegexOperation::IsMatch => self.independent[0].as_ref(),
            RegexOperation::Find => self.independent[1].as_ref(),
            RegexOperation::Captures => self.independent[2].as_ref(),
            _ => None,
        } {
            let portfolio = compact.materialize();
            let complexity = chosen_complexity(&portfolio);
            return OperationRecord {
                plan,
                complexity,
                score: chosen_score(&portfolio),
                selection: OperationSelectionKind::IndependentCandidates {
                    eligible: portfolio
                        .iter()
                        .filter(|attempt| Self::semantically_eligible(attempt.outcome))
                        .count()
                        .min(u8::MAX as usize) as u8,
                },
                dispatch: RegimeDispatch::single(plan.backend, complexity),
                work: self.independent_work[operation.index().min(2)]
                    .unwrap_or_else(|| operation_work(plan, complexity, chosen_score(&portfolio))),
            };
        }
        if operation == RegexOperation::Anchored
            && let Some(portfolio) = self.anchored.as_ref()
        {
            let portfolio = portfolio.materialize();
            let complexity = chosen_complexity(&portfolio);
            return OperationRecord {
                plan,
                complexity,
                score: chosen_score(&portfolio),
                selection: OperationSelectionKind::SingleEligible {
                    reason: SingleEligibility::SuppliedPositionEntryOnly,
                },
                dispatch: RegimeDispatch::single(plan.backend, complexity),
                work: sole_eligible_work(plan, complexity, chosen_score(&portfolio)),
            };
        }
        let delegated = match operation {
            RegexOperation::PushFind => Some(RegexOperation::Find),
            RegexOperation::PushReplacement => Some(RegexOperation::Replacement),
            RegexOperation::PushSplit => Some(RegexOperation::Split),
            _ => None,
        };
        if let Some(delegated) = delegated
            && plan.backend != PlanBackend::NotGenerated
        {
            let source = self.record(delegated);
            return OperationRecord {
                plan,
                complexity: source.complexity,
                score: price_operation(source.score, operation, plan),
                selection: OperationSelectionKind::Delegated {
                    operation: delegated,
                },
                dispatch: source.dispatch,
                work: operation_work(
                    plan,
                    source.complexity,
                    price_operation(source.score, operation, plan),
                ),
            };
        }
        let complexity = if operation == RegexOperation::Count
            && let Some(count) = self.count.as_ref()
        {
            chosen_complexity(count)
        } else if plan.backend == self.shared.chosen {
            self.primary_complexity
        } else {
            ComplexityBound::Unspecified
        };
        let selection = match operation {
            RegexOperation::Anchored => OperationSelectionKind::SingleEligible {
                reason: SingleEligibility::SuppliedPositionEntryOnly,
            },
            RegexOperation::Count => {
                let eligible = self.count.as_ref().map_or(1, |portfolio| {
                    portfolio
                        .iter()
                        .filter(|attempt| Self::semantically_eligible(attempt.outcome))
                        .count()
                });
                if eligible > 1 {
                    OperationSelectionKind::IndependentCandidates {
                        eligible: eligible.min(u8::MAX as usize) as u8,
                    }
                } else {
                    OperationSelectionKind::SingleEligible {
                        reason: SingleEligibility::CountFamilyOnly,
                    }
                }
            }
            RegexOperation::PushFind
            | RegexOperation::PushReplacement
            | RegexOperation::PushSplit
                if plan.backend == PlanBackend::NotGenerated =>
            {
                OperationSelectionKind::NotGenerated
            }
            _ => OperationSelectionKind::SingleEligible {
                reason: SingleEligibility::SelectedPrimaryFamilyOnly,
            },
        };
        let dispatch = if operation == RegexOperation::Count {
            self.count_dispatch
        } else if plan.backend == self.shared.chosen {
            self.primary_dispatch
        } else {
            None
        }
        .unwrap_or_else(|| RegimeDispatch::single(plan.backend, complexity));
        let mut work = if operation == RegexOperation::Count {
            self.count_work.unwrap_or_else(|| {
                sole_eligible_work(
                    plan,
                    complexity,
                    price_operation(self.score, operation, plan),
                )
            })
        } else if matches!(selection, OperationSelectionKind::SingleEligible { .. }) {
            self.primary_work
                .filter(|_| plan.backend == self.shared.chosen)
                .map_or_else(
                    || {
                        sole_eligible_work(
                            plan,
                            complexity,
                            price_operation(self.score, operation, plan),
                        )
                    },
                    |mut work| {
                        let projection = operation_work(
                            plan,
                            complexity,
                            price_operation(self.score, operation, plan),
                        );
                        work.operation_work = projection.operation_work;
                        work.match_publication_cost = projection.match_publication_cost;
                        work.capture_publication_cost = projection.capture_publication_cost;
                        work.early_termination_credit = projection.early_termination_credit;
                        work.limit_credit = projection.limit_credit;
                        // Primary miss coefficients were measured for Find, not
                        // the anchored entry or other public-operation wrappers.
                        if operation != RegexOperation::Find {
                            work.sparse_scan_work = None;
                            work.sparse_setup_cost = None;
                        }
                        work
                    },
                )
        } else {
            operation_work(
                plan,
                complexity,
                price_operation(self.score, operation, plan),
            )
        };
        if matches!(
            selection,
            OperationSelectionKind::SingleEligible {
                reason: SingleEligibility::CountFamilyOnly
                    | SingleEligibility::SuppliedPositionEntryOnly
            }
        ) {
            work.calibration = WorkCalibration::SoleEligible;
        }
        OperationRecord {
            plan,
            complexity,
            score: price_operation(self.score, operation, plan),
            selection,
            dispatch,
            work,
        }
    }

    fn semantically_eligible(outcome: Result<PlanScore, BackendDecline>) -> bool {
        matches!(outcome, Ok(_) | Err(BackendDecline::NotCompetitive))
    }

    /// This operation's record.
    #[must_use]
    pub fn get(&self, operation: RegexOperation) -> OperationPortfolio {
        let record = self.record(operation);
        OperationPortfolio {
            operation,
            plan: record.plan,
            backends: self.backends(operation, &record),
            information: operation.information(),
            floor: operation.complexity_floor(),
            selection: record.selection,
            dispatch: record.dispatch,
            work: record.work,
        }
    }

    /// Boolean existence test.
    #[must_use]
    pub fn is_match(&self) -> OperationPortfolio {
        self.get(RegexOperation::IsMatch)
    }

    /// Leftmost-first span search.
    #[must_use]
    pub fn find(&self) -> OperationPortfolio {
        self.get(RegexOperation::Find)
    }

    /// Match at a supplied position.
    #[must_use]
    pub fn anchored(&self) -> OperationPortfolio {
        self.get(RegexOperation::Anchored)
    }

    /// Span search with capture publication.
    #[must_use]
    pub fn captures(&self) -> OperationPortfolio {
        self.get(RegexOperation::Captures)
    }

    /// Repeated non-overlapping match count.
    #[must_use]
    pub fn count(&self) -> OperationPortfolio {
        self.get(RegexOperation::Count)
    }

    /// Replacement and replacement-into.
    #[must_use]
    pub fn replacement(&self) -> OperationPortfolio {
        self.get(RegexOperation::Replacement)
    }

    /// Splitting on match spans.
    #[must_use]
    pub fn split(&self) -> OperationPortfolio {
        self.get(RegexOperation::Split)
    }

    /// Streaming push operations.
    #[must_use]
    pub fn push_find(&self) -> OperationPortfolio {
        self.get(RegexOperation::PushFind)
    }

    /// Streaming replacement.
    #[must_use]
    pub fn push_replacement(&self) -> OperationPortfolio {
        self.get(RegexOperation::PushReplacement)
    }

    /// Streaming splitting.
    #[must_use]
    pub fn push_split(&self) -> OperationPortfolio {
        self.get(RegexOperation::PushSplit)
    }

    /// Iterate every operation's record in [`RegexOperation::ALL`] order.
    pub fn iter(&self) -> impl Iterator<Item = OperationPortfolio> + '_ {
        RegexOperation::ALL.into_iter().map(|op| self.get(op))
    }

    /// Whether forcing `backend` actually selected it for `operation`.
    ///
    /// `RegexBuilder::force_backend` enters through the matcher-wide emission
    /// boundary for primary backends and through the count portfolio for count
    /// families. Tests must nevertheless judge the operation they intend to
    /// exercise: a forced primary backend can leave `count` on its independent
    /// family, while a forced count family intentionally leaves `find` alone.
    ///
    /// An absent attempt is a structured operation-level refusal rather than a
    /// successful fallback. This is what lets a complete operation/backend
    /// matrix distinguish "this backend has no lowering for this operation"
    /// from both an eligible cost loser and a silently unforced matcher.
    ///
    /// # Errors
    ///
    /// Returns the backend's decline reason if it did not supply the requested operation.
    pub fn forcing_outcome(
        &self,
        operation: RegexOperation,
        backend: PlanBackend,
    ) -> Result<(), BackendDecline> {
        let record = self.get(operation);
        if record.backends.chosen == backend {
            return record
                .backends
                .iter()
                .find(|attempt| attempt.backend == backend)
                .map_or(Ok(()), |attempt| attempt.outcome.map(|_| ()));
        }
        let reason = record
            .backends
            .iter()
            .find(|attempt| attempt.backend == backend)
            .and_then(|attempt| attempt.outcome.err())
            .unwrap_or(BackendDecline::OperationLoweringUnavailable);
        Err(if reason == BackendDecline::NotCompetitive {
            BackendDecline::OperationLoweringUnavailable
        } else {
            reason
        })
    }

    /// Adopt `record` as [`RegexOperation::Anchored`]'s complete answer.
    ///
    /// The one operation a re-lowering carries across rather than re-deriving:
    /// see the [`Self::anchored`](Self#structfield.anchored) field.
    pub(crate) fn set_anchored(&mut self, record: &OperationPortfolio) {
        debug_assert_eq!(
            record.operation,
            RegexOperation::Anchored,
            "only the anchored operation's record may replace the anchored record",
        );
        self.plans.anchored = record.plan;
        self.anchored = Some(CompactOperationPortfolio::from_full(record.backends));
    }

    #[expect(
        clippy::large_types_passed_by_value,
        reason = "the owned fixed-size plan is transferred into the selected lowering without heap allocation"
    )]
    /// Install an independently selected operation result, including the exact
    /// candidate portfolio that selected it.
    pub(crate) fn set_independent(
        &mut self,
        operation: RegexOperation,
        selection: OperationSelection,
    ) {
        let slot = match operation {
            RegexOperation::IsMatch => 0,
            RegexOperation::Find => 1,
            RegexOperation::Captures => 2,
            _ => panic!("this operation has no independent portfolio slot"),
        };
        match operation {
            RegexOperation::IsMatch => self.plans.is_match = selection.plan,
            RegexOperation::Find => self.plans.find = selection.plan,
            RegexOperation::Captures => self.plans.captures = selection.plan,
            _ => unreachable!("independent slot validated above"),
        }
        self.independent[slot] = Some(CompactOperationPortfolio::from_full(selection.backends));
        self.independent_work[slot] = Some(selection.work);
    }

    /// Replace a delegated operation's plan after its source operation selected
    /// independently.
    pub(crate) fn set_delegated_plan(
        &mut self,
        operation: RegexOperation,
        _delegated: RegexOperation,
        plan: OperationPlan,
    ) {
        debug_assert!(matches!(
            operation,
            RegexOperation::PushFind | RegexOperation::PushReplacement | RegexOperation::PushSplit
        ));
        match operation {
            RegexOperation::PushFind => self.plans.push_find = plan,
            RegexOperation::PushReplacement => self.plans.push_replacement = plan,
            RegexOperation::PushSplit => self.plans.push_split = plan,
            _ => unreachable!("delegated operation validated above"),
        }
    }

    /// The portfolio behind one operation's record: the one it compared for
    /// itself, or the shared attempts judged by its own eligibility rule.
    fn backends(&self, operation: RegexOperation, record: &OperationRecord) -> BackendPortfolio {
        if let Some(portfolio) = match operation {
            RegexOperation::Count => self.count,
            RegexOperation::Anchored => self.anchored.map(CompactOperationPortfolio::materialize),
            _ => None,
        } {
            return portfolio;
        }
        if let Some(portfolio) = match operation {
            RegexOperation::IsMatch => self.independent[0],
            RegexOperation::Find => self.independent[1],
            RegexOperation::Captures => self.independent[2],
            _ => None,
        } {
            return portfolio.materialize();
        }
        match record.selection {
            OperationSelectionKind::NotGenerated => {
                let mut portfolio =
                    BackendPortfolio::unconditional(PlanBackend::NotGenerated, record.score);
                portfolio.set_chosen_complexity(record.complexity);
                portfolio
            }
            OperationSelectionKind::Delegated {
                operation: delegated,
            } => {
                let delegated_record = self.record(delegated);
                add_operation_price(
                    self.backends(delegated, &delegated_record),
                    operation,
                    record.plan,
                )
            }
            OperationSelectionKind::SingleEligible { .. } => {
                single_eligible_backends(operation, record, &self.shared)
            }
            OperationSelectionKind::IndependentCandidates { .. } => projected_backends(
                operation.publishes_captures(),
                record.plan.backend,
                &self.shared,
                record.complexity,
                self.score,
            ),
        }
    }
}

fn chosen_score(portfolio: &BackendPortfolio) -> PlanScore {
    portfolio
        .iter()
        .find(|attempt| attempt.backend == portfolio.chosen)
        .and_then(|attempt| attempt.outcome.ok())
        .unwrap_or_default()
}

fn operation_work(
    plan: OperationPlan,
    complexity: ComplexityBound,
    score: PlanScore,
) -> WorkEquation {
    let mut work = PlanCandidate::new(plan, complexity, score).work_equation();
    work.match_publication_cost = score.match_density_cost;
    work.capture_publication_cost = score.capture_publication_cost;
    work
}

fn sole_eligible_work(
    plan: OperationPlan,
    complexity: ComplexityBound,
    score: PlanScore,
) -> WorkEquation {
    let mut work = operation_work(plan, complexity, score);
    work.calibration = WorkCalibration::SoleEligible;
    work
}

fn single_eligible_backends(
    operation: RegexOperation,
    record: &OperationRecord,
    shared: &BackendPortfolio,
) -> BackendPortfolio {
    let mut portfolio = BackendPortfolio::unconditional(record.plan.backend, record.score);
    portfolio.set_chosen_complexity(record.complexity);
    for attempt in shared.iter() {
        if attempt.backend == record.plan.backend {
            continue;
        }
        let reason = if operation.publishes_captures() && !publishes_captures(attempt.backend) {
            BackendDecline::CapturesUnsupported
        } else {
            attempt
                .outcome
                .err()
                .unwrap_or(BackendDecline::OperationLoweringUnavailable)
        };
        portfolio.push_if_absent(BackendAttempt {
            backend: attempt.backend,
            outcome: Err(reason),
            complexity: attempt.complexity,
        });
    }
    portfolio
}

#[expect(
    clippy::large_types_passed_by_value,
    reason = "the owned fixed-size plan is transferred into the selected lowering without heap allocation"
)]
fn add_operation_price(
    source: BackendPortfolio,
    operation: RegexOperation,
    plan: OperationPlan,
) -> BackendPortfolio {
    let mut priced = BackendPortfolio::unconditional(
        source.chosen,
        price_operation(chosen_score(&source), operation, plan),
    );
    priced.set_chosen_complexity(chosen_complexity(&source));
    for attempt in source.iter() {
        if attempt.backend == source.chosen {
            continue;
        }
        priced.push(BackendAttempt {
            backend: attempt.backend,
            outcome: attempt
                .outcome
                .map(|score| price_operation(score, operation, plan)),
            complexity: attempt.complexity,
        });
    }
    priced
}

fn price_operation(
    mut score: PlanScore,
    operation: RegexOperation,
    plan: OperationPlan,
) -> PlanScore {
    const NORMALIZED_BYTES: u32 = 1_024;
    score.start_discovery_cost = match plan.anchor {
        super::ir::AnchorPlan::Beginning
        | super::ir::AnchorPlan::End
        | super::ir::AnchorPlan::EndZ
        | super::ir::AnchorPlan::SuppliedPosition => 0,
        super::ir::AnchorPlan::LineStart => 16,
        super::ir::AnchorPlan::Unanchored => score.candidate_density.min(NORMALIZED_BYTES),
    };
    score.early_termination_credit = if operation == RegexOperation::IsMatch {
        score
            .verification_cost
            .saturating_add(score.verification_distance)
            .max(1)
    } else {
        0
    };
    if operation.publishes_captures() {
        score.capture_publication_cost = score
            .capture_publication_cost
            .max(score.capture_cost.max(1));
    }
    match operation {
        RegexOperation::Replacement => {
            score.copied_output_cost = score.copied_output_cost.max(NORMALIZED_BYTES);
            score.replacement_expansion_cost = score.replacement_expansion_cost.max(1);
        }
        RegexOperation::Split => {
            score.separator_traversal_cost = score.separator_traversal_cost.max(NORMALIZED_BYTES);
        }
        RegexOperation::PushFind | RegexOperation::PushReplacement | RegexOperation::PushSplit => {
            score.stream_state_cost = NORMALIZED_BYTES;
            if operation != RegexOperation::PushFind {
                score.copied_output_cost = score.copied_output_cost.max(NORMALIZED_BYTES);
            }
        }
        _ => {}
    }
    let additions = u64::from(score.start_discovery_cost)
        .saturating_add(u64::from(score.capture_publication_cost))
        .saturating_add(u64::from(score.copied_output_cost))
        .saturating_add(u64::from(score.separator_traversal_cost))
        .saturating_add(u64::from(score.replacement_expansion_cost))
        .saturating_add(u64::from(score.stream_state_cost));
    score.total = score
        .total
        .saturating_add(additions)
        .saturating_sub(u64::from(score.anchor_bonus))
        .saturating_sub(u64::from(score.early_termination_credit))
        .saturating_sub(u64::from(score.limit_credit));
    score
}

impl Debug for OperationPortfolios {
    /// Every operation's materialized record, so a reader sees what the type
    /// reports rather than how it stores it.
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_map()
            .entries(self.iter().map(|record| (record.operation, record)))
            .finish()
    }
}

/// The bound `portfolio`'s own chosen backend was recorded at.
pub(crate) fn chosen_complexity(portfolio: &BackendPortfolio) -> ComplexityBound {
    portfolio
        .iter()
        .find(|attempt| attempt.backend == portfolio.chosen)
        .map_or(ComplexityBound::Unspecified, |attempt| attempt.complexity)
}

impl super::ir::OperationPlans {
    /// This operation's selected plan.
    ///
    /// Lives here rather than beside the struct because the operation
    /// vocabulary is this module's: a plan record indexed by anything other
    /// than [`RegexOperation`] would be a second, drift-prone naming of the
    /// same operation inventory.
    #[must_use]
    pub const fn get(&self, operation: RegexOperation) -> OperationPlan {
        match operation {
            RegexOperation::IsMatch => self.is_match,
            RegexOperation::Find => self.find,
            RegexOperation::Anchored => self.anchored,
            RegexOperation::Captures => self.captures,
            RegexOperation::Count => self.count,
            RegexOperation::Replacement => self.replacement,
            RegexOperation::Split => self.split,
            RegexOperation::PushFind => self.push_find,
            RegexOperation::PushReplacement => self.push_replacement,
            RegexOperation::PushSplit => self.push_split,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::ir::{
        AdvancePlan, AnchorPlan, CandidateSource, MatchExtent, RequiredFact, ValidatorPlan,
    };
    use super::*;

    fn captured_plan() -> OperationPlan {
        OperationPlan {
            candidate: CandidateSource::EveryPosition,
            validator: ValidatorPlan::SpanThenCaptures,
            extent: MatchExtent::Candidate,
            advance: AdvancePlan::NonOverlappingForward,
            anchor: AnchorPlan::Unanchored,
            captures: CapturePlan::Semantic,
            backend: PlanBackend::Cps,
            lowering: PlanBackend::Cps.lowering(),
            required: RequiredFact::UNFILTERED,
            fallback: FallbackPlan::CaptureReplay,
            requirements: PlanRequirements {
                capture_side_effects: true,
                ..PlanRequirements::default()
            },
        }
    }

    #[test]
    fn a_capture_erased_operation_cannot_inherit_a_capture_operations_plan() {
        let contaminated = captured_plan();
        for operation in RegexOperation::ALL {
            let plan = operation.erase_captures(contaminated);
            assert!(
                operation.capture_layout_is_sound(plan),
                "{operation:?} kept a capture-bearing field",
            );
            if operation.publishes_captures() {
                assert_eq!(plan.captures, CapturePlan::Semantic);
                assert_eq!(plan.fallback, FallbackPlan::CaptureReplay);
                assert!(plan.requirements.capture_side_effects);
            } else {
                assert_eq!(plan.captures, CapturePlan::Erased);
                assert_eq!(plan.fallback, FallbackPlan::None);
                assert!(!plan.requirements.capture_side_effects);
            }
        }
    }

    #[test]
    fn every_operation_declares_its_own_information_need() {
        assert!(!RegexOperation::IsMatch.information().span);
        assert!(RegexOperation::Find.information().span);
        assert!(RegexOperation::Count.information().all_matches);
        assert!(!RegexOperation::Count.information().span);
        assert!(RegexOperation::Split.information().output);
        assert!(!RegexOperation::Split.publishes_captures());
        assert!(RegexOperation::Replacement.publishes_captures());
        assert!(RegexOperation::Replacement.information().output);
    }

    #[test]
    fn the_complexity_floor_refuses_an_unbounded_backtracker_for_every_scanning_operation() {
        for operation in RegexOperation::ALL {
            let floor = operation.complexity_floor();
            assert!(floor.admits(ComplexityBound::LinearBytes));
            assert!(!floor.admits(ComplexityBound::Backtracking));
            assert!(!floor.admits(ComplexityBound::Unspecified));
        }
        assert!(
            !RegexOperation::Count
                .complexity_floor()
                .admits(ComplexityBound::PolynomialBytes { degree: 2 })
        );
        assert!(
            RegexOperation::Anchored
                .complexity_floor()
                .admits(ComplexityBound::PolynomialBytes { degree: 2 })
        );
    }

    #[test]
    fn the_complexity_floor_dominates_fitted_coefficients() {
        let plan = captured_plan();
        let bounded_plan = OperationPlan {
            backend: PlanBackend::Nfa,
            lowering: PlanBackend::Nfa.lowering(),
            ..plan
        };
        let unbounded_plan = OperationPlan {
            backend: PlanBackend::Cps,
            lowering: PlanBackend::Cps.lowering(),
            ..plan
        };
        let expensive = PlanScore {
            candidate_density: 4_000,
            total: u64::MAX / 2,
            ..PlanScore::default()
        };
        let cheap = PlanScore::default();
        let candidates = [
            OperationCandidateSpec {
                plan: bounded_plan,
                complexity: ComplexityBound::LinearBytesTimesStates { states: 32 },
                cost: expensive,
                work: PlanCandidate::new(
                    bounded_plan,
                    ComplexityBound::LinearBytesTimesStates { states: 32 },
                    expensive,
                )
                .work_equation(),
                priority: 1,
            },
            OperationCandidateSpec {
                plan: unbounded_plan,
                complexity: ComplexityBound::Backtracking,
                cost: cheap,
                work: PlanCandidate::new(unbounded_plan, ComplexityBound::Backtracking, cheap)
                    .work_equation(),
                priority: 0,
            },
        ];
        let selected = select_operation_plan(RegexOperation::Find, &candidates, None)
            .expect("a bounded candidate is available");
        assert_eq!(selected.plan.backend, PlanBackend::Nfa);
        assert_eq!(
            selected.backends.decline_reason(PlanBackend::Cps),
            Some(BackendDecline::UnboundedWorstCase)
        );
    }

    #[test]
    fn every_operation_indexes_its_own_slot_in_reporting_order() {
        // The stored records are an array indexed by `index()` and reported in
        // `ALL` order; the two agreeing is what makes `get` answer for the
        // operation it was asked about.
        for (slot, operation) in RegexOperation::ALL.into_iter().enumerate() {
            assert_eq!(
                operation.index(),
                slot,
                "{operation:?} indexes the wrong slot"
            );
        }
    }

    /// Attempts a primary matcher on the eager table would produce: the table
    /// itself, a capture-erased tier beside it, and one that publishes groups.
    fn shared_attempts() -> BackendPortfolio {
        let mut portfolio = BackendPortfolio::unconditional(PlanBackend::Dfa, PlanScore::default());
        portfolio.set_chosen_complexity(ComplexityBound::LinearBytes);
        portfolio.push(BackendAttempt {
            backend: PlanBackend::LazyDfa,
            outcome: Ok(PlanScore::default()),
            complexity: ComplexityBound::LazyLinearBytes { states: 4 },
        });
        portfolio.push(BackendAttempt {
            backend: PlanBackend::Nfa,
            outcome: Ok(PlanScore::default()),
            complexity: ComplexityBound::LinearBytesTimesStates { states: 4 },
        });
        portfolio
    }

    fn portfolios(
        shared: &BackendPortfolio,
        count: Option<&BackendPortfolio>,
    ) -> OperationPortfolios {
        let plan = |operation: RegexOperation| {
            let backend = if operation.publishes_captures() {
                PlanBackend::Nfa
            } else {
                shared.chosen
            };
            OperationPlan {
                backend,
                lowering: backend.lowering(),
                ..captured_plan()
            }
        };
        let plans = super::super::ir::OperationPlans {
            is_match: plan(RegexOperation::IsMatch),
            find: plan(RegexOperation::Find),
            anchored: plan(RegexOperation::Anchored),
            captures: plan(RegexOperation::Captures),
            count: plan(RegexOperation::Count),
            replacement: plan(RegexOperation::Replacement),
            split: plan(RegexOperation::Split),
            push_find: plan(RegexOperation::PushFind),
            push_replacement: plan(RegexOperation::PushReplacement),
            push_split: plan(RegexOperation::PushSplit),
        };
        OperationPortfolios::new(shared, PlanScore::default(), count, plans, None, None, None)
    }

    #[test]
    fn single_eligible_operations_do_not_report_unemitted_backends_as_cost_losers() {
        // The selected primary family emitted one complete operation body.
        // Other analyzed backends remain useful diagnostics, but cannot be
        // described as eligible alternatives until an operation-callable
        // lowering for them was emitted.
        let shared = shared_attempts();
        let records = portfolios(&shared, None);
        for operation in RegexOperation::ALL {
            let record = records.get(operation);
            assert_eq!(record.operation, operation);
            assert_eq!(record.backends.chosen, record.plan.backend);
            for backend in [PlanBackend::Dfa, PlanBackend::LazyDfa, PlanBackend::Nfa] {
                assert!(
                    record.backends.iter().any(|a| a.backend == backend),
                    "{operation:?} lost the {backend:?} attempt",
                );
            }
            if operation.publishes_captures() {
                assert_eq!(
                    record.backends.decline_reason(PlanBackend::Dfa),
                    Some(BackendDecline::CapturesUnsupported),
                );
                assert_eq!(
                    record.backends.decline_reason(PlanBackend::LazyDfa),
                    Some(BackendDecline::CapturesUnsupported),
                );
            } else {
                assert_eq!(record.backends.chosen, PlanBackend::Dfa);
                assert_eq!(record.backends.decline_reason(PlanBackend::Dfa), None);
                if operation != RegexOperation::Count {
                    assert_eq!(
                        record.backends.decline_reason(PlanBackend::LazyDfa),
                        Some(BackendDecline::OperationLoweringUnavailable),
                    );
                }
            }
        }
    }

    #[test]
    fn the_count_operation_reports_the_comparison_it_ran_for_itself() {
        // The one operation whose record is not a judgement of the shared
        // attempts at all: it compared its own families, so nothing derived
        // from the primary matcher's may replace it.
        let mut own = BackendPortfolio::unconditional(
            PlanBackend::CountKernel(super::super::ir::CountKernel::Record),
            PlanScore::default(),
        );
        own.push(BackendAttempt {
            backend: PlanBackend::Span,
            outcome: Err(BackendDecline::NotCompetitive),
            complexity: ComplexityBound::LinearBytes,
        });
        let records = portfolios(&shared_attempts(), Some(&own));
        assert_eq!(records.count().backends, own);
        assert_eq!(
            records.count().backends.decline_reason(PlanBackend::Span),
            Some(BackendDecline::NotCompetitive),
        );
        // ... and no other operation adopted it.
        assert_eq!(records.find().backends.chosen, PlanBackend::Dfa);
    }

    #[test]
    fn a_carried_anchored_record_survives_a_rebuild_over_different_attempts() {
        // `bounded_floor` and the forced-backend fallback re-judge the primary
        // route and then restore `anchored`, which that route never answered.
        // The restored record must be the one handed in, not a projection of
        // the attempts it was rebuilt beside.
        let original = portfolios(&shared_attempts(), None);
        let carried = original.anchored();
        let mut rebuilt = portfolios(
            &BackendPortfolio::unconditional(PlanBackend::Cps, PlanScore::default()),
            None,
        );
        assert_ne!(rebuilt.anchored().backends, carried.backends);
        rebuilt.set_anchored(&carried);
        assert_eq!(rebuilt.anchored().backends, carried.backends);
        assert_eq!(rebuilt.anchored().plan, carried.plan);
        assert_eq!(rebuilt.anchored().dispatch, carried.dispatch);
        // Only `anchored` moved: every other operation still reports the
        // attempts the rebuild was given.
        assert_eq!(rebuilt.find().backends.chosen, PlanBackend::Cps);
    }
}
