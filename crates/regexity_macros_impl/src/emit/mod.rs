//! Rust source emitter.
//!
//! Compiles each regex node into a Rust function that matches at `pos` and
//! tail-calls its statically known continuation on success.
//!
//! Captures are threaded through `caps` with zero-width open/close markers and
//! save/restore on backtrack. Right-to-left matching flips consumption order.
//!
//! The work is split by concern: [`emitter`] walks the node tree, [`analysis`]
//! and [`scan`] answer structural questions about it, [`heuristics`],
//! [`prefilter`] and [`next_start`] decide which haystack positions are worth
//! attempting at all, [`facts`] reports which of those decisions was taken,
//! [`regex`] and [`set`] assemble the finished types, and [`batch`] lowers
//! several of them together so that what they would emit twice is emitted once,
//! with [`share`] deciding which emitted items that applies to.

mod analysis;
mod batch;
mod count;
mod dfa;
mod emitter;
mod facts;
mod generated_attr;
mod heuristics;
mod lazydfa;
mod next_start;
mod nfa;
mod onepass;
mod plan;
mod prefilter;
mod regex;
mod reverse;
mod scan;
mod set;
mod share;
mod shift_and;
mod tuning;

#[cfg(test)]
mod coverage;
#[cfg(test)]
mod tests;

use analysis::*;
// Reused by `regex_builder::analyze` to decide, independent of any cost
// heuristic, whether the pattern is a candidate source for the reverse
// backend (P10) at all -- see `emit::regex::reverse_plan_candidate`.
pub(crate) use analysis::end_anchor_kind;
// Reused by `backend_programs::BackendPrograms` to compile the reverse
// backend's automaton and confirmation programs for a `\Z`/`$`-outside-
// multiline (or dialect `EndZAny`) tail anchor, which every automaton tier
// otherwise declines outright.
pub(crate) use analysis::end_anchor_to_end;
pub use batch::{BatchCodegenFacts, BatchMemberFacts, BatchSizeBudget};
pub(crate) use batch::{BatchMember, emit_regex_batch};
use count::{CountLowering, CountPortfolio};
use dfa::{DfaTableSource, emit_dfa, emit_dfa_tables};
use emitter::*;
pub use facts::{CodegenFacts, SearchStrategy};
pub(crate) use generated_attr::{
    default_derives, default_doc, describe_pattern, describe_set, generated_code_attr,
};
use heuristics::*;
use lazydfa::emit_lazydfa;
use next_start::*;
use nfa::emit_nfa;
use onepass::{
    emit_onepass, uses_candidate_start as onepass_uses_candidate_start, uses_direct_lowering,
};
pub(crate) use plan::requires_runtime_budget;
pub use plan::{
    AdvancePlan, AlternativeScore, AnchorPlan, BackendAttempt, BackendDecline, BackendPortfolio,
    CandidateAdvance, CandidateComparison, CandidateSource, CapturePlan, ComplexityBound,
    ComplexityFloor, CountKernel, DISPATCH_ARM_COST, DispatchCost, DispatchDecision, FallbackPlan,
    LONG_BAND_PROBE_LEN, LoweringMode, MAX_DISPATCH_ARMS, MAX_DISPATCH_BRANCH_DEPTH,
    MEDIUM_BAND_MAX_LEN, MatchExtent, OperationInformation, OperationPlan, OperationPlans,
    OperationPortfolio, OperationPortfolios, OperationSelectionKind, PlanBackend, PlanCandidate,
    PlanRequirements, PlanScore, PlanSizeEstimate, RegexOperation, RegimeArm, RegimeDispatch,
    RequiredContent, RequiredDirection, RequiredExactness, RequiredFact, RequiredFolding,
    RequiredPosition, SHORT_BAND_MAX_LEN, SingleEligibility, SizeBand, ValidatorPlan,
    WorkCalibration, WorkEquation,
};
pub(crate) use plan::{
    BandCandidate, CandidateStream, CountPlanSpec, CpsWorkBound, EXACT_STREAM_DENSITY,
    PatternFacts, PrimaryCandidateSpec, PrimaryDeclines, RequiredCandidate, RequiredFacts,
    RuntimeShapeInput, ScoreContext, SelectedRuntimeShape, SemanticProfile, SetMemberPlans,
    SetSelectionInput, best_literal_plan, byte_rank, class_member_rank, density_eligible,
    plan_regimes, score_ctx, score_default, select_primary_plan, select_runtime_shape,
    select_set_member_plans, simple_literal_tree, total_ascii_rank,
};
use plan::{OperationCandidateSpec, OperationSelection, select_operation_plan};
use prefilter::*;
pub(crate) use regex::dfa_beats_the_alternative;
use regex::*;
use reverse::{emit_reverse, emit_reverse_count};
use scan::*;
use tuning::*;

pub(crate) use regex::{EmitContext, PushBounds, emit_regex, emit_regex_reporting};
pub(crate) use set::{SetComponent, SetEmitContext, emit_regex_set};

#[cfg(test)]
pub(crate) use coverage::coverage_probe_helpers;

// The two gates that keep the compile-time `\p{...}` approximation out of
// codegen; asserted by `char_class::tests::runtime_agreement`.
#[cfg(test)]
pub(crate) use heuristics::class_ascii_membership_reliable;
#[cfg(test)]
pub(crate) use scan::class_ascii_membership_exact;
