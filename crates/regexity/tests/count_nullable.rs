//! Count nullable contracts.

#![allow(missing_docs, reason = "integration test wiring")]

#[path = "count_nullable/banded_word_runs.rs"]
mod banded_word_runs;

#[path = "count_nullable/indexed_resume_and_context.rs"]
mod indexed_resume_and_context;

#[path = "count_nullable/nullable_count_lookaround.rs"]
mod nullable_count_lookaround;

#[path = "count_nullable/nullable_prefix_shortcut.rs"]
mod nullable_prefix_shortcut;

#[path = "count_nullable/presence_and_anchor_context.rs"]
mod presence_and_anchor_context;

#[path = "count_nullable/suffix_validation.rs"]
mod suffix_validation;
