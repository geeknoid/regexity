//! Reductions over a repeated node.

use crate::ast::{INFINITE, LoopKind, Node, SingleUnit};

use super::budget::Budget;
use super::driver::{reduce_node, reduce_set};
use super::node_facts::{is_zero_width, node_as_unit, unit_to_node};

/// Reduce a general loop.
pub(super) fn reduce_loop(
    child: Node,
    min: u32,
    max: u32,
    kind: LoopKind,
    budget: &mut Budget,
) -> Node {
    let child = reduce_node(child, budget);

    // {1,1} around anything is just the child — except possessively, where the
    // count is not the point: `X{1}+` is `(?>X)`, one iteration with no
    // backtracking into it. Unwrapping to the bare child would make it
    // backtrackable again, so the barrier is kept as an atomic group.
    if min == 1 && max == 1 {
        return if kind == LoopKind::Atomic {
            super::driver::reduce_atomic(child)
        } else {
            child
        };
    }
    // Loop around Empty is Empty.
    if matches!(child, Node::Empty) {
        return Node::Empty;
    }
    // Loop around a zero-width assertion.
    if is_zero_width(&child) {
        return if min == 0 { Node::Empty } else { child };
    }
    // Specialize a loop whose body reduced to a single unit.
    if let Some(unit) = node_as_unit(&child) {
        return Node::SingleLoop {
            unit,
            min,
            max,
            kind,
        };
    }
    // Nested Unicode-class repeats otherwise fall back to the general loop
    // engine, which decodes and repartitions the same run for every outer
    // iteration. A contiguous count range is one equivalent character run and
    // retains the specialized decoded-character scanner.
    if let Node::SingleLoop {
        unit: SingleUnit::Set(cc),
        min: inner_min,
        max: inner_max,
        kind: inner_kind,
    } = &child
        && cc.max_char_bytes() > 1
        && *inner_kind == kind
        && !too_lumpy(min, max, *inner_min, *inner_max)
        && atomic_merge_preserves_commitment(kind, max, *inner_min, *inner_max)
        && let Some((merged_min, merged_max)) = mul_counts(min, max, *inner_min, *inner_max)
    {
        return Node::SingleLoop {
            unit: SingleUnit::Set(cc.clone()),
            min: merged_min,
            max: merged_max,
            kind,
        };
    }
    // Contiguous repeat totals alone do not preserve DFS priority for an
    // ambiguous body. A nonempty literal has one fixed, capture-free outcome.
    if let Node::Loop {
        child: inner,
        min: im,
        max: in_,
        kind: ikind,
    } = &child
        && matches!(inner.as_ref(), Node::Multi(text) if !text.is_empty())
        && *ikind == kind
        && !too_lumpy(min, max, *im, *in_)
        && atomic_merge_preserves_commitment(kind, max, *im, *in_)
        && let Some((nm, nn)) = mul_counts(min, max, *im, *in_)
    {
        return Node::Loop {
            child: inner.clone(),
            min: nm,
            max: nn,
            kind,
        };
    }

    Node::Loop {
        child: Box::new(child),
        min,
        max,
        kind,
    }
}

/// Reduce an already-single-char loop.
pub(super) fn reduce_single_loop(unit: SingleUnit, min: u32, max: u32, kind: LoopKind) -> Node {
    // {1,1} collapses to the bare unit, whatever the kind. Unlike the general
    // case in `reduce_loop`, a possessive barrier is redundant here: one match of
    // a single unit offers no alternative to backtrack into.
    if min == 1 && max == 1 {
        return unit_to_node(unit);
    }
    // {0,0} collapses to Empty.
    if max == 0 {
        return Node::Empty;
    }
    // Normalize the unit's inner set.
    let unit = match unit {
        SingleUnit::Set(cc) => match reduce_set(cc) {
            Node::One(c) => SingleUnit::One(c),
            Node::Notone(c) => SingleUnit::Notone(c),
            Node::Set(cc) => SingleUnit::Set(cc),
            // `reduce_set` yields only the three shapes above and `Nothing`;
            // treating anything else as `Nothing` keeps the reduction total.
            _ => return Node::Nothing,
        },
        other => other,
    };
    Node::SingleLoop {
        unit,
        min,
        max,
        kind,
    }
}

/// Reject nested-loop multiplication when the achievable totals are not contiguous.
///
/// Rewriting `(?:X{c,d}){a,b}` to `X{ac,bd}` is sound only when the repeat totals
/// the nested form can actually produce form an unbroken range. Those totals are
/// the union over `k ∈ [a,b]` of `[kc, kd]`, and that union equals `[ac, bd]` only
/// when consecutive intervals touch or overlap:
///
/// ```text
/// k*d + 1 >= (k+1)*c
/// ```
///
/// Checking `k = a` alone suffices: the slack `k(d - c) + 1 - c` is non-decreasing
/// in `k` because `d >= c`, so if the first pair touches, every later pair does.
///
/// When the intervals do not touch the rewrite *adds* strings to the language —
/// `(?:(?:ab){2}){1,2}` admits 2 or 4 repeats, but `(?:ab){2,4}` also admits 3.
pub(super) fn too_lumpy(m: u32, n: u32, im: u32, in_: u32) -> bool {
    // One interval cannot have a gap.
    if m == n {
        return false;
    }
    // An unbounded inner interval runs to infinity, so it overlaps its successor.
    if in_ == INFINITE {
        return false;
    }
    // Widened: `(m + 1) * im` overflows `u32` for large bounded counts.
    let reach = u64::from(m) * u64::from(in_) + 1;
    let next_start = (u64::from(m) + 1) * u64::from(im);
    reach < next_start
}

/// Whether merging a nested loop preserves a possessive quantifier's commitment.
///
/// [`too_lumpy`] settles whether repeat totals have gaps. For a body with one
/// fixed, capture-free outcome, that is enough for `Greedy` and `Lazy`; an
/// ambiguous body additionally requires preserving its nested DFS priority.
/// `Atomic` does not search. `X{c,d}+` takes the most it can at the position it starts from and
/// forbids revision, so a nested possessive loop allocates iterations greedily and
/// locally, per outer iteration, with no way to rebalance across them. The merged
/// form makes one commitment to one total instead, and can therefore succeed where
/// the nested form is starved: `(?:(?:ab){2,3}+){2}+` matches nothing on
/// `"abababab"` — the first iteration takes three `ab` and leaves the second below
/// its minimum — while `(?:ab){4,6}+` takes four and matches.
///
/// The rebalancing only exists when the inner range offers a choice and the outer
/// can run more than once, so those are the two cases withheld.
pub(super) fn atomic_merge_preserves_commitment(
    kind: LoopKind,
    max: u32,
    im: u32,
    in_: u32,
) -> bool {
    kind != LoopKind::Atomic || im == in_ || max == 1
}

pub(super) fn mul_counts(m1: u32, n1: u32, m2: u32, n2: u32) -> Option<(u32, u32)> {
    let min = m1.checked_mul(m2)?;
    if min == INFINITE {
        return None;
    }
    let max = if n1 == INFINITE || n2 == INFINITE {
        INFINITE
    } else {
        n1.checked_mul(n2)?
    };
    Some((min, max))
}
