//! Count literals contracts.

#![allow(missing_docs, reason = "integration test wiring")]

#[path = "count_literals/boundary_literal.rs"]
mod boundary_literal;

#[path = "count_literals/captured_literal_set.rs"]
mod captured_literal_set;

#[path = "count_literals/compact_literal_alternation.rs"]
mod compact_literal_alternation;

#[path = "count_literals/finite_literal_small_set.rs"]
mod finite_literal_small_set;

#[path = "count_literals/heterogeneous_literal_alternation.rs"]
mod heterogeneous_literal_alternation;

#[path = "count_literals/literal_class_edge.rs"]
mod literal_class_edge;

#[path = "count_literals/multi_prefix.rs"]
mod multi_prefix;

#[path = "count_literals/shared_primitives.rs"]
mod shared_primitives;

#[path = "count_literals/simple_literal.rs"]
mod simple_literal;

#[path = "count_literals/single_byte_literal.rs"]
mod single_byte_literal;
