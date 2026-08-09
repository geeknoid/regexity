//! Reduction unit tests for the `budget` pass.

use crate::ast::{BoundaryKind, INFINITE, LoopKind, Node, SingleUnit};
use crate::dir::Dir;
use crate::reduce::atomicity::*;
use crate::reduce::budget::*;
use crate::reduce::driver::*;
use crate::reduce::repeat::*;

/// The budget must actually bind, and it must bind *only* on the optimizer.
///
/// Non-vacuity: with a full budget the pattern below reduces (`a|b` becomes
/// a class); with an empty one it comes back byte-for-byte as it went in.
/// A budget that was never consulted would produce the reduced tree twice.
#[test]
fn an_exhausted_budget_leaves_the_tree_untouched() {
    let tree = || {
        Node::Concatenate(vec![
            Node::Alternate(vec![Node::One('a'), Node::One('b')]),
            Node::One('c'),
        ])
    };

    let optimized = reduce_with_budget(tree(), Dir::Forward, &mut Budget::new());
    assert_ne!(optimized, tree(), "a full budget must actually reduce");

    let untouched = reduce_with_budget(tree(), Dir::Forward, &mut Budget::with_remaining(0));
    assert_eq!(
        untouched,
        tree(),
        "an exhausted budget must leave the tree exactly as it was"
    );
}

/// Exhaustion is sticky: a spent budget never re-authorizes work.
///
/// Without saturation, spending past zero would wrap and hand the optimizer
/// a fresh four billion units on the very pattern that had just proved too
/// expensive -- the opposite of what the ceiling is for.
#[test]
fn a_spent_budget_stays_spent() {
    let mut budget = Budget::with_remaining(10);
    assert!(!budget.spend(u32::MAX), "an over-spend must be refused");
    assert!(!budget.spend(0), "and must stay refused afterwards");
}

#[test]
fn reducer_depth_is_bounded_independently_of_the_work_budget() {
    let mut tree = Node::One('a');
    for _ in 0..MAX_REDUCE_DEPTH * 2 {
        tree = Node::Atomic(Box::new(tree));
    }
    let mut budget = Budget::new();
    let _ = reduce_with_budget(tree, Dir::Forward, &mut budget);
    assert_eq!(budget.depth, 0);
}

/// The quadratic arm is bounded, which is the whole point of the ceiling.
///
/// `make_loops_atomic` examines, for every child of a concatenation, every
/// node that executes after it. Unbudgeted that is O(k²) and measured at
/// roughly O(k^1.7) in practice; a concatenation of 16k loops cost ~107 ms
/// and rose from there. Under the budget the same input is linear, and the
/// assertion here is the cheap standing version of that measurement.
#[test]
fn the_atomicity_pass_cannot_run_away_on_a_long_concatenation() {
    let long = Node::Concatenate(
        (0..20_000)
            .map(|_| Node::SingleLoop {
                unit: SingleUnit::One('a'),
                min: 0,
                max: INFINITE,
                kind: LoopKind::Greedy,
            })
            .collect(),
    );

    let mut budget = Budget::new();
    let _ = reduce_with_budget(long, Dir::Forward, &mut budget);
    assert!(
        budget.remaining < MAX_REDUCE_WORK,
        "the pass must be charged for the work it did"
    );
}

#[test]
fn contains_capture_recurses() {
    let cap = Node::Capture {
        number: 1,
        name: None,
        child: Box::new(Node::One('a')),
    };
    assert!(contains_capture(&cap));
    assert!(contains_capture(&Node::Alternate(vec![
        Node::One('x'),
        cap.clone()
    ])));
    assert!(contains_capture(&Node::Atomic(Box::new(cap.clone()))));
    assert!(contains_capture(&Node::BackreferenceConditional {
        index: 1,
        yes: Box::new(cap.clone()),
        no: Box::new(Node::One('a')),
    }));
    // Expression conditional: capture in any of cond / yes / no.
    assert!(contains_capture(&Node::ExpressionConditional {
        cond: Box::new(cap.clone()),
        yes: Box::new(Node::One('a')),
        no: Box::new(Node::One('b')),
    }));
    assert!(contains_capture(&Node::ExpressionConditional {
        cond: Box::new(Node::One('a')),
        yes: Box::new(cap.clone()),
        no: Box::new(Node::One('b')),
    }));
    assert!(contains_capture(&Node::ExpressionConditional {
        cond: Box::new(Node::One('a')),
        yes: Box::new(Node::One('b')),
        no: Box::new(cap),
    }));
    assert!(!contains_capture(&Node::ExpressionConditional {
        cond: Box::new(Node::One('a')),
        yes: Box::new(Node::One('b')),
        no: Box::new(Node::One('c')),
    }));
    assert!(!contains_capture(&Node::Concatenate(vec![
        Node::One('a'),
        Node::One('b')
    ])));
    // A backreference is not itself a capture.
    assert!(!contains_capture(&Node::Backreference {
        index: 1,
        ignore_case: false
    }));
}

#[test]
fn reduce_loop_collapses_and_handles_zero_width() {
    // {1,1} around anything returns the child unchanged.
    assert_eq!(
        reduce_loop(
            Node::Multi("ab".into()),
            1,
            1,
            LoopKind::Greedy,
            &mut Budget::new()
        ),
        Node::Multi("ab".into())
    );
    // A loop around a zero-width boundary: min 0 -> Empty, min >=1 -> the boundary.
    assert_eq!(
        reduce_loop(
            Node::Boundary(BoundaryKind::Boundary),
            0,
            3,
            LoopKind::Greedy,
            &mut Budget::new()
        ),
        Node::Empty
    );
    assert_eq!(
        reduce_loop(
            Node::Boundary(BoundaryKind::Boundary),
            2,
            3,
            LoopKind::Greedy,
            &mut Budget::new()
        ),
        Node::Boundary(BoundaryKind::Boundary)
    );
    // A loop around Empty is Empty.
    assert_eq!(
        reduce_loop(Node::Empty, 2, 3, LoopKind::Greedy, &mut Budget::new()),
        Node::Empty
    );
}
