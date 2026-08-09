//! What the emitter decided, reported back to the caller.
//!
//! The optimisation passes pick between search strategies whose *answers* are
//! identical and whose costs are not, so no behavioural test can tell which one
//! a pattern took. Regression tests that exist to pin a strategy therefore
//! reached it by guessing a pattern shape and asserting the match result, which
//! stays green when a threshold moves and the pattern quietly compiles down some
//! other path. This is the seam that makes the guess checkable.
//!
//! Reported by the emitter as it chooses, rather than recomputed here: a second
//! implementation of the same decision would be free to drift from the one that
//! actually runs, which is the failure this exists to prevent.

use super::plan::{
    AdvancePlan, AnchorPlan, BackendPortfolio, CandidateAdvance, CandidateComparison,
    CandidateSource, CapturePlan, FallbackPlan, OperationPlan, OperationPlans, OperationPortfolios,
    PlanBackend, PlanRequirements, PlanScore, RegexOperation, RegimeDispatch, RequiredContent,
    RequiredDirection, RequiredExactness, RequiredFact, RequiredPosition, ValidatorPlan,
    WorkEquation,
};

/// The search strategy a pattern compiled to -- how the matcher decides which
/// haystack positions are worth attempting a match from.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SearchStrategy {
    /// Built with [`RegexBuilder::heuristics(false)`]: every position in range is
    /// a candidate and nothing is skipped.
    ///
    /// [`RegexBuilder::heuristics(false)`]: crate::RegexBuilder::heuristics
    Disabled,
    /// A capture-free alternation of two or more literals, compiled to a direct
    /// literal search instead of to the CPS engine.
    LiteralSet,
    /// Reverse inner-literal: search for a required literal from the middle of
    /// the pattern, then walk the prefix backward to a candidate start.
    ///
    /// The flag is whether the forward pre-check over the literal and suffix was
    /// kept. It is dropped when the suffix reads capture state the pre-check does
    /// not have, and dropping it costs speed but never an answer -- so this is
    /// one of the decisions no behavioural test can see.
    ReverseInner {
        /// Whether the forward pre-check over the literal and suffix was kept.
        precheck: bool,
    },
    /// One required literal per alternation branch, followed by prefix recovery.
    ReverseInnerSet,
    /// A terminal required literal searched from right to left.
    ReverseSuffix,
    /// An end-constrained required literal confirmed from the end.
    ReverseAnchored,
    /// A large alternation partitioned into leading- and inner-literal candidate
    /// streams, with the earliest candidate from either stream verified by the
    /// original matcher.
    PartitionedLiterals,
    /// A large alternation whose branches each contribute one required literal
    /// to a single shared fingerprint scan, so that one forward traversal of the
    /// haystack yields the earliest candidate start across every branch.
    BranchCandidates,
    /// Trailing class-pair: scan for the last class and reject hits whose
    /// preceding byte is not in the more selective one.
    TrailingClassPair,
    /// A leading dot-all lazy star delegates search to its required suffix.
    LazyAnySuffix,
    /// An exact repeated Unicode letter/number pair sequence.
    UnicodePairRun,
    /// Exact Unicode word runs separated by one non-word character.
    UnicodeWordRuns,
    /// A fixed ASCII sequence searched with a bit-parallel automaton.
    ShiftAnd,
    /// Anchored to the start of input; only position 0 is viable.
    AnchoredStart,
    /// Anchored to the start of a line; only position 0 or a byte after the
    /// configured line terminator is viable.
    LineStart,
    /// Every match begins with one literal string (SIMD substring search).
    Literal,
    /// Every match begins with one of several literals (Aho-Corasick/Teddy), or
    /// with one literal matched case-insensitively.
    Literals,
    /// Every match begins with a character in a known set.
    FirstSet,
    /// Every match begins with a run of at least `min` characters of one class.
    ClassRun,
    /// Every match begins with a run of at least `min` characters of one class
    /// that no byte scan can measure, so the run is counted in decoded
    /// characters instead.
    CharClassRun,
    /// A build-time DFA: the pattern is run as a transition table, one state
    /// per byte, rather than as the CPS engine.
    ///
    /// Chosen only where the alternative is weak, because a table walk has no
    /// answer to a SIMD literal scan -- it reads every byte, and a prefilter
    /// reads a sixteenth of them. Its advantage is over the case where there is
    /// nothing to scan *for*, and the engine would otherwise attempt every
    /// alternative at every position.
    Dfa,
    /// No useful narrowing; every position is attempted.
    None,
}

/// The emitter's observable choices for one pattern.
///
/// Everything here is a *decision*, not a behaviour: two matchers differing in
/// any of these fields agree on every haystack. That is what makes them worth
/// asserting separately -- and why nothing else in the suite can.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct CodegenFacts {
    /// Which start-position strategy was chosen.
    pub strategy: SearchStrategy,
    /// The selected backend-neutral plan for every generated public operation.
    ///
    /// `strategy` remains the compatibility projection for start-position
    /// search; this record is the authoritative operation-specific decision.
    pub plans: OperationPlans,
    /// Whether the matcher carries a failure-memoization table, which
    /// `MEMO_THRESHOLD` and the unbounded-ambiguity bypasses decide.
    pub memoized: bool,
    /// Whether a leading class run was fused into the entry point, so that
    /// `next_start`'s confirmed characters are not re-checked.
    pub fused_leading_run: bool,
    /// How many matcher functions were emitted, which `MAX_UNROLL` and
    /// `MAX_EMIT_FUNCS` between them bound.
    pub emitted_funcs: usize,
    /// How many alternations were dispatched through a switch on the first
    /// byte, rather than by trying every branch at every position.
    pub alternation_switches: usize,
    /// The calibrated cost score of the selected start-position candidate, with
    /// its individual components. Two matchers differing only here agree on every
    /// haystack; the score is exposed so a caller (and F1) can see *why* one
    /// candidate plan was chosen over its alternatives (P4).
    pub score: PlanScore,
    /// The selected primary matcher's total-work equation and calibration
    /// provenance (P12).
    pub work: WorkEquation,
    /// The chosen candidate together with every rejected alternative and its
    /// score components, in selection order (P4). This is the F1-ready record
    /// that makes the decision — not just the winner — inspectable. `score` is
    /// the chosen entry's score, kept as a direct projection for compatibility.
    pub candidates: CandidateComparison,
    /// The backend selected for this pattern's primary matcher, together with
    /// every other backend attempted and, for each one declined, a structured
    /// reason (P7). Where selection has not yet migrated onto a compared
    /// candidate portfolio, this names the one backend that was authoritative.
    /// `RegexBuilder::force_backend` is the boundary that can compare more
    /// than one.
    pub backends: BackendPortfolio,
    /// Every public operation's *own* selection record: what it needed, which
    /// backends it could have used, which it chose, and the size-band
    /// dispatch it generated (P11/P13). The dispatch record also exposes a
    /// rejected crossover's proposed thresholds and calibrated runtime,
    /// generated-source, linked-size and macro-instruction charges, so absence
    /// of a branch is diagnosable rather than indistinguishable from a
    /// single-candidate portfolio.
    ///
    /// `plans` names what each operation runs and `backends` names what the
    /// primary matcher compared; this is the record that keeps the two from
    /// being confused for one another. An operation never adopts another
    /// operation's selection here -- in particular a capture-erased operation
    /// cannot inherit a capture-publishing one's plan, which
    /// [`OperationPortfolios::get`] enforces rather than documents.
    pub operations: OperationPortfolios,
}

/// The backend a required candidate implies, which is the one every plan
/// [`operation_plans`] derives from it names.
///
/// Split out because it is also the whole of what the primary matcher's
/// candidate portfolio needs from a plan it has not selected yet: an offered
/// family is recorded under the backend it would lower through, and deriving
/// eight operation plans to read one field off the first of them is work no
/// losing family should pay for.
pub(super) const fn selected_backend(required: RequiredFact) -> PlanBackend {
    match required.content {
        RequiredContent::Automaton => PlanBackend::Dfa,
        RequiredContent::ShiftAnd => PlanBackend::ShiftAnd,
        RequiredContent::BranchCandidates { .. } => PlanBackend::BranchCandidates,
        RequiredContent::Literal { .. } | RequiredContent::LiteralSet { .. }
            if matches!(required.exactness, RequiredExactness::Exact) =>
        {
            PlanBackend::Literal
        }
        _ => PlanBackend::Cps,
    }
}

pub(super) fn selected_work(
    plan: OperationPlan,
    portfolio: BackendPortfolio,
    fallback_score: PlanScore,
) -> WorkEquation {
    let attempt = portfolio
        .iter()
        .find(|attempt| attempt.backend == portfolio.chosen);
    let complexity = attempt
        .map(|attempt| attempt.complexity)
        .unwrap_or(super::plan::ComplexityBound::Unspecified);
    let score = attempt
        .and_then(|attempt| attempt.outcome.ok())
        .unwrap_or(fallback_score);
    super::plan::PlanCandidate::new(plan, complexity, score).work_equation()
}

pub(super) fn operation_plans(
    required: RequiredFact,
    requirements: PlanRequirements,
    push: bool,
) -> OperationPlans {
    let mut plans = OperationPlans::fallback(requirements, push);
    let candidate = match required.direction {
        RequiredDirection::Reverse => CandidateSource::ReverseRequiredAtom,
        RequiredDirection::Forward => match required.position {
            RequiredPosition::Beginning if matches!(required.content, RequiredContent::None) => {
                CandidateSource::Beginning
            }
            RequiredPosition::LineStart => CandidateSource::LineStarts,
            _ => match required.content {
                RequiredContent::Literal { .. } => CandidateSource::Literal,
                RequiredContent::LiteralSet { .. } | RequiredContent::ShiftAnd => {
                    CandidateSource::LiteralSet
                }
                RequiredContent::BranchCandidates { .. } => CandidateSource::BranchCandidates,
                RequiredContent::Class { .. } | RequiredContent::ClassPair { .. } => {
                    CandidateSource::CharacterClass
                }
                RequiredContent::Automaton => CandidateSource::Automaton,
                RequiredContent::Supplied => CandidateSource::SuppliedPosition,
                RequiredContent::None => CandidateSource::EveryPosition,
            },
        },
    };
    let validator = match (required.direction, required.exactness) {
        (_, RequiredExactness::Exact) => ValidatorPlan::Exact,
        (RequiredDirection::Reverse, RequiredExactness::Superset) => ValidatorPlan::Bidirectional,
        (RequiredDirection::Forward, RequiredExactness::Superset) => ValidatorPlan::Ast,
    };
    let backend = selected_backend(required);
    let anchor = match required.position {
        RequiredPosition::Beginning => AnchorPlan::Beginning,
        RequiredPosition::LineStart => AnchorPlan::LineStart,
        RequiredPosition::End => AnchorPlan::End,
        RequiredPosition::EndZ => AnchorPlan::EndZ,
        RequiredPosition::Anywhere
        | RequiredPosition::FixedOffset(_)
        | RequiredPosition::VariableOffset
        | RequiredPosition::Suffix => AnchorPlan::Unanchored,
    };
    let search = OperationPlan {
        candidate,
        validator,
        backend,
        lowering: backend.lowering(),
        anchor,
        required,
        captures: CapturePlan::Erased,
        ..plans.find
    };
    // Each operation takes the *facts* this search established -- the
    // candidate source, the validator, the backend that can run them -- and
    // then states its own contract over them. Nothing below assigns one
    // operation's finished plan to another (P11).
    //
    // `is_match` stops at the first accepting position, so it advances once
    // and never forms a second candidate; `find` reports that one span;
    // `count` and `split` walk every non-overlapping match. All four erase
    // captures, and `erase_captures` is what guarantees that rather than the
    // ordering of the assignments below.
    plans.is_match = RegexOperation::IsMatch.erase_captures(OperationPlan {
        advance: AdvancePlan::SingleResult,
        ..search
    });
    plans.find = RegexOperation::Find.erase_captures(search);
    plans.count = RegexOperation::Count.erase_captures(search);
    plans.split = RegexOperation::Split.erase_captures(search);
    let published = OperationPlan {
        captures: if matches!(backend, PlanBackend::Dfa | PlanBackend::Span) {
            CapturePlan::RecoverFromSpan
        } else {
            CapturePlan::Semantic
        },
        validator: if matches!(backend, PlanBackend::Dfa | PlanBackend::Span) {
            ValidatorPlan::SpanThenCaptures
        } else {
            validator
        },
        fallback: if matches!(backend, PlanBackend::Dfa | PlanBackend::Span) {
            FallbackPlan::CaptureReplay
        } else {
            FallbackPlan::None
        },
        ..search
    };
    plans.captures = RegexOperation::Captures.erase_captures(published);
    plans.replacement = RegexOperation::Replacement.erase_captures(published);
    plans.anchored.required = RequiredFact {
        position: RequiredPosition::FixedOffset(0),
        content: RequiredContent::Supplied,
        exactness: RequiredExactness::Superset,
        candidate_advance: CandidateAdvance::Single,
        ..RequiredFact::UNFILTERED
    };
    if push {
        plans.push_find = RegexOperation::PushFind.erase_captures(OperationPlan {
            advance: AdvancePlan::PushAbsolute,
            ..plans.find
        });
        plans.push_replacement = RegexOperation::PushReplacement.erase_captures(OperationPlan {
            advance: AdvancePlan::PushAbsolute,
            ..plans.replacement
        });
        plans.push_split = RegexOperation::PushSplit.erase_captures(OperationPlan {
            advance: AdvancePlan::PushAbsolute,
            ..plans.split
        });
    }
    plans
}

/// Every operation's independent selection record (P11).
///
/// `count` is supplied by its own portfolio when the count operation ran a
/// real comparison; every other operation states what it selected and
/// [`OperationPortfolios`] applies that operation's own eligibility rule to
/// the shared attempts on demand.
///
/// `primary_dispatch` is the P13/P14 size-band dispatch [`bounded_floor`]'s
/// own banded admission generated for the shared primary route, when it did
/// (`crate::emit::regex::banded_primary_dispatch`). It replaces the
/// single-armed default for every operation whose plan still names the
/// primary's chosen backend -- which is every operation but `Anchored`
/// (always answered by its own always-emitted `entry()` chain, never by
/// `primary.chosen`, see [`operation_plans`]) and `Count` (its own
/// independently banded portfolio, above).
pub(super) fn operation_portfolios(
    plans: OperationPlans,
    primary: BackendPortfolio,
    score: PlanScore,
    count: Option<(BackendPortfolio, RegimeDispatch, WorkEquation)>,
    primary_dispatch: Option<RegimeDispatch>,
) -> OperationPortfolios {
    let count_backends = count.map(|(backends, _, _)| backends);
    let count_work = count.map(|(_, _, work)| work);
    OperationPortfolios::new(
        &primary,
        score,
        count_backends.as_ref(),
        plans,
        primary_dispatch,
        count.map(|(_, dispatch, _)| dispatch),
        count_work,
    )
}
