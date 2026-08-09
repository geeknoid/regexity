//! Small queries and conversions over a [`Node`] that several passes share.
//!
//! Every helper here is direction-agnostic, and that is a claim about them, not
//! an accident of how they happen to be written. Elsewhere in `reduce` a helper
//! that does not name a direction is a hazard -- it is exactly the shape that let
//! the body side of `try_make_atomic` stay forward-only for two years after the
//! successor side was fixed. So these four owe an argument for why they are
//! exempt rather than merely unconverted.
//!
//! The argument is that each answers a question about a node's *contents*, not
//! about the order its parts execute in. Which end of a `Concatenate` runs first
//! cannot change how many characters it must consume, whether it is zero-width,
//! or which single unit it is equivalent to. The observable form of that is
//! symmetry under [`mirror`](super::mirror::mirror): reversing the tree must
//! leave every answer here unchanged.
//!
//! [`tests::node_facts`](super::tests::node_facts) states that as a property and
//! checks it over the direction-sensitive shapes, so a future edit that made one
//! of these read tree order would fail rather than be caught by review. Adding a
//! helper here means accepting the property; a helper that cannot satisfy it
//! belongs in a module whose signatures carry a [`Dir`](crate::dir::Dir).

use crate::ast::{Node, SingleUnit};

use super::driver::reduce_set;

pub(super) fn is_zero_width(node: &Node) -> bool {
    matches!(node, Node::Anchor(_) | Node::Boundary(_))
}

/// Conservative minimum number of characters this node can match, saturating at `u32::MAX`.
pub(crate) fn min_length(node: &Node) -> u32 {
    match node {
        Node::One(_) | Node::Notone(_) | Node::Set(_) => 1,
        Node::Multi(s) => u32::try_from(s.chars().count()).unwrap_or(u32::MAX),
        Node::SingleLoop { min, .. } => *min,
        Node::Loop { child, min, .. } => min.saturating_mul(min_length(child)),
        Node::Concatenate(v) => v.iter().map(min_length).fold(0, u32::saturating_add),
        Node::Alternate(v) => v.iter().map(min_length).min().unwrap_or(0),
        Node::Capture { child, .. } | Node::Atomic(child) => min_length(child),
        Node::BackreferenceConditional { yes, no, .. } => min_length(yes).min(min_length(no)),
        Node::ExpressionConditional { yes, no, .. } => min_length(yes).min(min_length(no)),
        // Zero-width / empty / backref / lookaround.
        _ => 0,
    }
}

pub(super) fn node_as_unit(node: &Node) -> Option<SingleUnit> {
    match node {
        Node::One(c) => Some(SingleUnit::One(*c)),
        Node::Notone(c) => Some(SingleUnit::Notone(*c)),
        Node::Set(cc) => Some(SingleUnit::Set(cc.clone())),
        _ => None,
    }
}

pub(super) fn unit_to_node(unit: SingleUnit) -> Node {
    match unit {
        SingleUnit::One(c) => Node::One(c),
        SingleUnit::Notone(c) => Node::Notone(c),
        SingleUnit::Set(cc) => reduce_set(cc),
    }
}
