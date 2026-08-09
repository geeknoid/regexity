#![allow(missing_docs, clippy::unwrap_used, reason = "integration test wiring")]

#[path = "syntax/control_escape_prescan.rs"]
mod control_escape_prescan;
#[path = "syntax/dialects.rs"]
mod dialects;
#[path = "syntax/posix_fallback_prescan.rs"]
mod posix_fallback_prescan;
#[path = "syntax/rust_extended_grammar.rs"]
mod rust_extended_grammar;
#[path = "syntax/rust_source_admission.rs"]
mod rust_source_admission;
