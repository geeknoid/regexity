//! Scan class runs contracts.

#![allow(missing_docs, reason = "integration test wiring")]

#[path = "scan_class_runs/accelerated_operations.rs"]
mod accelerated_operations;

#[path = "scan_class_runs/ascii_pairs.rs"]
mod ascii_pairs;

#[path = "scan_class_runs/char_class_run_scan.rs"]
mod char_class_run_scan;

#[path = "scan_class_runs/class_marker_fields.rs"]
mod class_marker_fields;

#[path = "scan_class_runs/class_run_operations.rs"]
mod class_run_operations;

#[path = "scan_class_runs/classpair_set_ops.rs"]
mod classpair_set_ops;

#[path = "scan_class_runs/firstset_utf8_needle_prefilter.rs"]
mod firstset_utf8_needle_prefilter;

#[path = "scan_class_runs/fixed_suffixes.rs"]
mod fixed_suffixes;

#[path = "scan_class_runs/fused_run_unconfirmed_start.rs"]
mod fused_run_unconfirmed_start;

#[path = "scan_class_runs/general_runs.rs"]
mod general_runs;

#[path = "scan_class_runs/scalar_range_oracle.rs"]
mod scalar_range_oracle;

#[path = "scan_class_runs/unicode_token_sequences.rs"]
mod unicode_token_sequences;

#[path = "scan_class_runs/vector_boundaries.rs"]
mod vector_boundaries;
