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
//! attempting at all, [`facts`] reports which of those decisions was taken, and
//! [`regex`] and [`set`] assemble the finished types.

mod analysis;
mod dfa;
mod emitter;
mod facts;
mod generated_attr;
mod heuristics;
mod next_start;
mod prefilter;
mod regex;
mod scan;
mod set;
mod shift_and;
mod tuning;

#[cfg(test)]
mod coverage;
#[cfg(test)]
mod tests;

use analysis::*;
use dfa::{emit_dfa, emit_dfa_tables};
use emitter::*;
pub use facts::{CodegenFacts, SearchStrategy};
pub(crate) use generated_attr::{
    default_derives, default_doc, describe_pattern, describe_set, generated_code_attr,
};
use heuristics::*;
use next_start::*;
use prefilter::*;
pub(crate) use regex::dfa_beats_the_alternative;
use regex::*;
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
