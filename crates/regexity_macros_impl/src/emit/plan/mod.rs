//! Backend-neutral execution plans selected between AST analysis and Rust
//! source emission.
//!
//! The parser and reducer describe what a pattern means. This module turns that
//! meaning into per-operation plans before any `TokenStream` is produced. A
//! plan records candidate discovery, validation, match extent, non-overlap
//! advancement, captures, semantic requirements, and the selected backend.
//! Lowering may reuse a runtime kernel, a DFA, or the CPS emitter, but those are
//! interchangeable implementations of the same plan contract.

mod calibration;
#[path = "backend_portfolio.rs"]
mod candidate;
mod complexity_bound;
mod cost;
mod count;
#[path = "cps_work_bound.rs"]
mod cps_bound;
#[path = "pattern_facts.rs"]
mod facts;
mod ir;
mod lower;
mod operation;
mod plan_candidate;
mod primary;
#[path = "regime_dispatch.rs"]
mod regime;
mod required;
mod select;
mod semantic_profile;
mod work_equation;

pub(crate) use calibration::{RANK_SCALE, core_work};
pub use candidate::{
    BackendAttempt, BackendDecline, BackendPortfolio, ComplexityBound, PlanCandidate,
    WorkCalibration, WorkEquation,
};
pub use cost::{AlternativeScore, CandidateComparison, PlanScore};
pub(crate) use cost::{
    ELIGIBILITY_DENSITY_CEILING, EXACT_STREAM_DENSITY, MAX_REPORTED_ALTERNATIVES, ScoreContext,
    best_literal_plan, byte_rank, class_mask_rank, class_member_rank, density_eligible, eligible,
    rarest_byte_rank, run_density, score_ctx, score_default, total_ascii_rank,
};
pub(crate) use count::{
    CountCandidateSpec, CountSelection, literal_set_work_equation, select_count_plan,
};
pub(crate) use cps_bound::{CpsWorkBound, requires_runtime_budget};
pub(crate) use facts::{PatternFacts, SemanticProfile, simple_literal_tree};
pub use ir::{
    AdvancePlan, AnchorPlan, CandidateAdvance, CandidateSource, CapturePlan, CountKernel,
    FallbackPlan, LoweringMode, MatchExtent, OperationPlan, OperationPlans, PlanBackend,
    PlanRequirements, PlanSizeEstimate, RequiredContent, RequiredDirection, RequiredExactness,
    RequiredFact, RequiredFolding, RequiredPosition, ValidatorPlan,
};
pub(crate) use lower::{RuntimeShapeInput, SelectedRuntimeShape, select_runtime_shape};
pub use operation::{
    ComplexityFloor, OperationInformation, OperationPortfolio, OperationPortfolios,
    OperationSelectionKind, RegexOperation, SingleEligibility,
};
pub(crate) use operation::{
    OperationCandidateSpec, OperationSelection, chosen_complexity, select_operation_plan,
};
pub(crate) use primary::{PrimaryCandidateSpec, PrimaryDeclines, select_primary_plan};
pub(crate) use regime::{BandCandidate, plan_regimes};
pub use regime::{
    DISPATCH_ARM_COST, DispatchCost, DispatchDecision, LONG_BAND_PROBE_LEN, MAX_DISPATCH_ARMS,
    MAX_DISPATCH_BRANCH_DEPTH, MEDIUM_BAND_MAX_LEN, RegimeArm, RegimeDispatch, SHORT_BAND_MAX_LEN,
    SizeBand,
};
pub(crate) use required::{
    CandidateStream, RequiredCandidate, RequiredFacts, RequiredLiteralSet, ascii_classes_density,
    pure_literal_route_applies,
};
pub(crate) use select::{
    CountPlanSpec, SetMemberPlans, SetSelectionInput, select_set_member_plans,
};
