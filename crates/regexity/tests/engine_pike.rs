//! Engine pike contracts.

#![allow(missing_docs, reason = "integration test wiring")]

#[path = "engine_pike/direct_pike_start_scan.rs"]
mod direct_pike_start_scan;

#[path = "engine_pike/direct_tagged_pike.rs"]
mod direct_tagged_pike;

#[path = "engine_pike/indexed_frontier.rs"]
mod indexed_frontier;

#[path = "engine_pike/indexed_priority.rs"]
mod indexed_priority;

#[path = "engine_pike/pike_utf8_seed_boundary.rs"]
mod pike_utf8_seed_boundary;

#[path = "engine_pike/reverse_assertions.rs"]
mod reverse_assertions;

#[path = "engine_pike/selected_nfa_spans.rs"]
mod selected_nfa_spans;

#[path = "engine_pike/tagged_arena_lifecycle.rs"]
mod tagged_arena_lifecycle;
