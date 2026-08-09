//! Reductions over a sequence of adjacent nodes.

use crate::ast::{AnchorKind, INFINITE, LoopKind, Node};

use super::budget::Budget;
use super::driver::reduce_node;
use super::node_facts::{min_length, node_as_unit};

/// Reduce a concatenation: flatten nesting and coalesce adjacent strings/loops.
pub(super) fn reduce_concatenation(children: Vec<Node>, budget: &mut Budget) -> Node {
    // Reduce and flatten child concatenations.
    let mut flat: Vec<Node> = Vec::with_capacity(children.len());
    for child in children {
        match reduce_node(child, budget) {
            Node::Concatenate(inner) => flat.extend(inner),
            Node::Empty => {}
            // A `Nothing` child makes the whole concatenation fail.
            Node::Nothing => return Node::Nothing,
            other => flat.push(other),
        }
    }

    // In either execution direction, consumption cannot precede the absolute
    // beginning or follow the absolute end. Nullable neighbors remain valid.
    if budget.allow_anchor_contradictions
        && flat.windows(2).any(|pair| {
            (matches!(pair[1], Node::Anchor(AnchorKind::Beginning)) && min_length(&pair[0]) > 0)
                || (matches!(pair[0], Node::Anchor(AnchorKind::End)) && min_length(&pair[1]) > 0)
        })
    {
        return Node::Nothing;
    }

    // Coalesce adjacent loops over the same unit.
    coalesce_adjacent_loops(&mut flat);
    // Coalesce adjacent One/Multi runs into Multi.
    coalesce_adjacent_strings(&mut flat);
    // Collapse duplicate adjacent anchors.
    flat.dedup_by(|a, b| {
        matches!((&*a, &*b), (Node::Anchor(x), Node::Anchor(y)) if x == y)
            || matches!((&*a, &*b), (Node::Boundary(x), Node::Boundary(y)) if x == y)
    });

    Node::concat(flat)
}

/// Merge runs of `One`/`Multi` into a single `Multi`.
fn coalesce_adjacent_strings(nodes: &mut Vec<Node>) {
    let mut out: Vec<Node> = Vec::with_capacity(nodes.len());
    for node in nodes.drain(..) {
        let text: Option<String> = match &node {
            Node::One(c) => Some(c.to_string()),
            Node::Multi(s) => Some(s.clone()),
            _ => None,
        };
        match text {
            Some(t) => {
                if let Some(Node::Multi(prev)) = out.last_mut() {
                    prev.push_str(&t);
                } else if let Some(Node::One(prev)) = out.last().cloned() {
                    out.pop();
                    let mut s = String::new();
                    s.push(prev);
                    s.push_str(&t);
                    out.push(Node::Multi(s));
                } else {
                    out.push(node);
                }
            }
            None => out.push(node),
        }
    }
    // Normalize any 1-char Multi back to One.
    for n in &mut out {
        if let Node::Multi(s) = n
            && s.chars().count() == 1
        {
            *n = Node::One(s.chars().next().unwrap());
        }
    }
    *nodes = out;
}

/// Merge adjacent loops over identical units, and fold a single unit into an
/// adjacent loop over the same unit.
fn coalesce_adjacent_loops(nodes: &mut Vec<Node>) {
    let mut out: Vec<Node> = Vec::with_capacity(nodes.len());
    for node in nodes.drain(..) {
        if let Some(last) = out.last_mut()
            && try_merge_loop_pair(last, &node)
        {
            continue;
        }
        out.push(node);
    }
    *nodes = out;
}

/// Attempt to merge `node` into `last` (modifying `last`). Returns true on success.
pub(super) fn try_merge_loop_pair(last: &mut Node, node: &Node) -> bool {
    // Two greedy loops over the same unit: combine counts.
    if let (
        Node::SingleLoop {
            unit: u1,
            min: m1,
            max: n1,
            kind: LoopKind::Greedy,
        },
        Node::SingleLoop {
            unit: u2,
            min: m2,
            max: n2,
            kind: LoopKind::Greedy,
        },
    ) = (&mut *last, node)
        && u1 == u2
        && let Some((min, max)) = combine_counts(*m1, *n1, *m2, *n2)
    {
        *m1 = min;
        *n1 = max;
        return true;
    }
    // Greedy loop + matching single unit.
    if let Node::SingleLoop {
        unit,
        min,
        max,
        kind: LoopKind::Greedy,
    } = last
        && let Some(other) = node_as_unit(node)
        && *unit == other
        && let Some((nmin, nmax)) = combine_counts(*min, *max, 1, 1)
    {
        *min = nmin;
        *max = nmax;
        return true;
    }
    false
}

/// Add loop count ranges, rejecting overflow and invalid infinity.
pub(super) fn combine_counts(m1: u32, n1: u32, m2: u32, n2: u32) -> Option<(u32, u32)> {
    let min = m1.checked_add(m2)?;
    if min == INFINITE {
        return None;
    }
    let max = if n1 == INFINITE || n2 == INFINITE {
        INFINITE
    } else {
        let s = n1.checked_add(n2)?;
        if s == INFINITE {
            return None;
        }
        s
    };
    Some((min, max))
}
