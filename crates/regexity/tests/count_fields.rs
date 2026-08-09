//! Count fields contracts.

#![allow(missing_docs, reason = "integration test wiring")]

#[path = "count_fields/anchored_literal_primitives.rs"]
mod anchored_literal_primitives;

#[path = "count_fields/bounded_fields.rs"]
mod bounded_fields;

#[path = "count_fields/count_fixed_width_regression.rs"]
mod count_fixed_width_regression;

#[path = "count_fields/deterministic_routes.rs"]
mod deterministic_routes;

#[path = "count_fields/finite_successor_count_contracts.rs"]
mod finite_successor_count_contracts;

#[path = "count_fields/fixed_prefix_tail.rs"]
mod fixed_prefix_tail;

#[path = "count_fields/ordered_greedy_chains.rs"]
mod ordered_greedy_chains;

#[path = "count_fields/prefix_any_end.rs"]
mod prefix_any_end;

#[path = "count_fields/prefix_class.rs"]
mod prefix_class;
