#![allow(missing_docs, reason = "integration test wiring")]

#[path = "contracts/benchmark_cli.rs"]
mod benchmark_cli;

#[path = "contracts/expressions.rs"]
mod expressions;

#[path = "contracts/matcher_loss_families.rs"]
mod matcher_loss_families;

#[path = "contracts/sherlock_counts.rs"]
mod sherlock_counts;
