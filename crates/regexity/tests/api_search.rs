//! Api search contracts.

#![allow(missing_docs, reason = "integration test wiring")]

#[path = "api_search/byte_haystacks.rs"]
mod byte_haystacks;

#[path = "api_search/count_cursor_agreement.rs"]
mod count_cursor_agreement;

#[path = "api_search/generic_inputs.rs"]
mod generic_inputs;

#[path = "api_search/iteration_progress.rs"]
mod iteration_progress;

#[path = "api_search/iterator_exhaustion.rs"]
mod iterator_exhaustion;

#[path = "api_search/span_lengths.rs"]
mod span_lengths;

#[path = "api_search/span_operations.rs"]
mod span_operations;

#[path = "api_search/start_offsets.rs"]
mod start_offsets;
