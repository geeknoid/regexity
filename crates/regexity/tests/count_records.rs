//! Count records contracts.

#![allow(missing_docs, reason = "integration test wiring")]

#[path = "count_records/command_context.rs"]
mod command_context;

#[path = "count_records/deterministic_identifier_field.rs"]
mod deterministic_identifier_field;

#[path = "count_records/deterministic_record.rs"]
mod deterministic_record;

#[path = "count_records/fixed_command_record.rs"]
mod fixed_command_record;

#[path = "count_records/fixed_marker_record.rs"]
mod fixed_marker_record;

#[path = "count_records/fixed_opener_field.rs"]
mod fixed_opener_field;

#[path = "count_records/fixed_opener_terminal_field.rs"]
mod fixed_opener_terminal_field;

#[path = "count_records/fixed_record.rs"]
mod fixed_record;

#[path = "count_records/line_record.rs"]
mod line_record;

#[path = "count_records/newline_candidate.rs"]
mod newline_candidate;
