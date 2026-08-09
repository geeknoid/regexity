//! Engine cps contracts.

#![allow(missing_docs, reason = "integration test wiring")]

#[path = "engine_cps/bounded_cps_candidate_window.rs"]
mod bounded_cps_candidate_window;

#[path = "engine_cps/bounded_cps_scan.rs"]
mod bounded_cps_scan;

#[path = "engine_cps/bounded_marker_windows.rs"]
mod bounded_marker_windows;

#[path = "engine_cps/emitter_candidate_runtime.rs"]
mod emitter_candidate_runtime;

#[path = "engine_cps/shared_runs_and_prefixes.rs"]
mod shared_runs_and_prefixes;

#[path = "engine_cps/work_budget_regressions.rs"]
mod work_budget_regressions;
