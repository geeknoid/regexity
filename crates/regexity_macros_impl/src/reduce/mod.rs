//! Node-tree reductions / optimizations.
//!
//! Bottom-up regex AST reductions and auto-atomicity passes that simplify nodes
//! and remove avoidable backtracking.

mod alternate;
mod atomicity;
mod budget;
mod concatenate;
mod disjoint;
mod driver;
pub(crate) mod mirror;
mod node_facts;
mod repeat;

#[cfg(test)]
mod coverage;
#[cfg(test)]
mod tests;

pub(crate) use atomicity::{atomicity_valid, contains_backref, contains_capture};
pub(crate) use disjoint::{
    FirstSet, adjacent_required_set, adjacent_required_set_nodes, classes_disjoint,
    node_chars_within, unit_to_class,
};
pub(crate) use driver::reduce;
pub(crate) use mirror::direction_property_violation;
/// Exposed outside `reduce` only so tests elsewhere can use mirroring to check
/// that a helper really is (or is not) direction-sensitive.
#[cfg(test)]
pub(crate) use mirror::mirror;
pub(crate) use node_facts::min_length;

#[cfg(test)]
pub(crate) use coverage::coverage_probe_helpers;

// The gate that keeps the compile-time `\p{...}` approximation out of
// disjointness; asserted by `char_class::tests::runtime_agreement`.
#[cfg(test)]
pub(crate) use disjoint::builtin_membership_exact_for;
