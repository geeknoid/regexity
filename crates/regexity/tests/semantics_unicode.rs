//! Semantics unicode contracts.

#![allow(missing_docs, reason = "integration test wiring")]

#[path = "semantics_unicode/ascii_str_matching.rs"]
mod ascii_str_matching;

#[path = "semantics_unicode/general_categories.rs"]
mod general_categories;

#[path = "semantics_unicode/unicode_age.rs"]
mod unicode_age;
