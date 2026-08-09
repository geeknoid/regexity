//! Tests for the per-pattern emitter entry points.
//!
//! Pins the exact return values of these helpers; see the module doc on the
//! parent for why the differential corpus cannot.

use std::collections::HashMap;

use crate::ast::{BoundaryKind, INFINITE, LoopKind, Node, SingleUnit};
use crate::emit::*;

use super::support::*;

#[test]
fn capture_names_array_indexes_names_and_guards_bounds() {
    let mut names = HashMap::new();
    names.insert("year".to_string(), 1u32);
    assert!(
        capture_names_array(2, &names)
            .to_string()
            .contains("\"year\"")
    );
    // Out-of-range group numbers are ignored (the `<` bound), never indexed.
    let mut bad = HashMap::new();
    bad.insert("oops".to_string(), 3u32); // ngroups = 3; index 3 is out of range
    assert!(
        !capture_names_array(2, &bad)
            .to_string()
            .contains("\"oops\"")
    );
}

#[test]
fn pure_literal_extracts_whole_node_literals() {
    assert_eq!(
        pure_literal(&Node::One('a')),
        Some(("a".to_string(), false))
    );
    assert_eq!(
        pure_literal(&Node::Multi("abc".into())),
        Some(("abc".to_string(), false))
    );
    // A case-pair set folds to a case-insensitive literal.
    assert_eq!(
        pure_literal(&Node::Set(cc(
            false,
            vec![range('A', 'A'), range('a', 'a')]
        ))),
        Some(("a".to_string(), true))
    );
    // Atomic unwraps to its child.
    assert_eq!(
        pure_literal(&Node::Atomic(Box::new(Node::One('a')))),
        Some(("a".to_string(), false))
    );
    // Concatenation joins parts, but only when they agree about case: a
    // case-sensitive `a` beside a case-insensitive `[Bb]` has no single
    // folding flag, and claiming one made a `RegexSet` report `"AB"`.
    assert_eq!(
        pure_literal(&Node::Concatenate(vec![
            Node::One('a'),
            Node::Set(cc(false, vec![range('B', 'B'), range('b', 'b')])),
        ])),
        None
    );
    // A caseless character has no opinion, so it joins either kind of run.
    assert_eq!(
        pure_literal(&Node::Concatenate(vec![
            Node::One('1'),
            Node::Set(cc(false, vec![range('B', 'B'), range('b', 'b')])),
        ])),
        Some(("1b".to_string(), true))
    );
    assert_eq!(
        pure_literal(&Node::Concatenate(vec![Node::One('1'), Node::One('a'),])),
        Some(("1a".to_string(), false))
    );
    // Empty concatenation -> None; non-literal -> None.
    assert_eq!(pure_literal(&Node::Concatenate(vec![])), None);
    assert_eq!(pure_literal(&Node::Notone('a')), None);
}

#[test]
fn as_pure_literal_set_requires_uniform_case_sensitivity() {
    // A single literal node -> one-element set.
    assert_eq!(
        as_pure_literal_set(&Node::Multi("abc".into())),
        Some((vec!["abc".to_string()], false))
    );
    // An alternation of literals.
    assert_eq!(
        as_pure_literal_set(&Node::Alternate(vec![
            Node::One('a'),
            Node::Multi("bc".into())
        ])),
        Some((vec!["a".to_string(), "bc".to_string()], false))
    );
    // A non-literal branch -> None.
    assert_eq!(
        as_pure_literal_set(&Node::Alternate(vec![Node::One('a'), Node::Notone('b')])),
        None
    );
    // An empty literal branch -> None (would match everywhere / never terminate).
    assert_eq!(as_pure_literal_set(&Node::Multi(String::new())), None);
    assert_eq!(
        as_pure_literal_set(&Node::Alternate(vec![
            Node::Multi("a".into()),
            Node::Multi(String::new())
        ])),
        None
    );
    // Mixed case sensitivity -> None (cs branch + ci branch).
    assert_eq!(
        as_pure_literal_set(&Node::Alternate(vec![
            Node::One('x'),
            Node::Set(cc(false, vec![range('A', 'A'), range('a', 'a')])),
        ])),
        None
    );
    // Uniform case-insensitive -> Some with ci = true (pins the `!=` uniformity check).
    assert_eq!(
        as_pure_literal_set(&Node::Alternate(vec![
            Node::Set(cc(false, vec![range('B', 'B'), range('b', 'b')])),
            Node::Set(cc(false, vec![range('C', 'C'), range('c', 'c')])),
        ])),
        Some((vec!["b".to_string(), "c".to_string()], true))
    );

    assert_eq!(
        as_pure_literal_set(&Node::Concatenate(vec![
            Node::Alternate(vec![Node::Multi("foo".into()), Node::Multi("bar".into())]),
            Node::One('!')
        ])),
        Some((vec!["foo!".to_string(), "bar!".to_string()], false))
    );
}

#[test]
fn emit_literal_set_picks_ci_teddy_only_when_eligible() {
    let ctx = set_ctx("EmitLitProbe", false, 0);
    // 5 ci literals each >= 3 bytes -> CiTeddy (pins the `s.len() >= 3` threshold).
    let lits: Vec<String> = vec![
        "abc".into(),
        "def".into(),
        "ghi".into(),
        "jkl".into(),
        "mno".into(),
    ];
    assert!(
        emit_literal_set(&lits, true, &ctx)
            .to_string()
            .contains("CiTeddy")
    );
    // Same literals under 3 bytes -> not eligible, falls back to CiLiteralSet.
    let short: Vec<String> = vec![
        "ab".into(),
        "cd".into(),
        "ef".into(),
        "gh".into(),
        "ij".into(),
    ];
    let out = emit_literal_set(&short, true, &ctx).to_string();
    assert!(
        out.contains("CiLiteralSet") && !out.contains("CiTeddy"),
        "{out}"
    );
}

#[test]
fn emit_regex_uses_direct_literal_set_for_capture_free_alternations() {
    let ctx = set_ctx("EmitRegexLitSet", false, 0);
    // LTR, capture-free alternation of >= 2 pure literals -> direct LiteralSet,
    // not the CPS engine (pins the `!right_to_left` and `capture_count == 0` gates).
    let root = Node::Alternate(vec![Node::Multi("foo".into()), Node::Multi("bar".into())]);
    assert!(emit_regex(&root, &ctx).to_string().contains("LiteralSet"));
}

#[test]
fn capture_reverse_inner_searches_reject_on_a_required_byte() {
    let ctx = set_ctx("EmitRegexCapturedInner", false, 1);
    let root = Node::Concatenate(vec![
        Node::Capture {
            number: 1,
            name: None,
            child: Box::new(Node::SingleLoop {
                unit: SingleUnit::Set(cc(false, vec![range(' ', ' ')])),
                min: 0,
                max: INFINITE,
                kind: LoopKind::Greedy,
            }),
        },
        Node::Multi("# noqa".into()),
    ]);
    let out = emit_regex(&root, &ctx).to_string();
    assert!(
        out.contains("contains_byte (bytes , from , 113u8)"),
        "{out}"
    );
}

#[test]
fn captured_unfiltered_alternation_rejects_on_a_common_required_byte() {
    let ctx = set_ctx("EmitRegexRequiredByte", false, 2);
    let root = Node::Alternate(vec![
        Node::Concatenate(vec![
            Node::Backreference {
                index: 1,
                ignore_case: false,
            },
            Node::Capture {
                number: 1,
                name: None,
                child: Box::new(Node::Multi("AKIA".into())),
            },
            Node::Set(cc(false, vec![range('0', '9')])),
        ]),
        Node::Concatenate(vec![
            Node::Backreference {
                index: 2,
                ignore_case: false,
            },
            Node::Capture {
                number: 2,
                name: None,
                child: Box::new(Node::Multi("AROA".into())),
            },
        ]),
    ]);

    let out = emit_regex(&root, &ctx).to_string();
    assert!(out.contains("contains_byte (bytes , from , 65u8)"), "{out}");
}

#[test]
fn leading_class_pair_uses_the_vector_pair_scan_only_for_large_haystacks() {
    let ctx = set_ctx("EmitRegexLeadingPair", false, 0);
    let root = Node::Loop {
        child: Box::new(Node::Concatenate(vec![
            Node::Set(cc(false, vec![range('A', 'Z')])),
            Node::SingleLoop {
                unit: SingleUnit::Set(cc(false, vec![range('a', 'z')])),
                min: 1,
                max: INFINITE,
                kind: LoopKind::Atomic,
            },
        ])),
        min: 10,
        max: 100,
        kind: LoopKind::Greedy,
    };
    let out = emit_regex(&root, &ctx).to_string();
    assert!(out.contains("find_pair"), "{out}");
    assert!(out.contains("1 << 20"), "{out}");
    assert!(out.contains("leading_pair_first . find"), "{out}");
}

#[test]
fn large_alternation_merges_literal_and_inner_candidate_streams() {
    let mut ctx = set_ctx("EmitRegexPartitioned", false, 0);
    ctx.bytes = true;
    let mut branches = (0..14)
        .map(|index| Node::Multi(format!("literal{index:02}")))
        .collect::<Vec<_>>();
    branches.push(Node::Concatenate(vec![
        Node::SingleLoop {
            unit: SingleUnit::Set(cc(false, vec![range('0', '9')])),
            min: 1,
            max: INFINITE,
            kind: LoopKind::Atomic,
        },
        Node::Multi(":AA".into()),
    ]));
    branches.push(Node::Concatenate(vec![
        Node::SingleLoop {
            unit: SingleUnit::Set(cc(false, vec![range('a', 'z')])),
            min: 36,
            max: 36,
            kind: LoopKind::Greedy,
        },
        Node::Set(cc(false, vec![range('n', 'n'), range('N', 'N')])),
        Node::Set(cc(false, vec![range('r', 'r'), range('R', 'R')])),
        Node::Set(cc(false, vec![range('a', 'a'), range('A', 'A')])),
        Node::Set(cc(false, vec![range('l', 'l'), range('L', 'L')])),
    ]));

    let out = emit_regex(&Node::Alternate(branches), &ctx).to_string();
    assert!(out.contains("candidate_cache"), "{out}");
    assert!(out.contains("offset_finder"), "{out}");
    assert!(out.contains("inner_finder"), "{out}");
}

#[test]
fn emit_regex_fuses_the_leading_run_scan_into_the_entry_loop() {
    // `[a-z]{8}` gets a `ClassRun` start scan, and the loop that scan speaks for
    // is the whole entry point, so the fused loop is emitted and `run_forward`
    // -- and only `run_forward` -- is given it.
    let ctx = set_ctx("EmitRegexFused", false, 0);
    let out = emit_regex(&run('a', 'z', 8), &ctx).to_string();
    assert!(out.contains("sloop_run"), "{out}");
    assert!(
        out.contains(
            "run_forward :: < NCAPS , _ , _ > (bytes , true , from , next_start () , sloop_run_"
        ),
        "{out}"
    );
    // The fused fixed run continues directly after the confirmed bytes.
    assert!(
        out.contains("accept_0 (bytes , caps , pos + 8usize)")
            || out.contains("accept_0 (bytes , caps , pos + 8)"),
        "{out}"
    );
}

#[test]
fn emit_regex_fuses_a_byte_run_through_leading_assertions() {
    let ctx = set_ctx("EmitRegexAssertedRun", false, 0);
    let root = Node::Concatenate(vec![
        Node::Boundary(BoundaryKind::Boundary),
        run('a', 'z', 8),
        Node::Boundary(BoundaryKind::Boundary),
    ]);
    let out = emit_regex(&root, &ctx).to_string();
    assert!(out.contains("sloop_run"), "{out}");
    assert!(
        out.contains(
            "run_forward :: < NCAPS , _ , _ > (bytes , true , from , next_start () , boundary_"
        ),
        "{out}"
    );
    assert!(
        out.contains("boundary_1 (bytes , caps , pos + 8usize)")
            || out.contains("boundary_1 (bytes , caps , pos + 8)"),
        "{out}"
    );
}

#[test]
fn emit_regex_declines_fusion_when_the_run_is_not_the_entry_point() {
    // The run is still the leading one -- `leading_class_run` looks through a
    // capture -- but the entry point is the capture's own state, which sets the
    // group's start before the loop runs. Entering the loop past the confirmed
    // characters there would skip that, so no fused form may be used.
    let ctx = set_ctx("EmitRegexNotEntry", false, 1);
    let root = Node::Capture {
        number: 1,
        name: None,
        child: Box::new(run('a', 'z', 8)),
    };
    let out = emit_regex(&root, &ctx).to_string();
    assert!(
        out.contains("ClassRun") || out.contains("RangeScanner"),
        "{out}"
    );
    assert!(!out.contains("sloop_run"), "{out}");
}

#[test]
fn emit_regex_declines_fusion_for_a_run_that_can_take_high_characters() {
    // `[^\x00]{8}` takes every non-ASCII character too, so eight confirmed
    // *bytes* are not eight confirmed *characters* and the count the fused
    // prologue would install would be wrong.
    let ctx = set_ctx("EmitRegexHighRun", false, 0);
    let root = class_run(cc(true, vec![range('\0', '\0')]), 8);
    let out = emit_regex(&root, &ctx).to_string();
    assert!(!out.contains("sloop_run"), "{out}");
}

#[test]
fn capture_heavy_matchers_emit_a_nested_span_only_matcher() {
    let root = Node::Concatenate(
        (1..=16)
            .map(|number| Node::Capture {
                number,
                name: None,
                child: Box::new(Node::One(char::from(b'a' + number as u8 - 1))),
            })
            .collect(),
    );

    let below = emit_regex(&root, &set_ctx("FifteenCaptures", false, 15)).to_string();
    assert!(!below.contains("SpanOnly"), "{below}");

    let at_threshold = emit_regex(&root, &set_ctx("SixteenCaptures", false, 16)).to_string();
    assert!(
        at_threshold.contains("SixteenCapturesSpanOnly"),
        "{at_threshold}"
    );
    assert!(
        at_threshold.contains("mod __regexity_sixteencapturesspanonly"),
        "{at_threshold}"
    );
}

#[test]
fn capture_dependent_matchers_do_not_erase_captures() {
    let root = Node::Concatenate(vec![
        Node::Capture {
            number: 1,
            name: None,
            child: Box::new(Node::One('a')),
        },
        Node::Backreference {
            index: 1,
            ignore_case: false,
        },
    ]);
    let out = emit_regex(&root, &set_ctx("CapturedBackref", false, 16)).to_string();
    assert!(!out.contains("SpanOnly"), "{out}");
}

#[test]
fn captured_literal_prefixes_precheck_before_capture_recovery() {
    let root = Node::Concatenate(vec![
        Node::Multi("# ".into()),
        Node::Set(cc(false, vec![range('N', 'N'), range('n', 'n')])),
        Node::Set(cc(false, vec![range('O', 'O'), range('o', 'o')])),
        Node::Set(cc(false, vec![range('Q', 'Q'), range('q', 'q')])),
        Node::Set(cc(false, vec![range('A', 'A'), range('a', 'a')])),
        Node::Multi(": ".into()),
        Node::Capture {
            number: 1,
            name: None,
            child: Box::new(Node::One('x')),
        },
    ]);
    let out = emit_regex(&root, &set_ctx("PrefilteredCaptures", false, 1)).to_string();
    assert!(out.contains("run_captures_from"), "{out}");
    assert!(out.contains("ltr_prefilter"), "{out}");
    let guard = out
        .find("contains_byte (bytes , from")
        .expect("a mandatory byte should reject lines before prefiltering");
    let scan = out
        .find("let scan")
        .expect("the capture prefilter should still be emitted");
    assert!(guard < scan, "{out}");
}

/// The three regimes of [`PushBounds::window`], including the floor that only a
/// retention past the ceiling reaches.
///
/// The floor is the interesting one: above `PUSH_MAX_WINDOW` the window stops
/// growing with the headroom and starts growing with the retention again, so
/// that a push always has room for one full retention of *new* input. Without
/// it a pattern whose retention approaches the ceiling gets a window with
/// almost no room to push into, and the pusher makes no progress -- a hang, not
/// a wrong answer.
#[test]
fn push_window_has_a_floor_above_the_ceiling() {
    let w = |max_match_len, max_lookbehind| {
        PushBounds {
            max_match_len,
            max_lookbehind,
        }
        .window()
    };

    // Small retention: the minimum headroom dominates, so the window is
    // `retention + 3 + 1024`.
    assert_eq!(w(1, 0), 1 + 3 + 1024);
    assert_eq!(w(4, 6), 10 + 3 + 1024);
    // Once `retention * 16` passes 1024 the scaled headroom takes over.
    assert_eq!(w(100, 0), 100 + 3 + 1600);
    // Large enough that `retention * 17 + 3` exceeds the 16 KiB ceiling, but
    // `2 * retention + 3` does not: the window is clamped to the ceiling.
    assert_eq!(w(2000, 0), 16 * 1024);
    // `2 * retention + 3` past the ceiling: the floor wins, and the window
    // grows with the retention rather than staying at the ceiling.
    assert_eq!(w(10_000, 0), 20_003);
    assert_eq!(w(9000, 1000), 20_003);
    // Exactly at the crossover, and one byte either side of it: `2 * 8190 + 3`
    // is 16383 and fits under the ceiling, while `2 * 8191 + 3` is 16385 and
    // does not, so 8191 is the first retention the floor rescues.
    assert_eq!(w(8189, 0), 16 * 1024);
    assert_eq!(w(8190, 0), 16 * 1024);
    assert_eq!(w(8191, 0), 2 * 8191 + 3);
    // Whatever the regime, the window always leaves room for a full retention
    // of new input on top of what a trim keeps.
    for r in [0usize, 1, 100, 8190, 8191, 8192, 10_000, 100_000] {
        assert!(
            w(r, 0) >= 2 * r + 3,
            "retention {r} has no room to push into"
        );
    }
}
