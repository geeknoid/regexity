//! Count class runs contracts.

#![allow(missing_docs, reason = "integration test wiring")]

#[path = "count_class_runs/boundary_class_suffix.rs"]
mod boundary_class_suffix;

#[path = "count_class_runs/boundary_minimum_class_run.rs"]
mod boundary_minimum_class_run;

#[path = "count_class_runs/deterministic_small_form.rs"]
mod deterministic_small_form;

#[path = "count_class_runs/fixed_byte_run_class.rs"]
mod fixed_byte_run_class;

#[path = "count_class_runs/greedy_class_segment.rs"]
mod greedy_class_segment;

#[path = "count_class_runs/maximal_class_run.rs"]
mod maximal_class_run;

#[path = "count_class_runs/mixed_opener_atom.rs"]
mod mixed_opener_atom;

#[path = "count_class_runs/paired_class.rs"]
mod paired_class;

#[path = "count_class_runs/prefix_suffix_class.rs"]
mod prefix_suffix_class;

#[path = "count_class_runs/prefixed_class_tail.rs"]
mod prefixed_class_tail;

#[path = "count_class_runs/word_ending_n.rs"]
mod word_ending_n;

#[path = "count_class_runs/word_punctuation_runs.rs"]
mod word_punctuation_runs;
