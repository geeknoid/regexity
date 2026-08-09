#![allow(missing_docs, clippy::unwrap_used, reason = "integration test wiring")]

#[path = "engine/ascii_pair_predicates.rs"]
mod ascii_pair_predicates;
#[path = "engine/bounded_cps_candidate_window_routes.rs"]
mod bounded_cps_candidate_window_routes;
#[path = "engine/dfa_acceleration_admission.rs"]
mod dfa_acceleration_admission;
#[path = "engine/dfa_prefiltered_runtime.rs"]
mod dfa_prefiltered_runtime;
#[path = "engine/execution_plan.rs"]
mod execution_plan;
#[path = "engine/general_class_run_admission.rs"]
mod general_class_run_admission;
#[path = "engine/marker_window_routes.rs"]
mod marker_window_routes;
#[path = "engine/nullable_presence_guard_admission.rs"]
mod nullable_presence_guard_admission;
#[path = "engine/onepass_span_count_admission.rs"]
mod onepass_span_count_admission;
#[path = "engine/onepass_start_scan_plan.rs"]
mod onepass_start_scan_plan;
#[path = "engine/ordered_tail_and_width_admission.rs"]
mod ordered_tail_and_width_admission;
#[path = "engine/positional_class_marker_admission.rs"]
mod positional_class_marker_admission;
#[path = "engine/reverse_candidate_admission.rs"]
mod reverse_candidate_admission;
#[path = "engine/root_search_admission.rs"]
mod root_search_admission;
#[path = "engine/scalar_giveback_candidates.rs"]
mod scalar_giveback_candidates;
#[path = "engine/selected_cps_proofs_admission.rs"]
mod selected_cps_proofs_admission;
#[path = "engine/selected_nfa_span_admission.rs"]
mod selected_nfa_span_admission;
#[path = "engine/shared_run_prefix_admission.rs"]
mod shared_run_prefix_admission;
#[path = "engine/tagged_arena_routes.rs"]
mod tagged_arena_routes;
