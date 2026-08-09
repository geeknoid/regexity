//! Semantics dialects contracts.

#![allow(missing_docs, reason = "integration test wiring")]

#[path = "semantics_dialects/conditional_oracle_snapshots.rs"]
mod conditional_oracle_snapshots;

#[path = "semantics_dialects/dialect_oracle_regressions.rs"]
mod dialect_oracle_regressions;

#[path = "semantics_dialects/dialect_semantics.rs"]
mod dialect_semantics;

#[path = "semantics_dialects/dotnet_semantics.rs"]
mod dotnet_semantics;

#[path = "semantics_dialects/python_nonboundary_empty.rs"]
mod python_nonboundary_empty;

#[path = "semantics_dialects/python_nonboundary.rs"]
mod python_nonboundary;
