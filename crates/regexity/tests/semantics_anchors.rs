//! Semantics anchors contracts.

#![allow(missing_docs, reason = "integration test wiring")]

#[path = "semantics_anchors/absolute_order.rs"]
mod absolute_order;

#[path = "semantics_anchors/count_edges_and_prefixes.rs"]
mod count_edges_and_prefixes;

#[path = "semantics_anchors/invocation_origin.rs"]
mod invocation_origin;

#[path = "semantics_anchors/nullable_end_positions.rs"]
mod nullable_end_positions;
