//! Scan case folding contracts.

#![allow(missing_docs, reason = "integration test wiring")]

#[path = "scan_case_folding/cache_and_byte_boundaries.rs"]
mod cache_and_byte_boundaries;

#[path = "scan_case_folding/capped_unicode_expansion.rs"]
mod capped_unicode_expansion;

#[path = "scan_case_folding/ci_prefilter_non_ascii.rs"]
mod ci_prefilter_non_ascii;

#[path = "scan_case_folding/ci_teddy_fold.rs"]
mod ci_teddy_fold;

#[path = "scan_case_folding/filtered_literal_counts.rs"]
mod filtered_literal_counts;

#[path = "scan_case_folding/filtered_literal_public_regressions.rs"]
mod filtered_literal_public_regressions;

#[path = "scan_case_folding/folded_names.rs"]
mod folded_names;

#[path = "scan_case_folding/folded_prefix_alternation.rs"]
mod folded_prefix_alternation;

#[path = "scan_case_folding/folded_prefix_bounded_fallback.rs"]
mod folded_prefix_bounded_fallback;

#[path = "scan_case_folding/local_flags.rs"]
mod local_flags;

#[path = "scan_case_folding/substring_oracles.rs"]
mod substring_oracles;

#[path = "scan_case_folding/unicode_literal_priority_regressions.rs"]
mod unicode_literal_priority_regressions;

#[path = "scan_case_folding/whole_ci_nullable.rs"]
mod whole_ci_nullable;
