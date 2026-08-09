//! Engine selection contracts.

#![allow(missing_docs, reason = "integration test wiring")]

#[path = "engine_selection/combined_lowerings.rs"]
mod combined_lowerings;

#[path = "engine_selection/dfa_terminal_proofs.rs"]
mod dfa_terminal_proofs;

#[path = "engine_selection/search_strategy_selection.rs"]
mod search_strategy_selection;

#[cfg(feature = "macros")]
#[path = "engine_selection/route_regressions.rs"]
mod route_regressions;
