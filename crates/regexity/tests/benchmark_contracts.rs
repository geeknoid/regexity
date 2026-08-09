//! Benchmark input and runner contracts.

#![allow(missing_docs, reason = "integration test wiring")]

#[path = "benchmark_contracts/benchmark_cli.rs"]
mod benchmark_cli;

#[path = "benchmark_contracts/corpus_parity.rs"]
mod corpus_parity;

#[path = "benchmark_contracts/customer_parity.rs"]
mod customer_parity;

#[path = "benchmark_contracts/sherlock_counts.rs"]
mod sherlock_counts;
