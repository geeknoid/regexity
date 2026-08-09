//! Tests for the prefilter and start-optimization heuristics.
//!
//! Pins the exact return values of these helpers; see the module doc on the
//! parent for why the differential corpus cannot.

use crate::ast::{INFINITE, LoopKind, Node, SingleUnit};
use crate::char_class::{Builtin, CharClass, ClassItem, SetOp};
use crate::emit::*;

use super::support::*;

#[test]
fn byte_freq_matches_the_reference_table() {
    for (b, f) in [
        (b' ', 1800u32),
        (b'e', 1270),
        (b't', 910),
        (b'a', 820),
        (b'o', 750),
        (b'i', 700),
        (b'n', 670),
        (b's', 630),
        (b'h', 610),
        (b'r', 600),
        (b'd', 430),
        (b'l', 400),
        (b'c', 280),
        (b'u', 280),
        (b'm', 240),
        (b'w', 240),
        (b'f', 220),
        (b'g', 200),
        (b'y', 200),
        (b'p', 190),
        (b'b', 150),
        (b'v', 98),
        (b'k', 77),
        (b'j', 15),
        (b'x', 15),
        (b'q', 10),
        (b'z', 7),
    ] {
        assert_eq!(byte_freq(b), f, "byte_freq({:?})", b as char);
        // The table is case-insensitive.
        assert_eq!(
            byte_freq(b.to_ascii_uppercase()),
            f,
            "byte_freq(upper {:?})",
            b as char
        );
    }
    for d in b'0'..=b'9' {
        assert_eq!(byte_freq(d), 100, "byte_freq({:?})", d as char);
    }
    // Anything else is the default rarity.
    assert_eq!(byte_freq(b'!'), 20);
    assert_eq!(byte_freq(b'-'), 20);
}

#[test]
fn reverse_inner_eligible_thresholds() {
    assert!(!reverse_inner_eligible("", true));
    // Length >= 3 is always eligible.
    assert!(reverse_inner_eligible("abc", false));
    // Short literals need a rare byte; the bar loosens for broad first sets.
    assert!(reverse_inner_eligible("z", false)); // z=7 <= 50
    assert!(!reverse_inner_eligible("d", false)); // d=430 > 50
    assert!(reverse_inner_eligible("d", true)); // d=430 <= 900
    assert!(!reverse_inner_eligible(" ", true)); // space=1800 > 900
}

#[test]
fn first_set_is_broad_classifies_leading_sets() {
    // A wide `[a-z]` first set is broad.
    assert!(first_set_is_broad(&Node::Set(cc(
        false,
        vec![range('a', 'z')]
    ))));
    // A single literal is not broad.
    assert!(!first_set_is_broad(&Node::One('a')));
    // An undeterminable first set counts as broad.
    assert!(first_set_is_broad(&Node::Backreference {
        index: 1,
        ignore_case: false
    }));
}

#[test]
fn class_is_broad_measures_span() {
    // Negated classes are broad.
    assert!(class_is_broad(&cc(true, vec![range('a', 'a')])));
    // A builtin is broad.
    assert!(class_is_broad(&cc(
        false,
        vec![ClassItem::Builtin(Builtin::Word)]
    )));
    // Span >= 16 is broad; a 16-wide range is exactly the boundary.
    assert!(class_is_broad(&cc(false, vec![range('a', 'p')]))); // 16 chars
    assert!(!class_is_broad(&cc(false, vec![range('a', 'o')]))); // 15 chars
    // The span accumulates across items (`+=`) and adds 1 per range (`+ 1`).
    assert!(class_is_broad(&cc(
        false,
        vec![range('a', 'h'), range('A', 'H')]
    ))); // 8 + 8 = 16
    assert!(!class_is_broad(&cc(
        false,
        vec![range('a', 'h'), range('A', 'G')]
    ))); // 8 + 7 = 15
}

#[test]
fn better_inner_prefers_longer_then_rarer() {
    // No incumbent: any candidate wins.
    assert!(better_inner("aa", None));
    // Strictly longer wins; shorter loses.
    assert!(better_inner("azzz", Some(&(0, "az".to_string()))));
    assert!(!better_inner("a", Some(&(0, "az".to_string()))));
    // Equal length: strictly rarer wins.
    assert!(better_inner("az", Some(&(0, "aa".to_string())))); // rarest 7 < 820
    assert!(!better_inner("aa", Some(&(0, "az".to_string())))); // rarest 820 !< 7
    // Equal length and equal rarity: not better.
    assert!(!better_inner("az", Some(&(0, "za".to_string())))); // both rarest 7
    // Equal length, common candidate vs rare incumbent: not better.
    assert!(!better_inner("xy", Some(&(0, "az".to_string())))); // 15 !< 7
}

#[test]
fn detect_reverse_inner_picks_the_best_required_literal() {
    let broad_loop = Node::SingleLoop {
        unit: SingleUnit::Set(cc(false, vec![range('a', 'z')])),
        min: 1,
        max: INFINITE,
        kind: LoopKind::Greedy,
    };
    // Two literal runs separated by a non-literal; the longer ("rare") wins.
    let v = vec![
        broad_loop.clone(),
        Node::One('z'),
        Node::One('q'),
        Node::Set(CharClass::single('0')),
        Node::One('r'),
        Node::One('a'),
        Node::One('r'),
        Node::One('e'),
    ];
    let root = Node::Concatenate(v.clone());
    let got = detect_reverse_inner(&root);
    assert_eq!(got, Some((&v[0..4], "rare".to_string(), Some(&v[4..]))));

    // A `Multi` literal run is collected too.
    let v2 = vec![broad_loop, Node::Multi("zq".into())];
    let root2 = Node::Concatenate(v2.clone());
    assert_eq!(
        detect_reverse_inner(&root2),
        Some((&v2[0..1], "zq".to_string(), Some(&v2[1..])))
    );

    // A pattern already starting with a literal is handled by the leading-literal
    // prefilter, not reverse-inner.
    assert_eq!(
        detect_reverse_inner(&Node::Concatenate(vec![
            Node::One('a'),
            Node::Multi("bc".into())
        ])),
        None
    );
    // Not a concatenation.
    assert_eq!(detect_reverse_inner(&Node::One('a')), None);
}

/// The forward pre-check runs against a fresh, all-unset capture array, so a suffix
/// that reads capture state must be withheld from it. The prefilter itself is kept:
/// only the pruning step is given up.
#[test]
fn a_suffix_that_reads_capture_state_is_withheld_from_the_pre_check() {
    let broad_loop = Node::SingleLoop {
        unit: SingleUnit::Set(cc(false, vec![range('a', 'z')])),
        min: 1,
        max: INFINITE,
        kind: LoopKind::Greedy,
    };
    let with_suffix = |tail: Vec<Node>| {
        let mut v = vec![broad_loop.clone(), Node::Multi("rare".into())];
        v.extend(tail);
        Node::Concatenate(v)
    };

    // A plain suffix is pre-checkable, so the prefilter keeps its pruning. It has to
    // be a non-literal, or it would just extend the literal run being selected.
    let plain = with_suffix(vec![Node::Set(cc(false, vec![range('0', '9')]))]);
    let (_, lit, suffix) = detect_reverse_inner(&plain).unwrap();
    assert_eq!(lit, "rare");
    assert!(
        suffix.is_some(),
        "a capture-free suffix must stay pre-checkable"
    );

    // A backreference is not: its group is unset when the pre-check runs.
    let backref = with_suffix(vec![Node::Backreference {
        index: 1,
        ignore_case: false,
    }]);
    let (prefix, lit, suffix) = detect_reverse_inner(&backref).unwrap();
    assert_eq!(lit, "rare", "the prefilter itself must be kept");
    assert_eq!(prefix.len(), 1, "the prefix is unaffected");
    assert_eq!(suffix, None, "a backreference must withhold the pre-check");

    // Nor is a backreference conditional.
    let cond = with_suffix(vec![Node::BackreferenceConditional {
        index: 1,
        yes: Box::new(Node::One('q')),
        no: Box::new(Node::One('z')),
    }]);
    assert_eq!(detect_reverse_inner(&cond).unwrap().2, None);

    // The read counts wherever it is nested, not only at the top of the suffix.
    let nested = with_suffix(vec![Node::Capture {
        number: 2,
        name: None,
        child: Box::new(Node::Alternate(vec![
            Node::One('q'),
            Node::Backreference {
                index: 1,
                ignore_case: false,
            },
        ])),
    }]);
    assert_eq!(detect_reverse_inner(&nested).unwrap().2, None);
}

#[test]
fn firstset_ranges_pins_the_simd_scan_policy() {
    // Sparse ASCII set -> collapse into ranges, no high bytes.
    assert_eq!(
        firstset_ranges(&[cc(false, vec![range('A', 'C')])]),
        Some((vec![(b'A', b'C')], false))
    );
    // A class with many disjoint ranges is still worth a SIMD scan: the scanner
    // classifies a chunk with a table lookup rather than with a compare per
    // range, so the range count stopped being a reason to decline. This class has
    // 32 of them, which the old cap of 25 rejected; `0x01 + i * 2` keeps every
    // member a low-density control character, so the density guard is not what
    // decides it either way.
    let many = cc(
        false,
        (0..32u8)
            .map(|i| range(char::from(1 + i * 2), char::from(1 + i * 2)))
            .collect(),
    );
    assert_eq!(
        firstset_ranges(&[many]),
        Some(((0..32u8).map(|i| (1 + i * 2, 1 + i * 2)).collect(), false))
    );
    let exact = cc(
        false,
        (0..25u8)
            .map(|i| range(char::from(b'!' + i * 2), char::from(b'!' + i * 2)))
            .collect(),
    );
    assert_eq!(
        firstset_ranges(&[exact]),
        Some((
            (0..25u8)
                .map(|i| (b'!' + i * 2, b'!' + i * 2))
                .collect::<Vec<_>>(),
            false
        ))
    );
    // Empty ASCII set but the class can match non-ASCII -> scan with high-byte
    // verification (kills the `&&`/`!` mutants in the first guard).
    assert_eq!(
        firstset_ranges(&[cc(false, vec![range('\u{80}', '\u{10FFFF}')])]),
        Some((vec![], true))
    );
    // Dense ASCII set (`[a-z]`, density 9600) is faster inline than via SIMD.
    assert_eq!(firstset_ranges(&[cc(false, vec![range('a', 'z')])]), None);
    // Density exactly 2000 (space=1800 + 'b'=200) is the `> 2000` boundary and
    // stays worthwhile (kills the `>`->`>=`/`==` mutants on the density guard).
    assert_eq!(
        firstset_ranges(&[cc(false, vec![range(' ', ' '), range('b', 'b')])]),
        Some((vec![(b' ', b' '), (b'b', b'b')], false))
    );
    // A general category's compile-time ASCII membership is exact, so a
    // first-set scan may use it: `\p{Sc}` scans for `$`, with high-byte
    // verification for the rest of the category.
    assert_eq!(
        firstset_ranges(&[cc(
            false,
            vec![ClassItem::Builtin(Builtin::UnicodeCategory("Sc".into()))]
        )]),
        Some((vec![(b'$', b'$')], true))
    );
    // A `\p{...}` name that is *not* a general category falls through to the
    // runtime's `std`-predicate boolean properties, whose compile-time ASCII
    // membership can still under-report, so it must bail to the exact
    // per-char classifier rather than skip ASCII start positions.
    assert_eq!(
        firstset_ranges(&[cc(
            false,
            vec![ClassItem::Builtin(Builtin::UnicodeCategory(
                "Alphabetic".into()
            ))]
        )]),
        None
    );
}

#[test]
fn backward_safe_rejects_only_unemittable_constructs() {
    // Leaves are safe.
    assert!(backward_safe(&Node::One('a')));
    // Backreferences and lookarounds cannot be emitted backward.
    assert!(!backward_safe(&Node::Backreference {
        index: 1,
        ignore_case: false
    }));
    assert!(!backward_safe(&Node::Lookaround {
        negative: false,
        behind: false,
        child: Box::new(Node::One('a')),
    }));
    // Concatenate/Alternate recurse: one unsafe child taints the node.
    assert!(backward_safe(&Node::Concatenate(vec![
        Node::One('a'),
        Node::One('b')
    ])));
    assert!(!backward_safe(&Node::Concatenate(vec![
        Node::One('a'),
        Node::Backreference {
            index: 1,
            ignore_case: false
        },
    ])));
    assert!(!backward_safe(&Node::Alternate(vec![
        Node::One('a'),
        Node::Backreference {
            index: 1,
            ignore_case: false
        },
    ])));
    // Capture/Atomic/Loop recurse into their child.
    assert!(backward_safe(&Node::Capture {
        number: 1,
        name: None,
        child: Box::new(Node::One('a')),
    }));
    assert!(!backward_safe(&Node::Capture {
        number: 1,
        name: None,
        child: Box::new(Node::Backreference {
            index: 1,
            ignore_case: false
        }),
    }));
    assert!(!backward_safe(&Node::Atomic(Box::new(
        Node::Backreference {
            index: 1,
            ignore_case: false,
        }
    ))));
    assert!(!backward_safe(&Node::Loop {
        child: Box::new(Node::Backreference {
            index: 1,
            ignore_case: false
        }),
        min: 0,
        max: INFINITE,
        kind: LoopKind::Greedy,
    }));
}

#[test]
fn first_set_bytes_collects_small_positive_ascii_sets() {
    // Up to 3 distinct ASCII bytes are collected (pins the dedup `!` and the
    // `> 3` cap: exactly 3 stays `Some`).
    assert_eq!(
        first_set_bytes(&[cc(false, vec![range('a', 'c')])]),
        Some(vec![b'a', b'b', b'c'])
    );
    // Duplicate bytes across classes are de-duplicated, not double-counted.
    assert_eq!(
        first_set_bytes(&[
            cc(false, vec![range('a', 'b')]),
            cc(false, vec![range('a', 'c')])
        ]),
        Some(vec![b'a', b'b', b'c'])
    );
    // A 4th distinct byte -> None.
    assert_eq!(first_set_bytes(&[cc(false, vec![range('a', 'd')])]), None);
    // Negated / subtracted / builtin classes disqualify.
    assert_eq!(first_set_bytes(&[cc(true, vec![range('a', 'a')])]), None);
    let mut sub = cc(false, vec![range('a', 'c')]);
    sub.ops.push((SetOp::Difference, CharClass::single('b')));
    assert_eq!(first_set_bytes(&[sub]), None);
    assert_eq!(
        first_set_bytes(&[cc(false, vec![ClassItem::Builtin(Builtin::Digit)])]),
        None
    );
    // `hi > 0x7F` boundary: a range ending exactly at 0x7F is allowed; 0x80 is not.
    assert_eq!(
        first_set_bytes(&[cc(false, vec![range('\u{7F}', '\u{7F}')])]),
        Some(vec![0x7F])
    );
    assert_eq!(
        first_set_bytes(&[cc(false, vec![range('\u{7E}', '\u{80}')])]),
        None
    );
    // Empty -> None.
    assert_eq!(first_set_bytes(&[]), None);
}

#[test]
fn single_class_ascii_bytes_extracts_scannable_bytes() {
    // A single ASCII `One`; non-ASCII `One` and non-class nodes -> None.
    assert_eq!(
        single_class_ascii_bytes(&Node::One('a'), 3),
        Some(vec![b'a'])
    );
    assert_eq!(single_class_ascii_bytes(&Node::One('\u{100}'), 3), None);
    assert_eq!(single_class_ascii_bytes(&Node::Multi("ab".into()), 3), None);
    // ASCII-only `Set` collects its bytes; a class reaching non-ASCII is rejected
    // even when its ASCII part is small (pins the `class_ascii_ranges_only` guard).
    assert_eq!(single_class_ascii_bytes(&set1('a'), 3), Some(vec![b'a']));
    assert_eq!(
        single_class_ascii_bytes(&Node::Set(cc(false, vec![range('a', 'c')])), 3),
        Some(vec![b'a', b'b', b'c'])
    );
    assert_eq!(
        single_class_ascii_bytes(
            &Node::Set(cc(
                false,
                vec![range('a', 'b'), range('\u{100}', '\u{101}')]
            )),
            8
        ),
        None
    );
    // Empty byte set -> None (the `||` in the size guard).
    assert_eq!(
        single_class_ascii_bytes(&Node::Set(cc(false, vec![])), 3),
        None
    );
    // `> max` boundary: fewer than max OK, exactly max OK, more than max -> None.
    assert_eq!(
        single_class_ascii_bytes(&Node::Set(cc(false, vec![range('a', 'b')])), 3),
        Some(vec![b'a', b'b'])
    );
    assert_eq!(
        single_class_ascii_bytes(&Node::Set(cc(false, vec![range('a', 'd')])), 3),
        None
    );
}

#[test]
fn detect_trailing_classpair_finds_selective_trailing_pairs() {
    // Valid: 3 nodes ending in selective C1 (`q`, density 200) and scannable C2
    // (`z`), with a non-nullable backward-safe prefix.
    let v = vec![Node::One('x'), set1('q'), set1('z')];
    let root = Node::Concatenate(v.clone());
    assert_eq!(
        detect_trailing_classpair(&root),
        Some((&v[0..1], vec![b'q'], vec![b'z']))
    );

    // Five nodes: pins the `len - 2` index math for both C1 and the prefix slice.
    let v5 = vec![
        Node::One('w'),
        Node::One('x'),
        Node::One('y'),
        set1('q'),
        set1('z'),
    ];
    let root5 = Node::Concatenate(v5.clone());
    assert_eq!(
        detect_trailing_classpair(&root5),
        Some((&v5[0..3], vec![b'q'], vec![b'z']))
    );

    // Non-concatenation and too-short concatenations are rejected.
    assert_eq!(detect_trailing_classpair(&Node::One('a')), None);
    assert_eq!(
        detect_trailing_classpair(&Node::Concatenate(vec![set1('q'), set1('z')])),
        None
    );
    // Non-selective C1 (density > 200, `e` = 600) is rejected.
    assert_eq!(
        detect_trailing_classpair(&Node::Concatenate(vec![
            Node::One('x'),
            set1('e'),
            set1('z')
        ])),
        None
    );
    // Nullable prefix (`a*`) is rejected (min_length == 0).
    assert_eq!(
        detect_trailing_classpair(&Node::Concatenate(vec![
            Node::SingleLoop {
                unit: SingleUnit::One('a'),
                min: 0,
                max: INFINITE,
                kind: LoopKind::Greedy
            },
            set1('q'),
            set1('z'),
        ])),
        None
    );
}

#[test]
fn ascii_text_density_matches_the_reference_table() {
    assert_eq!(ascii_text_density(b' '), 1800);
    assert_eq!(ascii_text_density(b'e'), 600); // common letter
    assert_eq!(ascii_text_density(b'q'), 200); // other lowercase
    assert_eq!(ascii_text_density(b'Z'), 15); // uppercase
    assert_eq!(ascii_text_density(b'5'), 30); // digit
    assert_eq!(ascii_text_density(b'!'), 10); // default
}

#[test]
fn class_can_match_non_ascii_detects_high_byte_reach() {
    // Negated / builtin / above-0x7F reach -> true.
    assert!(class_can_match_non_ascii(&cc(true, vec![range('a', 'a')])));
    assert!(class_can_match_non_ascii(&cc(
        false,
        vec![ClassItem::Builtin(Builtin::Word)]
    )));
    assert!(class_can_match_non_ascii(&cc(
        false,
        vec![range('a', '\u{100}')]
    )));
    // Boundary: a range ending exactly at 0x7F is still ASCII (not `> 0x7F`).
    assert!(!class_can_match_non_ascii(&cc(
        false,
        vec![range('a', '\u{7F}')]
    )));
}

/// A set operation contributes members the `items` list does not mention, so an
/// all-ASCII `items` is not enough to conclude the class is ASCII-only. Missing
/// that made `single_class_ascii_bytes` enumerate only the ASCII half and the
/// resulting byte scan skip real matches.
#[test]
fn a_class_with_a_set_operation_is_not_ascii_ranges_only() {
    use crate::char_class::SetOp;

    let ascii = cc(false, vec![range('a', 'c')]);
    // The control: the same items with no operation are ASCII-only.
    assert!(class_ascii_ranges_only(&ascii));

    for op in [
        SetOp::Union,
        SetOp::Intersection,
        SetOp::Difference,
        SetOp::SymmetricDifference,
    ] {
        let mut with_op = ascii.clone();
        with_op
            .ops
            .push((op, cc(false, vec![range('\u{e9}', '\u{e9}')])));
        assert!(!class_ascii_ranges_only(&with_op), "{op:?}");
        // Even an operand that is itself ASCII is declined: the predicate feeds a
        // byte enumeration, and being conservative there costs only a prefilter.
        let mut ascii_op = ascii.clone();
        ascii_op.ops.push((op, cc(false, vec![range('b', 'b')])));
        assert!(!class_ascii_ranges_only(&ascii_op), "{op:?}");
    }
}

#[test]
fn firstset_utf8_needles_takes_only_wholly_non_ascii_char_sets() {
    // The motivating case: a case-insensitive Cyrillic letter. Both variants are
    // returned so the prefilter searches for their encodings rather than for
    // "any high byte".
    assert_eq!(
        firstset_utf8_needles(&[cc(false, vec![range('Ш', 'Ш'), range('ш', 'ш')])]),
        Some(vec!["Ш".to_string(), "ш".to_string()])
    );
    // Members are unioned across classes and de-duplicated, matching the OR the
    // emitted class test performs.
    assert_eq!(
        firstset_utf8_needles(&[
            cc(false, vec![range('é', 'é')]),
            cc(false, vec![range('é', 'é'), range('É', 'É')]),
        ]),
        Some(vec!["é".to_string(), "É".to_string()])
    );
    // A single ASCII member disqualifies the whole set: the ASCII scans in
    // `first_set_bytes`/`firstset_ranges` are better whenever one exists, and
    // this path must not pre-empt them.
    assert_eq!(
        firstset_utf8_needles(&[cc(false, vec![range('a', 'a'), range('é', 'é')])]),
        None
    );
    // A multi-character range is not enumerated -- it stands for far more
    // members than are worth turning into needles.
    assert_eq!(
        firstset_utf8_needles(&[cc(false, vec![range('А', 'Я')])]),
        None
    );
    // Past the Teddy width the prefilter stops beating a byte scan, so decline.
    let nine = cc(
        false,
        (0..9u32)
            .map(|i| {
                let c = char::from_u32(0x410 + i).unwrap();
                range(c, c)
            })
            .collect(),
    );
    assert_eq!(firstset_utf8_needles(&[nine]), None);
    // Exactly the cap is still accepted, so the test above pins a boundary and
    // not merely the existence of a limit.
    let eight = cc(
        false,
        (0..8u32)
            .map(|i| {
                let c = char::from_u32(0x410 + i).unwrap();
                range(c, c)
            })
            .collect(),
    );
    assert_eq!(firstset_utf8_needles(&[eight]).map(|v| v.len()), Some(8));
    // Negation and set operations make compile-time membership inexact, so the
    // enumerated needles could miss real start positions.
    assert_eq!(
        firstset_utf8_needles(&[cc(true, vec![range('ш', 'ш')])]),
        None
    );
    let mut sub = cc(false, vec![range('Ш', 'Ш'), range('ш', 'ш')]);
    sub.ops.push((SetOp::Difference, CharClass::single('ш')));
    assert_eq!(firstset_utf8_needles(&[sub]), None);
    // A builtin stands for members it does not enumerate.
    assert_eq!(
        firstset_utf8_needles(&[cc(false, vec![ClassItem::Builtin(Builtin::Word)])]),
        None
    );
}
