//! Probes that reach the branches no pattern in the corpus reaches.

use crate::ast::{INFINITE, LoopKind, Node, SingleUnit};
use crate::char_class::{Builtin, CharClass};
use crate::dir::Dir;
use crate::follow::Follow;

use super::alternate::*;
use super::atomicity::*;
use super::budget::*;
use super::concatenate::*;
use super::disjoint::*;
use super::driver::*;
use super::node_facts::*;
use super::repeat::*;

pub(crate) fn coverage_probe_helpers() {
    let _ = combine_counts(1, 2, 3, 4);
    let _ = combine_counts(u32::MAX - 1, 1, 1, 1);
    let _ = combine_counts(u32::MAX, 1, 1, 1);
    let _ = combine_counts(1, u32::MAX - 1, 1, 1);
    let _ = combine_counts(1, u32::MAX, 1, 1);
    let _ = reduce_alternation(
        vec![
            Node::Alternate(vec![Node::One('a'), Node::One('b')]),
            Node::Nothing,
        ],
        &mut Budget::new(),
    );
    let _ = reduce_alternation(
        vec![Node::Alternate(vec![
            Node::Multi("ab".into()),
            Node::Multi("cd".into()),
        ])],
        &mut Budget::new(),
    );
    let _ = try_extract_common_prefix(&[Node::One('a'), Node::One('b')]);
    let _ = try_extract_common_prefix(&[Node::Multi("ab".into()), Node::Multi("ac".into())]);
    let _ = try_extract_common_prefix(&[
        Node::Concatenate(vec![Node::Multi("ab".into()), Node::One('x')]),
        Node::Concatenate(vec![Node::Multi("ac".into()), Node::One('y')]),
    ]);
    let _ = try_extract_common_prefix(&[
        Node::Concatenate(vec![
            Node::Multi("ab".into()),
            Node::Boundary(crate::ast::BoundaryKind::Boundary),
        ]),
        Node::Concatenate(vec![
            Node::Multi("ac".into()),
            Node::Boundary(crate::ast::BoundaryKind::Boundary),
        ]),
    ]);
    let _ = decompose_leading_literal(&Node::Concatenate(vec![Node::One('a'), Node::One('b')]));
    let _ = decompose_leading_literal(&Node::Concatenate(vec![
        Node::Multi("ab".into()),
        Node::One('c'),
    ]));
    let _ = decompose_leading_literal(&Node::Boundary(crate::ast::BoundaryKind::Boundary));
    let _ = literal_node_from_chars(&['a', 'b']);
    let _ = make_optional(Node::Multi("ab".into()), LoopKind::Lazy);
    let _ = unit_to_node(SingleUnit::One('a'));
    let _ = mul_counts(u32::MAX, 1, 1, 1);
    let _ = mul_counts(1, 2, 3, 4);

    let mut neg = CharClass::single('x');
    neg.negated = true;
    let _ = reduce_set(neg);
    let _ = reduce_set(CharClass::default());

    let sl = Node::SingleLoop {
        unit: SingleUnit::One('a'),
        min: 1,
        max: 2,
        kind: LoopKind::Greedy,
    };
    let _ = try_make_atomic(&sl, &Follow::new(&[Node::One('b')]), false, Dir::Forward);
    let _ = try_make_atomic(
        &Node::SingleLoop {
            unit: SingleUnit::One('a'),
            min: 1,
            max: 2,
            kind: LoopKind::Lazy,
        },
        &Follow::new(&[Node::One('b')]),
        false,
        Dir::Forward,
    );
    let lp = Node::Loop {
        child: Box::new(Node::One('a')),
        min: 1,
        max: INFINITE,
        kind: LoopKind::Greedy,
    };
    let _ = try_make_atomic(&lp, &Follow::new(&[Node::One('b')]), false, Dir::Forward);
    let _ = try_make_atomic(
        &Node::Loop {
            child: Box::new(Node::Capture {
                number: 1,
                name: None,
                child: Box::new(Node::One('a')),
            }),
            min: 1,
            max: INFINITE,
            kind: LoopKind::Greedy,
        },
        &Follow::new(&[Node::One('b')]),
        true,
        Dir::Forward,
    );
    let _ = contains_capture(&Node::Concatenate(vec![Node::Capture {
        number: 1,
        name: None,
        child: Box::new(Node::One('a')),
    }]));
    let _ = contains_capture(&Node::Atomic(Box::new(Node::Capture {
        number: 2,
        name: None,
        child: Box::new(Node::One('a')),
    })));
    let _ = contains_capture(&Node::ExpressionConditional {
        cond: Box::new(Node::Empty),
        yes: Box::new(Node::Capture {
            number: 3,
            name: None,
            child: Box::new(Node::One('y')),
        }),
        no: Box::new(Node::One('n')),
    });
    let _ = contains_capture(&Node::BackreferenceConditional {
        index: 1,
        yes: Box::new(Node::One('y')),
        no: Box::new(Node::Capture {
            number: 4,
            name: None,
            child: Box::new(Node::One('n')),
        }),
    });
    let _ = contains_capture(&Node::One('x'));

    let _ = node_edge_class(&Node::Notone('x'), Dir::Forward);
    let _ = node_edge_class(
        &Node::Loop {
            child: Box::new(Node::One('a')),
            min: 1,
            max: INFINITE,
            kind: LoopKind::Greedy,
        },
        Dir::Forward,
    );
    let _ = node_edge_class(
        &Node::Concatenate(vec![Node::One('a'), Node::One('b')]),
        Dir::Forward,
    );
    let _ = node_edge_class(
        &Node::Concatenate(vec![Node::Empty, Node::One('a')]),
        Dir::Forward,
    );
    let _ = node_edge_class(
        &Node::Boundary(crate::ast::BoundaryKind::Boundary),
        Dir::Forward,
    );
    // The backward arms take the trailing edge instead of the leading one.
    let _ = node_edge_class(&Node::Multi("ab".into()), Dir::Backward);
    let _ = node_edge_class(
        &Node::Concatenate(vec![Node::One('a'), Node::One('b')]),
        Dir::Backward,
    );
    let _ = node_edge_class(
        &Node::Concatenate(vec![Node::One('a'), Node::Empty]),
        Dir::Backward,
    );
    let _ = content_disjoint_from_following(
        &CharClass::single('a'),
        &Follow::new(&[Node::SingleLoop {
            unit: SingleUnit::One('b'),
            min: 0,
            max: 1,
            kind: LoopKind::Greedy,
        }]),
        Dir::Forward,
    );
    let _ = content_disjoint_from_following(
        &CharClass::single('a'),
        &Follow::new(&[Node::Empty]),
        Dir::Forward,
    );
    let _ = content_disjoint_from_following(
        &CharClass::single('a'),
        &Follow::new(&[Node::Anchor(crate::ast::AnchorKind::Beginning)]),
        Dir::Forward,
    );
    let _ = content_disjoint_from_following(
        &CharClass::single('a'),
        &Follow::new(&[Node::Multi(String::new())]),
        Dir::Backward,
    );
    let _ = adjacent_required_set(&Node::Notone('x'), Dir::Forward);
    let _ = adjacent_required_set(
        &Node::Capture {
            number: 1,
            name: None,
            child: Box::new(Node::One('a')),
        },
        Dir::Forward,
    );
    let _ = adjacent_required_set(&Node::Concatenate(vec![Node::One('a')]), Dir::Forward);
    let _ = adjacent_required_set(&Node::Empty, Dir::Forward);
    let _ = adjacent_required_set(
        &Node::Anchor(crate::ast::AnchorKind::Beginning),
        Dir::Forward,
    );
    let _ = adjacent_required_set(&Node::Concatenate(vec![]), Dir::Forward);

    let digit = CharClass::builtin(Builtin::Digit);
    let not_digit = CharClass::builtin(Builtin::NotDigit);
    let _ = classes_disjoint(&digit, &not_digit);
    let a = CharClass::single('a');
    let b = CharClass::single('b');
    let _ = classes_disjoint(&a, &b);
    let _ = classes_disjoint(&a, &digit);
    let _ = classes_disjoint(&digit, &a);
    let _ = classes_disjoint(&a, &{
        let mut cc = CharClass::single('a');
        cc.negated = true;
        cc
    });
    let _ = single_builtin(&digit);
}
