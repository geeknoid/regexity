//! Semantics pcre contracts.

#![allow(missing_docs, reason = "integration test wiring")]
#![recursion_limit = "512"]

#[path = "semantics_pcre/literal_quoting.rs"]
mod literal_quoting;

#[path = "semantics_pcre/pcre_extensions.rs"]
mod pcre_extensions;

#[path = "semantics_pcre/unknown_escape.rs"]
mod unknown_escape;
