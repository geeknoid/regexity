//! Count phrases contracts.

#![allow(missing_docs, reason = "integration test wiring")]

#[path = "count_phrases/boundary_command_fold.rs"]
mod boundary_command_fold;

#[path = "count_phrases/branch_keyword_phrase.rs"]
mod branch_keyword_phrase;

#[path = "count_phrases/edge_pair_alternation.rs"]
mod edge_pair_alternation;

#[path = "count_phrases/finite_keyword_phrase.rs"]
mod finite_keyword_phrase;

#[path = "count_phrases/folded_keyword_delimited.rs"]
mod folded_keyword_delimited;

#[path = "count_phrases/keyword_token_tail.rs"]
mod keyword_token_tail;

#[path = "count_phrases/mixed_gap_alternation.rs"]
mod mixed_gap_alternation;

#[path = "count_phrases/modified_keyword.rs"]
mod modified_keyword;
