//! Count guards contracts.

#![allow(missing_docs, reason = "integration test wiring")]

#[path = "count_guards/branch_candidate_count_guard.rs"]
mod branch_candidate_count_guard;

#[path = "count_guards/count_alternative_pruning.rs"]
mod count_alternative_pruning;

#[path = "count_guards/generic_prefix_count_guard.rs"]
mod generic_prefix_count_guard;

#[path = "count_guards/record_required_piece.rs"]
mod record_required_piece;

#[path = "count_guards/whole_ascii_count_guard.rs"]
mod whole_ascii_count_guard;
