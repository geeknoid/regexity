//! Shared matcher kernels and Unicode semantics for Regexity.
//!
//! This is an implementation crate. Use `regexity` for the public matcher API.

#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_code)]
#![expect(
    clippy::items_after_statements,
    clippy::cast_possible_truncation,
    reason = "dense matcher kernels and documented bounds invariants"
)]
#![allow(
    redundant_imports,
    reason = "imports differ between no_std and std/test configurations"
)]

extern crate alloc;

#[doc(hidden)]
pub mod anchor;
#[doc(hidden)]
pub mod case_fold;
#[doc(hidden)]
pub mod dfa;
#[doc(hidden)]
pub mod general_category;
#[doc(hidden)]
pub mod lazydfa;
#[doc(hidden)]
pub mod nfa;
#[doc(hidden)]
pub mod onepass;
#[doc(hidden)]
pub mod unicode;

#[doc(hidden)]
pub use general_category::in_category_mask;
#[doc(hidden)]
pub use unicode::{decode_char, decode_scalar_code};
