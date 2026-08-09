//! Reduction unit tests for the `node_facts` pass.

use crate::ast::{BoundaryKind, LoopKind, Node, SingleUnit};
use crate::char_class::CharClass;
use crate::reduce::node_facts::*;

fn min_length_overflow_repeat(c: char, min: u32) -> Node {
    Node::SingleLoop {
        unit: SingleUnit::One(c),
        min,
        max: min,
        kind: LoopKind::Greedy,
    }
}

#[test]
fn min_length_overflow_concat_boundaries() {
    for (left, right, expected) in [
        (0, 0, 0),
        (u32::MAX - 2, 1, u32::MAX - 1),
        (u32::MAX - 1, 1, u32::MAX),
        (u32::MAX, 1, u32::MAX),
        (1 << 31, 1 << 31, u32::MAX),
    ] {
        let node = Node::Concatenate(vec![
            min_length_overflow_repeat('a', left),
            Node::Empty,
            min_length_overflow_repeat('b', right),
        ]);
        assert_eq!(min_length(&node), expected, "{left} + {right}");
    }
    assert_eq!(min_length(&Node::Concatenate(vec![])), 0);
}

#[test]
fn min_length_overflow_reachable_parser_counts() {
    use crate::{builder::regex_options::RegexOptions, parser::parse};

    for (pattern, expected) in [
        ("a{2147483648}b{2147483648}", u32::MAX),
        ("a{4294967293}b", u32::MAX - 1),
        ("a{4294967294}b", u32::MAX),
        ("a{4294967295}b", u32::MAX),
    ] {
        let parsed = parse(pattern, RegexOptions::NONE).expect("valid u32 repeat bounds");
        assert_eq!(min_length(&parsed.root), expected, "{pattern}");
        for dir in [crate::dir::Dir::Forward, crate::dir::Dir::Backward] {
            let reduced = crate::reduce::reduce(parsed.root.clone(), dir);
            assert_eq!(min_length(&reduced), expected, "{pattern}, {dir:?}");
        }
    }
}

#[test]
fn min_length_overflow_wrappers_and_short_alternatives() {
    let saturated = Node::Concatenate(vec![
        min_length_overflow_repeat('a', u32::MAX),
        Node::One('b'),
    ]);
    for wrapped in [
        Node::Capture {
            number: 1,
            name: None,
            child: Box::new(saturated.clone()),
        },
        Node::Atomic(Box::new(saturated.clone())),
        Node::Loop {
            child: Box::new(saturated.clone()),
            min: 2,
            max: 3,
            kind: LoopKind::Greedy,
        },
        Node::Concatenate(vec![Node::Empty, saturated.clone(), Node::One('c')]),
    ] {
        assert_eq!(min_length(&wrapped), u32::MAX);
    }
    assert_eq!(
        min_length(&Node::Loop {
            child: Box::new(saturated.clone()),
            min: 0,
            max: 1,
            kind: LoopKind::Greedy,
        }),
        0
    );
    assert_eq!(
        min_length(&Node::Alternate(vec![
            saturated.clone(),
            Node::Multi("xyz".into())
        ])),
        3
    );
    assert_eq!(
        min_length(&Node::Alternate(vec![Node::Empty, saturated])),
        0
    );
}

#[test]
fn min_length_overflow_mirroring_invariance() {
    use crate::reduce::mirror::mirror;

    for (left, right, expected) in [
        (u32::MAX - 3, 1, u32::MAX - 2),
        (u32::MAX - 1, 1, u32::MAX),
        (u32::MAX, 2, u32::MAX),
    ] {
        let node = Node::Concatenate(vec![
            min_length_overflow_repeat('a', left),
            Node::Capture {
                number: 1,
                name: None,
                child: Box::new(min_length_overflow_repeat('b', right)),
            },
        ]);
        let flipped = mirror(&node);
        assert_ne!(node, flipped);
        assert_eq!(min_length(&node), expected);
        assert_eq!(min_length(&flipped), expected);
    }
}

#[test]
fn node_as_unit_classifies() {
    assert_eq!(node_as_unit(&Node::One('a')), Some(SingleUnit::One('a')));
    assert_eq!(
        node_as_unit(&Node::Notone('a')),
        Some(SingleUnit::Notone('a'))
    );
    assert!(matches!(
        node_as_unit(&Node::Set(CharClass::single('a'))),
        Some(SingleUnit::Set(_))
    ));
    assert_eq!(node_as_unit(&Node::Empty), None);
    assert_eq!(node_as_unit(&Node::Multi("ab".into())), None);
}

#[test]
fn min_length_over_node_shapes() {
    assert_eq!(min_length(&Node::One('a')), 1);
    assert_eq!(min_length(&Node::Notone('a')), 1);
    assert_eq!(min_length(&Node::Set(CharClass::single('a'))), 1);
    assert_eq!(min_length(&Node::Multi("abc".into())), 3);
    assert_eq!(
        min_length(&Node::SingleLoop {
            unit: SingleUnit::One('a'),
            min: 2,
            max: 5,
            kind: LoopKind::Greedy
        }),
        2
    );
    // Loop multiplies min by the child's min length.
    assert_eq!(
        min_length(&Node::Loop {
            child: Box::new(Node::Multi("ab".into())),
            min: 3,
            max: 4,
            kind: LoopKind::Greedy
        }),
        6
    );
    assert_eq!(
        min_length(&Node::Concatenate(vec![
            Node::One('a'),
            Node::Multi("bc".into())
        ])),
        3
    );
    // Alternation takes the minimum branch length.
    assert_eq!(
        min_length(&Node::Alternate(vec![
            Node::Multi("ab".into()),
            Node::One('x')
        ])),
        1
    );
    assert_eq!(
        min_length(&Node::Capture {
            number: 1,
            name: None,
            child: Box::new(Node::Multi("ab".into()))
        }),
        2
    );
    assert_eq!(min_length(&Node::Atomic(Box::new(Node::One('a')))), 1);
    assert_eq!(
        min_length(&Node::BackreferenceConditional {
            index: 1,
            yes: Box::new(Node::Multi("abc".into())),
            no: Box::new(Node::One('x')),
        }),
        1
    );
    // Expression conditional takes the smaller branch (the `cond` is zero-width).
    assert_eq!(
        min_length(&Node::ExpressionConditional {
            cond: Box::new(Node::Empty),
            yes: Box::new(Node::Multi("abcd".into())),
            no: Box::new(Node::One('x')),
        }),
        1
    );
    // Zero-width / lookaround / backref / empty -> 0.
    assert_eq!(min_length(&Node::Boundary(BoundaryKind::Boundary)), 0);
    assert_eq!(min_length(&Node::Empty), 0);
    assert_eq!(
        min_length(&Node::Lookaround {
            negative: false,
            behind: false,
            child: Box::new(Node::One('a'))
        }),
        0
    );
}

#[test]
fn is_zero_width_classifies() {
    assert!(is_zero_width(&Node::Boundary(BoundaryKind::Boundary)));
    assert!(is_zero_width(&Node::Anchor(
        crate::ast::AnchorKind::Beginning
    )));
    assert!(!is_zero_width(&Node::One('a')));
}

/// The module's exemption from carrying a direction, stated as a property.
///
/// `mirror` reverses execution order and nothing else, so it is exactly the
/// perturbation these helpers must be blind to. If one of them started reading
/// tree order -- taking the *first* element of a `Concatenate` where it meant
/// the one that runs first, say -- a mirrored tree would answer differently and
/// this fails. Asserting the agnosticism in the module doc alone would leave
/// that edit uncaught.
///
/// The corpus is deliberately made of shapes where mirroring is *not* the
/// identity: reversed sequences, asymmetric alternation, lookarounds that swap
/// ahead for behind, and anchors that swap ends. A corpus of palindromes would
/// pass no matter what these functions did.
#[test]
fn node_facts_are_invariant_under_mirroring() {
    use crate::ast::AnchorKind;
    use crate::reduce::mirror::mirror;

    let asymmetric = vec![
        Node::Multi("abc".into()),
        Node::Concatenate(vec![
            Node::One('a'),
            Node::Multi("bcd".into()),
            Node::Set(CharClass::single('e')),
        ]),
        // Branch lengths differ, so `min_length` reading position rather than
        // the minimum would move.
        Node::Alternate(vec![
            Node::Multi("abcd".into()),
            Node::One('x'),
            Node::Multi("ef".into()),
        ]),
        Node::Concatenate(vec![
            Node::Anchor(AnchorKind::Beginning),
            Node::Multi("ab".into()),
        ]),
        Node::Lookaround {
            negative: false,
            behind: false,
            child: Box::new(Node::Multi("abc".into())),
        },
        Node::Loop {
            child: Box::new(Node::Concatenate(vec![
                Node::One('a'),
                Node::Multi("bc".into()),
            ])),
            min: 2,
            max: 4,
            kind: LoopKind::Greedy,
        },
        Node::Capture {
            number: 1,
            name: None,
            child: Box::new(Node::Concatenate(vec![
                Node::Multi("ab".into()),
                Node::One('c'),
            ])),
        },
        Node::BackreferenceConditional {
            index: 1,
            yes: Box::new(Node::Multi("abc".into())),
            no: Box::new(Node::Concatenate(vec![
                Node::One('x'),
                Node::Multi("yz".into()),
            ])),
        },
    ];

    for node in &asymmetric {
        let flipped = mirror(node);
        assert_ne!(
            &flipped, node,
            "corpus entry must actually be moved by mirroring, or it proves nothing: {node:?}"
        );

        assert_eq!(
            min_length(&flipped),
            min_length(node),
            "min_length must not depend on execution order: {node:?}"
        );
        assert_eq!(
            is_zero_width(&flipped),
            is_zero_width(node),
            "is_zero_width must not depend on execution order: {node:?}"
        );
        assert_eq!(
            node_as_unit(&flipped),
            node_as_unit(node),
            "node_as_unit must not depend on execution order: {node:?}"
        );
    }
}

/// `unit_to_node` is the one helper with no `Node` input to mirror, so its
/// agnosticism is the statement that what it builds occupies a single position:
/// mirroring the result is the identity, whichever direction consumes it.
#[test]
fn unit_to_node_builds_a_direction_free_node() {
    use crate::reduce::mirror::mirror;

    for unit in [
        SingleUnit::One('a'),
        SingleUnit::Notone('b'),
        SingleUnit::Set(CharClass::single('c')),
    ] {
        let node = unit_to_node(unit);
        assert_eq!(
            mirror(&node),
            node,
            "a unit node must read the same in both directions: {node:?}"
        );
    }
}
