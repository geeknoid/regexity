//! SIMD byte-class scanning primitives for generated matchers.
//!
//! This module is the **only** place in the crate that uses `unsafe`: the rest of
//! the crate is `#![deny(unsafe_code)]` and this module is gated with
//! `#[allow(unsafe_code)]`. Targets without a SIMD backend transparently use the
//! scalar path.
//!
//! # Why so little `unsafe`
//!
//! Two language changes let this module keep `unsafe` down to three leaf
//! functions:
//!
//! - Since Rust 1.86, `#[target_feature]` may be applied to a *safe* `fn`. Only
//!   *calling* one from a context that lacks the feature is unsafe, so the
//!   `unsafe` lives at the runtime-dispatch sites in `find`, where the CPU
//!   feature check actually happens, instead of infecting every body.
//! - Since Rust 1.87, `core::arch` intrinsics that do not touch memory are safe
//!   to call once their target feature is statically enabled. Everything here
//!   except the loads is such an operation.
//!
//! What remains is memory access. Rather than dereference raw pointers computed
//! from loop indices, the loads take `&[u8; N]`, so "this reads N in-bounds
//! bytes" is discharged by the *type* rather than by a hand-written proof about
//! index arithmetic. Callers obtain those arrays from safe slicing (`chunk` or
//! `chunks_exact`), which means a bad index is a `None`/panic rather than
//! undefined behaviour.
//!
//! The safe wrappers are validated against a scalar reference implementation by
//! the property tests below.

mod alternation_candidates;
mod ascii_pair_set;
mod backend;
mod byte_set;
mod ci_substring;
mod ci_teddy;
mod range_scanner;
#[cfg(test)]
mod test_alphabet;
#[cfg(test)]
mod test_rng;

#[cfg(regexity_backend)]
pub use backend::selected_backend_name;

pub use alternation_candidates::{AlternationCandidates, BranchNeedle};
pub use ascii_pair_set::AsciiPairSet;
pub use byte_set::{
    FixedByteSetMatches, FixedByteSetScanner, count_byte, count_byte_set, count_repeated_byte_runs,
    find_byte_set,
};
pub use ci_substring::CiSubstring;
pub use ci_teddy::CiTeddy;
pub(crate) use range_scanner::find_ascii_long_word;
pub use range_scanner::{RangeScanner, find_ascii_base64_32, find_ascii_word_end};
