//! Count anchors contracts.

#![allow(missing_docs, reason = "integration test wiring")]

#[path = "count_anchors/anchored_class_envelope.rs"]
mod anchored_class_envelope;

#[path = "count_anchors/anchored_prefix_word.rs"]
mod anchored_prefix_word;

#[path = "count_anchors/anchored_segmented_word.rs"]
mod anchored_segmented_word;

#[path = "count_anchors/direct_anchored_start.rs"]
mod direct_anchored_start;

#[path = "count_anchors/end_anchored_count_terminal_guard.rs"]
mod end_anchored_count_terminal_guard;

#[path = "count_anchors/end_anchored_floor.rs"]
mod end_anchored_floor;

#[path = "count_anchors/end_exclusive_prefix.rs"]
mod end_exclusive_prefix;

#[path = "count_anchors/independent_end_literal.rs"]
mod independent_end_literal;

#[path = "count_anchors/invocation_context.rs"]
mod invocation_context;

#[path = "count_anchors/line_start_branch.rs"]
mod line_start_branch;

#[path = "count_anchors/shared_anchored_prefix.rs"]
mod shared_anchored_prefix;

#[path = "count_anchors/single_result_contracts.rs"]
mod single_result_contracts;
