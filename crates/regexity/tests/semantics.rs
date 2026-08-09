#![allow(missing_docs, clippy::unwrap_used, reason = "integration test wiring")]

#[path = "semantics/anchors/mod.rs"]
mod anchors;
#[path = "semantics/atomicity/mod.rs"]
mod atomicity;
#[path = "semantics/backreferences/mod.rs"]
mod backreferences;
#[path = "semantics/dialects/mod.rs"]
mod dialects;
#[path = "semantics/lookaround/mod.rs"]
mod lookaround;
#[path = "semantics/pcre/mod.rs"]
mod pcre;
#[path = "semantics/repetition/mod.rs"]
mod repetition;
#[path = "semantics/unicode/mod.rs"]
mod unicode;
