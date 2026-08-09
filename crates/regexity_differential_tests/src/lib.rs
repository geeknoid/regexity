//! Differential regex test suite.
//!
//! Every tested pattern is built through **both** front-ends — the
//! `RegexBuilder` (at build time, in `build.rs`) and the
//! `regexity::regex!` macro (expanded into the generated file) — and the two are
//! asserted to agree. Wherever the `regex` crate can build the same pattern and
//! options, both front-ends are additionally checked against it (the oracle for
//! the shared-feature subset). Features the `regex` crate lacks (back-references,
//! look-around, atomic/possessive, conditionals, octal, right-to-left, byte
//! classes, AT&T POSIX leftmost-longest) carry explicit expectations instead.

#![allow(
    clippy::unwrap_used,
    clippy::panic,
    clippy::missing_panics_doc,
    clippy::too_many_lines,
    missing_docs,
    missing_debug_implementations,
    reason = "test crate"
)]
#![allow(
    unreachable_pub,
    clippy::must_use_candidate,
    clippy::return_self_not_must_use,
    clippy::use_self,
    clippy::semicolon_outside_block,
    clippy::struct_excessive_bools,
    clippy::if_then_some_else_none,
    clippy::ref_option,
    clippy::single_match_else,
    clippy::unused_peekable,
    clippy::tuple_array_conversions,
    reason = "test harness and generated case tables, not published API"
)]

include!("../model.rs");
include!("../corpus.rs");
include!("../att_cases.rs");
include!("../specs.rs");

include!(concat!(env!("OUT_DIR"), "/misc_generated.rs"));

#[cfg(test)]
mod att;
#[cfg(test)]
mod byte_parity;
#[cfg(test)]
mod harness;
#[cfg(test)]
mod parity;
#[cfg(test)]
mod set_parity;
#[cfg(test)]
mod specs;

mod b_snap;
mod pool;
mod set_case;
mod snap;
#[cfg(test)]
use snap::REPL;

pub use b_snap::{BEvals, BSnap, bsnap};
pub use pool::POOL;
pub use set_case::SetCase;
pub use snap::{Evals, Snap, snap};
