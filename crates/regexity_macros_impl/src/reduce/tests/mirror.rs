//! Tests for the tree reversal the direction property is built on.
//!
//! The property `atomicity(mirror(t), backward) == mirror(atomicity(t, forward))`
//! is only as strong as `mirror`. A reversal that quietly did nothing would make
//! it read `atomicity(t, backward) == atomicity(t, forward)` -- which is false
//! for any direction-sensitive shape, so that particular degeneracy fails loudly.
//! One that reversed *some* structure and not the rest would not, and it is that
//! case these tests are for.

use crate::ast::{AnchorKind, LoopKind, Node, SingleUnit};
use crate::reduce::mirror::mirror;

use super::support::set_ranges;

fn cat(children: Vec<Node>) -> Node {
    Node::Concatenate(children)
}

fn lit(s: &str) -> Node {
    Node::Multi(s.to_string())
}

fn look(negative: bool, behind: bool, child: Node) -> Node {
    Node::Lookaround {
        negative,
        behind,
        child: Box::new(child),
    }
}

/// Every node this reverses must reverse back, or the property is comparing two
/// trees that were never meant to be equal and its passes and failures are both
/// meaningless.
#[test]
fn mirror_is_an_involution() {
    let cases = vec![
        Node::Empty,
        Node::Nothing,
        Node::One('a'),
        Node::Notone('b'),
        Node::Set(set_ranges(&[('a', 'z')])),
        lit("abcd"),
        cat(vec![Node::One('a'), lit("bc"), Node::Notone('d')]),
        Node::Alternate(vec![lit("ab"), cat(vec![Node::One('c'), Node::One('d')])]),
        Node::Loop {
            child: Box::new(cat(vec![Node::One('a'), Node::One('b')])),
            min: 1,
            max: 4,
            kind: LoopKind::Greedy,
        },
        Node::SingleLoop {
            unit: SingleUnit::One('x'),
            min: 0,
            max: 3,
            kind: LoopKind::Lazy,
        },
        Node::Capture {
            number: 1,
            name: Some("g".to_string()),
            child: Box::new(lit("xy")),
        },
        Node::Atomic(Box::new(lit("pq"))),
        look(false, false, lit("ab")),
        look(true, true, lit("ab")),
        Node::Backreference {
            index: 1,
            ignore_case: true,
        },
        Node::BackreferenceConditional {
            index: 1,
            yes: Box::new(lit("ab")),
            no: Box::new(lit("cd")),
        },
        Node::ExpressionConditional {
            cond: Box::new(lit("ab")),
            yes: Box::new(lit("cd")),
            no: Box::new(lit("ef")),
        },
        Node::Anchor(AnchorKind::Bol),
        Node::Anchor(AnchorKind::Eol),
        Node::Anchor(AnchorKind::Beginning),
        Node::Anchor(AnchorKind::End),
        Node::Anchor(AnchorKind::BolCrlf),
        Node::Anchor(AnchorKind::EolCrlf),
        // The three that deliberately do not swap: `\G` is behind the cursor in
        // either direction, and `\Z`'s asymmetry is a final newline rather than a
        // direction, so neither has a counterpart to map to. They are involutions
        // by staying put, which is what this records.
        Node::Anchor(AnchorKind::Start),
        Node::Anchor(AnchorKind::EndZ),
    ];
    for node in cases {
        assert_eq!(
            mirror(&mirror(&node)),
            node,
            "mirroring {node:?} twice changed it"
        );
    }
}

/// The reversal has to actually reverse. Without this, `mirror` could return its
/// argument for every shape the pool happens not to contain and the property
/// would report green over exactly the nodes it was not checking.
#[test]
fn mirror_reverses_order() {
    assert_eq!(
        mirror(&cat(vec![Node::One('a'), Node::One('b'), Node::One('c')])),
        cat(vec![Node::One('c'), Node::One('b'), Node::One('a')])
    );
    assert_eq!(mirror(&lit("abc")), lit("cba"));
    // Nested: the inner sequence reverses too, not just the outer one.
    assert_eq!(
        mirror(&cat(vec![
            Node::One('a'),
            Node::Atomic(Box::new(cat(vec![Node::One('b'), Node::One('c')]))),
        ])),
        cat(vec![
            Node::Atomic(Box::new(cat(vec![Node::One('c'), Node::One('b')]))),
            Node::One('a'),
        ])
    );
}

/// Alternation is preference order, not position, so it must *not* reverse.
///
/// Reversing it would be a silent change of which branch wins, and because the
/// property compares a mirrored tree against a mirrored tree the two errors
/// would cancel and it would still pass.
#[test]
fn mirror_leaves_branch_preference_alone() {
    assert_eq!(
        mirror(&Node::Alternate(vec![lit("ab"), lit("cd"), lit("ef")])),
        Node::Alternate(vec![lit("ba"), lit("dc"), lit("fe")])
    );
}

/// Looking ahead becomes looking behind. A lookbehind is the one construct whose
/// direction is fixed against the haystack rather than against the walk, so a
/// reversal that left it alone would be describing a different pattern.
#[test]
fn mirror_swaps_lookaround_direction() {
    assert_eq!(
        mirror(&look(false, false, lit("ab"))),
        look(false, true, lit("ba"))
    );
    assert_eq!(
        mirror(&look(true, true, lit("ab"))),
        look(true, false, lit("ba"))
    );
}

/// The anchors that name one end of the input or of a line swap ends.
#[test]
fn mirror_swaps_the_paired_anchors() {
    for (from, to) in [
        (AnchorKind::Bol, AnchorKind::Eol),
        (AnchorKind::Eol, AnchorKind::Bol),
        (AnchorKind::BolCrlf, AnchorKind::EolCrlf),
        (AnchorKind::EolCrlf, AnchorKind::BolCrlf),
        (AnchorKind::Beginning, AnchorKind::End),
        (AnchorKind::End, AnchorKind::Beginning),
    ] {
        assert_eq!(mirror(&Node::Anchor(from)), Node::Anchor(to));
    }
}
