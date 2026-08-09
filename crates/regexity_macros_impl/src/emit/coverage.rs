//! Probes that exercise helpers reachable only behind heuristics, keeping them
//! covered without contorting the production paths.

use crate::fast_hash::FastHashSet;

use quote::quote;

use crate::ast::{INFINITE, LoopKind, Node, SingleUnit};
use crate::char_class::{CharClass, ClassItem, SetOp};

use super::set::set_literal_info;
use super::*;

#[cfg(test)]
#[expect(clippy::field_reassign_with_default, reason = "test")]
pub(crate) fn coverage_probe_helpers() {
    let rt = quote! { ::regexity };
    let mut pair = CharClass::default();
    pair.items.push(ClassItem::Range('a', 'a'));
    pair.items.push(ClassItem::Range('A', 'A'));

    let mut wide_neg = CharClass::default();
    wide_neg.negated = true;
    wide_neg.items.push(ClassItem::Range('a', 'd'));
    let _ = loop_scan(&SingleUnit::Set(wide_neg));
    let mut three_stops = CharClass::default();
    three_stops.negated = true;
    three_stops.items.push(ClassItem::Range('a', 'c'));
    let _ = loop_scan(&SingleUnit::Set(three_stops));

    let mut letters = CharClass::default();
    letters.items.push(ClassItem::Range('a', 'z'));
    let trailing = Node::Concatenate(vec![
        Node::SingleLoop {
            unit: SingleUnit::Set(letters),
            min: 1,
            max: INFINITE,
            kind: LoopKind::Greedy,
        },
        Node::Set(CharClass::single('q')),
        Node::Set(CharClass::single('z')),
    ]);
    let mut em = Emitter::new(rt.clone(), Dir::Forward, 1);
    let facts = RequiredFacts::analyze(&trailing, em.bytes, true);
    let _ = emit_next_start(&mut em, &trailing, &rt, true, &facts, None);

    let _ = select_inner_literal(vec![(1, "aa".into()), (3, "az".into())], |_| true);
    let _ = detect_reverse_inner(&Node::Concatenate(vec![
        Node::Empty,
        Node::Multi("rare".into()),
    ]));
    let _ = detect_reverse_inner(&Node::Concatenate(vec![
        Node::Backreference {
            index: 1,
            ignore_case: false,
        },
        Node::Multi("rare".into()),
    ]));
    let unsafe_nonnullable = Node::ExpressionConditional {
        cond: Box::new(Node::One('c')),
        yes: Box::new(Node::One('y')),
        no: Box::new(Node::One('n')),
    };
    let _ = detect_reverse_inner(&Node::Concatenate(vec![
        unsafe_nonnullable.clone(),
        Node::Multi("rare".into()),
    ]));
    let _ = backward_safe(&Node::Backreference {
        index: 1,
        ignore_case: false,
    });

    let _ = first_set_bytes(&[]);
    let mut four = CharClass::default();
    four.items.push(ClassItem::Range('a', 'd'));
    let _ = first_set_bytes(&[four]);
    let mut high = CharClass::default();
    high.items.push(ClassItem::Range('\u{80}', '\u{80}'));
    let _ = first_set_bytes(&[high]);
    let mut neg = CharClass::single('x');
    neg.negated = true;
    let _ = class_ascii_ranges_only(&neg);

    let _ = detect_trailing_classpair(&Node::One('x'));
    let _ = detect_trailing_classpair(&Node::Concatenate(vec![Node::One('x')]));
    let _ = detect_trailing_classpair(&Node::Concatenate(vec![
        Node::One('e'),
        Node::One('e'),
        Node::One('z'),
    ]));
    let _ = detect_trailing_classpair(&Node::Concatenate(vec![
        Node::Empty,
        Node::Set(CharClass::single('q')),
        Node::Set(CharClass::single('z')),
    ]));
    let _ = detect_trailing_classpair(&Node::Concatenate(vec![
        Node::Backreference {
            index: 1,
            ignore_case: false,
        },
        Node::Set(CharClass::single('q')),
        Node::Set(CharClass::single('z')),
    ]));
    let _ = detect_trailing_classpair(&Node::Concatenate(vec![
        unsafe_nonnullable,
        Node::Set(CharClass::single('q')),
        Node::Set(CharClass::single('z')),
    ]));
    let _ = firstset_ranges(&[CharClass::default()]);

    let _ = pure_literal(&Node::Concatenate(vec![]));
    let _ = as_pure_literal_set(&Node::Alternate(vec![Node::One('a'), Node::Set(pair)]));
    let ctx = EmitContext {
        runtime_path: super::private_runtime_path(&rt),
        public_runtime_path: rt.clone(),
        ..EmitContext::for_test("ProbeLiteral", "probe")
    };
    let _ = emit_literal_set(&["abc".into()], true, &ctx);
    let rtl_ctx = EmitContext {
        runtime_path: super::private_runtime_path(&rt),
        public_runtime_path: rt.clone(),
        right_to_left: true,
        ..EmitContext::for_test("ProbeRtlLazy", "rtl")
    };
    let rtl_root = Node::SingleLoop {
        unit: SingleUnit::One('a'),
        min: 0,
        max: INFINITE,
        kind: LoopKind::Lazy,
    };
    let _ = emit_regex(&rtl_root, &rtl_ctx.rooted(&rtl_root));

    let root = Node::One('x');
    let component = SetComponent {
        ctx: EmitContext {
            right_to_left: true,
            ..ctx
        }
        .rooted(&root),
        root,
    };
    let _ = set_literal_info(&[component]);
    let root = Node::Alternate(vec![Node::One('a'), Node::One('b')]);
    let component = SetComponent {
        ctx: EmitContext {
            runtime_path: super::private_runtime_path(&rt),
            public_runtime_path: rt,
            capture_count: 1,
            ..EmitContext::for_test("ProbeSet2", "probe2")
        }
        .rooted(&root),
        root,
    };
    let _ = set_literal_info(&[component]);

    // A loop over a class built with set operators: `contains` cannot answer for
    // it, so the ambiguity test has to fall back on assuming the worst.
    let mut with_ops = CharClass::default();
    with_ops.items.push(ClassItem::Range('a', 'c'));
    with_ops
        .ops
        .push((SetOp::Intersection, CharClass::single('b')));
    let mut points = FastHashSet::default();
    collect_memo_points(
        &Node::Concatenate(vec![
            Node::SingleLoop {
                unit: SingleUnit::Set(with_ops),
                min: 0,
                max: INFINITE,
                kind: LoopKind::Greedy,
            },
            Node::One('x'),
        ]),
        &mut points,
    );
    assert_eq!(points.len(), 1);

    // Every ambiguous loop here sits inside the outer loop's body, where
    // memoization is unsound and therefore suppressed. The pre-pass counts
    // enough of them to switch memoization on, emission then places none, and
    // the second pass has to go back and emit the module without it.
    //
    // The points are parked inside a lookahead, which makes the loop body
    // zero-width. That matters twice: the body is nullable, so the loop keeps
    // the progress slot that makes memoizing under it unsound, and its width
    // does not vary, so it is not the kind of loop that switches memoization on
    // by itself and would take this pattern down the other path entirely.
    let repeated = (0..12)
        .flat_map(|_| {
            let mut ab = CharClass::default();
            ab.items.push(ClassItem::Range('a', 'b'));
            let mut bc = CharClass::default();
            bc.items.push(ClassItem::Range('b', 'c'));
            [
                Node::SingleLoop {
                    unit: SingleUnit::Set(ab),
                    min: 0,
                    max: INFINITE,
                    kind: LoopKind::Greedy,
                },
                Node::SingleLoop {
                    unit: SingleUnit::Set(bc),
                    min: 0,
                    max: 1,
                    kind: LoopKind::Greedy,
                },
            ]
        })
        .collect();
    let root = Node::Concatenate(vec![
        Node::Loop {
            child: Box::new(Node::Lookaround {
                negative: false,
                behind: false,
                child: Box::new(Node::Concatenate(repeated)),
            }),
            min: 0,
            max: INFINITE,
            kind: LoopKind::Greedy,
        },
        Node::One('q'),
    ]);
    let ctx = EmitContext::for_test("P", "coverage").rooted(&root);
    let src = emit_regex(&root, &ctx).to_string();
    assert_eq!(src.matches("memo . failed").count(), 0);
}
