//! Reduction unit tests for the `alternate` pass.

use crate::ast::{BoundaryKind, INFINITE, LoopKind, Node, SingleUnit};
use crate::char_class::CharClass;
use crate::reduce::alternate::*;

use super::support::*;

#[test]
fn decompose_leading_literal_splits() {
    assert_eq!(
        decompose_leading_literal(&Node::One('a')),
        (vec!['a'], Node::Empty)
    );
    assert_eq!(
        decompose_leading_literal(&Node::Multi("abc".into())),
        (vec!['a', 'b', 'c'], Node::Empty)
    );
    let (lit, rest) = decompose_leading_literal(&Node::Concatenate(vec![
        Node::One('a'),
        Node::Multi("bc".into()),
        Node::SingleLoop {
            unit: SingleUnit::One('x'),
            min: 1,
            max: 2,
            kind: LoopKind::Greedy,
        },
    ]));
    assert_eq!(lit, vec!['a', 'b', 'c']);
    assert!(matches!(rest, Node::SingleLoop { .. }));
    // A node with no leading literal.
    assert_eq!(
        decompose_leading_literal(&Node::Boundary(BoundaryKind::Boundary)),
        (Vec::new(), Node::Boundary(BoundaryKind::Boundary))
    );
}

#[test]
fn merge_single_char_branches_unions_sets() {
    let mut branches = vec![Node::One('a'), Node::One('b'), Node::One('c')];
    merge_single_char_branches(&mut branches);
    assert_eq!(branches.len(), 1);
    assert!(matches!(&branches[0], Node::Set(_)));
    // Two adjacent positive sets merge into one (the Set arm).
    let mut sets = vec![
        Node::Set(set_ranges(&[('a', 'c')])),
        Node::Set(set_ranges(&[('x', 'z')])),
    ];
    merge_single_char_branches(&mut sets);
    assert_eq!(sets.len(), 1);
    match &sets[0] {
        Node::Set(cc) => assert_eq!(cc.items.len(), 2),
        other => panic!("expected merged Set, got {other:?}"),
    }
    // A negated set is not merged into the run.
    let mut nx = CharClass::single('z');
    nx.negated = true;
    let mut branches2 = vec![Node::One('a'), Node::Set(nx), Node::One('b')];
    merge_single_char_branches(&mut branches2);
    assert_eq!(branches2.len(), 3);
}

#[test]
fn try_extract_common_suffix_factoring() {
    // `[0-9]+X|[A-Z]+X` -> `(?:[0-9]+|[A-Z]+)X`: an alternation followed by
    // the hoisted literal. The two remainders require disjoint adjacent
    // sets, so only one can ever match the backward prefix walk.
    let cls = |lo: char, hi: char| {
        let mut cc = CharClass::default();
        cc.push_range(lo, hi);
        cc
    };
    let digits = Node::SingleLoop {
        unit: SingleUnit::Set(cls('0', '9')),
        min: 1,
        max: INFINITE,
        kind: LoopKind::Greedy,
    };
    let uppers = Node::SingleLoop {
        unit: SingleUnit::Set(cls('A', 'Z')),
        min: 1,
        max: INFINITE,
        kind: LoopKind::Greedy,
    };
    let branch = |head: &Node| Node::Concatenate(vec![head.clone(), Node::One('X')]);
    let out = try_extract_common_suffix(&[branch(&digits), branch(&uppers)]);
    let Some(Node::Concatenate(parts)) = out else {
        panic!("expected a factored concatenation, got {out:?}");
    };
    assert_eq!(parts.len(), 2);
    assert_eq!(parts[1], Node::One('X'));
    let Node::Alternate(alts) = &parts[0] else {
        panic!("expected an alternation of remainders, got {:?}", parts[0]);
    };
    assert_eq!(alts, &vec![digits.clone(), uppers.clone()]);

    // Overlapping adjacent sets are refused: a backward walk would report the
    // first branch that matches rather than the leftmost start, so
    // `([0-9]+)X|([0-9a-z]+)X` on "a9X" would lose the match at 0.
    let wide = Node::SingleLoop {
        unit: SingleUnit::Set(cls('0', 'z')),
        min: 1,
        max: INFINITE,
        kind: LoopKind::Greedy,
    };
    assert_eq!(
        try_extract_common_suffix(&[branch(&digits), branch(&wide)]),
        None
    );
    assert_eq!(
        try_extract_common_suffix(&[
            Node::Concatenate(vec![
                digits.clone(),
                Node::One('a'),
                Node::Multi("αβ".into())
            ]),
            Node::Concatenate(vec![
                uppers.clone(),
                Node::Multi("bα".into()),
                Node::One('β')
            ]),
        ]),
        Some(Node::Concatenate(vec![
            Node::Alternate(vec![
                Node::Concatenate(vec![digits.clone(), Node::One('a')]),
                Node::Concatenate(vec![uppers.clone(), Node::One('b')]),
            ]),
            Node::Multi("αβ".into()),
        ]))
    );

    // Wholly literal branches are left for the literal-set prefilter.
    assert_eq!(
        try_extract_common_suffix(&[Node::Multi("ab".into()), Node::Multi("xb".into())]),
        None
    );
    // No common suffix -> None.
    assert_eq!(
        try_extract_common_suffix(&[
            branch(&digits),
            Node::Concatenate(vec![uppers, Node::One('Y')])
        ]),
        None
    );
    // Fewer than two branches -> None.
    assert_eq!(try_extract_common_suffix(&[branch(&digits)]), None);
}

#[test]
fn try_extract_common_prefix_factoring() {
    // `abc|abd` -> `ab(c|d)`: a Concatenate of the "ab" prefix and an alternation.
    let out = try_extract_common_prefix(&[Node::Multi("abc".into()), Node::Multi("abd".into())]);
    let Some(Node::Concatenate(parts)) = out else {
        panic!("expected a factored concatenation, got {out:?}");
    };
    assert_eq!(parts[0], Node::Multi("ab".into()));
    // The remaining alternation must carry the distinct suffixes "c" and "d"
    // (the `!matches!(rest, Empty)` guard keeps Empty suffixes out).
    let Node::Alternate(alts) = &parts[1] else {
        panic!("expected an alternation of suffixes, got {:?}", parts[1]);
    };
    assert_eq!(alts.len(), 2);
    assert!(alts.contains(&Node::One('c')));
    assert!(alts.contains(&Node::One('d')));
    let boundary = Node::Boundary(BoundaryKind::Boundary);
    assert_eq!(
        try_extract_common_prefix(&[
            Node::Concatenate(vec![
                Node::One('α'),
                Node::Multi("βc".into()),
                boundary.clone()
            ]),
            Node::Multi("αβd".into()),
        ]),
        Some(Node::Concatenate(vec![
            Node::Multi("αβ".into()),
            Node::Alternate(vec![
                Node::Concatenate(vec![Node::One('c'), boundary]),
                Node::One('d'),
            ]),
        ]))
    );
    // No common prefix -> None.
    assert_eq!(
        try_extract_common_prefix(&[Node::Multi("abc".into()), Node::Multi("xyz".into())]),
        None
    );
    // Fewer than two branches -> None.
    assert_eq!(try_extract_common_prefix(&[Node::One('a')]), None);
}
