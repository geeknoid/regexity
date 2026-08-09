//! Api captures contracts.

#![allow(missing_docs, reason = "integration test wiring")]

#[path = "api_captures/accessor_forms.rs"]
mod accessor_forms;

#[path = "api_captures/atomic_group_rollback.rs"]
mod atomic_group_rollback;

#[path = "api_captures/atomic_loop_rollback.rs"]
mod atomic_loop_rollback;

#[path = "api_captures/borrowed_iteration.rs"]
mod borrowed_iteration;

#[path = "api_captures/conditional_rollback.rs"]
mod conditional_rollback;

#[path = "api_captures/date_locations.rs"]
mod date_locations;

#[path = "api_captures/debug_values.rs"]
mod debug_values;

#[path = "api_captures/duplicate_names.rs"]
mod duplicate_names;

#[path = "api_captures/fixed_layouts.rs"]
mod fixed_layouts;

#[path = "api_captures/generated_layouts.rs"]
mod generated_layouts;

#[path = "api_captures/group_iterators.rs"]
mod group_iterators;

#[path = "api_captures/location_state.rs"]
mod location_state;

#[path = "api_captures/lookaround_rollback.rs"]
mod lookaround_rollback;

#[path = "api_captures/match_values.rs"]
mod match_values;

#[path = "api_captures/name_iterator_adapters.rs"]
mod name_iterator_adapters;

#[path = "api_captures/name_iterator_traits.rs"]
mod name_iterator_traits;

#[path = "api_captures/nameable_iterator.rs"]
mod nameable_iterator;

#[path = "api_captures/named_groups.rs"]
mod named_groups;

#[path = "api_captures/pair_iteration.rs"]
mod pair_iteration;

#[path = "api_captures/participating_groups.rs"]
mod participating_groups;

#[path = "api_captures/reused_groups.rs"]
mod reused_groups;

#[path = "api_captures/static_group_counts.rs"]
mod static_group_counts;

#[path = "api_captures/storage_layouts.rs"]
mod storage_layouts;

#[path = "api_captures/unnamed_groups.rs"]
mod unnamed_groups;

#[path = "api_captures/wide_layouts.rs"]
mod wide_layouts;
