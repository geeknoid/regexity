//! Api regex sets contracts.

#![allow(missing_docs, reason = "integration test wiring")]

#[path = "api_regex_sets/empty_membership.rs"]
mod empty_membership;

#[path = "api_regex_sets/membership.rs"]
mod membership;

#[path = "api_regex_sets/membership_and_guards.rs"]
mod membership_and_guards;

#[path = "api_regex_sets/presence_bits.rs"]
mod presence_bits;
