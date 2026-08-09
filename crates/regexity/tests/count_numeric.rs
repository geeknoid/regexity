//! Count numeric contracts.

#![allow(missing_docs, reason = "integration test wiring")]

#[path = "count_numeric/boundary_digit_marker_suffix.rs"]
mod boundary_digit_marker_suffix;

#[path = "count_numeric/boundary_fixed_class.rs"]
mod boundary_fixed_class;

#[path = "count_numeric/boundary_numeric_fields.rs"]
mod boundary_numeric_fields;

#[path = "count_numeric/bounded_numeric_suffix.rs"]
mod bounded_numeric_suffix;

#[path = "count_numeric/deterministic_numeric_sequence.rs"]
mod deterministic_numeric_sequence;

#[path = "count_numeric/fixed_prefix_two_field.rs"]
mod fixed_prefix_two_field;

#[path = "count_numeric/labeled_numeric_identifier.rs"]
mod labeled_numeric_identifier;

#[path = "count_numeric/numeric_count_simd.rs"]
mod numeric_count_simd;

#[path = "count_numeric/numeric_token_alternation.rs"]
mod numeric_token_alternation;

#[path = "count_numeric/numeric_token_sequence.rs"]
mod numeric_token_sequence;

#[path = "count_numeric/suffix_fixed_field.rs"]
mod suffix_fixed_field;
