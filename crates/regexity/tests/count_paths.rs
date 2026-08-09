//! Count paths contracts.

#![allow(missing_docs, reason = "integration test wiring")]

#[path = "count_paths/deterministic_path_segment.rs"]
mod deterministic_path_segment;

#[path = "count_paths/fixed_route.rs"]
mod fixed_route;

#[path = "count_paths/greedy_path_token.rs"]
mod greedy_path_token;

#[path = "count_paths/optional_path.rs"]
mod optional_path;

#[path = "count_paths/path_opener.rs"]
mod path_opener;

#[path = "count_paths/path_opener_count_correctness.rs"]
mod path_opener_count_correctness;
