#![allow(missing_docs, clippy::unwrap_used, reason = "integration test wiring")]

#[path = "count/anchored_count_kernel_admission.rs"]
mod anchored_count_kernel_admission;
#[path = "count/bounded_field_count_binding.rs"]
mod bounded_field_count_binding;
#[path = "count/branch_candidate_count_guard.rs"]
mod branch_candidate_count_guard;
#[path = "count/captured_runtime_count_binding.rs"]
mod captured_runtime_count_binding;
#[path = "count/ci_substring_admission.rs"]
mod ci_substring_admission;
#[path = "count/class_suffix_fixed_width_admission.rs"]
mod class_suffix_fixed_width_admission;
#[path = "count/count_alternative_pruning_admission.rs"]
mod count_alternative_pruning_admission;
#[path = "count/deterministic_count_admission.rs"]
mod deterministic_count_admission;
#[path = "count/dfa_prefiltered_count_contract.rs"]
mod dfa_prefiltered_count_contract;
#[path = "count/end_anchored_reverse_count_admission.rs"]
mod end_anchored_reverse_count_admission;
#[path = "count/filtered_literal_ci_count_admission.rs"]
mod filtered_literal_ci_count_admission;
#[path = "count/folded_prefix_bounded_admission.rs"]
mod folded_prefix_bounded_admission;
#[path = "count/generic_prefix_count_guard.rs"]
mod generic_prefix_count_guard;
#[path = "count/greedy_chain_count_admission.rs"]
mod greedy_chain_count_admission;
#[path = "count/line_and_union_count_binding.rs"]
mod line_and_union_count_binding;
#[path = "count/nullable_count_workspace_binding.rs"]
mod nullable_count_workspace_binding;
#[path = "count/nullable_prefix_count_binding.rs"]
mod nullable_prefix_count_binding;
#[path = "count/nullable_soft_end_admission.rs"]
mod nullable_soft_end_admission;
#[path = "count/prefix_and_chain_acceleration_admission.rs"]
mod prefix_and_chain_acceleration_admission;
#[path = "count/public_count_binding.rs"]
mod public_count_binding;
#[path = "count/record_required_piece_binding.rs"]
mod record_required_piece_binding;
#[path = "count/whole_ascii_count_guard.rs"]
mod whole_ascii_count_guard;
#[path = "count/whole_ci_nullable_admission.rs"]
mod whole_ci_nullable_admission;
