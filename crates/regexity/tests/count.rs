#![allow(missing_docs, clippy::unwrap_used, reason = "integration test wiring")]

#[path = "count/anchored_fields/mod.rs"]
mod anchored_fields;
#[path = "count/anchors/mod.rs"]
mod anchors;
#[path = "count/bytes/mod.rs"]
mod bytes;
#[path = "count/captures/mod.rs"]
mod captures;
#[path = "count/case_folding/mod.rs"]
mod case_folding;
#[path = "count/class_runs/mod.rs"]
mod class_runs;
#[path = "count/delimited/mod.rs"]
mod delimited;
#[path = "count/fields/mod.rs"]
mod fields;
#[path = "count/guards/mod.rs"]
mod guards;
#[path = "count/literals/mod.rs"]
mod literals;
#[path = "count/nullable/mod.rs"]
mod nullable;
#[path = "count/nullable_suffixes/mod.rs"]
mod nullable_suffixes;
#[path = "count/numeric/mod.rs"]
mod numeric;
#[path = "count/paths/mod.rs"]
mod paths;
#[path = "count/phrases/mod.rs"]
mod phrases;
#[path = "count/records/mod.rs"]
mod records;
#[path = "count/reverse/mod.rs"]
mod reverse;
#[path = "count/scaling/mod.rs"]
mod scaling;
