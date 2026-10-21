//! Reduction unit tests for the `driver` pass.

use crate::ast::{AnchorKind, BoundaryKind, INFINITE, LoopKind, Node, SingleUnit};
use crate::char_class::{Builtin, CharClass, ClassItem, SetOp};
use crate::dir::Dir;
use crate::reduce::driver::*;

use super::support::*;

#[test]
fn set_reduction_merges_interval_unions() {
    for (input, expected) in [
        (vec![('b', 'd'), ('a', 'c')], vec![('a', 'd')]),
        (vec![('d', 'f'), ('a', 'c')], vec![('a', 'f')]),
        (
            vec![('e', 'g'), ('a', 'c'), ('b', 'b')],
            vec![('a', 'c'), ('e', 'g')],
        ),
        (
            vec![('m', 'z'), ('a', 'z'), ('b', 'c'), ('a', 'z')],
            vec![('a', 'z')],
        ),
        (
            vec![('z', 'z'), ('a', 'a'), ('m', 'm')],
            vec![('a', 'a'), ('m', 'm'), ('z', 'z')],
        ),
    ] {
        let class = set_ranges(&input);
        let reduced = set_reduction_assert_preserves_all_scalars(&class);
        assert_eq!(reduced, Node::Set(set_ranges(&expected)));
    }
}

#[test]
fn set_reduction_unicode_boundaries_preserve_membership() {
    for (input, expected) in [
        (
            vec![('\u{1}', '\u{2}'), ('\0', '\0')],
            vec![('\0', '\u{2}')],
        ),
        (
            vec![('\u{80}', '\u{81}'), ('\u{7e}', '\u{7f}')],
            vec![('\u{7e}', '\u{81}')],
        ),
        (
            vec![('\u{e000}', '\u{e001}'), ('\u{d7fe}', '\u{d7ff}')],
            vec![('\u{d7fe}', '\u{d7ff}'), ('\u{e000}', '\u{e001}')],
        ),
        (
            vec![(char::MAX, char::MAX), ('\u{10fffd}', '\u{10fffe}')],
            vec![('\u{10fffd}', char::MAX)],
        ),
        (
            vec![(char::MAX, char::MAX), ('\0', char::MAX)],
            vec![('\0', char::MAX)],
        ),
    ] {
        let class = set_ranges(&input);
        let reduced = set_reduction_assert_preserves_all_scalars(&class);
        assert_eq!(reduced, Node::Set(set_ranges(&expected)));
    }
}

#[test]
fn set_reduction_conservative_guards_preserve_membership() {
    assert_eq!(
        set_reduction_assert_preserves_all_scalars(&CharClass::empty()),
        Node::Nothing
    );
    let mut negated_empty = CharClass::empty();
    negated_empty.negated = true;
    assert_eq!(
        set_reduction_assert_preserves_all_scalars(&negated_empty),
        Node::Set(negated_empty)
    );

    let base = set_ranges(&[('b', 'd'), ('a', 'c')]);
    let mut guarded = Vec::new();
    let mut negated = base.clone();
    negated.negated = true;
    guarded.push(negated);
    for first in [false, true] {
        let mut builtin = base.clone();
        let item = ClassItem::Builtin(Builtin::AsciiDigit);
        if first {
            builtin.items.insert(0, item);
        } else {
            builtin.items.push(item);
        }
        guarded.push(builtin);
    }
    let mut reversed = base.clone();
    reversed.push_range('z', 'a');
    guarded.push(reversed);
    for op in [
        SetOp::Union,
        SetOp::Intersection,
        SetOp::Difference,
        SetOp::SymmetricDifference,
    ] {
        let mut class = base.clone();
        class.ops.push((op, set_ranges(&[('c', 'f')])));
        guarded.push(class);
    }
    let mut ordered = base;
    ordered
        .ops
        .push((SetOp::Difference, CharClass::single('c')));
    ordered.ops.push((SetOp::Union, CharClass::single('z')));
    ordered.negated = true;
    guarded.push(ordered);
    for class in guarded {
        let reduced = set_reduction_assert_preserves_all_scalars(&class);
        assert_eq!(reduced, Node::Set(class));
    }
}

#[test]
fn set_reduction_folded_classes_preserve_membership() {
    for ascii in [false, true] {
        for ranges in [
            vec![('a', 'c'), ('b', 'd')],
            vec![('\u{3c3}', '\u{3c3}'), ('\u{3c2}', '\u{3c2}')],
            vec![('7', '7'), ('7', '7')],
        ] {
            let mut class = set_ranges(&ranges);
            class.fold_case(ascii);
            set_reduction_assert_preserves_all_scalars(&class);
        }
        let mut builtin = CharClass::builtin(Builtin::UnicodeCategory("Lu".into()));
        builtin.push_char('a');
        builtin.fold_case(ascii);
        let reduced = set_reduction_assert_preserves_all_scalars(&builtin);
        assert_eq!(reduced, Node::Set(builtin));
    }
}

#[test]
fn set_reduction_duplicate_literals_collapse() {
    for scalar in ['a', '\0', '\u{e9}', '\u{1f980}', char::MAX] {
        let class = set_ranges(&[(scalar, scalar); 3]);
        assert_eq!(
            set_reduction_assert_preserves_all_scalars(&class),
            Node::One(scalar)
        );
        let mut negated = class;
        negated.negated = true;
        set_reduction_assert_preserves_all_scalars(&negated);
    }
}

fn set_reduction_assert_preserves_all_scalars(class: &CharClass) -> Node {
    let reduced = reduce_set(class.clone());
    for scalar in '\0'..=char::MAX {
        let actual = match &reduced {
            Node::Nothing => false,
            Node::One(literal) => scalar == *literal,
            Node::Notone(literal) => scalar != *literal,
            Node::Set(set) => set.contains(scalar),
            other => panic!("set reduction produced a non-character node: {other:?}"),
        };
        assert_eq!(
            actual,
            class.contains(scalar),
            "membership changed at {scalar:?}: {class:?} -> {reduced:?}"
        );
    }
    if let Node::Set(set) = &reduced {
        assert_eq!(reduce_set(set.clone()), reduced);
    }
    for dir in [Dir::Forward, Dir::Backward] {
        assert_eq!(reduce(Node::Set(class.clone()), dir), reduced);
    }
    reduced
}

#[test]
fn reduce_set_collapses() {
    assert_eq!(reduce_set(CharClass::single('a')), Node::One('a'));
    let mut neg = CharClass::single('a');
    neg.negated = true;
    assert_eq!(reduce_set(neg), Node::Notone('a'));
    assert_eq!(reduce_set(CharClass::empty()), Node::Nothing);
    assert!(matches!(
        reduce_set(set_ranges(&[('a', 'z')])),
        Node::Set(_)
    ));
}

#[test]
fn reduce_atomic_unwraps_or_wraps() {
    // Greedy single loop becomes atomic in-place.
    assert_eq!(
        reduce_atomic(Node::SingleLoop {
            unit: SingleUnit::One('a'),
            min: 1,
            max: 3,
            kind: LoopKind::Greedy
        }),
        Node::SingleLoop {
            unit: SingleUnit::One('a'),
            min: 1,
            max: 3,
            kind: LoopKind::Atomic
        }
    );
    // Atomic-by-nature node passes through unwrapped.
    assert_eq!(reduce_atomic(Node::One('a')), Node::One('a'));
    // Otherwise wrapped in Atomic.
    assert!(matches!(
        reduce_atomic(Node::Concatenate(vec![Node::One('a'), Node::One('b')])),
        Node::Atomic(_)
    ));
}

/// Both atomicity passes ask "what runs after this loop?", and for a right-to-left
/// matcher that is the node to the loop's *left*. Getting this wrong is silent: the
/// loop still compiles, it just can never give back, so `a\w*` matched right-to-left
/// consumed the `a` with `\w*` and then failed with nothing to backtrack into.
#[test]
fn atomicity_follows_execution_order_not_pattern_order() {
    // `a` then a greedy `\w*`. Going forward nothing executes after the loop, so it
    // is atomic; going backward the `a` executes after it and overlaps `\w`.
    let seq = || {
        Node::Concatenate(vec![
            Node::One('a'),
            Node::SingleLoop {
                unit: SingleUnit::Set(builtin_class(Builtin::Word)),
                min: 0,
                max: INFINITE,
                kind: LoopKind::Greedy,
            },
        ])
    };
    let kind_of = |n: &Node| match n {
        Node::Concatenate(v) => v
            .iter()
            .find_map(|c| match c {
                Node::SingleLoop { kind, .. } => Some(*kind),
                _ => None,
            })
            .expect("the loop survives reduction"),
        other => panic!("expected a concatenation, got {other:?}"),
    };
    assert_eq!(kind_of(&reduce(seq(), Dir::Forward)), LoopKind::Atomic);
    assert_eq!(kind_of(&reduce(seq(), Dir::Backward)), LoopKind::Greedy);

    // The mirrored pattern `\w*a` mirrors the verdict.
    let rev = || {
        Node::Concatenate(vec![
            Node::SingleLoop {
                unit: SingleUnit::Set(builtin_class(Builtin::Word)),
                min: 0,
                max: INFINITE,
                kind: LoopKind::Greedy,
            },
            Node::One('a'),
        ])
    };
    assert_eq!(kind_of(&reduce(rev(), Dir::Forward)), LoopKind::Greedy);
    assert_eq!(kind_of(&reduce(rev(), Dir::Backward)), LoopKind::Atomic);
}

#[test]
fn reduce_pipeline_behaviours() {
    // Adjacent literals coalesce into a Multi.
    assert_eq!(
        reduce(
            Node::Concatenate(vec![Node::One('a'), Node::One('b'), Node::One('c')]),
            Dir::Forward
        ),
        Node::Multi("abc".into())
    );
    // Adjacent Multi runs coalesce (exercises the Multi arm of coalesce_adjacent_strings).
    assert_eq!(
        reduce(
            Node::Concatenate(vec![Node::Multi("ab".into()), Node::Multi("cd".into())]),
            Dir::Forward
        ),
        Node::Multi("abcd".into())
    );
    // Adjacent same-unit loops coalesce (exercises coalesce_adjacent_loops):
    // a+ a+ -> a{2,}.
    assert_eq!(
        reduce(
            Node::Concatenate(vec![
                Node::SingleLoop {
                    unit: SingleUnit::One('a'),
                    min: 1,
                    max: INFINITE,
                    kind: LoopKind::Greedy
                },
                Node::SingleLoop {
                    unit: SingleUnit::One('a'),
                    min: 1,
                    max: INFINITE,
                    kind: LoopKind::Greedy
                },
            ]),
            Dir::Forward
        ),
        Node::SingleLoop {
            unit: SingleUnit::One('a'),
            min: 2,
            max: INFINITE,
            kind: LoopKind::Atomic
        }
    );
    // Duplicate adjacent boundaries collapse (exercises the `||` in the dedup).
    assert_eq!(
        reduce(
            Node::Concatenate(vec![
                Node::Boundary(BoundaryKind::Boundary),
                Node::Boundary(BoundaryKind::Boundary),
            ]),
            Dir::Forward
        ),
        Node::Boundary(BoundaryKind::Boundary)
    );
    // Nested same-kind general loops multiply counts: ((ab){2}){3} -> (ab){6}.
    let nested = Node::Loop {
        child: Box::new(Node::Loop {
            child: Box::new(Node::Multi("ab".into())),
            min: 2,
            max: 2,
            kind: LoopKind::Greedy,
        }),
        min: 3,
        max: 3,
        kind: LoopKind::Greedy,
    };
    let reduced = reduce(nested, Dir::Forward);
    let Node::Loop {
        child, min, max, ..
    } = reduced
    else {
        panic!("expected a Loop, got {reduced:?}");
    };
    assert_eq!(*child, Node::Multi("ab".into()));
    assert_eq!((min, max), (6, 6));
}

#[test]
fn common_leading_assertion_is_hoisted_out_of_an_alternation() {
    // `^foo|^bar` must reduce to the same shape as `^(?:foo|bar)`, otherwise the
    // emitter sees an unanchored pattern and scans the whole haystack for
    // candidate starts only to reject each one on the per-branch `pos == 0`.
    let hoisted = reduce(
        Node::Concatenate(vec![
            Node::Anchor(AnchorKind::Start),
            Node::Alternate(vec![Node::Multi("foo".into()), Node::Multi("bar".into())]),
        ]),
        Dir::Forward,
    );
    assert_eq!(
        alt(vec![
            Node::Concatenate(vec![
                Node::Anchor(AnchorKind::Start),
                Node::Multi("foo".into())
            ]),
            Node::Concatenate(vec![
                Node::Anchor(AnchorKind::Start),
                Node::Multi("bar".into())
            ]),
        ]),
        hoisted
    );
}

#[test]
fn hoisting_generalizes_past_anchors_and_repeats() {
    // Any zero-width node qualifies, not just `^`.
    assert_eq!(
        alt(vec![
            Node::Concatenate(vec![Node::Boundary(BoundaryKind::Boundary), Node::One('a')]),
            Node::Concatenate(vec![Node::Boundary(BoundaryKind::Boundary), Node::One('b')]),
        ]),
        reduce(
            Node::Concatenate(vec![
                Node::Boundary(BoundaryKind::Boundary),
                Node::Alternate(vec![Node::One('a'), Node::One('b')]),
            ]),
            Dir::Forward
        )
    );

    // A bare assertion branch leaves `Empty` behind rather than blocking the hoist.
    let both = alt(vec![
        Node::Concatenate(vec![Node::Anchor(AnchorKind::Start), Node::One('a')]),
        Node::Anchor(AnchorKind::Start),
    ]);
    let Node::Concatenate(parts) = &both else {
        panic!("expected the assertion to be lifted, got {both:?}");
    };
    assert_eq!(parts[0], Node::Anchor(AnchorKind::Start));

    // Repeated application peels one layer per pass: `^\ba|^\bb`.
    let stacked = alt(vec![
        Node::Concatenate(vec![
            Node::Anchor(AnchorKind::Start),
            Node::Boundary(BoundaryKind::Boundary),
            Node::One('a'),
        ]),
        Node::Concatenate(vec![
            Node::Anchor(AnchorKind::Start),
            Node::Boundary(BoundaryKind::Boundary),
            Node::One('b'),
        ]),
    ]);
    let Node::Concatenate(parts) = &stacked else {
        panic!("expected both assertions to be lifted, got {stacked:?}");
    };
    assert_eq!(parts[0], Node::Anchor(AnchorKind::Start));
    assert_eq!(parts[1], Node::Boundary(BoundaryKind::Boundary));
}

#[test]
fn hoisting_declines_when_the_assertions_disagree() {
    // A branch without a leading assertion blocks the hoist: the pattern really
    // is unanchored and still needs a prefilter scan.
    let mixed = alt(vec![
        Node::Multi("foo".into()),
        Node::Concatenate(vec![
            Node::Anchor(AnchorKind::Start),
            Node::Multi("bar".into()),
        ]),
    ]);
    assert!(matches!(mixed, Node::Alternate(_)), "got {mixed:?}");

    // Both branches are viable, but only the first requires the start:
    // `\bb` can also match after a space, unlike the impossible `$b`.
    let differing = vec![
        Node::Concatenate(vec![Node::Anchor(AnchorKind::Start), Node::One('a')]),
        Node::Concatenate(vec![
            Node::Boundary(BoundaryKind::Boundary),
            Node::One('b'),
        ]),
    ];
    assert_eq!(alt(differing.clone()), Node::Alternate(differing));
}
