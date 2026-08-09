//! Count case folding contracts.

#![allow(missing_docs, reason = "integration test wiring")]

#[path = "count_case_folding/captured_folded_literal.rs"]
mod captured_folded_literal;

#[path = "count_case_folding/finite_folded_literal_set.rs"]
mod finite_folded_literal_set;

#[path = "count_case_folding/folded_boundary_class_token.rs"]
mod folded_boundary_class_token;

#[path = "count_case_folding/folded_literal.rs"]
mod folded_literal;

#[path = "count_case_folding/folded_prefix_tail.rs"]
mod folded_prefix_tail;

#[path = "count_case_folding/folded_tag_attribute.rs"]
mod folded_tag_attribute;
