//! Count reverse contracts.

#![allow(missing_docs, reason = "integration test wiring")]

#[path = "count_reverse/anchored_workloads.rs"]
mod anchored_workloads;

#[path = "count_reverse/end_captured_word_record.rs"]
mod end_captured_word_record;

#[path = "count_reverse/end_description_record.rs"]
mod end_description_record;

#[path = "count_reverse/positional_class_literal_gate.rs"]
mod positional_class_literal_gate;

#[path = "count_reverse/reverse_alternative_run.rs"]
mod reverse_alternative_run;

#[path = "count_reverse/reverse_end_class_field.rs"]
mod reverse_end_class_field;

#[path = "count_reverse/reverse_end_finite.rs"]
mod reverse_end_finite;

#[path = "count_reverse/reverse_end_word.rs"]
mod reverse_end_word;

#[path = "count_reverse/reverse_identifier_param.rs"]
mod reverse_identifier_param;

#[path = "count_reverse/reverse_inner_literal.rs"]
mod reverse_inner_literal;

#[path = "count_reverse/reverse_numeric_field.rs"]
mod reverse_numeric_field;

#[path = "count_reverse/single_result_contracts.rs"]
mod single_result_contracts;
