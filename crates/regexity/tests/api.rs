#![allow(missing_docs, clippy::unwrap_used, reason = "integration test wiring")]

#[path = "api/captures/mod.rs"]
mod captures;
#[path = "api/documentation/mod.rs"]
mod documentation;
#[path = "api/generated_types.rs"]
mod generated_types;
#[path = "api/io/mod.rs"]
mod io;
#[path = "api/macros/mod.rs"]
mod macros;
#[path = "api/panics/mod.rs"]
mod panics;
#[path = "api/regex_sets/mod.rs"]
mod regex_sets;
#[path = "api/replace_split/mod.rs"]
mod replace_split;
#[path = "api/search/mod.rs"]
mod search;
#[path = "api/streaming/mod.rs"]
mod streaming;
