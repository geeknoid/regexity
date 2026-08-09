//! A DFA tier for the patterns that do not need backtracking.
//!
//! The DFA merges alternatives into states and advances once per byte.
//! Build-time determinization produces complete static tables without a runtime
//! cache. State, table, and work budgets bound construction and select a fallback
//! when the pattern exceeds them. See [`budget`].
//!
//! The DFA finds match spans, not captures. The full matcher supplies captures
//! and handles patterns that this tier declines.

mod budget;
mod determinize;
pub(crate) mod lazy;
mod nfa;
pub(crate) mod onepass;
#[path = "pike_program.rs"]
pub(crate) mod pike;
pub(crate) mod reverse;
mod utf8;

mod compiled_dfa;

pub(crate) use compiled_dfa::{CompiledDfa, compile, compile_forward_only, compile_prefix_reverse};
pub(crate) use determinize::Dfa;
pub(crate) use lazy::{LazyDirProgram, LazyProgram};
pub(crate) use nfa::{Look, Unsupported, class_ranges};
pub(crate) use onepass::{OnePassProgram, OnePassUnsupported};
pub(crate) use pike::PikeProgram;
pub(crate) use reverse::{ReverseConfirm, ReverseDriver, ReverseEngine, ReversePlan};
