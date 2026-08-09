//! Reduction unit tests for the `concatenate` pass.

use crate::ast::{INFINITE, LoopKind, Node, SingleUnit};
use crate::reduce::concatenate::*;

#[test]
fn combine_counts_add_overflow_infinity() {
    assert_eq!(combine_counts(1, 2, 3, 4), Some((4, 6)));
    // Either max infinite -> infinite max.
    assert_eq!(combine_counts(1, INFINITE, 2, 3), Some((3, INFINITE)));
    assert_eq!(combine_counts(1, 2, 2, INFINITE), Some((3, INFINITE)));
    // min that overflows to INFINITE is rejected.
    assert_eq!(combine_counts(INFINITE - 1, INFINITE, 1, INFINITE), None);
    // max sum overflow rejected.
    assert_eq!(combine_counts(0, INFINITE - 1, 0, 2), None);
}

#[test]
fn try_merge_loop_pair_combines() {
    // `a{1,2}` followed by `a{2,3}` (same greedy unit) -> `a{3,5}`.
    let mut last = Node::SingleLoop {
        unit: SingleUnit::One('a'),
        min: 1,
        max: 2,
        kind: LoopKind::Greedy,
    };
    let node = Node::SingleLoop {
        unit: SingleUnit::One('a'),
        min: 2,
        max: 3,
        kind: LoopKind::Greedy,
    };
    assert!(try_merge_loop_pair(&mut last, &node));
    assert_eq!(
        last,
        Node::SingleLoop {
            unit: SingleUnit::One('a'),
            min: 3,
            max: 5,
            kind: LoopKind::Greedy
        }
    );
    // `a{1,2}` followed by a bare `a` -> `a{2,3}`.
    let mut last2 = Node::SingleLoop {
        unit: SingleUnit::One('a'),
        min: 1,
        max: 2,
        kind: LoopKind::Greedy,
    };
    assert!(try_merge_loop_pair(&mut last2, &Node::One('a')));
    assert_eq!(
        last2,
        Node::SingleLoop {
            unit: SingleUnit::One('a'),
            min: 2,
            max: 3,
            kind: LoopKind::Greedy
        }
    );
    // Different units do not merge.
    let mut last3 = Node::SingleLoop {
        unit: SingleUnit::One('a'),
        min: 1,
        max: 2,
        kind: LoopKind::Greedy,
    };
    assert!(!try_merge_loop_pair(&mut last3, &Node::One('b')));
}
