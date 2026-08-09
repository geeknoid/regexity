//! Semantics atomicity contracts.

#![allow(missing_docs, reason = "integration test wiring")]

#[path = "semantics_atomicity/atomic_possessive.rs"]
mod atomic_possessive;

#[path = "semantics_atomicity/atomic_variable_width_body.rs"]
mod atomic_variable_width_body;

#[path = "semantics_atomicity/backward_loop_body_edge.rs"]
mod backward_loop_body_edge;

#[path = "semantics_atomicity/backward_prefilter_atomicity.rs"]
mod backward_prefilter_atomicity;

#[path = "semantics_atomicity/loop_atomicity_scopes.rs"]
mod loop_atomicity_scopes;

#[path = "semantics_atomicity/nested_possessive_merge.rs"]
mod nested_possessive_merge;

#[path = "semantics_atomicity/nested_repeat_atomicity.rs"]
mod nested_repeat_atomicity;

#[path = "semantics_atomicity/nullable_adjacent_atomicity.rs"]
mod nullable_adjacent_atomicity;

#[path = "semantics_atomicity/outer_negation_complements.rs"]
mod outer_negation_complements;

#[path = "semantics_atomicity/possessive_single_repeat.rs"]
mod possessive_single_repeat;

#[path = "semantics_atomicity/scaling_capture_atomicity.rs"]
mod scaling_capture_atomicity;

#[path = "semantics_atomicity/unicode_category_atomic.rs"]
mod unicode_category_atomic;

#[path = "semantics_atomicity/vectorized_unicode_floor.rs"]
mod vectorized_unicode_floor;
