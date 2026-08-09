#![allow(missing_docs, clippy::unwrap_used, reason = "integration test wiring")]

#[path = "api/batch.rs"]
mod batch;
#[path = "api/once_purity.rs"]
mod once_purity;
#[path = "api/public_surface.rs"]
mod public_surface;
#[path = "api/tuning.rs"]
mod tuning;
