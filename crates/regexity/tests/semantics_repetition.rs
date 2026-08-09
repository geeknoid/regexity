//! Semantics repetition contracts.

#![allow(missing_docs, reason = "integration test wiring")]

#[path = "semantics_repetition/bounded_repeats.rs"]
mod bounded_repeats;

#[path = "semantics_repetition/emit_budget.rs"]
mod emit_budget;

#[path = "semantics_repetition/everything_greedy.rs"]
mod everything_greedy;

#[path = "semantics_repetition/root_search_priority.rs"]
mod root_search_priority;
