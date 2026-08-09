//! Scan alternations contracts.

#![allow(missing_docs, reason = "integration test wiring")]

#[path = "scan_alternations/alternation_candidates.rs"]
mod alternation_candidates;

#[path = "scan_alternations/alternation_dispatch.rs"]
mod alternation_dispatch;

#[path = "scan_alternations/alternation_switch.rs"]
mod alternation_switch;

#[path = "scan_alternations/common_suffix_factoring.rs"]
mod common_suffix_factoring;
