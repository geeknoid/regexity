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
#![allow(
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

mod ast;
mod backend_programs;
mod batch_compile_error;
mod builder_options;
mod char_class;
mod compile_error;
mod dfa;
pub mod dialect;
mod dir;
mod follow;
// `regexity`'s copy of the Pike-VM runtime kernel (`nfa_search` below) is
// written once for both crates and so uses `alloc::vec::Vec`, which is how it
// stays `no_std`-compatible on the runtime side. This crate always links
// `std`, and `alloc` is part of the same sysroot `std` is built on, so this
// costs nothing here -- it only exists so that one shared file does not need a
// second, `std`-flavoured copy of its own imports.
extern crate alloc;
// Shared verbatim with the runtime crate rather than copied: the compiler folds
// `(?i)` classes with this table and the runtime compares backreferences with
// it, so a second copy that drifted would silently produce wrong matches.
#[path = "../../regexity/src/helpers/case_fold.rs"]
mod case_fold;
// Shared verbatim for the same reason: the compiler builds the DFA tables and
// its tests run them through this loop, so a drifted second copy would let the
// tests agree with a loop the generated code does not use.
#[path = "../../regexity/src/helpers/dfa.rs"]
mod dfa_search;
// Shared verbatim for the same reason: the compiler builds the Pike-VM
// program (`dfa::pike`) and its tests run it through this loop, so a drifted
// second copy would let the tests agree with a loop the generated code does
// not use.
#[expect(
    dead_code,
    unreachable_pub,
    reason = "shared anchor decoder for the Pike runtime kernel"
)]
#[path = "../../regexity/src/helpers/anchor.rs"]
mod anchor;
#[path = "../../regexity/src/helpers/nfa.rs"]
mod nfa_search;
#[allow(
    dead_code,
    unused_imports,
    unreachable_pub,
    reason = "shared boundary implementation for Pike codegen tests"
)]
#[path = "../../regexity/src/helpers/unicode.rs"]
mod unicode;
// Shared verbatim for the same reason: the compiler builds the one-pass
// program (`dfa::onepass`) and its tests run it through this loop, so a
// drifted second copy would let the tests agree with a loop the generated
// code does not use.
#[path = "../../regexity/src/helpers/onepass.rs"]
mod onepass_search;
// Shared verbatim for the same reason: the compiler builds the bounded
// lazy-DFA programs (`dfa::lazy`) and its tests run them through this loop, so
// a drifted second copy would let the tests agree with a loop the generated
// code does not use.
#[path = "../../regexity/src/helpers/lazydfa.rs"]
mod lazydfa_search;
// Shared verbatim for the same reason: the compiler decides what a `\p{...}`
// class contains and the generated code re-decides it at match time, so a
// drifted second copy would optimise against a set the matcher does not have.
mod emit;
#[path = "../../regexity/src/helpers/general_category.rs"]
mod general_category;
pub(crate) use general_category::in_category_mask;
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

pub use batch_compile_error::BatchCompileError;
pub use compile_error::{CompileError, CompileErrorKind};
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
pub use regex_batch_builder::RegexBatchBuilder;
pub use regex_builder::RegexBuilder;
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
