#![allow(missing_docs, clippy::unwrap_used, reason = "integration test wiring")]

#[path = "scan/alternations/mod.rs"]
mod alternations;
#[path = "scan/case_folding/mod.rs"]
mod case_folding;
#[path = "scan/class_runs/mod.rs"]
mod class_runs;
#[path = "scan/literals/mod.rs"]
mod literals;
#[path = "scan/optional_chains/mod.rs"]
mod optional_chains;
#[path = "scan/reverse/mod.rs"]
mod reverse;
#[path = "scan/utf8_prefix_width.rs"]
mod utf8_prefix_width;
