//! The internal parse -> reduce -> emit pipeline, asserted on shapes.
//!
//! Pattern *behaviour* is not asserted here -- this crate only produces token
//! streams and cannot run a matcher. The reduce/emit corpus that used to live
//! here as a compiles-without-error sweep is in `regexity_tests::specs`, where
//! every pattern carries haystack expectations and an oracle.

use crate::RegexBuilder;
use crate::ast::{AnchorKind, BoundaryKind, INFINITE, LoopKind, Node, SingleUnit};
use crate::char_class::{
    Builtin, CharClass, ClassItem, SetOp, ascii_case_variants, builtin_contains, case_variants,
};
use crate::dialect::Dialect;
use crate::dir::Dir;
use crate::emit::emit_regex;
use crate::reduce::{min_length, reduce};

use super::support::*;

#[test]
fn charclass_membership_helpers() {
    for (builtin, yes, no) in [
        (Builtin::Digit, '5', 'x'),
        (Builtin::NotDigit, 'x', '5'),
        (Builtin::Word, '_', '-'),
        (Builtin::NotWord, '-', '_'),
        (Builtin::Space, ' ', 'x'),
        (Builtin::NotSpace, 'x', ' '),
        (Builtin::AsciiDigit, '5', 'x'),
        (Builtin::AsciiNotDigit, 'x', '5'),
        (Builtin::AsciiWord, '_', '-'),
        (Builtin::AsciiNotWord, '-', '_'),
        (Builtin::AsciiSpace, '\n', 'x'),
        (Builtin::AsciiNotSpace, 'x', '\n'),
        (Builtin::UnicodeCategory("Lu".into()), 'A', 'a'),
        (Builtin::NotUnicodeCategory("Lu".into()), 'a', 'A'),
        (Builtin::CharRanges(vec![('a', 'c')]), 'b', 'z'),
        (Builtin::NotCharRanges(vec![('a', 'c')]), 'z', 'b'),
    ] {
        assert!(builtin_contains(&builtin, yes));
        assert!(!builtin_contains(&builtin, no));
    }

    for (name, ch) in [
        ("Alphabetic", 'A'),
        ("White_Space", ' '),
        ("Uppercase", 'A'),
        ("Lowercase", 'a'),
        ("ASCII_Hex_Digit", 'A'),
        ("Alphanumeric", 'A'),
    ] {
        assert!(builtin_contains(&Builtin::UnicodeCategory(name.into()), ch));
    }
    assert!(builtin_contains(&Builtin::Digit, '٣'));

    let mut cc = CharClass::default();
    cc.items.push(ClassItem::Range('a', 'c'));
    cc.ops.push((SetOp::Difference, CharClass::single('b')));
    assert!(cc.contains('a'));
    assert!(!cc.contains('b'));
    let mut negated_empty = CharClass::default();
    negated_empty.negated = true;
    assert!(negated_empty.contains('x'));

    assert!(case_variants('A').contains(&'a'));
    assert_eq!(ascii_case_variants('A'), vec!['A', 'a']);
    assert_eq!(ascii_case_variants('1'), vec!['1']);
}

// Characterises `reduce`: every case below pins the exact `Node` the rewriter is
// expected to produce, so a change in any reduction rule fails with a readable
// diff rather than passing silently.
//
// Split by behaviour rather than swept in one function. It used to be a single
// 523-line `#[test]`, which cost two things: a failure named the pass that broke
// rather than the rule that regressed, and the first failing assertion masked
// every rule after it -- so a change touching several rules reported one of
// them, was fixed, and reported the next. Each `#[test]` below runs and reports
// independently.

/// The probe helpers exist so that inherently untestable code -- `Debug`
/// impls, exhaustive `match` arms over private enums -- is still executed.
/// Nothing here asserts; running without panicking is the whole claim.
#[test]
fn the_reduction_and_emission_coverage_probes_execute() {
    crate::emit::coverage_probe_helpers();

    crate::parser::coverage_probe_helpers();

    crate::reduce::coverage_probe_helpers();
}

#[test]
fn an_alternation_with_no_branches_is_unmatchable() {
    assert!(matches!(Node::alternate(Vec::new()), Node::Nothing));
}

#[test]
fn reducing_a_concatenation() {
    assert_eq!(
        reduce(
            Node::Concatenate(vec![
                Node::Concatenate(vec![Node::One('a')]),
                Node::Empty,
                Node::Nothing,
            ]),
            Dir::Forward,
        ),
        Node::Nothing,
        "`Nothing` in a concatenation makes the whole concatenation unmatchable"
    );

    assert_eq!(
        reduce(
            Node::Concatenate(vec![Node::Multi("x".into())]),
            Dir::Forward
        ),
        Node::One('x'),
        "a one-character `Multi` degrades to `One`"
    );
}

#[test]
fn merging_a_loop_with_an_adjacent_copy_of_its_unit() {
    assert_eq!(
        reduce(
            Node::Concatenate(vec![
                Node::SingleLoop {
                    unit: SingleUnit::One('a'),
                    min: 1,
                    max: 2,
                    kind: LoopKind::Greedy,
                },
                Node::One('a'),
            ]),
            Dir::Forward,
        ),
        Node::SingleLoop {
            unit: SingleUnit::One('a'),
            min: 2,
            max: 3,
            kind: LoopKind::Atomic,
        },
        "a loop absorbs an adjacent copy of its own unit, widening both bounds"
    );

    assert_eq!(
        reduce(
            Node::Concatenate(vec![
                Node::SingleLoop {
                    unit: SingleUnit::One('a'),
                    min: u32::MAX,
                    max: INFINITE,
                    kind: LoopKind::Greedy,
                },
                Node::SingleLoop {
                    unit: SingleUnit::One('a'),
                    min: 1,
                    max: 1,
                    kind: LoopKind::Greedy,
                },
            ]),
            Dir::Forward,
        ),
        Node::Concatenate(vec![
            Node::SingleLoop {
                unit: SingleUnit::One('a'),
                min: u32::MAX,
                max: u32::MAX,
                kind: LoopKind::Greedy,
            },
            Node::One('a'),
        ]),
        "loop merging saturates rather than overflowing `u32`, so the pair stays split"
    );
}

#[test]
fn flattening_and_factoring_alternations() {
    assert_eq!(
        reduce(
            Node::Alternate(vec![
                Node::Alternate(vec![Node::One('a')]),
                Node::Nothing,
                Node::Multi("bc".into()),
            ]),
            Dir::Forward,
        ),
        Node::Alternate(vec![Node::One('a'), Node::Multi("bc".into())]),
        "nested alternations flatten and `Nothing` branches drop out"
    );

    assert_eq!(
        reduce(
            Node::Alternate(vec![Node::Multi("ab".into()), Node::Multi("ac".into())]),
            Dir::Forward,
        ),
        Node::Concatenate(vec![Node::One('a'), Node::Set(class_of(&['b', 'c'])),]),
        "alternations sharing a prefix factor it out, leaving a set of the suffixes"
    );
}

#[test]
fn narrowing_a_loop_over_a_set_to_its_narrowest_unit() {
    let mut non_single = CharClass::default();

    non_single.items.push(ClassItem::Range('a', 'c'));

    assert_eq!(
        reduce(
            Node::Loop {
                child: Box::new(Node::Set(non_single.clone())),
                min: 2,
                max: 4,
                kind: LoopKind::Greedy,
            },
            Dir::Forward,
        ),
        Node::SingleLoop {
            unit: SingleUnit::Set(non_single.clone()),
            min: 2,
            max: 4,
            kind: LoopKind::Atomic,
        },
        "a `Loop` over a single-width child becomes a `SingleLoop`, and one over a set that cannot match empty becomes atomic"
    );

    assert_eq!(
        reduce(
            Node::SingleLoop {
                unit: SingleUnit::Set(CharClass::single('x')),
                min: 2,
                max: 3,
                kind: LoopKind::Greedy,
            },
            Dir::Forward,
        ),
        Node::SingleLoop {
            unit: SingleUnit::One('x'),
            min: 2,
            max: 3,
            kind: LoopKind::Atomic,
        },
        "a one-character set narrows to `One`"
    );

    let mut neg_single = CharClass::single('x');

    neg_single.negated = true;

    assert_eq!(
        reduce(
            Node::SingleLoop {
                unit: SingleUnit::Set(neg_single),
                min: 2,
                max: 3,
                kind: LoopKind::Greedy,
            },
            Dir::Forward,
        ),
        Node::SingleLoop {
            unit: SingleUnit::Notone('x'),
            min: 2,
            max: 3,
            kind: LoopKind::Atomic,
        },
        "a negated one-character set narrows to `Notone`"
    );

    assert_eq!(
        reduce(
            Node::SingleLoop {
                unit: SingleUnit::Set(CharClass::default()),
                min: 2,
                max: 3,
                kind: LoopKind::Greedy,
            },
            Dir::Forward,
        ),
        Node::Nothing,
        "a loop over a set that matches nothing is itself unmatchable"
    );
}

#[test]
fn collapsing_a_single_iteration_loop() {
    let mut non_single = CharClass::default();

    non_single.items.push(ClassItem::Range('a', 'c'));

    assert_eq!(
        reduce(
            Node::SingleLoop {
                unit: SingleUnit::Notone('x'),
                min: 1,
                max: 1,
                kind: LoopKind::Greedy,
            },
            Dir::Forward,
        ),
        Node::Notone('x'),
        "a `{{1,1}}` loop collapses to its unit"
    );

    assert_eq!(
        reduce(
            Node::SingleLoop {
                unit: SingleUnit::Set(non_single.clone()),
                min: 1,
                max: 1,
                kind: LoopKind::Greedy,
            },
            Dir::Forward,
        ),
        Node::Set(non_single.clone()),
        "a `{{1,1}}` loop over a set collapses to the set"
    );
}

#[test]
fn a_nested_loop_with_min_above_max_is_left_alone() {
    assert_eq!(
        reduce(
            Node::Loop {
                child: Box::new(Node::Loop {
                    child: Box::new(Node::One('a')),
                    min: u32::MAX,
                    max: 2,
                    kind: LoopKind::Greedy,
                }),
                min: 2,
                max: 3,
                kind: LoopKind::Greedy,
            },
            Dir::Forward,
        ),
        Node::Loop {
            child: Box::new(Node::SingleLoop {
                unit: SingleUnit::One('a'),
                min: u32::MAX,
                max: 2,
                kind: LoopKind::Greedy,
            }),
            min: 2,
            max: 3,
            kind: LoopKind::Greedy,
        },
        "nested loops with min > max are left alone rather than merged into nonsense"
    );
}

#[test]
fn reducing_a_degenerate_set() {
    assert_eq!(
        reduce(Node::Set(CharClass::single('z')), Dir::Forward),
        Node::One('z'),
        "a one-character set is a `One`"
    );

    assert_eq!(
        reduce(Node::Set(CharClass::default()), Dir::Forward),
        Node::Nothing,
        "an empty set matches nothing"
    );
}

#[test]
fn nodes_that_recurse_without_changing_shape() {
    let capture = Node::Capture {
        number: 1,
        name: Some("c".into()),
        child: Box::new(Node::One('a')),
    };

    assert_eq!(
        reduce(
            Node::Concatenate(vec![
                Node::Loop {
                    child: Box::new(capture.clone()),
                    min: 0,
                    max: INFINITE,
                    kind: LoopKind::Greedy,
                },
                Node::Backreference {
                    index: 1,
                    ignore_case: false,
                },
            ]),
            Dir::Forward,
        ),
        Node::Concatenate(vec![
            Node::Loop {
                child: Box::new(capture.clone()),
                min: 0,
                max: INFINITE,
                kind: LoopKind::Greedy,
            },
            Node::Backreference {
                index: 1,
                ignore_case: false,
            },
        ]),
        "a loop whose capture is backreferenced later keeps its `Loop` form and stays greedy"
    );

    assert_eq!(
        reduce(
            Node::ExpressionConditional {
                cond: Box::new(capture.clone()),
                yes: Box::new(Node::Capture {
                    number: 2,
                    name: None,
                    child: Box::new(Node::One('y')),
                }),
                no: Box::new(Node::Atomic(Box::new(Node::Capture {
                    number: 3,
                    name: None,
                    child: Box::new(Node::One('n')),
                }))),
            },
            Dir::Forward,
        ),
        Node::ExpressionConditional {
            cond: Box::new(capture.clone()),
            yes: Box::new(Node::Capture {
                number: 2,
                name: None,
                child: Box::new(Node::One('y')),
            }),
            no: Box::new(Node::Atomic(Box::new(Node::Capture {
                number: 3,
                name: None,
                child: Box::new(Node::One('n')),
            }))),
        },
        "conditionals recurse into all three arms without rewriting their structure"
    );

    assert_eq!(
        reduce(
            Node::BackreferenceConditional {
                index: 1,
                yes: Box::new(Node::Capture {
                    number: 4,
                    name: None,
                    child: Box::new(Node::One('y')),
                }),
                no: Box::new(Node::Capture {
                    number: 5,
                    name: None,
                    child: Box::new(Node::One('n')),
                }),
            },
            Dir::Forward,
        ),
        Node::BackreferenceConditional {
            index: 1,
            yes: Box::new(Node::Capture {
                number: 4,
                name: None,
                child: Box::new(Node::One('y')),
            }),
            no: Box::new(Node::Capture {
                number: 5,
                name: None,
                child: Box::new(Node::One('n')),
            }),
        },
        "backreference conditionals likewise pass through"
    );
}

#[test]
fn making_a_loop_atomic_against_what_follows_it() {
    assert_eq!(
        reduce(
            Node::Concatenate(vec![
                Node::Loop {
                    child: Box::new(Node::Notone('x')),
                    min: 1,
                    max: INFINITE,
                    kind: LoopKind::Greedy,
                },
                Node::One('x'),
            ]),
            Dir::Forward,
        ),
        Node::Concatenate(vec![
            Node::SingleLoop {
                unit: SingleUnit::Notone('x'),
                min: 1,
                max: INFINITE,
                kind: LoopKind::Atomic,
            },
            Node::One('x'),
        ]),
        "`[^x]+x` is made atomic: the follower cannot match what the loop consumes, so backtracking is pointless"
    );

    assert_eq!(
        reduce(
            Node::Concatenate(vec![
                Node::SingleLoop {
                    unit: SingleUnit::Set(CharClass::builtin(Builtin::Digit)),
                    min: 1,
                    max: INFINITE,
                    kind: LoopKind::Greedy,
                },
                Node::Set(CharClass::builtin(Builtin::NotDigit)),
            ]),
            Dir::Forward,
        ),
        Node::Concatenate(vec![
            Node::SingleLoop {
                unit: SingleUnit::Set(CharClass::builtin(Builtin::Digit)),
                min: 1,
                max: INFINITE,
                kind: LoopKind::Atomic,
            },
            Node::Set(CharClass::builtin(Builtin::NotDigit)),
        ]),
        "disjoint builtin classes are recognised as non-overlapping, so the loop is made atomic"
    );

    assert_eq!(
        reduce(
            Node::Concatenate(vec![
                Node::SingleLoop {
                    unit: SingleUnit::One('x'),
                    min: 1,
                    max: INFINITE,
                    kind: LoopKind::Greedy,
                },
                Node::Set(CharClass::builtin(Builtin::Digit)),
            ]),
            Dir::Forward,
        ),
        Node::Concatenate(vec![
            Node::SingleLoop {
                unit: SingleUnit::One('x'),
                min: 1,
                max: INFINITE,
                kind: LoopKind::Atomic,
            },
            Node::Set(CharClass::builtin(Builtin::Digit)),
        ]),
        "a literal disjoint from the following class also permits atomicity"
    );

    assert_eq!(
        reduce(
            Node::Concatenate(vec![
                Node::SingleLoop {
                    unit: SingleUnit::Set(CharClass::builtin(Builtin::Word)),
                    min: 1,
                    max: INFINITE,
                    kind: LoopKind::Greedy,
                },
                Node::One('-'),
            ]),
            Dir::Forward,
        ),
        Node::Concatenate(vec![
            Node::SingleLoop {
                unit: SingleUnit::Set(CharClass::builtin(Builtin::Word)),
                min: 1,
                max: INFINITE,
                kind: LoopKind::Atomic,
            },
            Node::One('-'),
        ]),
        r"`\w+-` is atomic because `-` is not a word character"
    );

    assert_eq!(
        reduce(
            Node::Concatenate(vec![
                Node::SingleLoop {
                    unit: SingleUnit::One('a'),
                    min: 0,
                    max: 1,
                    kind: LoopKind::Greedy,
                },
                Node::One('b'),
            ]),
            Dir::Forward,
        ),
        Node::Concatenate(vec![
            Node::SingleLoop {
                unit: SingleUnit::One('a'),
                min: 0,
                max: 1,
                kind: LoopKind::Atomic,
            },
            Node::One('b'),
        ]),
        "atomicity applies to optional loops too"
    );

    assert_eq!(
        reduce(
            Node::Alternate(vec![
                Node::SingleLoop {
                    unit: SingleUnit::One('a'),
                    min: 1,
                    max: INFINITE,
                    kind: LoopKind::Greedy,
                },
                Node::Boundary(BoundaryKind::Boundary),
            ]),
            Dir::Forward,
        ),
        Node::Alternate(vec![
            Node::SingleLoop {
                unit: SingleUnit::One('a'),
                min: 1,
                max: INFINITE,
                kind: LoopKind::Atomic,
            },
            Node::Boundary(BoundaryKind::Boundary),
        ]),
        "a loop in an alternation branch is made atomic against what follows the alternation"
    );
}

#[test]
fn a_loop_stays_greedy_when_what_follows_consumes_nothing() {
    assert_eq!(
        reduce(
            Node::Concatenate(vec![
                Node::Loop {
                    child: Box::new(Node::Concatenate(vec![Node::Empty, Node::One('a')])),
                    min: 1,
                    max: INFINITE,
                    kind: LoopKind::Greedy,
                },
                Node::Anchor(AnchorKind::End),
            ]),
            Dir::Forward,
        ),
        Node::Concatenate(vec![
            Node::SingleLoop {
                unit: SingleUnit::One('a'),
                min: 1,
                max: INFINITE,
                kind: LoopKind::Greedy,
            },
            Node::Anchor(AnchorKind::End),
        ]),
        "a loop followed by an anchor stays greedy: the anchor consumes nothing, so giving back can still succeed"
    );
}

#[test]
fn the_minimum_length_of_a_backreference_conditional_spans_both_arms() {
    assert_eq!(
        min_length(&Node::BackreferenceConditional {
            index: 1,
            yes: Box::new(Node::Multi("yes".into())),
            no: Box::new(Node::One('n')),
        }),
        1
    );
}

#[test]
fn emitting_the_degenerate_nodes_that_match_nothing() {
    let ctx = test_emit_context("DirectNothing", "(?!)");

    emit_regex(&Node::Nothing, &ctx);

    let mut empty_negated = CharClass::default();

    empty_negated.negated = true;

    emit_regex(
        &Node::Set(empty_negated),
        &test_emit_context("EmptyNeg", "[^]"),
    );

    emit_regex(
        &Node::Set(CharClass::builtin(Builtin::CharRanges(Vec::new()))),
        &test_emit_context("EmptyRanges", "[]"),
    );

    emit_regex(
        &Node::Set(CharClass::builtin(Builtin::NotCharRanges(Vec::new()))),
        &test_emit_context("EmptyNotRanges", "[^]"),
    );
}

#[test]
fn conditional_capture_numbers_visit_every_branch() {
    let cap = |n: u32, c: char| Node::Capture {
        number: n,
        name: None,
        child: Box::new(Node::One(c)),
    };
    for node in conditionals(cap(2, 'b'), cap(3, 'c')) {
        let mut out = Vec::new();
        node.capture_numbers(&mut out);
        out.sort_unstable();
        // The backreference form has no condition subtree; the expression form
        // adds group 1 from its condition.
        assert!(out.ends_with(&[2, 3]), "unexpected groups {out:?}");
    }
}

#[test]
fn conditional_width_spans_both_branches() {
    // The condition is zero-width, so only the branches contribute: the low bound
    // is the narrower branch and the high bound the wider one.
    for node in conditionals(Node::Multi("abc".to_string()), Node::One('z')) {
        assert_eq!(node.width(), (1, 3));
    }
}

#[test]
fn width_of_literals_loops_and_backreferences() {
    // A multi-character literal is as wide as its character count (characters,
    // not bytes).
    assert_eq!(Node::Multi("a\u{00E9}c".to_string()).width(), (3, 3));

    // A counted loop multiplies its child's width by the bounds.
    let ab = || {
        Box::new(Node::Loop {
            child: Box::new(Node::Multi("ab".to_string())),
            min: 2,
            max: 3,
            kind: LoopKind::Greedy,
        })
    };
    assert_eq!(ab().width(), (4, 6));

    // An unbounded maximum saturates rather than wrapping.
    assert_eq!(
        Node::Loop {
            child: Box::new(Node::One('a')),
            min: 1,
            max: INFINITE,
            kind: LoopKind::Greedy,
        }
        .width(),
        (1, INFINITE)
    );
    // A backreference's width is only known at match time, so it reports an
    // unbounded maximum rather than being silently treated as narrow.
    let backref = || {
        Box::new(Node::Backreference {
            index: 1,
            ignore_case: false,
        })
    };
    assert_eq!(backref().width(), (0, INFINITE));

    // A zero bound against an unbounded side is still zero, not unbounded.
    assert_eq!(
        Node::Loop {
            child: backref(),
            min: 0,
            max: 0,
            kind: LoopKind::Greedy,
        }
        .width(),
        (0, 0)
    );
    // A non-zero bound against an unbounded side stays unbounded.
    assert_eq!(
        Node::Loop {
            child: backref(),
            min: 0,
            max: 2,
            kind: LoopKind::Greedy,
        }
        .width(),
        (0, INFINITE)
    );
}

#[test]
fn right_to_left_byte_matching_emits_backward_byte_steps() {
    // A byte haystack scanned right to left takes the `Dir::Backward` arm of
    // every single-byte emitter, including the case-insensitive backreference
    // helper, which has an ASCII-only variant for bytes.
    for pat in [r"a.c", r"[a-z]+x", r"(\w)\1", r"(?i)(\w)\1", r"(?i)abc"] {
        RegexBuilder::new("T", pat)
            .dialect(Dialect::DotNet)
            .right_to_left(true)
            .bytes(true)
            .build()
            .unwrap_or_else(|e| panic!("expected `{pat}` to compile as RTL bytes: {e}"));
    }
}

#[test]
fn ascii_builtin_negations_emit_under_every_dialect_that_has_them() {
    // Python's `\W`/`\S`/`\D` are ASCII-only, so they lower to the negated
    // ASCII built-ins rather than the Unicode ones.
    for dialect in [Dialect::Python, Dialect::Pcre, Dialect::DotNet] {
        ok_in(dialect, r"\W\S\D\w\s\d");
        ok_in(dialect, r"[\W\S\D]+");
    }
    // Without Unicode the same built-ins take their ASCII definitions.
    RegexBuilder::new("T", r"\W\S\D+")
        .unicode(false)
        .build()
        .unwrap();
}

#[test]
fn case_insensitive_unicode_classes_emit_a_folded_closure() {
    // A `\p{...}` under `(?i)` cannot be folded at compile time, so it emits
    // the `ascii_case_folded_any` wrapper around the built-in test.
    for pat in [
        r"(?i)\p{L}+",
        r"(?i)[\p{L}x]+",
        r"(?i)\P{L}",
        r"(?i)[^\p{Lu}]",
    ] {
        ok(pat);
    }
}

#[test]
fn class_set_operations_defeat_the_ascii_scan_fast_paths() {
    // `has_ops()` classes are never exact enough for a vectorized run scan, so
    // the membership helpers must decline them in both polarities.
    for pat in [
        r"[\w&&[\p{L}]]+",
        r"[a-z&&[^q]]+",
        r"[^\w&&[a-z]]+",
        r"[[a-z]&&[^\x00-\x7f]]+",
    ] {
        ok_in(Dialect::Java, pat);
    }
}

#[test]
fn multi_character_literal_runs_feed_the_reverse_inner_scan() {
    // A folded multi-character literal inside an alternation contributes a
    // `Node::Multi` to the literal-run collector.
    for pat in [r"(?:abcdefgh|ijklmnop)xyz", r"\w+abcdefghij\d+"] {
        ok(pat);
    }
}

#[test]
fn case_folding_a_range_that_spans_the_surrogate_gap() {
    // Expanding the range walks code points, and the surrogate block has no
    // `char` to fold.
    ok(r"(?i)[\uD7FF-\uE000]");
    ok(r"(?i)[\uD000-\uE000]");
}

#[test]
fn ascii_case_folding_wraps_a_class_it_cannot_expand() {
    // Without Unicode the fold is ASCII-only, and a range too wide to expand at
    // compile time defers to the runtime folding helper.
    for pat in [r"(?i)[\u0000-\uFFFF]", r"(?i)[^\u0100-\uFFFF]"] {
        RegexBuilder::new("T", pat)
            .unicode(false)
            .build()
            .unwrap_or_else(|e| panic!("expected `{pat}` to compile: {e}"));
    }
}

#[test]
fn a_loop_class_with_too_many_ascii_ranges_is_left_to_the_scalar_scan() {
    // Alternating members give more ranges than a SIMD chunk can compare, so the
    // range scanner declines and the scalar loop runs instead.
    ok(r"[acegikmoqsuwy]+");
    ok(r"[^acegikmoqsuwy]+");
    // A class covering all of ASCII has an empty complement.
    ok(r"[\x00-\x7f]+");
}
