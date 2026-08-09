//! Tests for the node-level analyses the emitters build on.
//!
//! Pins the exact return values of these helpers; see the module doc on the
//! parent for why the differential corpus cannot.

use proc_macro2::TokenStream;

use crate::ast::{AnchorKind, BoundaryKind, INFINITE, LoopKind, Node, SingleUnit};
use crate::char_class::{Builtin, CharClass, ClassItem, SetOp};
use crate::emit::*;

use super::support::*;

/// The first-byte set an alternation branch is bucketed by.
///
/// `None` means "could start with anything", which is the safe answer: such a
/// branch is tried in every arm of the switch. A wrong `Some` silently drops
/// the branch from the arms it left out, so the cases that matter here are the
/// ones that must *refuse* to classify.
#[test]
fn branch_first_bytes_classifies_only_what_it_is_sure_of() {
    let bytes = |n: &Node| branch_first_bytes(n);

    assert_eq!(bytes(&Node::One('x')), Some(vec![b'x']));
    assert_eq!(bytes(&Node::Multi("ab".into())), Some(vec![b'a']));
    assert_eq!(
        bytes(&Node::Concatenate(vec![
            Node::Multi("yz".into()),
            Node::One('q')
        ])),
        Some(vec![b'y'])
    );

    // A class contributes every ASCII byte it admits, which is the whole point:
    // `leading_char` refused these outright and so gave up the switch.
    assert_eq!(bytes(&Node::Set(CharClass::single('a'))), Some(vec![b'a']));
    assert_eq!(
        bytes(&Node::Set(cc(false, vec![range('a', 'z')]))),
        Some((b'a'..=b'z').collect())
    );
    assert_eq!(
        bytes(&Node::Concatenate(vec![
            Node::SingleLoop {
                unit: SingleUnit::One('a'),
                min: 0,
                max: INFINITE,
                kind: LoopKind::Greedy,
            },
            Node::One('b'),
        ])),
        Some(vec![b'a', b'b'])
    );

    // A non-ASCII literal has no single leading *byte*, so it is not
    // classified rather than being filed under its first UTF-8 byte.
    assert_eq!(bytes(&Node::One('\u{e9}')), None);

    // An empty concatenation matches the empty string, so no byte test can
    // rule it out.
    assert_eq!(bytes(&Node::Concatenate(vec![])), None);
    assert_eq!(bytes(&Node::Empty), None);
}

#[test]
fn node_nullable_detects_empty_matchers() {
    assert!(!node_nullable(&Node::One('a')));
    assert!(!node_nullable(&Node::Multi("ab".into())));
    assert!(node_nullable(&Node::Empty));
    assert!(node_nullable(&Node::SingleLoop {
        unit: SingleUnit::One('a'),
        min: 0,
        max: INFINITE,
        kind: LoopKind::Greedy,
    }));
}

#[test]
fn set_as_case_pair_only_folds_true_ascii_case_pairs() {
    // A genuine `[Aa]` folds to its lowercase letter.
    assert_eq!(
        set_as_case_pair(&cc(false, vec![range('A', 'A'), range('a', 'a')])),
        Some('a')
    );
    assert_eq!(
        set_as_case_pair(&cc(false, vec![range('z', 'z'), range('Z', 'Z')])),
        Some('z')
    );
    // A range pair like `[a-zA-Z]` is NOT a single-char case pair.
    assert_eq!(
        set_as_case_pair(&cc(false, vec![range('a', 'z'), range('A', 'Z')])),
        None
    );
    // A negated set is never a case pair.
    assert_eq!(
        set_as_case_pair(&cc(true, vec![range('A', 'A'), range('a', 'a')])),
        None
    );
    // Two different non-case-equivalent letters are not a pair.
    assert_eq!(
        set_as_case_pair(&cc(false, vec![range('a', 'a'), range('b', 'b')])),
        None
    );
    // The same letter twice is not a pair (must differ by case only).
    assert_eq!(
        set_as_case_pair(&cc(false, vec![range('a', 'a'), range('a', 'a')])),
        None
    );
    // Non-alphabetic single chars are not a case pair.
    assert_eq!(
        set_as_case_pair(&cc(false, vec![range('1', '1'), range('2', '2')])),
        None
    );
    // A set with more or fewer than two items is not a pair.
    assert_eq!(set_as_case_pair(&cc(false, vec![range('a', 'a')])), None);
    // A case pair carrying a subtraction is rejected.
    let mut sub = cc(false, vec![range('A', 'A'), range('a', 'a')]);
    sub.ops.push((SetOp::Difference, CharClass::single('a')));
    assert_eq!(set_as_case_pair(&sub), None);
}

#[test]
fn extract_lit_collects_leading_literal_chars() {
    assert_eq!(extract_lit(&Node::One('a')), Some((vec!['a'], false)));
    assert_eq!(
        extract_lit(&Node::Multi("ab".into())),
        Some((vec!['a', 'b'], false))
    );
    // A case-pair set folds to one ci char.
    assert_eq!(
        extract_lit(&Node::Set(cc(
            false,
            vec![range('A', 'A'), range('a', 'a')]
        ))),
        Some((vec!['a'], true))
    );
    assert_eq!(
        extract_lit(&Node::Set(cc(
            false,
            vec![range('Ш', 'Ш'), range('ш', 'ш')]
        ))),
        Some((vec!['Ш'], true))
    );
    assert_eq!(
        extract_lit(&Node::Set(cc(
            false,
            vec![range('С', 'С'), range('с', 'с'), range('ᲃ', 'ᲃ')]
        ))),
        Some((vec!['С'], true))
    );
    // A non-case-pair set yields no literal.
    assert_eq!(extract_lit(&Node::Set(CharClass::single('a'))), None);
    assert_eq!(
        extract_lit(&Node::Capture {
            number: 1,
            name: None,
            child: Box::new(Node::One('a')),
        }),
        Some((vec!['a'], false))
    );
    assert_eq!(
        extract_lit(&Node::Atomic(Box::new(Node::Multi("ab".into())))),
        Some((vec!['a', 'b'], false))
    );
    // Concatenation collects the leading literal run and stops at the first
    // non-literal.
    assert_eq!(
        extract_lit(&Node::Concatenate(vec![
            Node::One('a'),
            Node::One('b'),
            Node::Set(CharClass::single('z'))
        ])),
        Some((vec!['a', 'b'], false))
    );
    assert_eq!(
        extract_lit(&Node::Concatenate(vec![
            Node::One('a'),
            Node::Multi("bc".into())
        ])),
        Some((vec!['a', 'b', 'c'], false))
    );
    // A leading boundary/anchor is skipped only while nothing has been collected.
    assert_eq!(
        extract_lit(&Node::Concatenate(vec![
            Node::Boundary(BoundaryKind::Boundary),
            Node::One('a')
        ])),
        Some((vec!['a'], false))
    );
    // A mid-run boundary stops collection (guard `out.is_empty()` is false).
    assert_eq!(
        extract_lit(&Node::Concatenate(vec![
            Node::One('a'),
            Node::Boundary(BoundaryKind::Boundary),
            Node::One('b')
        ])),
        Some((vec!['a'], false))
    );
    // A case-pair set inside a run folds and continues.
    assert_eq!(
        extract_lit(&Node::Concatenate(vec![
            Node::Set(cc(false, vec![range('H', 'H'), range('h', 'h')])),
            Node::One('i'),
        ])),
        Some((vec!['h', 'i'], true))
    );
    // Nothing to collect.
    assert_eq!(extract_lit(&Node::Notone('a')), None);
}

#[test]
fn leading_literal_set_groups_alternation_literals() {
    assert_eq!(
        leading_literal_set(&Node::Alternate(vec![Node::One('a'), Node::One('b')])),
        Some((vec!["a".to_string(), "b".to_string()], false))
    );
    assert_eq!(
        leading_literal_set(&Node::Multi("abc".into())),
        Some((vec!["abc".to_string()], false))
    );
    // A case-pair-led branch marks the whole set ci.
    assert_eq!(
        leading_literal_set(&Node::Alternate(vec![
            Node::Set(cc(false, vec![range('H', 'H'), range('h', 'h')])),
            Node::One('x'),
        ])),
        Some((vec!["h".to_string(), "x".to_string()], true))
    );
    // A branch with no literal aborts the whole set.
    assert_eq!(
        leading_literal_set(&Node::Alternate(vec![Node::One('a'), Node::Notone('b')])),
        None
    );
}

#[test]
fn anchored_to_start_detects_start_anchors() {
    assert!(anchored_to_start(&Node::Anchor(AnchorKind::Beginning)));
    assert!(anchored_to_start(&Node::Anchor(AnchorKind::Start)));
    assert!(anchored_to_start(&Node::Concatenate(vec![
        Node::Anchor(AnchorKind::Beginning),
        Node::One('a'),
    ])));
    assert!(anchored_to_start(&Node::Capture {
        number: 1,
        name: None,
        child: Box::new(Node::Anchor(AnchorKind::Beginning)),
    }));
    assert!(anchored_to_start(&Node::Atomic(Box::new(Node::Anchor(
        AnchorKind::Start
    )))));
    // Non-start anchors and plain literals are not start-anchored.
    assert!(!anchored_to_start(&Node::One('a')));
    assert!(!anchored_to_start(&Node::Anchor(AnchorKind::End)));
    assert!(!anchored_to_start(&Node::Concatenate(vec![Node::One('a')])));
}

#[test]
fn leading_literal_extracts_required_prefix() {
    assert_eq!(leading_literal(&Node::One('a')), Some(vec!['a']));
    assert_eq!(
        leading_literal(&Node::Multi("ab".into())),
        Some(vec!['a', 'b'])
    );
    assert_eq!(
        leading_literal(&Node::Concatenate(vec![
            Node::One('a'),
            Node::Multi("bc".into())
        ])),
        Some(vec!['a', 'b', 'c'])
    );
    assert_eq!(
        leading_literal(&Node::Capture {
            number: 1,
            name: None,
            child: Box::new(Node::One('a')),
        }),
        Some(vec!['a'])
    );
    assert_eq!(
        leading_literal(&Node::Atomic(Box::new(Node::One('a')))),
        Some(vec!['a'])
    );
    // A leading boundary is skipped; a mid-run boundary stops collection.
    assert_eq!(
        leading_literal(&Node::Concatenate(vec![
            Node::Boundary(BoundaryKind::Boundary),
            Node::One('a')
        ])),
        Some(vec!['a'])
    );
    assert_eq!(
        leading_literal(&Node::Concatenate(vec![
            Node::One('a'),
            Node::Boundary(BoundaryKind::Boundary),
            Node::One('b')
        ])),
        Some(vec!['a'])
    );
    assert_eq!(leading_literal(&Node::Set(CharClass::single('a'))), None);
}

#[test]
fn required_ascii_bytes_intersect_alternatives_and_ignore_optional_text() {
    let root = Node::Alternate(vec![
        Node::Concatenate(vec![
            Node::Multi("AKIA".into()),
            Node::SingleLoop {
                unit: SingleUnit::One('x'),
                min: 0,
                max: 4,
                kind: LoopKind::Greedy,
            },
        ]),
        Node::Concatenate(vec![
            Node::Multi("prefix".into()),
            Node::Multi("AROA".into()),
        ]),
    ]);

    assert_eq!(
        required_ascii_bytes(&root),
        std::collections::HashSet::from([b'A'])
    );
}

#[test]
fn first_chars_supersets_possible_starts() {
    assert_eq!(
        first_chars(&Node::One('a')),
        Some(vec![CharClass::single('a')])
    );
    assert_eq!(
        first_chars(&Node::Notone('a')),
        Some(vec![cc(true, vec![range('a', 'a')])])
    );
    assert_eq!(
        first_chars(&Node::Set(cc(false, vec![range('a', 'z')]))),
        Some(vec![cc(false, vec![range('a', 'z')])])
    );
    assert_eq!(
        first_chars(&Node::Multi("xy".into())),
        Some(vec![CharClass::single('x')])
    );
    assert_eq!(
        first_chars(&Node::Capture {
            number: 1,
            name: None,
            child: Box::new(Node::One('a')),
        }),
        Some(vec![CharClass::single('a')])
    );
    // Zero-width nodes contribute an empty set (allow looking past them).
    assert_eq!(
        first_chars(&Node::Anchor(AnchorKind::Beginning)),
        Some(vec![])
    );
    assert_eq!(
        first_chars(&Node::Boundary(BoundaryKind::Boundary)),
        Some(vec![])
    );
    // Alternation unions each branch's first set.
    assert_eq!(
        first_chars(&Node::Alternate(vec![Node::One('a'), Node::One('b')])),
        Some(vec![CharClass::single('a'), CharClass::single('b')])
    );
    // Concatenation stops at the first non-nullable node.
    assert_eq!(
        first_chars(&Node::Concatenate(vec![Node::One('a'), Node::One('b')])),
        Some(vec![CharClass::single('a')])
    );
    // A concatenation that is nullable throughout runs off the end and
    // constrains nothing, which is not the same as having no first set at all.
    assert_eq!(
        first_chars(&Node::Concatenate(vec![Node::Empty])),
        Some(vec![])
    );
    // A single-char loop contributes the loop unit's class (the `SingleLoop` arm).
    assert_eq!(
        first_chars(&Node::SingleLoop {
            unit: SingleUnit::One('a'),
            min: 0,
            max: INFINITE,
            kind: LoopKind::Greedy,
        }),
        Some(vec![CharClass::single('a')])
    );
    // A general loop delegates to its child's first set (the `Loop` arm).
    assert_eq!(
        first_chars(&Node::Loop {
            child: Box::new(Node::One('b')),
            min: 1,
            max: INFINITE,
            kind: LoopKind::Greedy,
        }),
        Some(vec![CharClass::single('b')])
    );
}

#[test]
fn compute_start_opt_selects_the_expected_strategy() {
    // Start-anchored.
    assert_eq!(
        compute_start_opt(
            &Node::Concatenate(vec![Node::Anchor(AnchorKind::Beginning), Node::One('a')]),
            false
        ),
        StartOpt::AnchoredStart
    );
    // Single case-sensitive literal -> memmem.
    assert_eq!(
        compute_start_opt(&Node::Multi("foo".into()), false),
        StartOpt::Literal(vec!['f', 'o', 'o'])
    );
    // Alternation of literals -> Aho-Corasick set.
    assert_eq!(
        compute_start_opt(
            &Node::Alternate(vec![Node::One('a'), Node::One('b')]),
            false
        ),
        StartOpt::Literals {
            literals: vec!["a".to_string(), "b".to_string()],
            ci: false
        }
    );
    // A leading class that is not a literal -> first-set scan.
    assert_eq!(
        compute_start_opt(
            &Node::Concatenate(vec![
                Node::Set(cc(false, vec![range('x', 'y')])),
                Node::One('z'),
            ]),
            false
        ),
        StartOpt::FirstSet(vec![cc(false, vec![range('x', 'y')])])
    );
}

#[test]
fn range_match_arms_render_singletons_and_ranges() {
    let norm = |arms: Vec<TokenStream>| -> Vec<String> {
        arms.iter()
            .map(|t| t.to_string().replace(' ', ""))
            .collect()
    };
    // A proper range yields `lo..=hi`; deleting the whole fn (-> vec![] /
    // vec![Default]) drops or blanks the arm.
    assert_eq!(
        norm(range_match_arms(&[('a', 'z')])),
        vec!["'a'..='z'".to_string()]
    );
    // A single-char range (`lo == hi`) becomes a bare char; the `==`->`!=` flip
    // would emit `'a'..='a'` here and a bare char for the real range below.
    assert_eq!(
        norm(range_match_arms(&[('a', 'a')])),
        vec!["'a'".to_string()]
    );
    assert_eq!(
        norm(range_match_arms(&[('a', 'a'), ('0', '9')])),
        vec!["'a'".to_string(), "'0'..='9'".to_string()]
    );
}

/// The two conditional forms over the same pair of branches, so a test can
/// assert both without writing the shape twice.
fn conditionals(cond: Node, yes: Node, no: Node) -> [Node; 2] {
    [
        Node::BackreferenceConditional {
            index: 1,
            yes: Box::new(yes.clone()),
            no: Box::new(no.clone()),
        },
        Node::ExpressionConditional {
            cond: Box::new(cond),
            yes: Box::new(yes),
            no: Box::new(no),
        },
    ]
}

#[test]
fn has_choice_point_looks_in_every_arm_of_a_conditional() {
    // A greedy `a*` is a choice point; a bare literal is not.
    let star = || Node::SingleLoop {
        unit: SingleUnit::One('a'),
        min: 0,
        max: INFINITE,
        kind: LoopKind::Greedy,
    };
    let lit = || Node::One('b');

    // Neither branch nor condition offers one.
    for n in conditionals(lit(), lit(), lit()) {
        assert!(!has_choice_point(&n, Dir::Forward), "{n:?}");
    }
    // In `yes` only, then in `no` only: an arm that reads one branch twice
    // misses whichever it dropped.
    for n in conditionals(lit(), star(), lit()) {
        assert!(has_choice_point(&n, Dir::Forward), "{n:?}");
    }
    for n in conditionals(lit(), lit(), star()) {
        assert!(has_choice_point(&n, Dir::Forward), "{n:?}");
    }
    // In the condition only. The backreference form has no condition subtree,
    // so it must still answer `false` here while the expression form answers
    // `true` -- this is the pair that distinguishes the two arms.
    let [bref, expr] = conditionals(star(), lit(), lit());
    assert!(!has_choice_point(&bref, Dir::Forward));
    assert!(has_choice_point(&expr, Dir::Forward));
}

/// [`fixed_byte_width`] over every shape it decides, in both modes.
///
/// A wrong answer here is a *miscompile*, not an error: the width picks between
/// two valid emitted shapes, so a pattern that is silently given a fixed width
/// it does not have reads the wrong number of bytes and both spellings compile.
/// `None` -- "not known to be fixed" -- is always safe, so every case below
/// pairs a `Some` with the nearest shape that must answer `None`.
#[test]
fn fixed_byte_width_decides_the_shapes_it_can_and_refuses_the_rest() {
    let ascii = || Node::Set(cc(false, vec![range('a', 'z')]));
    // Two-byte range: `é` and `ÿ` are both two bytes in UTF-8.
    let two_byte = || Node::Set(cc(false, vec![range('\u{e9}', '\u{ff}')]));
    // Spans the 1/2-byte boundary, so there is no shared width.
    let mixed = || Node::Set(cc(false, vec![range('a', '\u{e9}')]));

    // Zero-width nodes.
    assert_eq!(fixed_byte_width(&Node::Empty, false), Some(0));
    assert_eq!(
        fixed_byte_width(&Node::Anchor(AnchorKind::Beginning), false),
        Some(0)
    );
    assert_eq!(
        fixed_byte_width(&Node::Boundary(BoundaryKind::Boundary), false),
        Some(0)
    );

    // A literal character is its UTF-8 length in character mode and one unit in
    // byte mode; `Notone` matched *something*, of unknown width, unless the
    // matcher reads raw bytes.
    assert_eq!(fixed_byte_width(&Node::One('a'), false), Some(1));
    assert_eq!(fixed_byte_width(&Node::One('\u{e9}'), false), Some(2));
    assert_eq!(fixed_byte_width(&Node::One('\u{4e2d}'), false), Some(3));
    assert_eq!(fixed_byte_width(&Node::One('\u{1d51e}'), false), Some(4));
    assert_eq!(fixed_byte_width(&Node::One('\u{1d51e}'), true), Some(1));
    assert_eq!(fixed_byte_width(&Node::Notone('a'), false), None);
    assert_eq!(fixed_byte_width(&Node::Notone('a'), true), Some(1));

    // A multi-character literal is bytes in character mode and characters in
    // byte mode, which differ exactly when it is not ASCII.
    let multi = Node::Multi("a\u{e9}c".into());
    assert_eq!(fixed_byte_width(&multi, false), Some(4));
    assert_eq!(fixed_byte_width(&multi, true), Some(3));

    // A class has a width only when all of its members share one.
    assert_eq!(fixed_byte_width(&ascii(), false), Some(1));
    assert_eq!(fixed_byte_width(&two_byte(), false), Some(2));
    assert_eq!(fixed_byte_width(&mixed(), false), None);
    // ...and in byte mode it is one byte whatever it holds.
    assert_eq!(fixed_byte_width(&mixed(), true), Some(1));
    // A negated class accepts almost everything, and a class with set
    // operations is not walked at all.
    assert_eq!(
        fixed_byte_width(&Node::Set(cc(true, vec![range('a', 'z')])), false),
        None
    );
    assert_eq!(
        fixed_byte_width(
            &Node::Set(CharClass {
                negated: false,
                items: vec![range('a', 'z')],
                ops: vec![(SetOp::Intersection, CharClass::builtin(Builtin::Word))],
            }),
            false
        ),
        None
    );
    // A builtin is not a plain range, so it has no decidable shared width.
    assert_eq!(
        fixed_byte_width(
            &Node::Set(cc(false, vec![ClassItem::Builtin(Builtin::Word)])),
            false
        ),
        None
    );

    // Concatenation sums, and one unknown child poisons the sum.
    assert_eq!(
        fixed_byte_width(&Node::Concatenate(vec![Node::One('a'), two_byte()]), false),
        Some(3)
    );
    assert_eq!(
        fixed_byte_width(&Node::Concatenate(vec![Node::One('a'), mixed()]), false),
        None
    );

    // Alternation needs every branch to agree, and it must compare *all* of
    // them, not just the first pair.
    assert_eq!(
        fixed_byte_width(
            &Node::Alternate(vec![Node::One('a'), ascii(), Node::One('z')]),
            false
        ),
        Some(1)
    );
    assert_eq!(
        fixed_byte_width(
            &Node::Alternate(vec![Node::One('a'), Node::One('b'), two_byte()]),
            false
        ),
        None
    );

    // Captures and atomic groups are transparent; a lookaround consumes nothing.
    let wrapped = Node::Capture {
        number: 1,
        name: None,
        child: Box::new(Node::Atomic(Box::new(two_byte()))),
    };
    assert_eq!(fixed_byte_width(&wrapped, false), Some(2));
    assert_eq!(
        fixed_byte_width(
            &Node::Lookaround {
                behind: true,
                negative: false,
                child: Box::new(Node::Multi("abc".into())),
            },
            false
        ),
        Some(0)
    );

    // An exact repeat multiplies; an inexact one has no fixed width at all.
    let rep = |min, max, unit| Node::SingleLoop {
        unit,
        min,
        max,
        kind: LoopKind::Greedy,
    };
    assert_eq!(
        fixed_byte_width(&rep(3, 3, SingleUnit::One('\u{e9}')), false),
        Some(6)
    );
    assert_eq!(
        fixed_byte_width(&rep(3, 3, SingleUnit::One('\u{e9}')), true),
        Some(3)
    );
    assert_eq!(
        fixed_byte_width(&rep(2, 3, SingleUnit::One('a')), false),
        None
    );
    assert_eq!(
        fixed_byte_width(&rep(3, INFINITE, SingleUnit::One('a')), false),
        None
    );
    // A `Notone` unit is one byte in byte mode and undecidable otherwise --
    // the `_` arm of the per-unit match, which the two `SingleUnit::One` and
    // `SingleUnit::Set` arms above do not reach.
    assert_eq!(
        fixed_byte_width(&rep(2, 2, SingleUnit::Notone('a')), true),
        Some(2)
    );
    assert_eq!(
        fixed_byte_width(&rep(2, 2, SingleUnit::Notone('a')), false),
        None
    );
    // A `Set` unit goes through the same shared-width test as a bare class.
    assert_eq!(
        fixed_byte_width(
            &rep(
                2,
                2,
                SingleUnit::Set(cc(false, vec![range('\u{e9}', '\u{ff}')]))
            ),
            false
        ),
        Some(4)
    );
    assert_eq!(
        fixed_byte_width(
            &rep(2, 2, SingleUnit::Set(cc(false, vec![range('a', '\u{e9}')]))),
            false
        ),
        None
    );

    // A general `Loop` multiplies its child's width, and only when exact.
    let loop_of = |min, max| Node::Loop {
        child: Box::new(Node::Multi("ab".into())),
        min,
        max,
        kind: LoopKind::Greedy,
    };
    assert_eq!(fixed_byte_width(&loop_of(3, 3), false), Some(6));
    assert_eq!(fixed_byte_width(&loop_of(2, 3), false), None);

    // A backreference replays text of unknown length, in either mode.
    let br = Node::Backreference {
        index: 1,
        ignore_case: false,
    };
    assert_eq!(fixed_byte_width(&br, false), None);
    assert_eq!(fixed_byte_width(&br, true), None);
}

/// `[ab]+` as a greedy unbounded single loop.
fn ab_plus() -> Node {
    Node::SingleLoop {
        unit: SingleUnit::Set(cc(false, vec![range('a', 'b')])),
        min: 1,
        max: INFINITE,
        kind: LoopKind::Greedy,
    }
}

fn capture(number: u32, child: Node) -> Node {
    Node::Capture {
        number,
        name: None,
        child: Box::new(child),
    }
}

fn backref(index: u32) -> Node {
    Node::Backreference {
        index,
        ignore_case: false,
    }
}

fn unsound_set(root: &Node) -> std::collections::HashSet<*const Node> {
    let mut out = std::collections::HashSet::new();
    collect_memo_unsound(root, &std::collections::HashSet::new(), &mut out);
    out
}

#[test]
fn a_loop_that_rewrites_its_group_before_reading_it_keeps_its_memo_point() {
    // `(?:([ab]+)\1)+c`: the body writes group 1 and only then reads it, so no
    // slot is live at the loop's re-entry and the point is keyed by position
    // alone after all. This is the pattern that took 395 s on 64 bytes.
    let body = Node::Concatenate(vec![capture(1, ab_plus()), backref(1)]);
    let looped = Node::Loop {
        child: Box::new(body),
        min: 1,
        max: INFINITE,
        kind: LoopKind::Greedy,
    };
    let root = Node::Concatenate(vec![looped, Node::One('c')]);
    let out = unsound_set(&root);

    let Node::Concatenate(top) = &root else {
        unreachable!()
    };
    assert!(!out.contains(&std::ptr::from_ref(&top[0])), "loop re-entry");

    // The single loop *inside* the capture is a different matter: it sits
    // between that group's open and its close, so two visits to it at one
    // position can have begun the group in different places and would go on to
    // write different text into the slot the backreference reads.
    let Node::Loop { child, .. } = &top[0] else {
        unreachable!()
    };
    let Node::Concatenate(inner) = child.as_ref() else {
        unreachable!()
    };
    let Node::Capture { child: run, .. } = &inner[0] else {
        unreachable!()
    };
    assert!(
        out.contains(&std::ptr::from_ref(run.as_ref())),
        "inside the capture"
    );
}

#[test]
fn a_group_read_later_shuts_every_point_before_it() {
    // `([ab]+)([ab]+)([ab]+)\1\2\3c`, the pattern COR1's growth anchor drives.
    // Nothing before the last backreference survives, and that is why this one
    // stays `O(n^4)` while `(?:([ab]+)\1)+c` collapses: a capture's close writes
    // `(start, pos)`, and `start` comes from the open, which is upstream of every
    // vertex inside the group. Two visits to such a vertex at one position -- and
    // the table is shared across start positions, so there are two -- can have
    // begun the group in different places. The close is only an overwrite for
    // something that has the open ahead of it as well, which is what
    // `backref_live_in` models and what the walk into a `Capture` declines to.
    let root = Node::Concatenate(vec![
        capture(1, ab_plus()),
        capture(2, ab_plus()),
        capture(3, ab_plus()),
        backref(1),
        backref(2),
        backref(3),
        Node::One('c'),
    ]);
    let out = unsound_set(&root);
    let Node::Concatenate(top) = &root else {
        unreachable!()
    };
    let group_run = |i: usize| {
        let Node::Capture { child, .. } = &top[i] else {
            unreachable!()
        };
        std::ptr::from_ref(child.as_ref())
    };
    for (i, group) in top.iter().take(3).enumerate() {
        assert!(out.contains(&group_run(i)), "loop in group {}", i + 1);
        assert!(out.contains(&std::ptr::from_ref(group)), "group {}", i + 1);
    }
    // Past the last read there is nothing left to be wrong about.
    assert!(out.contains(&std::ptr::from_ref(&top[4])), "before `\\3`");
    assert!(!out.contains(&std::ptr::from_ref(&top[5])), "at `\\3`");
    assert!(!out.contains(&std::ptr::from_ref(&top[6])), "at `c`");
}

#[test]
fn a_pattern_with_no_backreference_has_nothing_unsound() {
    let root = Node::Concatenate(vec![
        capture(1, ab_plus()),
        Node::Alternate(vec![Node::One('a'), Node::Multi("ab".into())]),
        Node::One('c'),
    ]);
    assert!(unsound_set(&root).is_empty());
}

#[test]
fn a_lookaround_and_a_conditional_do_not_kill_a_slot() {
    // A lookaround's captures outlive it in some dialects, so a write inside
    // one is not allowed to count as the overwrite that makes a slot dead.
    let root = Node::Concatenate(vec![
        ab_plus(),
        Node::Lookaround {
            negative: false,
            behind: false,
            child: Box::new(capture(1, ab_plus())),
        },
        backref(1),
    ]);
    let out = unsound_set(&root);
    let Node::Concatenate(top) = &root else {
        unreachable!()
    };
    assert!(out.contains(&std::ptr::from_ref(&top[0])), "leading loop");

    // Testing whether a group participated reads it just as replaying it does.
    let root = Node::Concatenate(vec![
        ab_plus(),
        Node::BackreferenceConditional {
            index: 1,
            yes: Box::new(Node::One('y')),
            no: Box::new(Node::One('n')),
        },
    ]);
    let out = unsound_set(&root);
    let Node::Concatenate(top) = &root else {
        unreachable!()
    };
    assert!(
        out.contains(&std::ptr::from_ref(&top[0])),
        "conditional read"
    );
}

/// `first_chars` says "forward-only" in its doc; this is what makes that a claim
/// the compiler runs rather than a comment.
///
/// The claim has teeth only if the function actually distinguishes the two ends
/// of a pattern. Mirroring reverses execution order and nothing else, so a helper
/// that answered the same for a tree and its mirror would be reading something
/// that is not "the start" at all -- and the backward-walking consumer in
/// `detect_reverse_inner` would be silently fed a fact with no direction in it.
///
/// **What this does and does not add.** It guards one specific future edit: making
/// `first_chars` direction-blind, most plausibly by over-approximating to "the
/// characters at either end" in the name of safety. It is not claimed to catch
/// mutations that `first_chars_supersets_possible_starts` misses -- any edit that
/// collapses the two ends also moves a pinned value, so that test fails too. An
/// inequality is hard to break locally; its value is stating the direction
/// contract where a reader and a future editor will meet it, not extra detection.
/// The pinned test remains the one measuring *what* the answers are.
///
/// Each case below begins and ends with a different character, so the forward and
/// backward starting sets are disjoint and the difference cannot be a rounding of
/// some superset.
///
/// The comparison is on the classes as an unordered *set*. Comparing the returned
/// `Vec` in order would let the degeneracy through: an "either end" union answers
/// `[a, z]` forward and `[z, a]` mirrored, which are unequal as vectors and equal
/// as start sets. That version of this test passed the sabotage it exists for.
#[test]
fn first_chars_is_a_forward_only_fact() {
    use crate::reduce::mirror;

    let cases = vec![
        Node::Multi("ab".into()),
        Node::Concatenate(vec![Node::One('a'), Node::One('b')]),
        Node::Concatenate(vec![
            Node::Multi("ab".into()),
            Node::Set(CharClass::single('z')),
        ]),
        Node::Alternate(vec![
            Node::Multi("ax".into()),
            Node::Concatenate(vec![Node::One('b'), Node::One('y')]),
        ]),
    ];

    for node in &cases {
        let flipped = mirror(node);
        assert_ne!(&flipped, node, "case must be moved by mirroring: {node:?}");

        let as_set = |n: &Node| {
            let mut classes: Vec<String> = first_chars(n)
                .expect("start set must be determinable")
                .iter()
                .map(|cc| format!("{cc:?}"))
                .collect();
            classes.sort_unstable();
            classes.dedup();
            classes
        };
        assert_ne!(
            as_set(node),
            as_set(&flipped),
            "first_chars must read the forward start, not both ends alike: {node:?}"
        );
    }
}
