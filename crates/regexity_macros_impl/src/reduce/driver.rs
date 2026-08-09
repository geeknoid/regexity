//! The traversal that drives every other pass.

use crate::ast::{LoopKind, Node, set_node};
use crate::char_class::CharClass;
use crate::dir::Dir;

use super::alternate::reduce_alternation;
use super::atomicity::{contains_backref, eliminate_ending_backtracking, make_loops_atomic};
use super::budget::Budget;
use super::concatenate::reduce_concatenation;
use super::repeat::{reduce_loop, reduce_single_loop};

/// Fully reduce a parsed tree: bottom-up reductions, then the two atomicity passes.
///
/// `dir` is the direction the emitted matcher walks the haystack. Both atomicity
/// passes reason about which node runs *after* a loop, and for a right-to-left matcher
/// that is the node to the loop's left, so the direction has to reach them.
///
/// Runs under a work budget; see [`MAX_REDUCE_WORK`] for what happens when a
/// pattern exhausts it.
pub(crate) fn reduce(root: Node, dir: Dir) -> Node {
    reduce_with_budget(root, dir, &mut Budget::new())
}

pub(super) fn reduce_with_budget(root: Node, dir: Dir, budget: &mut Budget) -> Node {
    let reduced = reduce_node(root, budget);
    reduce_directional(reduced, dir, budget)
}

/// The half of [`reduce`] that reads `dir`.
///
/// Split out because it is exactly the code the direction property in
/// [`mirror`](super::mirror) checks: everything before it takes no direction at
/// all, and everything after it is emission. Keeping the seam a named function
/// rather than a comment is what lets the property test drive the two atomicity
/// passes on a tree the shared reductions have already settled.
pub(super) fn reduce_directional(reduced: Node, dir: Dir, budget: &mut Budget) -> Node {
    // Turn greedy loops atomic when backtracking cannot help.
    let reduced = eliminate_ending_backtracking(reduced, dir, budget);
    make_loops_atomic(&reduced, dir, budget)
}

/// Recursively reduce the AST bottom-up.
pub(super) fn reduce_node(node: Node, budget: &mut Budget) -> Node {
    if !budget.enter() {
        return node;
    }
    // Charged per node visited. `reduce_alternation` re-enters this function on
    // the tree it just rewrote, so the traversal is not bounded by the input
    // size alone and this is the charge that closes that loop.
    if !budget.spend(1) {
        budget.leave();
        return node;
    }
    if budget.depth == 1 {
        // Subroutines can call captures in otherwise unreachable branches.
        // The existing conservative query includes those calls and conditionals.
        budget.allow_anchor_contradictions = !contains_backref(&node);
    }
    let reduced = match node {
        Node::Concatenate(children) => reduce_concatenation(children, budget),
        Node::Alternate(branches) => reduce_alternation(branches, budget),
        Node::Loop {
            child,
            min,
            max,
            kind,
        } => reduce_loop(*child, min, max, kind, budget),
        Node::SingleLoop {
            unit,
            min,
            max,
            kind,
        } => reduce_single_loop(unit, min, max, kind),
        Node::Set(cc) => reduce_set(cc),
        Node::Capture {
            number,
            name,
            child,
        } => Node::Capture {
            number,
            name,
            child: Box::new(reduce_node(*child, budget)),
        },
        Node::Atomic(child) => reduce_atomic(reduce_node(*child, budget)),
        Node::Lookaround {
            negative,
            behind,
            child,
        } => Node::Lookaround {
            negative,
            behind,
            child: Box::new(reduce_node(*child, budget)),
        },
        Node::BackreferenceConditional { index, yes, no } => Node::BackreferenceConditional {
            index,
            yes: Box::new(reduce_node(*yes, budget)),
            no: Box::new(reduce_node(*no, budget)),
        },
        Node::ExpressionConditional { cond, yes, no } => Node::ExpressionConditional {
            cond: Box::new(reduce_node(*cond, budget)),
            yes: Box::new(reduce_node(*yes, budget)),
            no: Box::new(reduce_node(*no, budget)),
        },
        other => other,
    };
    budget.leave();
    reduced
}

/// Reduce a character set to One/Notone or Nothing when possible.
///
/// An empty non-negated class matches nothing at all, which is a reduction the
/// parser has no use for; everything else is the shared collapse.
pub(super) fn reduce_set(mut cc: CharClass) -> Node {
    use crate::char_class::ClassItem;

    if !cc.negated && cc.items.is_empty() && !cc.has_ops() {
        return Node::Nothing;
    }
    if !cc.negated
        && !cc.has_ops()
        && cc.items.len() > 1
        && cc
            .items
            .iter()
            .all(|item| matches!(item, ClassItem::Range(lo, hi) if lo <= hi))
    {
        // Parsing and case folding can leave overlapping or adjacent literal ranges.
        cc.items.sort_unstable_by_key(|item| match item {
            ClassItem::Range(lo, hi) => Some((*lo, *hi)),
            ClassItem::Builtin(_) => None,
        });
        cc.items.dedup_by(|item, previous| {
            if let (ClassItem::Range(lo, hi), ClassItem::Range(_, previous_hi)) = (item, previous)
                && u32::from(*lo) <= u32::from(*previous_hi) + 1
            {
                *previous_hi = (*previous_hi).max(*hi);
                true
            } else {
                false
            }
        });
    }
    set_node(cc)
}

/// Remove atomic wrappers around nodes that cannot backtrack.
pub(super) fn reduce_atomic(child: Node) -> Node {
    match child {
        // Atomic around a greedy single-char loop just makes the loop atomic.
        Node::SingleLoop {
            unit,
            min,
            max,
            kind: LoopKind::Greedy,
        } => Node::SingleLoop {
            unit,
            min,
            max,
            kind: LoopKind::Atomic,
        },
        c if c.is_atomic_by_nature() => c,
        c => Node::Atomic(Box::new(c)),
    }
}
