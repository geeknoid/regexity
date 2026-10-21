//! Reduction unit tests for the `concatenate` pass.

use crate::ast::{AnchorKind, INFINITE, LoopKind, Node, SingleUnit};
use crate::dir::Dir;
use crate::reduce::concatenate::*;
use crate::reduce::driver::reduce;

use super::support::set_ranges;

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

        #[test]
        fn mandatory_consumption_contradicts_adjacent_absolute_anchors() {
            let atoms = [
                Node::One('a'),
                Node::One('\u{3bb}'),
                Node::Notone('x'),
                Node::Multi("\n\t\t\t".into()),
                Node::Set(set_ranges(&[('0', '9')])),
                Node::SingleLoop {
                    unit: SingleUnit::One('a'),
                    min: 1,
                    max: INFINITE,
                    kind: LoopKind::Greedy,
                },
                Node::Loop {
                    child: Box::new(Node::Multi("ab".into())),
                    min: 1,
                    max: 2,
                    kind: LoopKind::Lazy,
                },
                Node::Capture {
                    number: 1,
                    name: Some("dead".into()),
                    child: Box::new(Node::One('a')),
                },
                Node::Atomic(Box::new(Node::One('a'))),
                Node::Alternate(vec![Node::One('a'), Node::Multi("bc".into())]),
            ];
            for dir in [Dir::Forward, Dir::Backward] {
                for atom in &atoms {
                    for children in [
                        vec![atom.clone(), Node::Anchor(AnchorKind::Beginning)],
                        vec![Node::Anchor(AnchorKind::End), atom.clone()],
                    ] {
                        assert_eq!(
                            reduce(Node::Concatenate(children.clone()), dir),
                            Node::Nothing,
                            "{dir:?}: {children:?}"
                        );
                    }
                }
            }
        }

        #[test]
        fn nullable_atoms_and_zero_width_assertions_do_not_contradict_absolute_anchors() {
            let atoms = [
                Node::Empty,
                Node::SingleLoop {
                    unit: SingleUnit::One('a'),
                    min: 0,
                    max: INFINITE,
                    kind: LoopKind::Greedy,
                },
                Node::Alternate(vec![Node::One('a'), Node::Empty]),
                Node::Capture {
                    number: 1,
                    name: None,
                    child: Box::new(Node::Empty),
                },
                Node::Lookaround {
                    negative: false,
                    behind: false,
                    child: Box::new(Node::One('a')),
                },
                Node::Lookaround {
                    negative: true,
                    behind: true,
                    child: Box::new(Node::One('a')),
                },
            ];
            for dir in [Dir::Forward, Dir::Backward] {
                for atom in &atoms {
                    for children in [
                        vec![atom.clone(), Node::Anchor(AnchorKind::Beginning)],
                        vec![Node::Anchor(AnchorKind::End), atom.clone()],
                    ] {
                        assert_ne!(
                            reduce(Node::Concatenate(children.clone()), dir),
                            Node::Nothing,
                            "{dir:?}: {children:?}"
                        );
                    }
                }
            }
        }

        #[test]
        fn line_and_final_newline_anchors_are_not_absolute_contradictions() {
            for dir in [Dir::Forward, Dir::Backward] {
                for anchor in [AnchorKind::Bol, AnchorKind::BolCrlf] {
                    assert_ne!(
                        reduce(
                            Node::Concatenate(vec![Node::One('\n'), Node::Anchor(anchor)]),
                            dir
                        ),
                        Node::Nothing
                    );
                }
                for anchor in [AnchorKind::Eol, AnchorKind::EolCrlf, AnchorKind::EndZ] {
                    assert_ne!(
                        reduce(
                            Node::Concatenate(vec![Node::Anchor(anchor), Node::One('\n')]),
                            dir
                        ),
                        Node::Nothing
                    );
                }
            }
        }

        #[test]
        fn dead_concatenation_does_not_remove_a_live_alternative() {
            let tree = Node::Alternate(vec![
                Node::Concatenate(vec![
                    Node::Multi("\n\t\t\t".into()),
                    Node::Anchor(AnchorKind::Beginning),
                    Node::Multi("error".into()),
                ]),
                Node::Multi("warning".into()),
            ]);
            for dir in [Dir::Forward, Dir::Backward] {
                assert_eq!(reduce(tree.clone(), dir), Node::Multi("warning".into()));
            }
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
