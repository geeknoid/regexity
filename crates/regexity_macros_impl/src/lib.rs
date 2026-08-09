//! `regexity_macros_impl`: compile a static regex pattern into dedicated Rust source.

//!
//! A pattern string is parsed into an AST, reduced/optimized, and emitted as Rust
//! source (a [`proc_macro2::TokenStream`]) implementing a dedicated matcher. No
//! regex parsing happens at runtime.
//!
//! # Stability
//!
//! Reach for `regexity` rather than this crate: its public API
//! ([`RegexBuilder`], [`CompileError`] and the [`Dialect`](dialect::Dialect) family) is re-exported
//! from the `regexity` crate root under its `codegen` feature, and depending on
//! `regexity` alone guarantees you hold the same types it hands back.
//!
//! That re-export makes this crate's surface part of `regexity`'s own, so it is
//! versioned and evolved as a stable public API — not as an implementation detail
//! free to break between patch releases. `regexity_macros`, a published
//! proc-macro crate, also depends on it, so it cannot be unpublished.

#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![expect(
    clippy::unnecessary_wraps,
    clippy::too_long_first_doc_paragraph,
    clippy::cast_possible_truncation,
    clippy::too_many_lines,
    clippy::similar_names,
    clippy::many_single_char_names,
    clippy::match_same_arms,
    clippy::needless_continue,
    clippy::manual_let_else,
    clippy::match_wildcard_for_single_variants,
    clippy::branches_sharing_code,
    clippy::needless_pass_by_value,
    clippy::panic,
    clippy::unwrap_used,
    reason = "build-time code generator: a uniform Result-returning pipeline, dense codegen helpers, and infallible-by-construction unwraps are clearer than working around these pedantic/restriction lints"
)]

#[path = "node.rs"]
mod ast;
mod backend_programs;
mod batch_compile_error;
mod bounded_cache;
mod builder_options;
mod char_class;
mod compile_error;
mod dfa;
pub mod dialect;
mod dir;
mod fast_hash;
mod follow;
#[cfg(test)]
use regexity_core::dfa as dfa_search;
use regexity_core::{case_fold, general_category, nfa as nfa_search};

mod emit;
mod parser;
mod reduce;
mod regex_batch_builder;
mod regex_builder;
mod regex_options;
mod regex_set_builder;
mod unicode_blocks;
mod unicode_categories;
mod unicode_props;

#[cfg(test)]
mod parser_tests;

#[cfg(test)]
mod coverage_tests;

#[doc(inline)]
pub use batch_compile_error::BatchCompileError;
#[doc(inline)]
pub use compile_error::{CompileError, CompileErrorKind};
#[doc(inline)]
pub use emit::{
    AdvancePlan, AlternativeScore, AnchorPlan, BackendAttempt, BackendDecline, BackendPortfolio,
    BatchCodegenFacts, BatchMemberFacts, BatchSizeBudget, CandidateAdvance, CandidateComparison,
    CandidateSource, CapturePlan, CodegenFacts, ComplexityBound, ComplexityFloor, CountKernel,
    DISPATCH_ARM_COST, DispatchCost, DispatchDecision, FallbackPlan, LONG_BAND_PROBE_LEN,
    LoweringMode, MAX_DISPATCH_ARMS, MAX_DISPATCH_BRANCH_DEPTH, MEDIUM_BAND_MAX_LEN, MatchExtent,
    OperationInformation, OperationPlan, OperationPlans, OperationPortfolio, OperationPortfolios,
    OperationSelectionKind, PlanBackend, PlanCandidate, PlanRequirements, PlanScore,
    PlanSizeEstimate, RegexOperation, RegimeArm, RegimeDispatch, RequiredContent,
    RequiredDirection, RequiredExactness, RequiredFact, RequiredFolding, RequiredPosition,
    SHORT_BAND_MAX_LEN, SearchStrategy, SingleEligibility, SizeBand, ValidatorPlan,
    WorkCalibration, WorkEquation,
};
#[doc(inline)]
pub use regex_batch_builder::RegexBatchBuilder;
#[doc(inline)]
pub use regex_builder::RegexBuilder;
#[doc(inline)]
pub use regex_set_builder::RegexSetBuilder;

/// The `proc_macro2` crate, re-exported.
///
/// [`RegexBuilder`] and [`RegexSetBuilder`] express their whole surface in
/// [`proc_macro2::TokenStream`], so a caller needs to name that type. Chaining
/// the re-export rather than asking the caller to add `proc_macro2` to its own
/// manifest is what makes the type *identical* rather than merely
/// same-named: an independently resolved copy at a different major version
/// produces a mismatch between two types that print the same, which is one of
/// the more confusing errors Rust emits.
pub use proc_macro2;
