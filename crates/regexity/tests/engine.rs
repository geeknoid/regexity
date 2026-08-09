#![allow(missing_docs, clippy::unwrap_used, reason = "integration test wiring")]

#[path = "engine/cps/mod.rs"]
mod cps;
#[path = "engine/cps_memoization/mod.rs"]
mod cps_memoization;
#[path = "engine/cps_proofs.rs"]
mod cps_proofs;
#[path = "engine/cps_stack/mod.rs"]
mod cps_stack;
#[path = "engine/dfa/mod.rs"]
mod dfa;
#[path = "engine/onepass/mod.rs"]
mod onepass;
#[path = "engine/operations/mod.rs"]
mod operations;
#[path = "engine/pike/mod.rs"]
mod pike;
#[path = "engine/selection/mod.rs"]
mod selection;
