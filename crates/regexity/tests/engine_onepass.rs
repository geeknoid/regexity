//! Engine onepass contracts.

#![allow(missing_docs, reason = "integration test wiring")]

#[path = "engine_onepass/onepass_boundary_accept.rs"]
mod onepass_boundary_accept;

#[path = "engine_onepass/onepass_candidate_start.rs"]
mod onepass_candidate_start;

#[path = "engine_onepass/onepass_span_count.rs"]
mod onepass_span_count;

#[path = "engine_onepass/onepass_start_scan.rs"]
mod onepass_start_scan;

#[path = "engine_onepass/runtime_candidate_contracts.rs"]
mod runtime_candidate_contracts;
