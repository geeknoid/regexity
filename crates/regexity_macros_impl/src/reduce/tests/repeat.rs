//! Reduction unit tests for the `repeat` pass.

use crate::ast::{INFINITE, LoopKind, Node, SingleUnit};
use crate::reduce::repeat::*;

#[test]
fn mul_counts_multiply_overflow_infinity() {
    assert_eq!(mul_counts(2, 3, 4, 5), Some((8, 15)));
    assert_eq!(mul_counts(2, INFINITE, 3, 4), Some((6, INFINITE)));
    assert_eq!(mul_counts(2, 3, 4, INFINITE), Some((8, INFINITE)));
    // min overflow.
    assert_eq!(mul_counts(INFINITE, 1, 2, 2), None);
}

/// `X{1}+` is `(?>X)`, so the degenerate-count unwrap has to keep the barrier —
/// the count is not what a possessive `{1}` is about.
#[test]
fn a_possessive_single_repeat_reduces_to_an_atomic_group() {
    use crate::reduce::budget::Budget;
    use crate::reduce::repeat::reduce_loop;

    // Branches of differing length, so the alternation is not folded to a set:
    // it is exactly the shape a possessive `{1}` must forbid backtracking into.
    let body = || {
        Node::Alternate(vec![
            Node::One('a'),
            Node::Concatenate(vec![Node::One('a'), Node::One('b')]),
        ])
    };

    // The searching form is the reference: whatever the body reduces to, the
    // possessive form must be that same thing behind a barrier.
    let unwrapped = reduce_loop(body(), 1, 1, LoopKind::Greedy, &mut Budget::new());
    assert!(!matches!(unwrapped, Node::Atomic(_)));
    assert_eq!(
        reduce_loop(body(), 1, 1, LoopKind::Atomic, &mut Budget::new()),
        Node::Atomic(Box::new(unwrapped.clone()))
    );
    // The other searching kind unwraps too.
    assert_eq!(
        reduce_loop(body(), 1, 1, LoopKind::Lazy, &mut Budget::new()),
        unwrapped
    );
    // A body that cannot be backtracked into needs no wrapper even possessively.
    assert_eq!(
        reduce_loop(Node::One('a'), 1, 1, LoopKind::Atomic, &mut Budget::new()),
        Node::One('a')
    );
}

/// `too_lumpy` asks whether the merge preserves the language, which is the whole
/// question for a searching quantifier. A possessive one does not search, so it
/// needs the second gate: an inner range that offers a choice is allocated
/// greedily per outer iteration and cannot be rebalanced, which the merged single
/// commitment can do.
#[test]
fn a_possessive_merge_is_withheld_when_the_inner_range_offers_a_choice() {
    use LoopKind::{Atomic, Greedy, Lazy};

    // The defect: contiguous totals (`too_lumpy` says yes) but a different
    // possessive allocation. `(?:(?:ab){2,3}+){2}+` must not become `(?:ab){4,6}+`.
    assert!(!too_lumpy(2, 2, 2, 3));
    assert!(!atomic_merge_preserves_commitment(Atomic, 2, 2, 3));
    assert!(!atomic_merge_preserves_commitment(Atomic, 2, 1, 2));
    // An unbounded inner range is the same problem: the first iteration takes
    // everything and starves the rest.
    assert!(!atomic_merge_preserves_commitment(Atomic, 2, 2, INFINITE));

    // A fixed inner count offers no allocation to get wrong, so the merge stands.
    assert!(atomic_merge_preserves_commitment(Atomic, 2, 3, 3));
    // An outer that runs at most once has nothing to rebalance across.
    assert!(atomic_merge_preserves_commitment(Atomic, 1, 2, 3));

    // The controls: searching quantifiers are governed by the language argument
    // alone, so this gate must never withhold their merge.
    assert!(atomic_merge_preserves_commitment(Greedy, 2, 2, 3));
    assert!(atomic_merge_preserves_commitment(Lazy, 2, 2, 3));
    assert!(atomic_merge_preserves_commitment(Greedy, 2, 2, INFINITE));
}

#[test]
fn too_lumpy_rejects_non_contiguous_totals() {
    // The counterexample: `(?:X{2}){1,2}` reaches 2 or 4 repeats, never 3, so
    // merging to `X{2,4}` would add strings to the language.
    assert!(too_lumpy(1, 2, 2, 2));
    // Contiguous, so the merge is sound: [1,2] then [2,4] overlap.
    assert!(!too_lumpy(1, 2, 1, 2));
    // The intervals abut exactly — `k*d + 1 == (k+1)*c` is the boundary case and
    // must be accepted: [2,3] then [4,6] leaves no gap.
    assert!(!too_lumpy(1, 2, 2, 3));
    // One repeat count means one interval, which cannot be discontiguous.
    assert!(!too_lumpy(2, 2, 3, 5));
    // An unbounded inner max runs to infinity and always overlaps its successor.
    assert!(!too_lumpy(1, 2, 5, INFINITE));
    // A nullable inner min starts every interval at 0, so nothing can gap.
    assert!(!too_lumpy(1, 2, 0, 1));
    // `{0,n}` outer: the gap between k=0's [0,0] and k=1's [2,2] is real.
    assert!(too_lumpy(0, 2, 2, 2));
    // Large bounded counts must not overflow the widened arithmetic.
    assert!(!too_lumpy(
        u32::MAX - 1,
        u32::MAX - 1,
        u32::MAX - 1,
        u32::MAX - 1
    ));
}

#[test]
fn reduce_single_loop_collapses() {
    // Every kind, because all three arms are kind-carrying and the possessive
    // one is the interesting case: unlike the general `reduce_loop`, a barrier
    // here is redundant -- one match of a single unit offers no alternative to
    // backtrack into -- so `{1,1}` must collapse to the bare unit at `Atomic`
    // too, and not to an atomic group.
    for kind in ALL_KINDS {
        // {1,1} -> bare unit.
        assert_eq!(
            reduce_single_loop(SingleUnit::One('a'), 1, 1, kind),
            Node::One('a'),
            "at {kind:?}"
        );
        // {0,0} -> Empty.
        assert_eq!(
            reduce_single_loop(SingleUnit::One('a'), 0, 0, kind),
            Node::Empty,
            "at {kind:?}"
        );
        // Otherwise a SingleLoop, carrying the kind through.
        assert_eq!(
            reduce_single_loop(SingleUnit::One('a'), 1, 3, kind),
            Node::SingleLoop {
                unit: SingleUnit::One('a'),
                min: 1,
                max: 3,
                kind,
            },
            "at {kind:?}"
        );
    }
}

/// Every `LoopKind`, at every arm of `reduce_loop`.
///
/// `reduce_loop` is kind-carrying in four places -- the `{1,1}` collapse, the
/// zero-width shortcut, the single-unit specialisation and the nested merge --
/// and the suite used to reach three of them at `Greedy` only. That gap has
/// already cost two defects, both possessive: the `{1,1}` arm discarded the
/// barrier, and the nested merge treated `Atomic` as just another kind.
/// Possessive quantifiers lower onto `LoopKind::Atomic` (there is no separate
/// `Possessive` variant), so a `Greedy`-only suite cannot see either. Each was
/// fixed with its own targeted test above; this sweeps the rest rather than
/// waiting for the next one.
const ALL_KINDS: [LoopKind; 3] = [LoopKind::Greedy, LoopKind::Lazy, LoopKind::Atomic];

/// A new `LoopKind` must not pass this file vacuously by simply not being in
/// [`ALL_KINDS`]. The `match` is exhaustive, so adding a variant fails to
/// compile here and the author has to decide what the new kind does at each arm.
#[test]
fn the_kind_sweep_covers_every_variant() {
    for kind in ALL_KINDS {
        match kind {
            LoopKind::Greedy | LoopKind::Lazy | LoopKind::Atomic => {}
        }
    }
    assert_eq!(
        ALL_KINDS.len(),
        3,
        "a variant was added without a case here"
    );
}

#[test]
fn a_single_iteration_loop_collapses_at_every_kind() {
    use crate::reduce::budget::Budget;

    // A body that *can* be backtracked into, so the possessive barrier is
    // observable: branches of differing length do not fold to a set.
    let body = || {
        Node::Alternate(vec![
            Node::One('a'),
            Node::Concatenate(vec![Node::One('a'), Node::One('b')]),
        ])
    };
    for kind in ALL_KINDS {
        let got = reduce_loop(body(), 1, 1, kind, &mut Budget::new());
        let want = if kind == LoopKind::Atomic {
            // `X{1}+` is `(?>X)`: the count is not what a possessive `{1}` is
            // about, and unwrapping to the bare child would make it
            // backtrackable again.
            Node::Atomic(Box::new(reduce_loop(
                body(),
                1,
                1,
                LoopKind::Greedy,
                &mut Budget::new(),
            )))
        } else {
            // A searching quantifier that runs exactly once *is* its child.
            reduce_loop(body(), 1, 1, LoopKind::Greedy, &mut Budget::new())
        };
        assert_eq!(got, want, "at {kind:?}");
    }
}

#[test]
fn a_loop_around_nothing_that_consumes_reduces_at_every_kind() {
    use crate::ast::BoundaryKind;
    use crate::reduce::budget::Budget;

    for kind in ALL_KINDS {
        assert_eq!(
            reduce_loop(Node::Empty, 2, 3, kind, &mut Budget::new()),
            Node::Empty,
            "a loop around `Empty` is `Empty` at {kind:?}"
        );
        assert_eq!(
            reduce_loop(
                Node::Boundary(BoundaryKind::Boundary),
                0,
                3,
                kind,
                &mut Budget::new()
            ),
            Node::Empty,
            "an optional loop around a zero-width assertion is `Empty` at {kind:?}"
        );
        assert_eq!(
            reduce_loop(
                Node::Boundary(BoundaryKind::Boundary),
                2,
                3,
                kind,
                &mut Budget::new()
            ),
            Node::Boundary(BoundaryKind::Boundary),
            "a required loop around a zero-width assertion is the assertion at {kind:?}"
        );
    }
}

#[test]
fn the_single_unit_specialisation_carries_the_kind_through() {
    use crate::reduce::budget::Budget;

    for kind in ALL_KINDS {
        assert_eq!(
            reduce_loop(Node::One('a'), 2, 5, kind, &mut Budget::new()),
            Node::SingleLoop {
                unit: SingleUnit::One('a'),
                min: 2,
                max: 5,
                kind,
            },
            "at {kind:?}"
        );
    }
}

#[test]
fn the_general_loop_fallback_carries_the_kind_through() {
    use crate::reduce::budget::Budget;

    // Two characters, so it is not a single unit, and no inner loop to merge
    // with: the fallback at the end of `reduce_loop`.
    for kind in ALL_KINDS {
        assert_eq!(
            reduce_loop(Node::Multi("ab".into()), 2, 5, kind, &mut Budget::new()),
            Node::Loop {
                child: Box::new(Node::Multi("ab".into())),
                min: 2,
                max: 5,
                kind,
            },
            "at {kind:?}"
        );
    }
}

#[test]
fn the_nested_merge_applies_at_every_kind_and_never_across_kinds() {
    use crate::reduce::budget::Budget;

    // A multi-character body, so the pair stays `Loop` and the merge is the
    // observable effect rather than the single-unit specialisation.
    let inner = |kind| Node::Loop {
        child: Box::new(Node::Multi("ab".into())),
        min: 2,
        max: 2,
        kind,
    };
    for kind in ALL_KINDS {
        // A fixed inner count offers no allocation to get wrong, so the merge
        // stands at every kind including the possessive one.
        assert_eq!(
            reduce_loop(inner(kind), 3, 3, kind, &mut Budget::new()),
            Node::Loop {
                child: Box::new(Node::Multi("ab".into())),
                min: 6,
                max: 6,
                kind,
            },
            "a same-kind nested loop with a fixed inner count merges at {kind:?}"
        );

        // Different kinds mean different backtracking behaviour, so the counts
        // may not be multiplied however contiguous the totals are.
        for other in ALL_KINDS {
            if other == kind {
                continue;
            }

            assert_eq!(
                reduce_loop(inner(other), 3, 3, kind, &mut Budget::new()),
                Node::Loop {
                    child: Box::new(inner(other)),
                    min: 3,
                    max: 3,
                    kind,
                },
                "an inner {other:?} loop must not merge into an outer {kind:?} one"
            );
        }
    }

    // The possessive-only gate, at the arm rather than through the predicate:
    // an inner range that offers a choice is allocated greedily per outer
    // iteration and cannot be rebalanced, so `(?:(?:ab){2,3}+){2}+` must not
    // become `(?:ab){4,6}+` -- while the searching kinds, governed by the
    // language argument alone, do merge.
    let ranged = |kind| Node::Loop {
        child: Box::new(Node::Multi("ab".into())),
        min: 2,
        max: 3,
        kind,
    };
    assert_eq!(
        reduce_loop(
            ranged(LoopKind::Atomic),
            2,
            2,
            LoopKind::Atomic,
            &mut Budget::new()
        ),
        Node::Loop {
            child: Box::new(ranged(LoopKind::Atomic)),
            min: 2,
            max: 2,
            kind: LoopKind::Atomic,
        },
        "a possessive merge is withheld when the inner range offers a choice"
    );
    for kind in [LoopKind::Greedy, LoopKind::Lazy] {
        assert_eq!(
            reduce_loop(ranged(kind), 2, 2, kind, &mut Budget::new()),
            Node::Loop {
                child: Box::new(Node::Multi("ab".into())),
                min: 4,
                max: 6,
                kind,
            },
            "a searching merge is governed by the language argument alone, at {kind:?}"
        );
    }
}
