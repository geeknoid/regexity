//! Reduction unit tests for the `disjoint` pass.

use crate::ast::{AnchorKind, BoundaryKind, LoopKind, Node, SingleUnit};
use crate::char_class::{Builtin, CharClass, SetOp};
use crate::dir::Dir;
use crate::follow::Follow;
use crate::reduce::disjoint::*;
use core::slice;

use super::support::*;

fn nullable_adjacent_optional(c: char) -> Node {
    Node::SingleLoop {
        unit: SingleUnit::One(c),
        min: 0,
        max: 1,
        kind: LoopKind::Greedy,
    }
}

#[test]
fn nullable_adjacent_required_union_both_directions() {
    let node = Node::Concatenate(vec![nullable_adjacent_optional('b'), Node::One('a')]);
    for node in [
        node.clone(),
        Node::Capture {
            number: 1,
            name: None,
            child: Box::new(node.clone()),
        },
        Node::Atomic(Box::new(node)),
    ] {
        for (node, dir) in [
            (node.clone(), Dir::Forward),
            (crate::reduce::mirror::mirror(&node), Dir::Backward),
        ] {
            let FirstSet::Required(Some(set)) = adjacent_required_set(&node, dir) else {
                panic!("b?a always consumes, with either a or b at its execution edge");
            };
            assert!(set.contains('a'));
            assert!(set.contains('b'));
            assert!(!set.contains('c'));
        }
    }
}

#[test]
fn nullable_adjacent_all_optional_union_both_directions() {
    let node = Node::Concatenate(vec![
        nullable_adjacent_optional('b'),
        Node::Empty,
        nullable_adjacent_optional('d'),
    ]);
    for (node, dir) in [
        (node.clone(), Dir::Forward),
        (crate::reduce::mirror::mirror(&node), Dir::Backward),
    ] {
        let FirstSet::Nullable(Some(set)) = adjacent_required_set(&node, dir) else {
            panic!("b?d? may be empty, but either character can be its first");
        };
        assert!(set.contains('b'));
        assert!(set.contains('d'));
        assert!(!set.contains('a'));
        let neighbours = if dir == Dir::Forward {
            vec![node, Node::One('c')]
        } else {
            vec![Node::One('c'), node]
        };
        for c in ['b', 'd'] {
            assert!(!content_disjoint_from_following(
                &CharClass::single(c),
                &Follow::new(&neighbours),
                dir,
            ));
        }
        assert!(content_disjoint_from_following(
            &CharClass::single('a'),
            &Follow::new(&neighbours),
            dir,
        ));
    }
}

#[test]
fn nullable_adjacent_capture_follow_requires_giveback() {
    use crate::reduce::{atomicity::make_loops_atomic, budget::Budget};

    // On "ac", a* must yield its a to the capture even though b? is disjoint.
    let node = Node::Concatenate(vec![
        Node::SingleLoop {
            unit: SingleUnit::One('a'),
            min: 0,
            max: u32::MAX,
            kind: LoopKind::Greedy,
        },
        Node::Capture {
            number: 1,
            name: None,
            child: Box::new(Node::Concatenate(vec![
                nullable_adjacent_optional('b'),
                Node::One('a'),
            ])),
        },
        Node::One('c'),
    ]);
    for (node, dir, loop_index) in [
        (node.clone(), Dir::Forward, 0),
        (crate::reduce::mirror::mirror(&node), Dir::Backward, 2),
    ] {
        let reduced = make_loops_atomic(&node, dir, &mut Budget::new());
        let Node::Concatenate(parts) = reduced else {
            panic!("atomicity pass must preserve the concatenation");
        };
        assert!(
            matches!(
                parts[loop_index],
                Node::SingleLoop {
                    kind: LoopKind::Greedy,
                    ..
                }
            ),
            "the loop must give back a for a*(b?a)c / c(ab?)a*: {parts:?}"
        );
    }
}

#[test]
fn nullable_adjacent_unknown_blocks_atomicity() {
    let mut except_b = CharClass::single('b');
    except_b.negated = true;
    let mut difference = set_ranges(&[('a', 'z')]);
    difference
        .ops
        .push((SetOp::Difference, CharClass::single('b')));
    for unknown in [
        Node::Backreference {
            index: 1,
            ignore_case: false,
        },
        Node::Alternate(vec![Node::Empty, Node::One('a')]),
        Node::Set(except_b),
        Node::Set(difference),
    ] {
        let node = Node::Concatenate(vec![nullable_adjacent_optional('b'), unknown]);
        for (node, dir) in [
            (node.clone(), Dir::Forward),
            (crate::reduce::mirror::mirror(&node), Dir::Backward),
        ] {
            let neighbours = if dir == Dir::Forward {
                vec![node, Node::One('c')]
            } else {
                vec![Node::One('c'), node]
            };
            assert!(
                !content_disjoint_from_following(
                    &CharClass::single('a'),
                    &Follow::new(&neighbours),
                    dir,
                ),
                "unknown consumption may overlap a, despite the later disjoint c"
            );
        }
    }
}

#[test]
fn nullable_adjacent_zero_width_and_required_stop() {
    let node = Node::Concatenate(vec![
        Node::Anchor(AnchorKind::Beginning),
        nullable_adjacent_optional('b'),
        Node::Lookaround {
            negative: false,
            behind: false,
            child: Box::new(Node::One('z')),
        },
        nullable_adjacent_optional('d'),
        Node::One('a'),
        Node::One('z'),
        Node::Backreference {
            index: 1,
            ignore_case: false,
        },
    ]);
    for (node, dir) in [
        (node.clone(), Dir::Forward),
        (crate::reduce::mirror::mirror(&node), Dir::Backward),
    ] {
        let FirstSet::Required(Some(set)) = adjacent_required_set(&node, dir) else {
            panic!("zero-width assertions do not hide the required a");
        };
        assert!(set.contains('a'));
        assert!(set.contains('b'));
        assert!(set.contains('d'));
        assert!(
            !set.contains('z'),
            "neither lookaround content nor later tokens are an edge"
        );
    }
}

#[test]
fn negated_single_detects_inverted_char() {
    let mut neg = CharClass::single('x');
    neg.negated = true;
    assert_eq!(negated_single(&neg), Some('x'));
    // Positive class -> None.
    assert_eq!(negated_single(&CharClass::single('x')), None);
    // Multi-item negated -> None.
    let mut multi = CharClass::empty();
    multi.negated = true;
    multi.push_char('a');
    multi.push_char('b');
    assert_eq!(negated_single(&multi), None);
    // Range (not single char) -> None.
    let mut range = CharClass::empty();
    range.negated = true;
    range.push_range('a', 'z');
    assert_eq!(negated_single(&range), None);
}

#[test]
fn single_builtin_and_literal() {
    assert_eq!(
        single_builtin(&builtin_class(Builtin::Digit)),
        Some(&Builtin::Digit)
    );
    assert_eq!(single_builtin(&CharClass::single('a')), None);
    // A builtin class with a subtraction is not a "single builtin".
    let mut sub = builtin_class(Builtin::Digit);
    sub.ops.push((SetOp::Difference, CharClass::single('5')));
    assert_eq!(single_builtin(&sub), None);
    // A builtin plus another item is not a single builtin.
    let mut two = builtin_class(Builtin::Digit);
    two.push_char('a');
    assert_eq!(single_builtin(&two), None);
    assert_eq!(single_literal(&CharClass::single('a')), Some('a'));
    let mut neg = CharClass::single('a');
    neg.negated = true;
    assert_eq!(single_literal(&neg), None);
}

#[test]
fn are_complementary_pairs() {
    use Builtin::*;
    for (positive, negative) in outer_negation_builtin_pairs() {
        assert!(are_complementary(&positive, &negative), "{positive:?}");
        assert!(are_complementary(&negative, &positive), "{negative:?}");
        assert!(!are_complementary(&positive, &positive), "{positive:?}");
        assert!(!are_complementary(&negative, &negative), "{negative:?}");
    }
    assert!(!are_complementary(&Digit, &Word));
    assert!(!are_complementary(&Digit, &Digit));

    let folded = |inner, ascii, negated| CaseFolded {
        inner: Box::new(inner),
        ascii,
        negated,
    };
    for (left, right) in [
        (Digit, AsciiNotDigit),
        (Word, PythonNotWord),
        (Word, DotNetNotWord),
        (Space, PythonNotSpace),
        (UnicodeCategory("L".into()), NotUnicodeCategory("Lu".into())),
        (CategoryMask(1), NotCategoryMask(2)),
        (
            CharRanges(std::rc::Rc::from([('a', 'z')])),
            NotCharRanges(std::rc::Rc::from([('a', 'y')])),
        ),
        (
            folded(UnicodeCategory("Lu".into()), false, false),
            folded(UnicodeCategory("Ll".into()), false, true),
        ),
        (
            folded(UnicodeCategory("Lu".into()), false, false),
            folded(UnicodeCategory("Lu".into()), true, true),
        ),
        (
            folded(UnicodeCategory("Lu".into()), false, false),
            folded(NotUnicodeCategory("Lu".into()), false, false),
        ),
    ] {
        assert!(!are_complementary(&left, &right), "{left:?}, {right:?}");
        assert!(!are_complementary(&right, &left), "{right:?}, {left:?}");
    }
}

fn outer_negation_builtin_pairs() -> Vec<(Builtin, Builtin)> {
    use Builtin::*;
    let ranges: std::rc::Rc<[(char, char)]> =
        std::rc::Rc::from([('\0', '\0'), ('a', 'z'), ('\u{10ffff}', '\u{10ffff}')]);
    let mut pairs = vec![
        (Digit, NotDigit),
        (Word, NotWord),
        (Space, NotSpace),
        (AsciiDigit, AsciiNotDigit),
        (AsciiWord, AsciiNotWord),
        (AsciiSpace, AsciiNotSpace),
        (PythonWord, PythonNotWord),
        (PythonSpace, PythonNotSpace),
        (DotNetWord, DotNetNotWord),
        (
            UnicodeCategory("Lu".into()),
            NotUnicodeCategory("Lu".into()),
        ),
        (CategoryMask(1), NotCategoryMask(1)),
        (CategoryMask(0), NotCategoryMask(0)),
        (
            CharRanges(std::rc::Rc::clone(&ranges)),
            NotCharRanges(ranges),
        ),
        (
            CharRanges(std::rc::Rc::from([])),
            NotCharRanges(std::rc::Rc::from([])),
        ),
    ];
    for ascii in [false, true] {
        let folded = |negated| CaseFolded {
            inner: Box::new(UnicodeCategory("Lu".into())),
            ascii,
            negated,
        };
        pairs.push((folded(false), folded(true)));
    }
    pairs
}

#[test]
fn simple_ranges_and_overlap() {
    assert_eq!(
        simple_ranges(&set_ranges(&[('a', 'c'), ('x', 'z')])).map(Iterator::collect::<Vec<_>>),
        Some(vec![('a', 'c'), ('x', 'z')])
    );
    // Negated -> None.
    let mut neg = set_ranges(&[('a', 'c')]);
    neg.negated = true;
    assert!(simple_ranges(&neg).is_none());
    // Builtin item -> None.
    assert!(simple_ranges(&builtin_class(Builtin::Digit)).is_none());

    assert!(ranges_overlap(
        [('a', 'm')].into_iter(),
        [('h', 'z')].into_iter()
    ));
    assert!(!ranges_overlap(
        [('a', 'c')].into_iter(),
        [('x', 'z')].into_iter()
    ));
    // Touching at a boundary counts as overlap (inclusive ranges).
    assert!(ranges_overlap(
        [('a', 'm')].into_iter(),
        [('m', 'z')].into_iter()
    ));
}

#[test]
fn range_proofs_handle_unordered_nested_and_touching_intervals() {
    let families = [
        vec![],
        vec![('a', 'c'), ('x', 'z')],
        vec![('x', 'z'), ('a', 'c')],
        vec![('a', 'z'), ('c', 'd')],
        vec![('a', 'c'), ('c', 'f')],
        vec![('d', 'w'), ('d', 'w')],
    ];
    for a in &families {
        for b in &families {
            let overlap = ('\0'..='\u{7f}').any(|c| {
                a.iter().any(|&(lo, hi)| lo <= c && c <= hi)
                    && b.iter().any(|&(lo, hi)| lo <= c && c <= hi)
            });
            assert_eq!(
                classes_disjoint(&set_ranges(a), &set_ranges(b)),
                !overlap,
                "{a:?}, {b:?}"
            );
        }
    }
    assert!(node_chars_within(
        &Node::Set(set_ranges(&[('x', 'z'), ('a', 'c')])),
        &set_ranges(&[('a', 'c'), ('x', 'z')]),
    ));
    assert!(node_chars_within(
        &Node::Set(set_ranges(&[('c', 'f')])),
        &set_ranges(&[('a', 'z'), ('c', 'd')]),
    ));
}

#[test]
fn classes_disjoint_cases() {
    // Complementary builtins.
    assert!(classes_disjoint(
        &builtin_class(Builtin::Digit),
        &builtin_class(Builtin::NotDigit)
    ));
    // Disjoint literal ranges.
    assert!(classes_disjoint(
        &set_ranges(&[('a', 'c')]),
        &set_ranges(&[('x', 'z')])
    ));
    assert!(!classes_disjoint(
        &set_ranges(&[('a', 'm')]),
        &set_ranges(&[('h', 'z')])
    ));
    // Literal vs builtin: 'a' is not a digit.
    assert!(classes_disjoint(
        &CharClass::single('a'),
        &builtin_class(Builtin::Digit)
    ));
    assert!(!classes_disjoint(
        &CharClass::single('5'),
        &builtin_class(Builtin::Digit)
    ));
    assert!(classes_disjoint(
        &set_ranges(&[('a', 'z')]),
        &builtin_class(Builtin::Space)
    ));
    assert!(!classes_disjoint(
        &set_ranges(&[('a', 'z'), (' ', ' ')]),
        &builtin_class(Builtin::Space)
    ));
    assert!(!classes_disjoint(
        &set_ranges(&[('α', 'ω')]),
        &builtin_class(Builtin::Space)
    ));
    // Negated single `[^x]` disjoint from positive literal `x`.
    let mut nx = CharClass::single('x');
    nx.negated = true;
    assert!(classes_disjoint(&nx, &CharClass::single('x')));
    assert!(!classes_disjoint(&nx, &CharClass::single('y')));
    // Reversed argument order (positive literal first, negated set second).
    assert!(classes_disjoint(&CharClass::single('x'), &nx));
    assert!(!classes_disjoint(&CharClass::single('y'), &nx));

    // A complement proof is invalid once a union or set operation changes it.
    let mut union = builtin_class(Builtin::Digit);
    union.push_char('a');
    let mut difference = builtin_class(Builtin::Digit);
    difference
        .ops
        .push((SetOp::Difference, CharClass::single('5')));
    for (left, right) in [
        (union, builtin_class(Builtin::NotDigit)),
        (difference, builtin_class(Builtin::Digit)),
    ] {
        assert!(!classes_disjoint(&left, &right));
        assert!(!classes_disjoint(&right, &left));
    }
}

#[test]
fn builtin_subset_rules_hold_for_every_scalar() {
    use crate::char_class::builtin_contains;
    let bases = [
        BaseBuiltin::Digit,
        BaseBuiltin::Word,
        BaseBuiltin::Space,
        BaseBuiltin::AsciiDigit,
        BaseBuiltin::AsciiWord,
        BaseBuiltin::AsciiSpace,
    ];
    let builtins = bases.map(BaseBuiltin::builtin);
    for c in (0..=0x10_ffff).filter_map(char::from_u32) {
        let inside = builtins
            .each_ref()
            .map(|builtin| builtin_contains(builtin, c));
        for (i, a) in bases.into_iter().enumerate() {
            for (j, b) in bases.into_iter().enumerate() {
                let (in_left, in_right) = (inside[i], inside[j]);
                assert!(
                    !builtin_subset(a, b) || !in_left || in_right,
                    "{a:?} ⊆ {b:?} fails at {c:?}"
                );
                assert!(
                    !(builtins_disjoint(a, b) && in_left && in_right),
                    "{a:?} ∩ {b:?} holds {c:?}"
                );
            }
        }
    }
    // A class inside a built-in is disjoint from that built-in's complement.
    assert!(classes_disjoint(
        &builtin_class(Builtin::Digit),
        &builtin_class(Builtin::NotWord)
    ));
    let mut not_word = builtin_class(Builtin::Word);
    not_word.negated = true;
    assert!(classes_disjoint(
        &not_word,
        &builtin_class(Builtin::AsciiDigit)
    ));
    assert!(classes_disjoint(
        &builtin_class(Builtin::Space),
        &builtin_class(Builtin::Digit)
    ));
    assert!(!classes_disjoint(
        &builtin_class(Builtin::Word),
        &builtin_class(Builtin::NotDigit)
    ));
}

#[test]
fn outer_negation_preserves_complement_quadrants() {
    for (positive, negative) in outer_negation_builtin_pairs() {
        for negate_left in [false, true] {
            for negate_right in [false, true] {
                let mut left = builtin_class(positive.clone());
                let mut right = builtin_class(negative.clone());
                left.negated = negate_left;
                right.negated = negate_right;
                // Opposite inner predicates remain complements only when the
                // outer negations agree. Otherwise they denote the same set.
                if negate_left == negate_right {
                    assert!(classes_disjoint(&left, &right), "{left:?}, {right:?}");
                    assert!(classes_disjoint(&right, &left), "{right:?}, {left:?}");
                } else {
                    // An empty predicate is also disjoint from itself.
                    let witnesses = ['\0', 'a', 'A', '5', ' ', '\u{10ffff}'];
                    if witnesses.iter().any(|&c| left.contains(c)) {
                        assert!(!classes_disjoint(&left, &right), "{left:?}, {right:?}");
                        assert!(!classes_disjoint(&right, &left), "{right:?}, {left:?}");
                    }
                }
            }
        }
        for builtin in [positive, negative] {
            let left = builtin_class(builtin.clone());
            let mut right = builtin_class(builtin);
            right.negated = true;
            assert!(classes_disjoint(&left, &right), "{left:?}, {right:?}");
            assert!(classes_disjoint(&right, &left), "{right:?}, {left:?}");
        }
    }
}

#[test]
fn outer_negation_overlap_has_independent_membership_witnesses() {
    for (positive, negative, inside, outside) in [
        (Builtin::Digit, Builtin::NotDigit, '5', 'a'),
        (Builtin::AsciiDigit, Builtin::AsciiNotDigit, '5', '\u{0665}'),
        (Builtin::PythonWord, Builtin::PythonNotWord, '\u{00b2}', '-'),
        (Builtin::DotNetWord, Builtin::DotNetNotWord, '\u{0301}', '-'),
        (
            Builtin::PythonSpace,
            Builtin::PythonNotSpace,
            '\u{001c}',
            'a',
        ),
        (
            Builtin::UnicodeCategory("Lu".into()),
            Builtin::NotUnicodeCategory("Lu".into()),
            'A',
            'a',
        ),
    ] {
        for (negate_left, negate_right, witness) in [(false, true, inside), (true, false, outside)]
        {
            let mut left = builtin_class(positive.clone());
            let mut right = builtin_class(negative.clone());
            left.negated = negate_left;
            right.negated = negate_right;
            assert!(left.contains(witness));
            assert!(right.contains(witness));
            for dir in [Dir::Forward, Dir::Backward] {
                assert!(!content_disjoint_from_following(
                    &left,
                    &Follow::new(&[Node::Set(right.clone())]),
                    dir,
                ));
            }
        }
    }
}

#[test]
fn outer_negation_reduction_retains_required_giveback() {
    for dir in [Dir::Forward, Dir::Backward] {
        for negate_left in [false, true] {
            for negate_right in [false, true] {
                let mut left = builtin_class(Builtin::Digit);
                let mut right = builtin_class(Builtin::NotDigit);
                left.negated = negate_left;
                right.negated = negate_right;
                let repeated = Node::SingleLoop {
                    unit: SingleUnit::Set(left),
                    min: 1,
                    max: u32::MAX,
                    kind: LoopKind::Greedy,
                };
                let nodes = match dir {
                    Dir::Forward => vec![repeated, Node::Set(right), Node::Anchor(AnchorKind::End)],
                    Dir::Backward => {
                        vec![
                            Node::Anchor(AnchorKind::Beginning),
                            Node::Set(right),
                            repeated,
                        ]
                    }
                };
                let reduced = crate::reduce::driver::reduce(Node::Concatenate(nodes), dir);
                let Node::Concatenate(nodes) = reduced else {
                    panic!("expected the loop and required successor to survive");
                };
                let kind = nodes.iter().find_map(|node| match node {
                    Node::SingleLoop { kind, .. } => Some(*kind),
                    _ => None,
                });
                assert_eq!(
                    kind,
                    Some(if negate_left == negate_right {
                        LoopKind::Atomic
                    } else {
                        LoopKind::Greedy
                    }),
                    "{dir:?}, outer negations {negate_left}/{negate_right}: {nodes:?}",
                );
            }
        }
    }
}

#[test]
fn node_edge_class_shapes() {
    assert_eq!(
        node_edge_class(&Node::One('a'), Dir::Forward),
        Some(CharClass::single('a'))
    );
    assert!(
        node_edge_class(&Node::Notone('a'), Dir::Forward)
            .expect("test fixture must compile or produce the expected match")
            .negated
    );
    assert_eq!(
        node_edge_class(&Node::Set(set_ranges(&[('a', 'z')])), Dir::Forward),
        Some(set_ranges(&[('a', 'z')]))
    );
    assert_eq!(
        node_edge_class(&Node::Multi("abc".into()), Dir::Forward),
        Some(CharClass::single('a'))
    );
    assert!(
        node_edge_class(
            &Node::SingleLoop {
                unit: SingleUnit::One('a'),
                min: 1,
                max: 2,
                kind: LoopKind::Greedy
            },
            Dir::Forward
        )
        .is_some()
    );
    // Concatenate with a non-nullable first element.
    assert_eq!(
        node_edge_class(
            &Node::Concatenate(vec![Node::One('a'), Node::One('b')]),
            Dir::Forward
        ),
        Some(CharClass::single('a'))
    );
    // Concatenate whose first element is nullable -> None.
    assert_eq!(
        node_edge_class(
            &Node::Concatenate(vec![
                Node::SingleLoop {
                    unit: SingleUnit::One('a'),
                    min: 0,
                    max: 2,
                    kind: LoopKind::Greedy
                },
                Node::One('b'),
            ]),
            Dir::Forward
        ),
        None
    );
    assert_eq!(
        node_edge_class(&Node::Boundary(BoundaryKind::Boundary), Dir::Forward),
        None
    );
}

#[test]
fn first_required_set_variants() {
    assert!(matches!(
        adjacent_required_set(&Node::One('a'), Dir::Forward),
        FirstSet::Required(Some(_))
    ));
    // Notone -> negated required set.
    match adjacent_required_set(&Node::Notone('a'), Dir::Forward) {
        FirstSet::Required(Some(cc)) => assert!(cc.negated),
        other => panic!("expected required negated set, got {other:?}"),
    }
    // Set -> required set.
    assert!(matches!(
        adjacent_required_set(&Node::Set(set_ranges(&[('a', 'z')])), Dir::Forward),
        FirstSet::Required(Some(_))
    ));
    // Multi -> required set of its first char.
    match adjacent_required_set(&Node::Multi("xyz".into()), Dir::Forward) {
        FirstSet::Required(Some(cc)) => assert_eq!(cc.as_single_char(), Some('x')),
        other => panic!("expected required set, got {other:?}"),
    }
    assert!(matches!(
        adjacent_required_set(&Node::Empty, Dir::Forward),
        FirstSet::Nullable(None)
    ));
    // Min-zero single loop is nullable; min>=1 is required.
    assert!(matches!(
        adjacent_required_set(
            &Node::SingleLoop {
                unit: SingleUnit::One('a'),
                min: 0,
                max: 2,
                kind: LoopKind::Greedy
            },
            Dir::Forward
        ),
        FirstSet::Nullable(Some(_))
    ));
    assert!(matches!(
        adjacent_required_set(
            &Node::SingleLoop {
                unit: SingleUnit::One('a'),
                min: 1,
                max: 2,
                kind: LoopKind::Greedy
            },
            Dir::Forward
        ),
        FirstSet::Required(Some(_))
    ));
    // Zero-width assertions contribute no consuming set.
    assert!(matches!(
        adjacent_required_set(
            &Node::Anchor(crate::ast::AnchorKind::Beginning),
            Dir::Forward
        ),
        FirstSet::Nullable(None)
    ));
    assert!(matches!(
        adjacent_required_set(&Node::Boundary(BoundaryKind::Boundary), Dir::Forward),
        FirstSet::Nullable(None)
    ));
    let through_assertion = Node::Concatenate(vec![
        Node::Lookaround {
            negative: false,
            behind: false,
            child: Box::new(Node::One('b')),
        },
        Node::One('x'),
    ]);
    match adjacent_required_set(&through_assertion, Dir::Forward) {
        FirstSet::Required(Some(cc)) => assert_eq!(cc.as_single_char(), Some('x')),
        other => panic!("expected the set after the assertion, got {other:?}"),
    }
    // Capture / Atomic recurse into the child.
    assert!(matches!(
        adjacent_required_set(
            &Node::Capture {
                number: 1,
                name: None,
                child: Box::new(Node::One('a'))
            },
            Dir::Forward
        ),
        FirstSet::Required(Some(_))
    ));
    assert!(matches!(
        adjacent_required_set(&Node::Atomic(Box::new(Node::One('a'))), Dir::Forward),
        FirstSet::Required(Some(_))
    ));
    // Empty concatenation is nullable.
    assert!(matches!(
        adjacent_required_set(&Node::Concatenate(vec![]), Dir::Forward),
        FirstSet::Nullable(None)
    ));
}

/// The neighbour list is consumed in execution order, which is the reverse of
/// tree order when the matcher runs backwards.
///
/// Only the *nearest* neighbour decides the verdict here -- the walk stops at the
/// first element that must consume a character -- so a list whose two ends disagree
/// pins the direction. Reading this list front-to-back in both directions is the
/// direction-confusion defect this file has produced before, and a single-element
/// list cannot catch it.
#[test]
fn the_neighbour_list_is_walked_in_execution_order() {
    let a = CharClass::single('a');
    let neighbours = [Node::One('a'), Node::One('b')];
    // Forward, the nearest neighbour is the front `a`, which overlaps.
    assert!(!content_disjoint_from_following(
        &a,
        &Follow::new(&neighbours),
        Dir::Forward
    ));
    // Backward, the nearest neighbour is the back `b`, which does not.
    assert!(content_disjoint_from_following(
        &a,
        &Follow::new(&neighbours),
        Dir::Backward
    ));
}

/// A `Multi` presents its last character to a loop on its left, not its first.
#[test]
fn adjacent_set_of_a_literal_run_depends_on_direction() {
    let ab = Node::Multi("ab".into());
    let a = CharClass::single('a');
    // Forward, the edge facing a loop to the left is `a`, which overlaps.
    assert!(!content_disjoint_from_following(
        &a,
        &Follow::new(slice::from_ref(&ab)),
        Dir::Forward
    ));
    // Backward, the edge facing a loop to the right is `b`, which does not.
    assert!(content_disjoint_from_following(
        &a,
        &Follow::new(slice::from_ref(&ab)),
        Dir::Backward
    ));
}

#[test]
fn content_disjoint_from_following_decides_atomicity() {
    // A `\d` content followed by a required non-digit `x` is disjoint.
    let digit = builtin_class(Builtin::Digit);
    assert!(content_disjoint_from_following(
        &digit,
        &Follow::new(&[Node::One('x')]),
        Dir::Forward
    ));
    // Followed by another digit -> not disjoint.
    assert!(!content_disjoint_from_following(
        &digit,
        &Follow::new(&[Node::Set(builtin_class(Builtin::Digit))]),
        Dir::Forward
    ));
    // A nullable following digit (overlapping) blocks atomicity even though it
    // is nullable; a disjoint required token after it then confirms disjoint.
    assert!(!content_disjoint_from_following(
        &digit,
        &Follow::new(&[
            Node::SingleLoop {
                unit: SingleUnit::Set(builtin_class(Builtin::Digit)),
                min: 0,
                max: 2,
                kind: LoopKind::Greedy
            },
            Node::One('x')
        ]),
        Dir::Forward
    ));
    // A nullable non-overlapping token is skipped; the required `x` after is disjoint.
    assert!(content_disjoint_from_following(
        &digit,
        &Follow::new(&[
            Node::SingleLoop {
                unit: SingleUnit::One('z'),
                min: 0,
                max: 2,
                kind: LoopKind::Greedy
            },
            Node::One('x')
        ]),
        Dir::Forward
    ));
    // No following required token -> false.
    assert!(!content_disjoint_from_following(
        &digit,
        &Follow::new(&[]),
        Dir::Forward
    ));
}

#[test]
fn unicode_category_not_wrongly_disjoint_from_non_ascii_literal() {
    // `\p{P}` (all Unicode punctuation) vs a non-ASCII punctuation literal
    // must NOT be reported disjoint: the compile-time membership test is an
    // ASCII approximation, so trusting it would unsoundly atomicize a loop.
    let punct = builtin_class(Builtin::UnicodeCategory("P".into()));
    let non_ascii = CharClass::single('\u{00A1}'); // ¡, category Po
    assert!(!classes_disjoint(&punct, &non_ascii));
    assert!(!classes_disjoint(&non_ascii, &punct));
    // A greedy `\p{P}` loop followed by that literal must stay non-atomic.
    assert!(!content_disjoint_from_following(
        &punct,
        &Follow::new(&[Node::One('\u{00A1}')]),
        Dir::Forward
    ));
}

/// The edge a node presents is the one facing the give-back boundary: its first
/// character going forward, its last going backward. Every shape that can have two
/// different edges must report both.
#[test]
fn node_edge_class_takes_the_edge_the_direction_asks_for() {
    // A literal run: "abc" starts with `a` and ends with `c`.
    let abc = Node::Multi("abc".into());
    assert_eq!(
        node_edge_class(&abc, Dir::Forward),
        Some(CharClass::single('a'))
    );
    assert_eq!(
        node_edge_class(&abc, Dir::Backward),
        Some(CharClass::single('c'))
    );

    // A concatenation: the first element forward, the last backward.
    let cat = Node::Concatenate(vec![Node::One('a'), Node::One('b')]);
    assert_eq!(
        node_edge_class(&cat, Dir::Forward),
        Some(CharClass::single('a'))
    );
    assert_eq!(
        node_edge_class(&cat, Dir::Backward),
        Some(CharClass::single('b'))
    );

    // The nullable-edge bail applies to whichever edge was chosen, not always the
    // first: `a?b` is nullable at its front and `ab?` at its back.
    let opt = |c| Node::SingleLoop {
        unit: SingleUnit::One(c),
        min: 0,
        max: 1,
        kind: LoopKind::Greedy,
    };
    let nullable_front = Node::Concatenate(vec![opt('a'), Node::One('b')]);
    assert_eq!(node_edge_class(&nullable_front, Dir::Forward), None);
    assert_eq!(
        node_edge_class(&nullable_front, Dir::Backward),
        Some(CharClass::single('b'))
    );
    let nullable_back = Node::Concatenate(vec![Node::One('a'), opt('b')]);
    assert_eq!(
        node_edge_class(&nullable_back, Dir::Forward),
        Some(CharClass::single('a'))
    );
    assert_eq!(node_edge_class(&nullable_back, Dir::Backward), None);

    // Direction threads through the transparent wrappers.
    let wrapped = Node::Capture {
        number: 1,
        name: None,
        child: Box::new(Node::Multi("xy".into())),
    };
    assert_eq!(
        node_edge_class(&wrapped, Dir::Forward),
        Some(CharClass::single('x'))
    );
    assert_eq!(
        node_edge_class(&wrapped, Dir::Backward),
        Some(CharClass::single('y'))
    );

    // A single-character node has one edge, so direction cannot matter.
    assert_eq!(
        node_edge_class(&Node::One('a'), Dir::Backward),
        Some(CharClass::single('a'))
    );
}

/// `node_chars_within` is the second of the two disjuncts that let a multi-node
/// loop body be made atomic: every character the body can consume is one it could
/// have started with, so a blocked path has eaten the whole maximal run of that
/// class and has nowhere else to be. It is what keeps `(a+)+b` atomic.
#[test]
fn node_chars_within_admits_only_bodies_confined_to_the_class() {
    let lower = set_ranges(&[('a', 'z')]);

    // Every shape whose character set can be read straight off the tree.
    assert!(node_chars_within(&Node::One('a'), &lower));
    assert!(!node_chars_within(&Node::One('A'), &lower));
    assert!(node_chars_within(&Node::Multi("abc".into()), &lower));
    assert!(
        !node_chars_within(&Node::Multi("abC".into()), &lower),
        "one character outside the class is enough to disqualify a literal run"
    );
    assert!(node_chars_within(
        &Node::Set(set_ranges(&[('b', 'd')])),
        &lower
    ));
    assert!(!node_chars_within(
        &Node::Set(set_ranges(&[('a', '{')])),
        &lower
    ));
    assert!(node_chars_within(
        &Node::SingleLoop {
            unit: SingleUnit::One('q'),
            min: 1,
            max: u32::MAX,
            kind: LoopKind::Greedy,
        },
        &lower
    ));

    // Zero-width nodes consume nothing, so they impose no requirement.
    assert!(node_chars_within(&Node::Empty, &lower));
    assert!(node_chars_within(&Node::Anchor(AnchorKind::Bol), &lower));
    assert!(node_chars_within(
        &Node::Boundary(BoundaryKind::Boundary),
        &lower
    ));
    assert!(
        node_chars_within(
            &Node::Lookaround {
                negative: false,
                behind: false,
                child: Box::new(Node::One('A')),
            },
            &lower
        ),
        "a lookaround consumes nothing, so what it inspects does not matter"
    );

    // Compounds are the conjunction of their parts, in both the sequence and the
    // choice case, and the wrappers are transparent.
    assert!(node_chars_within(
        &Node::Concatenate(vec![Node::One('a'), Node::One('b')]),
        &lower
    ));
    assert!(!node_chars_within(
        &Node::Concatenate(vec![Node::One('a'), Node::One('B')]),
        &lower
    ));
    assert!(node_chars_within(
        &Node::Alternate(vec![Node::One('a'), Node::One('b')]),
        &lower
    ));
    assert!(
        !node_chars_within(
            &Node::Alternate(vec![Node::One('a'), Node::One('B')]),
            &lower
        ),
        "an alternation is only confined if every branch is"
    );
    assert!(node_chars_within(
        &Node::Capture {
            number: 1,
            name: None,
            child: Box::new(Node::One('a')),
        },
        &lower
    ));
    assert!(node_chars_within(
        &Node::Atomic(Box::new(Node::One('a'))),
        &lower
    ));

    // Anything whose set cannot be read off the tree answers `false`, which costs
    // an atomicity opportunity and never soundness.
    assert!(
        !node_chars_within(&Node::Notone('A'), &lower),
        "a negated character spans nearly everything"
    );
    assert!(
        !node_chars_within(
            &Node::Backreference {
                index: 1,
                ignore_case: false,
            },
            &lower
        ),
        "a backreference's text is not known until match time"
    );
    assert!(
        !node_chars_within(&Node::Set(CharClass::builtin(Builtin::Word)), &lower),
        "a builtin is not decidable as plain ranges, so it is refused"
    );
}

/// `node_chars_within` refuses a conditional rather than walking it.
///
/// Both branches would have to be inside `content` for the answer to be `true`,
/// which is decidable -- but the pass only uses this to widen a loop's body, and
/// a conditional never appears there in practice, so the catch-all is the
/// deliberate answer. Asserting it keeps a later "obvious" extension honest: if
/// someone teaches the walk about conditionals, this test tells them the
/// refusal was a choice.
#[test]
fn node_chars_within_refuses_a_conditional() {
    let ab = set_ranges(&[('a', 'b')]);
    // Both branches are well inside `[a-b]`, and the answer is still `false`.
    let inside = Node::BackreferenceConditional {
        index: 1,
        yes: Box::new(Node::One('a')),
        no: Box::new(Node::One('b')),
    };
    assert!(!node_chars_within(&inside, &ab));
    assert!(node_chars_within(&Node::One('a'), &ab));

    let expr = Node::ExpressionConditional {
        cond: Box::new(Node::One('a')),
        yes: Box::new(Node::One('a')),
        no: Box::new(Node::One('b')),
    };
    assert!(!node_chars_within(&expr, &ab));
}
