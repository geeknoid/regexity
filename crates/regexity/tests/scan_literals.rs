//! Scan literals contracts.

#![allow(missing_docs, reason = "integration test wiring")]

#[path = "scan_literals/cold_prefilter_initialization.rs"]
mod cold_prefilter_initialization;

#[path = "scan_literals/finite_literal_expansion_count.rs"]
mod finite_literal_expansion_count;

#[path = "scan_literals/fixed_literal_probe_count.rs"]
mod fixed_literal_probe_count;

#[path = "scan_literals/literal_count_streams.rs"]
mod literal_count_streams;

#[path = "scan_literals/literal_runs.rs"]
mod literal_runs;

#[path = "scan_literals/literal_set_algorithms.rs"]
mod literal_set_algorithms;

#[path = "scan_literals/literal_set_priority_overlap.rs"]
mod literal_set_priority_overlap;

#[path = "scan_literals/required_candidate_streams.rs"]
mod required_candidate_streams;

#[path = "scan_literals/stop_set_variants.rs"]
mod stop_set_variants;
