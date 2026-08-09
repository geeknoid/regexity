#![allow(
    clippy::field_reassign_with_default,
    clippy::assertions_on_result_states,
    clippy::needless_collect,
    clippy::unreadable_literal,
    clippy::redundant_clone,
    clippy::needless_for_each,
    clippy::manual_let_else,
    clippy::needless_pass_by_value,
    reason = "test code"
)]
//! Coverage-focused tests: drive the public builder API and the internal
//! parse -> reduce -> emit pipeline across a broad spread of patterns, options,
//! and error cases. These complement `parser_tests` (which checks tree shapes)
//! by exercising the full code-generation path and the error/formatting paths.
//!
//! See the module comment on `parser::tests` for which of the four parser test
//! homes a new case belongs in.

mod support;

mod errors;
mod options;
mod pipeline;
mod syntax;
