//! Api streaming contracts.

#![allow(missing_docs, reason = "integration test wiring")]

#[path = "api_streaming/chunk_boundaries.rs"]
mod chunk_boundaries;

#[path = "api_streaming/finish_and_reset.rs"]
mod finish_and_reset;

#[path = "api_streaming/match_values.rs"]
mod match_values;

#[path = "api_streaming/replacers_and_sinks.rs"]
mod replacers_and_sinks;

#[path = "api_streaming/unicode_window_bounds.rs"]
mod unicode_window_bounds;
