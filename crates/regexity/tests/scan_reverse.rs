//! Scan reverse contracts.

#![allow(missing_docs, reason = "integration test wiring")]

#[path = "scan_reverse/backward_prefilter_leftmost.rs"]
mod backward_prefilter_leftmost;

#[path = "scan_reverse/candidate_end_context.rs"]
mod candidate_end_context;

#[path = "scan_reverse/find_at_reverse_prefilter.rs"]
mod find_at_reverse_prefilter;

#[path = "scan_reverse/iteration_and_captures.rs"]
mod iteration_and_captures;

#[path = "scan_reverse/reverse_inner_nullable_prefix.rs"]
mod reverse_inner_nullable_prefix;

#[path = "scan_reverse/reverse_inner_precheck_captures.rs"]
mod reverse_inner_precheck_captures;

#[path = "scan_reverse/reverse_inner_seed_guard.rs"]
mod reverse_inner_seed_guard;

#[path = "scan_reverse/rtl_metamorphic.rs"]
mod rtl_metamorphic;

#[path = "scan_reverse/scoped_case_prefilter.rs"]
mod scoped_case_prefilter;

#[path = "scan_reverse/suffix_marker_search.rs"]
mod suffix_marker_search;

#[path = "scan_reverse/trailing_class_probe.rs"]
mod trailing_class_probe;

#[path = "scan_reverse/word_space_literal.rs"]
mod word_space_literal;
