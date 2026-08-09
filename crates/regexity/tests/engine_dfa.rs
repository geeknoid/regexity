//! Engine dfa contracts.

#![allow(missing_docs, reason = "integration test wiring")]

#[path = "engine_dfa/byte_end_of_input.rs"]
mod byte_end_of_input;

#[path = "engine_dfa/count_dfa_support_ownership.rs"]
mod count_dfa_support_ownership;

#[path = "engine_dfa/dfa_runtime_acceleration.rs"]
mod dfa_runtime_acceleration;

#[path = "engine_dfa/lazy_dfa_on_demand.rs"]
mod lazy_dfa_on_demand;

#[path = "engine_dfa/predicate_context.rs"]
mod predicate_context;
