//! Structural reversal of a tree, and the direction property it makes checkable.
//!
//! The defect family this codebase keeps rediscovering is one shape: a fact
//! computed for one direction of travel and consumed for the other. `7a07b46`
//! fixed the neighbour side of `try_make_atomic`; the body side survived it and
//! was found only because an audit went looking, and the body-side fix then
//! pinned *its* reported inputs the same way. Each fix pins the input, not the
//! property, so the next sibling survives too.
//!
//! The property itself is cheap and needs no second engine:
//!
//! ```text
//! atomicity(mirror(t), backward) == mirror(atomicity(t, forward))
//! ```
//!
//! The comparison is drawn after the bottom-up reductions rather than around the
//! whole of `reduce`, because those take no direction and are not required to
//! commute with a reversal: `a|aa` factors its common *prefix* into `a` followed
//! by an optional `a`, and the mirror of that is not what factoring the mirrored
//! tree produces. Both are correct, they are simply not reflections of each
//! other, and folding them in would bury every real finding under that noise.
//! `reduce_directional` is the seam, and it is the whole of the code that reads
//! the flag.
//!
//! Reducing a reversed tree for a right-to-left matcher must give the reverse of
//! what reducing the original gives a left-to-right one, because the two describe
//! the same walk over the same nodes. Every direction-conditional line in
//! `reduce` is on that path, so one that reads the wrong neighbour breaks it on
//! any shape that reaches it -- rather than only on a shape someone thought to
//! write down.

use crate::ast::{AnchorKind, BoundaryKind, Node};
use crate::dir::Dir;

use super::budget::Budget;
use super::driver::{reduce_directional, reduce_node};

/// Reverse a tree: the pattern read right to left.
///
/// Sequences reverse, `Multi` runs reverse, lookarounds swap ahead for behind,
/// and the anchors that name an end of the input swap ends. Everything else is
/// either a single position (a class, a boundary) or an ordering that is not
/// about direction at all -- alternation branches are in *preference* order,
/// which a mirrored matcher still tries in the same sequence.
///
/// This is an involution on the nodes it fully reverses; see
/// [`tests::mirror_is_an_involution`](super::tests::mirror::mirror_is_an_involution)
/// for the ones it is not, and why.
pub(crate) fn mirror(node: &Node) -> Node {
    match node {
        Node::Multi(s) => Node::Multi(s.chars().rev().collect()),
        Node::Concatenate(children) => {
            Node::Concatenate(children.iter().rev().map(mirror).collect())
        }
        // Branch order is preference, not position.
        Node::Alternate(branches) => Node::Alternate(branches.iter().map(mirror).collect()),
        Node::Loop {
            child,
            min,
            max,
            kind,
        } => Node::Loop {
            child: Box::new(mirror(child)),
            min: *min,
            max: *max,
            kind: *kind,
        },
        Node::Capture {
            number,
            name,
            child,
        } => Node::Capture {
            number: *number,
            name: name.clone(),
            child: Box::new(mirror(child)),
        },
        Node::Atomic(child) => Node::Atomic(Box::new(mirror(child))),
        Node::Lookaround {
            negative,
            behind,
            child,
        } => Node::Lookaround {
            negative: *negative,
            behind: !*behind,
            child: Box::new(mirror(child)),
        },
        Node::BackreferenceConditional { index, yes, no } => Node::BackreferenceConditional {
            index: *index,
            yes: Box::new(mirror(yes)),
            no: Box::new(mirror(no)),
        },
        Node::ExpressionConditional { cond, yes, no } => Node::ExpressionConditional {
            cond: Box::new(mirror(cond)),
            yes: Box::new(mirror(yes)),
            no: Box::new(mirror(no)),
        },
        Node::Anchor(kind) => Node::Anchor(mirror_anchor(*kind)),
        Node::Boundary(kind) => Node::Boundary(mirror_boundary(*kind)),
        // Leaves that occupy one position, so reversing the walk does not move
        // them relative to anything: single-character units and the loops over
        // them, symmetric boundaries, backreferences, `Empty` and `Nothing`.
        other => other.clone(),
    }
}

fn mirror_boundary(kind: BoundaryKind) -> BoundaryKind {
    match kind {
        BoundaryKind::WordStart => BoundaryKind::WordEnd,
        BoundaryKind::WordEnd => BoundaryKind::WordStart,
        BoundaryKind::AsciiWordStart => BoundaryKind::AsciiWordEnd,
        BoundaryKind::AsciiWordEnd => BoundaryKind::AsciiWordStart,
        other => other,
    }
}

/// Swap the anchors that name one end of the input or of a line.
///
/// Only the plain pairs swap. The `BolAny`/`EolAny` forms carry a dialect's
/// terminator set and differ in their payloads -- a line start also records
/// whether the end of input counts as one, and a line end has no such field --
/// so mapping between them would lose information and not be reversible. `\G`
/// is the end of the *previous match*, which is
/// behind the cursor in either direction and so has no mirror; `\Z` is "end of
/// input, or before a final newline", whose asymmetry is the newline rather than
/// the direction, and there is no start-of-input counterpart to map it to. Both
/// stay put, which is sound for this property because `reduce` treats every
/// anchor as a zero-width leaf: it is their *position* in a sequence that its
/// direction-sensitive passes read, and reversing the sequence has already moved
/// them.
fn mirror_anchor(kind: AnchorKind) -> AnchorKind {
    match kind {
        AnchorKind::Bol => AnchorKind::Eol,
        AnchorKind::Eol => AnchorKind::Bol,
        AnchorKind::BolCrlf => AnchorKind::EolCrlf,
        AnchorKind::EolCrlf => AnchorKind::BolCrlf,
        AnchorKind::Beginning => AnchorKind::End,
        AnchorKind::End => AnchorKind::Beginning,
        other => other,
    }
}

/// Check the property on one tree.
///
/// Returns `None` when it holds and a report naming both sides when it does not.
pub(crate) fn direction_property_violation(root: Node) -> Option<String> {
    // Fresh budgets: an exhausted budget stops rewriting wherever it ran out,
    // which is a difference between the two sides that says nothing about
    // direction. Both halves get the same allowance for the same tree.
    let settled = reduce_node(root, &mut Budget::new());
    let forward = reduce_directional(settled.clone(), Dir::Forward, &mut Budget::new());
    let backward = reduce_directional(mirror(&settled), Dir::Backward, &mut Budget::new());
    let want = mirror(&forward);
    if backward == want {
        return None;
    }
    Some(format!(
        "the atomicity passes disagree across directions
           shared reduction:            {settled:?}
           atomicity(mirror(t), back):  {backward:?}
           mirror(atomicity(t, fwd)):   {want:?}"
    ))
}
