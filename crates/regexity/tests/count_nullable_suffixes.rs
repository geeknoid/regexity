//! Count nullable suffixes contracts.

#![allow(missing_docs, reason = "integration test wiring")]

#[path = "count_nullable_suffixes/class_nullable_greedy_suffix.rs"]
mod class_nullable_greedy_suffix;

#[path = "count_nullable_suffixes/class_unit_greedy_suffix.rs"]
mod class_unit_greedy_suffix;

#[path = "count_nullable_suffixes/guarded_unit_greedy_suffix.rs"]
mod guarded_unit_greedy_suffix;

#[path = "count_nullable_suffixes/nonboundary_nullable_greedy_suffix.rs"]
mod nonboundary_nullable_greedy_suffix;

#[path = "count_nullable_suffixes/nullable_greedy_suffix.rs"]
mod nullable_greedy_suffix;

#[path = "count_nullable_suffixes/positive_minimum_class_nullable_suffix.rs"]
mod positive_minimum_class_nullable_suffix;

#[path = "count_nullable_suffixes/positive_minimum_class_unit_suffix.rs"]
mod positive_minimum_class_unit_suffix;

#[path = "count_nullable_suffixes/unicode_nullable_greedy_suffix.rs"]
mod unicode_nullable_greedy_suffix;

#[path = "count_nullable_suffixes/unicode_unit_fallback_greedy_suffix.rs"]
mod unicode_unit_fallback_greedy_suffix;

#[path = "count_nullable_suffixes/unicode_word_nullable_greedy_suffix.rs"]
mod unicode_word_nullable_greedy_suffix;

#[path = "count_nullable_suffixes/unit_fallback_greedy_suffix.rs"]
mod unit_fallback_greedy_suffix;

#[path = "count_nullable_suffixes/word_nullable_greedy_suffix.rs"]
mod word_nullable_greedy_suffix;
