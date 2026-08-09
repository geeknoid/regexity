//! Count delimited contracts.

#![allow(missing_docs, reason = "integration test wiring")]

#[path = "count_delimited/delimited_field.rs"]
mod delimited_field;

#[path = "count_delimited/delimited_word_list.rs"]
mod delimited_word_list;

#[path = "count_delimited/delimiter_line.rs"]
mod delimiter_line;

#[path = "count_delimited/deterministic_delimited.rs"]
mod deterministic_delimited;

#[path = "count_delimited/escaped_delimited_class.rs"]
mod escaped_delimited_class;

#[path = "count_delimited/inner_assignment.rs"]
mod inner_assignment;

#[path = "count_delimited/markup.rs"]
mod markup;

#[path = "count_delimited/multi_delimited.rs"]
mod multi_delimited;

#[path = "count_delimited/paired_block_delimiter.rs"]
mod paired_block_delimiter;

#[path = "count_delimited/placeholder.rs"]
mod placeholder;

#[path = "count_delimited/required_class_delimited.rs"]
mod required_class_delimited;

#[path = "count_delimited/required_inner_field.rs"]
mod required_inner_field;

#[path = "count_delimited/residual_delimiter.rs"]
mod residual_delimiter;

#[path = "count_delimited/token_alternation.rs"]
mod token_alternation;

#[path = "count_delimited/whitespace_delimited_suffix.rs"]
mod whitespace_delimited_suffix;
