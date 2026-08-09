//! Tests for the node-level analyses the emitters build on.
//!
//! Pins the exact return values of these helpers; see the module doc on the
//! parent for why the differential corpus cannot.

use crate::fast_hash::FastHashSet;
use std::ptr;

use proc_macro2::TokenStream;

use crate::ast::{AnchorKind, BoundaryKind, INFINITE, LoopKind, Node, SingleUnit};
use crate::builder::regex_options::RegexOptions;
use crate::char_class::{Builtin, CharClass, ClassItem, SetOp};
use crate::emit::*;
use crate::parser::parse;
use crate::reduce::{FirstSet, reduce};

use super::support::*;

#[test]
fn anchored_ascii_token_proofs_require_complete_uncommitted_character_paths() {
    let proof = |pattern| {
        let parsed = parse(pattern, RegexOptions::NONE)
            .expect("test fixture must compile or produce the expected match");
        crate::emit::regex::whole_ascii_class_match(&reduce(parsed.root, Dir::Forward))
    };
    for (pattern, expected) in [
        (r"^(?:word\(|[0-9]|[-+])+$", true),
        (r"\A(?:word\(|[0-9]){2,}\z", true),
        (r"^(?:word\(|[0-9]){1,3}$", false),
        (r"^(?:word\(|[0-9])*$", false),
        (r"^(?>(?:a?|[0-9])+)$", false),
        (r"^(?=Z)(?:word\(|[0-9])+$", false),
        (r"^(?:word\(|[0-9])+(?=Z)$", false),
        (r"^(?:word\(|[0-9])+\b$", false),
    ] {
        let result = proof(pattern);
        assert_eq!(result.is_some(), expected, "{pattern}: {result:?}");
        if let Some((mask, min)) = result {
            assert_ne!(mask & (1 << b'0'), 0, "{pattern}");
            assert_eq!(mask & (1 << b'w'), 0, "{pattern}");
            assert!(min > 0);
        }
    }
}

#[test]
fn contextual_literals_use_alternative_suffixes_and_allow_empty_predecessors() {
    let edges = |pattern| {
        let parsed = parse(pattern, RegexOptions::NONE)
            .expect("test fixture must compile or produce the expected match");
        crate::emit::regex::contextual_literal_edges(&reduce(parsed.root, Dir::Forward), b"AFTER")
            .expect("test fixture must compile or produce the expected match")
    };
    let (FirstSet::Required(Some(before)), FirstSet::Required(Some(after))) =
        edges(r"(?:(foo)|(bar))AFTER[xy]")
    else {
        panic!("both consumed context sets are required");
    };
    for character in ['o', 'r'] {
        assert!(before.contains(character));
    }
    for character in ['f', 'b', ')'] {
        assert!(!before.contains(character));
    }
    assert!(after.contains('x') && after.contains('y'));
    let (FirstSet::Required(Some(before)), _) = edges(r"(?:(foo)|(bar\d*))AFTER[xy]") else {
        panic!("optional suffixes retain every possible final character");
    };
    for character in ['o', 'r', '3', '٣'] {
        assert!(before.contains(character));
    }
    assert!(!before.contains('a'));
    let (before, _) = edges(r"(?:\[[^]]+\]|)AFTER[xy]");
    assert!(!matches!(before, FirstSet::Required(_)));
}

#[test]
fn mandatory_successor_pairs_cross_repeats_and_nonnullable_alternations() {
    let pairs = |pattern| {
        let parsed = parse(pattern, RegexOptions::NONE)
            .expect("test fixture must compile or produce the expected match");
        required_byte_successors(&reduce(parsed.root, Dir::Forward))
    };
    for (pattern, expected) in [
        (r"(?:[a-z]!\b){2,4}(?:2[0-4]|[01]?[0-9])", true),
        (r"(?:[a-z]!\b){0,4}(?:2[0-4]|[01]?[0-9])", false),
        (r"(?:[a-z]!){2,4}(?:[0-9])?", false),
        (r"(?:[a-z]!){2,4}(?:[0-9]|)", false),
        (r"(?:[a-z]!)?(?:[0-9]|x)", false),
        (r"(?:[a-z]!){2,4}(?:[0-9]|xy)", true),
    ] {
        let found = pairs(pattern);
        let successor = found.iter().find(|(byte, _)| *byte == b'!');
        assert_eq!(successor.is_some(), expected, "{pattern}: {found:?}");
        if let Some((_, class)) = successor {
            assert!(class.contains('0'), "{pattern}");
            assert!(!class.contains('\n'), "{pattern}");
        }
    }
}

#[test]
fn successor_prefix_bounds_follow_the_same_pair_witness() {
    for (pattern, expected) in [
        (r"(?:[a-c]{1,3}!){2}[0-9]", Some(7)),
        (
            r"(?:[a-c]{1,3}!){2}[0-9]|(?:[d-f]{1,5}!){2,3}[A-F]",
            Some(17),
        ),
        (r"[é🙂]{1,3}![0-9]+", Some(12)),
        (r"(?:[a-c]{1,3}![0-9])+", Some(3)),
        (r"[ab]x!Q[uv]*![0-9]+", None),
    ] {
        let parsed = parse(pattern, RegexOptions::NONE)
            .expect("test fixture must compile or produce the expected match");
        let root = reduce(parsed.root, Dir::Forward);
        let pairs = required_byte_successor_bounds(&root);
        let (_, successors, bound) = pairs
            .iter()
            .find(|(byte, _, _)| *byte == b'!')
            .expect("every branch requires an exclamation pair");
        assert_eq!(*bound, expected, "{pattern}: {pairs:?}");
        assert!(successors.contains('0'), "{pattern}: {pairs:?}");
        assert!(!successors.contains('Q'), "{pattern}: {pairs:?}");
    }
}

#[test]
fn contextual_literals_only_follow_mandatory_paths() {
    for (pattern, expected) in [
        (r"((?:[xy]TOKEN[ab]){1,2})", true),
        (r"(?>[xy]TOKEN[ab])", true),
        (r"(?:[xy]TOKEN[ab])?", false),
        (r"[xy](?:TOKEN)?[ab]", false),
        (r"[xy]TOKEN[ab]|[zw]TOKEN[cd]", false),
        (r"(?=[xy]TOKEN[ab])", false),
    ] {
        let root = reduce(
            parse(pattern, RegexOptions::NONE)
                .expect("test fixture must compile or produce the expected match")
                .root,
            Dir::Forward,
        );
        assert_eq!(
            crate::emit::regex::contextual_literal_edges(&root, b"TOKEN").is_some(),
            expected,
            "{pattern}",
        );
    }
    let root = reduce(
        parse(r"[ \t]Ж+[ab]", RegexOptions::NONE)
            .expect("test fixture must compile or produce the expected match")
            .root,
        Dir::Forward,
    );
    let (before, after) = crate::emit::regex::contextual_literal_edges(&root, "Ж".as_bytes())
        .expect("test fixture must compile or produce the expected match");
    assert!(matches!(before, crate::reduce::FirstSet::Required(Some(_))));
    assert!(matches!(after, crate::reduce::FirstSet::Unknown));
}

#[test]
fn count_neutral_literal_edges_preserve_branch_priority_and_single_unit_progress() {
    for (pattern, expected) in [
        (r"(.*?)/services/vendor\.security.*?", true),
        (r"(.*?)/services/vendor.security.*?", false),
        (r"[xy]{0,3}?(?:ax|ay)z*?", true),
        (r".*?ab", true),
        (r"ab.*?", true),
        (r"abx*", true),
        (r"ab.*", false),
        (r"ab.*?c", false),
        (r"(?:x*?ab|x)", false),
        (r"(?:ab)*?b", false),
        (r"^.*?ab", false),
        (r".*?\bab", false),
        (r"(?>.*?ab)", false),
        (r"a*?.*?", false),
    ] {
        let root = parse(pattern, RegexOptions::NONE)
            .expect("test fixture must compile or produce the expected match")
            .root;
        assert_eq!(
            crate::emit::regex::count_neutral_literal_set(&root, false).is_some(),
            expected,
            "{pattern}",
        );
    }
}

#[test]
fn mandatory_run_minima_exclude_optional_paths_and_separated_repetitions() {
    let Node::Set(class) = parse(r"[0-9]", RegexOptions::NONE)
        .expect("test fixture must compile or produce the expected match")
        .root
    else {
        panic!("digit set should remain a class");
    };
    for (pattern, expected) in [
        (r"([0-9]{7})", 7),
        (r"([0-9]{7})?", 0),
        (r"(?:x[0-9]{7}z){2}", 7),
        (r"(?:x[0-9]{7}z){0,2}", 0),
        (r"[0-9]{2}x[0-9]{5}", 5),
        (r"(?:x[0-9]{7}|y[0-9]{3})", 3),
        (r"(?:x[0-9]{7}|y)", 0),
        (r"[0-5][0-9]{2}", 3),
        (r"(?:[0-5][0-9]){3}", 6),
        (r"(?:[0-5][0-9]?){3}", 3),
        (r"[0-9]{2}x?[0-9]{3}", 3),
        (r"[0-9]{2}[x0-9]?[0-9]{3}", 3),
        (r"[0-9]{2}[0-9]?[0-9]{3}", 5),
        (r"[0-9]{2}(?:x[0-9]{7}z){2}[0-9]{4}", 7),
        (r"[0-9]{2}(?=...)[0-9]{3}", 5),
        (r"(?=[0-9]{7})x", 0),
        (r"(?:[0-9]{7}|x[0-9]{3}){2}", 3),
        (r"[0-9]{3}界[0-9]{4}", 4),
        (r"\d[0-9]{2}", 2),
        (r"[0-9]{2}(?:[0-9]{3}|[2-4]{4})[0-9]{2}", 7),
    ] {
        let root = reduce(
            parse(pattern, RegexOptions::NONE)
                .expect("test fixture must compile or produce the expected match")
                .root,
            Dir::Forward,
        );
        assert_eq!(
            required_class_run_minimum(&root, &class),
            expected,
            "{pattern}"
        );
    }
    let repeated = Node::Loop {
        child: Box::new(Node::SingleLoop {
            unit: SingleUnit::Set(class.clone()),
            min: 2,
            max: 2,
            kind: LoopKind::Greedy,
        }),
        min: u32::MAX - 1,
        max: u32::MAX - 1,
        kind: LoopKind::Greedy,
    };
    assert_eq!(required_class_run_minimum(&repeated, &class), u32::MAX);
}

#[test]
fn end_required_ascii_mask_ignores_zero_width_assertions_but_not_nullable_matches() {
    let root = parse(r"\b\d{4}\b$", RegexOptions::NONE)
        .expect("test fixture must compile or produce the expected match")
        .root;
    let mask = end_required_ascii_mask(&root)
        .expect("test fixture must compile or produce the expected match");
    assert!(ascii_mask_has(mask, '4'));
    assert!(!ascii_mask_has(mask, 'a'));
    let nullable = parse(r"\b\d*\b$", RegexOptions::NONE)
        .expect("test fixture must compile or produce the expected match")
        .root;
    assert!(end_required_ascii_mask(&nullable).is_none());
    let tails = parse(r"\d+[xyz]?\b$", RegexOptions::NONE)
        .expect("test fixture must compile or produce the expected match")
        .root;
    let mask = end_required_ascii_mask(&tails)
        .expect("test fixture must compile or produce the expected match");
    assert!(ascii_mask_has(mask, '4') && ascii_mask_has(mask, 'x'));
    assert!(!ascii_mask_has(mask, 'a'));
}

fn ascii_mask_has(mask: u128, character: char) -> bool {
    (mask >> u32::from(character)) & 1 != 0
}

#[test]
fn repeated_byte_count_declines_lazy_runs() {
    for kind in [LoopKind::Greedy, LoopKind::Lazy, LoopKind::Atomic] {
        let run = Node::SingleLoop {
            unit: SingleUnit::One('a'),
            min: 1,
            max: INFINITE,
            kind,
        };
        assert_eq!(
            unbounded_single_byte_run(&run),
            (kind != LoopKind::Lazy).then_some((b'a', 1))
        );
    }
    let lazy_tail = Node::Concatenate(vec![
        Node::One('a'),
        Node::SingleLoop {
            unit: SingleUnit::One('a'),
            min: 0,
            max: INFINITE,
            kind: LoopKind::Lazy,
        },
    ]);
    assert_eq!(unbounded_single_byte_run(&lazy_tail), None);
}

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
fn required_character_class_unions_mandatory_alternatives() {
    let spaces = CharClass::builtin(Builtin::PythonSpace);
    let root = Node::Concatenate(vec![
        Node::SingleLoop {
            unit: SingleUnit::Notone('\n'),
            min: 0,
            max: INFINITE,
            kind: LoopKind::Greedy,
        },
        Node::Capture {
            child: Box::new(Node::Alternate(vec![
                Node::SingleLoop {
                    unit: SingleUnit::Set(spaces),
                    min: 1,
                    max: INFINITE,
                    kind: LoopKind::Greedy,
                },
                Node::One('*'),
            ])),
            number: 1,
            name: None,
        },
    ]);
    let required = required_character_classes(&root);
    assert_eq!(required.len(), 1);
    assert!(required[0].contains('*'));
    assert!(required[0].contains(' '));
    assert!(required[0].contains('\u{2028}'));
    assert!(!required[0].contains('a'));
}

#[test]
fn required_character_classes_keep_reordered_common_requirements() {
    let letters = cc(false, vec![range('a', 'z')]);
    let digits = cc(false, vec![range('0', '9')]);
    let root = Node::Alternate(vec![
        Node::Concatenate(vec![Node::Set(letters.clone()), Node::Set(digits.clone())]),
        Node::Concatenate(vec![Node::Set(digits.clone()), Node::Set(letters.clone())]),
    ]);

    assert_eq!(required_character_classes(&root), vec![letters, digits]);
}

#[test]
fn required_classes_count_each_branch_once_and_keep_complements() {
    let root = Node::Alternate(vec![
        Node::Concatenate(vec![Node::One('x'), Node::One('x'), Node::One('y')]),
        Node::Concatenate(vec![Node::One('y'), Node::One('z')]),
    ]);
    let required = required_character_classes(&root);
    assert_eq!(required.len(), 2);
    assert_eq!(required[0], CharClass::single('y'));
    assert!(required[1].contains('x') && required[1].contains('z'));
    assert!(!required[1].contains('y'));

    let root = Node::Alternate(vec![
        Node::Concatenate(vec![Node::Notone('a'), Node::One('x')]),
        Node::Concatenate(vec![Node::Notone('b'), Node::One('y')]),
    ]);
    let required = required_character_classes(&root);
    let complement_rank = (0u8..=127)
        .filter(|byte| !matches!(*byte, b'a' | b'b'))
        .map(byte_rank)
        .min()
        .expect("test fixture must compile or produce the expected match");
    assert!(complement_rank < byte_rank(b'x') && complement_rank < byte_rank(b'y'));
    // Both complements are unique: the primary frequency-first selection
    // therefore unions them, while the extra width-first proofs stay narrower.
    assert_eq!(required.len(), 3);
    for character in ['\0', 'a', 'b', 'x', 'y', '\u{80}', '\u{10ffff}'] {
        assert!(required[0].contains(character), "{character:?}");
    }
    assert!(!required[1].contains('a'));
    assert!(required[1].contains('b') && required[1].contains('\u{80}'));
    assert!(required[2].contains('x') && required[2].contains('y'));
    assert!(!required[2].contains('a') && !required[2].contains('\u{80}'));
}

#[test]
fn borrowed_first_chars_preserve_nullable_and_unknown_suffixes() {
    let optional = Node::SingleLoop {
        unit: SingleUnit::One('a'),
        min: 0,
        max: INFINITE,
        kind: LoopKind::Greedy,
    };
    let unknown = Node::Backreference {
        index: 1,
        ignore_case: false,
    };
    for (nodes, expected) in [
        (vec![], Some(vec![])),
        (
            vec![Node::Empty, Node::Anchor(AnchorKind::Beginning)],
            Some(vec![]),
        ),
        (
            vec![optional.clone(), Node::One('b'), unknown.clone()],
            Some(vec![CharClass::single('a'), CharClass::single('b')]),
        ),
        (vec![optional, unknown], None),
    ] {
        assert_eq!(first_chars_sequence(&nodes), expected);
        assert_eq!(
            first_chars_sequence(&nodes),
            first_chars(&Node::Concatenate(nodes.clone())),
        );
    }
}

#[test]
fn required_character_classes_keep_branch_specific_alternatives() {
    let word = cc(false, vec![range('a', 'z')]);
    let root = Node::Alternate(vec![
        Node::Concatenate(vec![Node::One('$'), Node::Set(word.clone())]),
        Node::Concatenate(vec![Node::Set(word.clone()), Node::One(':')]),
    ]);

    let required = required_character_classes(&root);
    assert_eq!(required.len(), 2);
    assert_eq!(required[0], word);
    assert!(required[1].contains('$'));
    assert!(required[1].contains(':'));
    assert!(!required[1].contains('a'));
}

#[test]
fn required_character_classes_avoid_partially_shared_branch_bytes() {
    let digits = || Node::Set(cc(false, vec![range('0', '9')]));
    let root = Node::Alternate(vec![
        Node::Concatenate(vec![Node::One('0'), Node::One('x')]),
        Node::Concatenate(vec![Node::One('0'), Node::One('b')]),
        Node::Concatenate(vec![Node::One('0'), Node::One('o')]),
        Node::Concatenate(vec![digits(), Node::One(':')]),
        Node::Concatenate(vec![digits(), Node::One('/')]),
        Node::Concatenate(vec![digits(), Node::One('e')]),
    ]);

    let required = required_character_classes(&root);
    assert_eq!(required.len(), 1);
    for character in ['x', 'b', 'o', ':', '/', 'e'] {
        assert!(required[0].contains(character));
    }
    assert!(!required[0].contains('0'));
}

#[test]
fn nested_optional_dotall_run_is_a_wildcard_with_continuation() {
    let any = cc(false, vec![range('\0', char::MAX)]);
    let root = Node::Concatenate(vec![
        Node::Loop {
            child: Box::new(Node::Capture {
                number: 1,
                name: None,
                child: Box::new(Node::Concatenate(vec![
                    Node::SingleLoop {
                        unit: SingleUnit::Set(any),
                        min: 1,
                        max: INFINITE,
                        kind: LoopKind::Greedy,
                    },
                    Node::One(' '),
                ])),
            }),
            min: 0,
            max: 1,
            kind: LoopKind::Greedy,
        },
        Node::Set(cc(false, vec![range('1', '9')])),
        Node::Anchor(AnchorKind::End),
    ]);

    assert!(has_unbounded_wildcard_with_continuation(&root));
}

#[test]
fn leading_unbounded_unit_requires_a_substantial_continuation() {
    let run = |min| Node::SingleLoop {
        unit: SingleUnit::Set(cc(false, vec![range('a', 'z')])),
        min,
        max: INFINITE,
        kind: LoopKind::Greedy,
    };
    let substantial = Node::Concatenate(vec![
        Node::Capture {
            child: Box::new(run(0)),
            number: 1,
            name: None,
        },
        Node::One(' '),
        Node::Capture {
            child: Box::new(run(1)),
            number: 2,
            name: None,
        },
    ]);
    assert!(leading_unbounded_unit(&substantial).is_some());

    assert!(leading_unbounded_unit(&run(1)).is_none());
    assert!(leading_unbounded_unit(&Node::Concatenate(vec![run(1), Node::One('x')])).is_none());
    assert!(
        leading_unbounded_unit(&Node::Concatenate(vec![
            run(1),
            Node::Lookaround {
                negative: true,
                behind: false,
                child: Box::new(Node::One('x')),
            },
        ]))
        .is_none()
    );

    let repeated = Node::Loop {
        child: Box::new(Node::Concatenate(vec![
            run(1),
            Node::One('='),
            Node::One('"'),
        ])),
        min: 1,
        max: INFINITE,
        kind: LoopKind::Greedy,
    };
    assert!(leading_unbounded_unit(&repeated).is_some());
}

#[test]
fn split_leading_unbounded_unit_requires_the_same_unit() {
    let class = cc(true, vec![range(':', ':'), range('=', '=')]);
    let split = Node::Capture {
        child: Box::new(Node::Concatenate(vec![
            Node::Set(class.clone()),
            Node::SingleLoop {
                unit: SingleUnit::Set(class.clone()),
                min: 0,
                max: INFINITE,
                kind: LoopKind::Greedy,
            },
        ])),
        number: 1,
        name: None,
    };
    assert!(has_split_leading_unbounded_unit(&split));

    let different = Node::Concatenate(vec![
        Node::Set(class),
        Node::SingleLoop {
            unit: SingleUnit::One('x'),
            min: 0,
            max: INFINITE,
            kind: LoopKind::Greedy,
        },
    ]);
    assert!(!has_split_leading_unbounded_unit(&different));
}

#[test]
fn leading_nullable_unbounded_unit_excludes_other_repetitions() {
    let star = Node::SingleLoop {
        unit: SingleUnit::One(','),
        min: 0,
        max: INFINITE,
        kind: LoopKind::Greedy,
    };
    assert!(has_leading_nullable_unbounded_unit(&Node::Concatenate(
        vec![star, Node::Multi("DEV_".into())]
    )));
    assert!(!has_leading_nullable_unbounded_unit(&Node::Loop {
        child: Box::new(Node::Multi("abc".into())),
        min: 1,
        max: 64,
        kind: LoopKind::Greedy,
    }));
}

#[test]
fn leading_nullable_unbounded_unit_sees_optional_and_general_runs() {
    for (pattern, expected) in [
        (r"^(.+?)?x", true),
        (r"^(?:ab)*x", true),
        (r"^(?:ab)*?x", true),
        (r"^(?:ab){0,4}x", false),
        (r"^(.+?){1,2}x", false),
        (r"^(?:a?)*x", false),
    ] {
        let parsed = parse(pattern, RegexOptions::NONE)
            .expect("test fixture must compile or produce the expected match");
        assert_eq!(
            has_leading_nullable_unbounded_unit(&parsed.root),
            expected,
            "{pattern}"
        );
    }
}

#[test]
fn leading_unbounded_run_sees_through_alternation_branches() {
    let letters = cc(false, vec![range('a', 'z')]);
    let fixed_branch = Node::Concatenate(vec![
        Node::Anchor(AnchorKind::Start),
        Node::Multi("az.".into()),
        Node::SingleLoop {
            unit: SingleUnit::Set(letters.clone()),
            min: 1,
            max: INFINITE,
            kind: LoopKind::Greedy,
        },
    ]);
    let unbounded_branch = Node::Concatenate(vec![
        Node::Anchor(AnchorKind::Start),
        Node::SingleLoop {
            unit: SingleUnit::Set(letters),
            min: 1,
            max: INFINITE,
            kind: LoopKind::Greedy,
        },
        Node::One('-'),
        Node::One('x'),
    ]);
    assert!(!has_leading_unbounded_run(&fixed_branch));
    assert!(has_leading_unbounded_run(&Node::Alternate(vec![
        fixed_branch.clone(),
        unbounded_branch,
    ])));
    assert!(!has_leading_unbounded_run(&Node::Alternate(vec![
        fixed_branch.clone(),
        fixed_branch,
    ])));
}

#[test]
fn long_leading_class_run_requires_a_suffix() {
    let run = |min, max| Node::SingleLoop {
        unit: SingleUnit::Set(cc(false, vec![range('0', '9')])),
        min,
        max,
        kind: LoopKind::Greedy,
    };

    assert!(has_long_leading_class_run_with_required_continuation(
        &Node::Concatenate(vec![run(8, 8), Node::One('-')]),
        false,
    ));
    assert!(!has_long_leading_class_run_with_required_continuation(
        &run(32, 32),
        false,
    ));
    assert!(!has_long_leading_class_run_with_required_continuation(
        &Node::Concatenate(vec![run(4, 4), Node::One('-')]),
        false,
    ));
}

#[test]
fn line_start_run_literal_accepts_only_the_direct_shape() {
    let spaces = SingleUnit::Set(cc(false, vec![range(' ', ' ')]));
    let root = Node::Concatenate(vec![
        Node::Anchor(AnchorKind::Bol),
        Node::SingleLoop {
            unit: spaces,
            min: 0,
            max: INFINITE,
            kind: LoopKind::Greedy,
        },
        Node::Multi("topics".into()),
        Node::One('='),
    ]);
    assert_eq!(
        line_start_run_literal(&root).map(|(_, literal, ci)| (literal, ci)),
        Some(("topics=".into(), false))
    );
    assert!(
        line_start_run_literal(&Node::Concatenate(vec![
            Node::Anchor(AnchorKind::Bol),
            Node::Multi("topics".into()),
        ]))
        .is_none()
    );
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
    // A leading alternation remains visible through the surrounding
    // concatenation, so its branches can drive a shared candidate scan.
    assert_eq!(
        leading_literal_set(&Node::Concatenate(vec![
            Node::Alternate(vec![
                Node::Multi("please".into()),
                Node::Multi("retry".into())
            ]),
            Node::One('!'),
        ])),
        Some((vec!["please!".to_string(), "retry!".to_string()], false))
    );
}

#[test]
fn nested_leading_literal_sets_keep_their_complete_finite_prefixes() {
    for (pattern, expected) in [
        (r"\b((?:pack|bundle):\S+) near ", vec!["bundle:", "pack:"]),
        (
            r"\b((?:pack|bundle)_?=\S+) near ",
            vec!["bundle=", "bundle_=", "pack=", "pack_="],
        ),
        (r"\b((?:包装|集合):\S+) near ", vec!["包装:", "集合:"]),
    ] {
        let root = reduce(
            parse(pattern, RegexOptions::NONE)
                .expect("test fixture must compile or produce the expected match")
                .root,
            Dir::Forward,
        );
        let (mut literals, folded) = leading_literal_set(&root)
            .expect("test fixture must compile or produce the expected match");
        literals.sort();
        assert_eq!(literals, expected, "{pattern}");
        assert!(!folded, "{pattern}");
    }
}

#[test]
fn anchored_to_start_detects_start_anchors() {
    assert!(anchored_to_start(&Node::Anchor(AnchorKind::Beginning)));
    assert!(!anchored_to_start(&Node::Anchor(AnchorKind::Start)));
    assert!(anchored_to_start(&Node::Concatenate(vec![
        Node::Anchor(AnchorKind::Beginning),
        Node::One('a'),
    ])));
    assert!(anchored_to_start(&Node::Capture {
        number: 1,
        name: None,
        child: Box::new(Node::Anchor(AnchorKind::Beginning)),
    }));
    assert!(!anchored_to_start(&Node::Atomic(Box::new(Node::Anchor(
        AnchorKind::Start
    )))));
    // Non-start anchors and plain literals are not start-anchored.
    assert!(!anchored_to_start(&Node::One('a')));
    assert!(!anchored_to_start(&Node::Anchor(AnchorKind::End)));
    assert!(!anchored_to_start(&Node::Concatenate(vec![Node::One('a')])));
}

#[test]
fn without_input_start_removes_only_start_anchored_paths() {
    let start = || Node::Anchor(AnchorKind::Beginning);
    assert_eq!(without_input_start(&Node::One('a')), None);
    assert_eq!(
        without_input_start(&Node::Anchor(AnchorKind::Bol)),
        None,
        "a line start can match later"
    );
    assert_eq!(
        without_input_start(&Node::Concatenate(vec![start(), Node::One('a')])),
        Some(Node::Nothing)
    );
    assert_eq!(
        without_input_start(&Node::Alternate(vec![
            Node::Concatenate(vec![start(), Node::One('a')]),
            Node::One('b'),
            Node::One('c'),
        ])),
        Some(Node::Alternate(vec![Node::One('b'), Node::One('c')]))
    );
    assert_eq!(
        without_input_start(&Node::Concatenate(vec![
            Node::Capture {
                number: 1,
                name: None,
                child: Box::new(Node::Alternate(vec![start(), Node::One('/')])),
            },
            Node::One('a'),
        ])),
        Some(Node::Concatenate(vec![
            Node::Capture {
                number: 1,
                name: None,
                child: Box::new(Node::One('/')),
            },
            Node::One('a'),
        ]))
    );
    let optional_start = |min| Node::Loop {
        child: Box::new(start()),
        min,
        max: 1,
        kind: LoopKind::Greedy,
    };
    assert_eq!(
        without_input_start(&Node::Concatenate(vec![optional_start(0), Node::One('a')])),
        Some(Node::Concatenate(vec![Node::Empty, Node::One('a')]))
    );
    assert_eq!(
        without_input_start(&Node::Concatenate(vec![optional_start(1), Node::One('a')])),
        Some(Node::Nothing)
    );
}

#[test]
fn without_leading_line_start_keeps_a_line_start_after_consumed_text() {
    let line_start = || Node::Anchor(AnchorKind::Bol);
    assert_eq!(without_leading_line_start(&Node::One('a')), None);
    assert_eq!(
        without_leading_line_start(&Node::Concatenate(vec![
            Node::One('a'),
            Node::One('\n'),
            line_start(),
        ])),
        None,
        "a line start after a consumed newline can still hold"
    );
    assert_eq!(
        without_leading_line_start(&Node::Alternate(vec![
            Node::Concatenate(vec![line_start(), Node::One('a')]),
            Node::One('b'),
        ])),
        Some(Node::One('b'))
    );
    assert_eq!(
        without_leading_line_start(&Node::Alternate(vec![line_start(), line_start()])),
        Some(Node::Nothing)
    );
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
        std::collections::BTreeSet::from([b'A'])
    );
}

#[test]
fn positive_lookahead_contributes_required_classes() {
    let root = Node::Concatenate(vec![
        Node::Lookaround {
            negative: false,
            behind: false,
            child: Box::new(Node::Set(cc(false, vec![range('0', '9')]))),
        },
        Node::SingleLoop {
            unit: SingleUnit::Set(cc(false, vec![range('a', 'z')])),
            min: 0,
            max: INFINITE,
            kind: LoopKind::Greedy,
        },
    ]);
    assert_eq!(
        required_character_classes(&root),
        vec![cc(false, vec![range('0', '9')])]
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

#[test]
fn capture_free_assertions_offer_only_one_answer() {
    for (pattern, expected) in [
        (r"(?=a|aa)", false),
        (r"(?!a+)", false),
        (r"(?<=a|aa)", false),
        (r"(?<!a{1,2})", false),
        (r"(?=(a|aa))", true),
        (r"(?<!(a{1,2}))", true),
    ] {
        let parsed = parse(pattern, RegexOptions::NONE)
            .expect("test fixture must compile or produce the expected match");
        for dir in [Dir::Forward, Dir::Backward] {
            assert_eq!(has_choice_point(&parsed.root, dir), expected, "{pattern}");
        }
    }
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

#[test]
fn bounded_anchored_ascii_match_has_a_maximum_haystack_length() {
    let root = Node::Concatenate(vec![
        Node::Anchor(AnchorKind::Beginning),
        Node::SingleLoop {
            unit: SingleUnit::Set(cc(false, vec![range('a', 'z')])),
            min: 1,
            max: 240,
            kind: LoopKind::Greedy,
        },
        Node::Anchor(AnchorKind::End),
    ]);

    assert_eq!(anchored_max_haystack_bytes(&root, false), Some(240));
}

#[test]
fn bounded_end_anchored_match_has_a_maximum_search_window() {
    let root = Node::Concatenate(vec![Node::Notone(';'), Node::Anchor(AnchorKind::End)]);
    assert_eq!(end_anchored_max_match_bytes(&root, false), Some(4));
}

#[test]
fn bounded_end_anchored_alternation_has_a_maximum_search_window() {
    let anchored = |literal: &str| {
        Node::Concatenate(vec![
            Node::Multi(literal.into()),
            Node::Anchor(AnchorKind::End),
        ])
    };
    let root = Node::Alternate(vec![anchored("true"), anchored("false")]);
    assert_eq!(end_anchor_kind(&root), Some(AnchorKind::End));
    assert_eq!(end_anchored_max_match_bytes(&root, false), Some(5));

    let root = Node::Alternate(vec![anchored("true"), Node::Multi("false".into())]);
    assert_eq!(end_anchor_kind(&root), None);
    assert_eq!(end_anchored_max_match_bytes(&root, false), None);
}

#[test]
fn end_required_ascii_mask_unions_nullable_consuming_suffixes_without_admitting_empty() {
    let digits = Node::SingleLoop {
        unit: SingleUnit::Set(cc(false, vec![ClassItem::Builtin(Builtin::Digit)])),
        min: 1,
        max: INFINITE,
        kind: LoopKind::Greedy,
    };
    let optional = |child| Node::Loop {
        child: Box::new(child),
        min: 0,
        max: 1,
        kind: LoopKind::Greedy,
    };
    let root = Node::Concatenate(vec![
        digits.clone(),
        optional(Node::Capture {
            number: 1,
            name: None,
            child: Box::new(Node::Concatenate(vec![
                Node::One('-'),
                Node::SingleLoop {
                    unit: SingleUnit::Set(cc(false, vec![range('a', 'z')])),
                    min: 1,
                    max: INFINITE,
                    kind: LoopKind::Greedy,
                },
                optional(Node::Concatenate(vec![Node::One('.'), digits.clone()])),
            ])),
        }),
        Node::Anchor(AnchorKind::End),
    ]);
    assert_eq!(end_required_class(&root), None);
    let mask = end_required_ascii_mask(&root)
        .expect("test fixture must compile or produce the expected match");
    for ch in ['0', '9', 'a', 'z'] {
        assert!(ascii_mask_has(mask, ch), "{ch:?}");
    }
    for ch in ['.', '-', ' ', '\n'] {
        assert!(!ascii_mask_has(mask, ch), "{ch:?}");
    }
    assert_eq!(end_required_ascii_mask(&optional(root)), None);

    let root = Node::Concatenate(vec![
        digits,
        Node::Alternate(vec![Node::Empty, Node::One('x')]),
        Node::Anchor(AnchorKind::End),
    ]);
    let mask = end_required_ascii_mask(&root)
        .expect("test fixture must compile or produce the expected match");
    assert!(ascii_mask_has(mask, 'x') && ascii_mask_has(mask, '3'));
    assert!(!ascii_mask_has(mask, 'y'));
}

#[test]
fn end_required_ascii_mask_covers_complements_and_set_operations() {
    let at_end = |node| Node::Concatenate(vec![node, Node::Anchor(AnchorKind::End)]);
    let complement = Node::Set(cc(true, vec![range('a', 'a')]));
    let mask = end_required_ascii_mask(&at_end(complement.clone()))
        .expect("test fixture must compile or produce the expected match");
    assert!(!ascii_mask_has(mask, 'a'));
    assert!(ascii_mask_has(mask, 'b') && ascii_mask_has(mask, '\n'));
    for branches in [
        vec![complement.clone(), Node::One('a')],
        vec![Node::One('a'), complement],
    ] {
        let mask = end_required_ascii_mask(&at_end(Node::Alternate(branches)))
            .expect("test fixture must compile or produce the expected match");
        assert!(ascii_mask_has(mask, 'a') && ascii_mask_has(mask, 'b'));
    }
    // A set operation's membership is not computed here, so its mask admits
    // every ASCII character rather than risk leaving one out.
    let difference = Node::Set(CharClass {
        negated: false,
        items: vec![range('a', 'z')],
        ops: vec![(SetOp::Difference, CharClass::single('x'))],
    });
    assert_eq!(
        end_required_ascii_mask(&at_end(difference)),
        Some(u128::MAX)
    );
    let root = at_end(Node::Concatenate(vec![
        Node::One('a'),
        Node::SingleLoop {
            unit: SingleUnit::One('x'),
            min: 0,
            max: 0,
            kind: LoopKind::Greedy,
        },
    ]));
    assert_eq!(end_required_ascii_mask(&root), Some(1u128 << b'a'));
    let empty_literal = at_end(Node::Concatenate(vec![
        Node::One('a'),
        Node::Multi(String::new()),
    ]));
    assert_eq!(end_required_ascii_mask(&empty_literal), Some(1u128 << b'a'));
}

#[test]
fn end_required_boundary_preserves_the_assertion_position() {
    let at_end = |node| Node::Concatenate(vec![node, Node::Anchor(AnchorKind::End)]);
    let word_end = Node::Boundary(BoundaryKind::WordEnd);
    let captured = Node::Capture {
        number: 1,
        name: None,
        child: Box::new(Node::Concatenate(vec![Node::One('a'), word_end.clone()])),
    };
    assert_eq!(
        end_required_boundary(&at_end(captured.clone())),
        Some(BoundaryKind::WordEnd)
    );
    assert_eq!(
        end_required_boundary(&at_end(Node::Alternate(vec![
            captured.clone(),
            Node::Atomic(Box::new(word_end.clone())),
        ]))),
        Some(BoundaryKind::WordEnd)
    );
    for alternative in [
        Node::Empty,
        Node::One('a'),
        Node::Boundary(BoundaryKind::AsciiWordEnd),
    ] {
        assert_eq!(
            end_required_boundary(&at_end(Node::Alternate(vec![
                captured.clone(),
                alternative,
            ]))),
            None
        );
    }
    let optional_space = Node::SingleLoop {
        unit: SingleUnit::One(' '),
        min: 0,
        max: INFINITE,
        kind: LoopKind::Greedy,
    };
    assert_eq!(
        end_required_boundary(&at_end(Node::Concatenate(vec![
            word_end.clone(),
            optional_space,
        ]))),
        None
    );
    for min in [0, 1] {
        let repeated = Node::Loop {
            child: Box::new(word_end.clone()),
            min,
            max: INFINITE,
            kind: LoopKind::Greedy,
        };
        assert_eq!(
            end_required_boundary(&at_end(repeated)),
            (min > 0).then_some(BoundaryKind::WordEnd)
        );
    }
}

#[test]
fn end_required_class_looks_through_a_required_capture_loop() {
    let digits = cc(false, vec![range('0', '9')]);
    let root = Node::Concatenate(vec![
        Node::Capture {
            number: 1,
            name: None,
            child: Box::new(Node::SingleLoop {
                unit: SingleUnit::Set(digits.clone()),
                min: 1,
                max: INFINITE,
                kind: LoopKind::Greedy,
            }),
        },
        Node::Anchor(AnchorKind::End),
    ]);

    assert_eq!(end_required_class(&root), Some(digits));
}

#[test]
fn end_required_class_unions_captured_alternative_endings() {
    let root = Node::Concatenate(vec![
        Node::Capture {
            number: 1,
            name: None,
            child: Box::new(Node::Alternate(vec![
                Node::Multi("yaml".into()),
                Node::Multi("md".into()),
            ])),
        },
        Node::Anchor(AnchorKind::End),
    ]);
    let class = end_required_class(&root).expect("both branches consume a final character");

    assert!(class.contains('l'));
    assert!(class.contains('d'));
    assert!(!class.contains('a'));
}

#[test]
fn end_required_class_handles_reduced_captured_digits() {
    let root = reduce(
        parse(r"(.*)\.d(\d+)$", RegexOptions::NONE)
            .expect("pattern should parse")
            .root,
        Dir::Forward,
    );
    assert_eq!(end_anchor_kind(&root), Some(AnchorKind::EndZ));
    let class = end_required_class(&root).expect("final digits should be required");

    assert!(class.contains('0'));
    assert!(class.contains('9'));
    assert!(!class.contains('x'));
}

/// [`end_anchor_to_end`] rewrites exactly the tail anchor [`end_anchor_kind`]
/// identifies, in every position that helper looks: `Concatenate`'s last
/// child, straight through `Capture`/`Atomic`, and every branch of an
/// `Alternate`. See `crate::backend_programs`'s reverse backend (P10) for why:
/// every automaton tier declines `EndZ`/`EndZAny` outright, and this rewrite
/// plus a haystack slice externally truncated to a validated end position is
/// how the reverse backend recovers their semantics without touching those
/// tiers.
#[test]
fn end_anchor_to_end_rewrites_a_trailing_end_z() {
    let root = Node::Concatenate(vec![
        Node::Multi("abc".into()),
        Node::Anchor(AnchorKind::EndZ),
    ]);
    let rewritten = end_anchor_to_end(&root);
    assert_eq!(
        rewritten,
        Node::Concatenate(vec![
            Node::Multi("abc".into()),
            Node::Anchor(AnchorKind::End)
        ])
    );
}

#[test]
fn end_anchor_to_end_rewrites_a_trailing_end_z_any() {
    const JS: &[char] = &['\n', '\r', '\u{2028}', '\u{2029}'];
    let root = Node::Concatenate(vec![
        Node::Multi("abc".into()),
        Node::Anchor(AnchorKind::EndZAny(JS)),
    ]);
    let rewritten = end_anchor_to_end(&root);
    assert_eq!(
        rewritten,
        Node::Concatenate(vec![
            Node::Multi("abc".into()),
            Node::Anchor(AnchorKind::End)
        ])
    );
}

#[test]
fn end_anchor_to_end_is_identity_for_a_plain_end() {
    let root = Node::Concatenate(vec![
        Node::Multi("abc".into()),
        Node::Anchor(AnchorKind::End),
    ]);
    assert_eq!(end_anchor_to_end(&root), root);
}

#[test]
fn end_anchor_to_end_rewrites_through_captures_and_alternation() {
    let root = Node::Alternate(vec![
        Node::Capture {
            number: 1,
            name: None,
            child: Box::new(Node::Concatenate(vec![
                Node::Multi("a".into()),
                Node::Anchor(AnchorKind::EndZ),
            ])),
        },
        Node::Atomic(Box::new(Node::Concatenate(vec![
            Node::Multi("b".into()),
            Node::Anchor(AnchorKind::EndZ),
        ]))),
    ]);
    let rewritten = end_anchor_to_end(&root);
    assert_eq!(
        rewritten,
        Node::Alternate(vec![
            Node::Capture {
                number: 1,
                name: None,
                child: Box::new(Node::Concatenate(vec![
                    Node::Multi("a".into()),
                    Node::Anchor(AnchorKind::End),
                ])),
            },
            Node::Atomic(Box::new(Node::Concatenate(vec![
                Node::Multi("b".into()),
                Node::Anchor(AnchorKind::End),
            ]))),
        ])
    );
}

/// A node with no trailing anchor at all is returned unchanged rather than
/// panicking: callers only invoke this after `end_anchor_kind` already
/// confirmed a tail anchor exists, but the traversal itself stays total.
#[test]
fn end_anchor_to_end_is_a_no_op_without_a_tail_anchor() {
    let root = Node::Multi("abc".into());
    assert_eq!(end_anchor_to_end(&root), root);
}

#[test]
fn simple_delimited_bytes_accepts_safe_whole_expression_wrappers() {
    for pattern in [
        r#""[^"]*""#,
        r#""[^"]*?""#,
        r#"(?>"[^"]*")"#,
        r#"("[^"]*")"#,
        r#"(?>(("[^"]*")))"#,
    ] {
        let root = reduce(
            parse(pattern, RegexOptions::NONE)
                .expect("pattern should parse")
                .root,
            Dir::Forward,
        );
        assert_eq!(
            simple_delimited_bytes(&root),
            Some((vec![b'"'], vec![b'"'])),
            "{pattern}: {root:#?}"
        );
    }
}

#[test]
fn simple_delimited_bytes_rejects_unvalidated_exclusions() {
    for (pattern, options) in [
        (r#""[^"é]*""#, RegexOptions::NONE),
        (r#"(?>"[^"é]*")"#, RegexOptions::NONE),
        (r#""[^"\x80]*""#, RegexOptions::BYTES),
        (r#"("[^"\x80]*")"#, RegexOptions::BYTES),
        (r"(?i:a[^a]*a)", RegexOptions::IGNORE_CASE),
    ] {
        let root = reduce(
            parse(pattern, options).expect("pattern should parse").root,
            Dir::Forward,
        );
        assert_eq!(simple_delimited_bytes(&root), None, "{pattern}: {root:#?}");
    }

    let span = |interior: CharClass| {
        Node::Concatenate(vec![
            Node::One('"'),
            Node::SingleLoop {
                unit: SingleUnit::Set(interior),
                min: 0,
                max: INFINITE,
                kind: LoopKind::Greedy,
            },
            Node::One('"'),
        ])
    };
    let rejected = [
        CharClass {
            negated: true,
            items: vec![ClassItem::Range('"', '#')],
            ops: Vec::new(),
        },
        CharClass {
            negated: true,
            items: vec![ClassItem::Builtin(Builtin::AsciiWord)],
            ops: Vec::new(),
        },
        CharClass {
            negated: true,
            items: vec![ClassItem::Range('"', '"')],
            ops: vec![(SetOp::Union, CharClass::single('x'))],
        },
        CharClass {
            negated: true,
            items: vec![ClassItem::Range('"', '"'), ClassItem::Range('\'', '\'')],
            ops: Vec::new(),
        },
    ];
    for interior in rejected {
        assert_eq!(simple_delimited_bytes(&span(interior)), None);
    }
}

#[test]
fn multi_delimited_openers_detects_comment_alternatives() {
    let root = reduce(
        parse(
            r"(/\*([^*]|\*+[^*/*])*\*+/)|(--[^\n]*\n)",
            RegexOptions::NONE,
        )
        .expect("pattern should parse")
        .root,
        Dir::Forward,
    );
    assert_eq!(
        multi_delimited_openers(&root),
        Some((
            vec!["/*".to_owned(), "--".to_owned()],
            false,
            vec![b'\n', b'/'],
        ))
    );
}

#[test]
fn repeated_alternation_prefixes_accepts_shared_two_byte_openers() {
    for pattern in [r"az.*|aq[\s\S]*?zx", r"aq([\s\S]*?)zx|az.*"] {
        let root = reduce(
            parse(pattern, RegexOptions::NONE)
                .expect("pattern parses")
                .root,
            Dir::Forward,
        );
        assert!(
            repeated_alternation_prefixes(&root).is_some(),
            "{pattern}: {root:#?}"
        );
        let analyzed = crate::RegexBuilder::new("PrefixProof", pattern)
            .analyze()
            .expect("builder analysis succeeds");
        assert!(
            repeated_alternation_prefixes(&analyzed.root).is_some(),
            "builder root: {:#?}",
            analyzed.root
        );
    }
}

#[test]
fn repeated_alternation_prefixes_declines_ineligible_short_openers() {
    for pattern in [
        r"(?i)az.*|aq[\s\S]*?zx",
        r"az.*|bq[\s\S]*?zx",
        r"a.*|aq[\s\S]*?zx",
        r"az.*|aqq[\s\S]*?zx",
        r"az.*|aq.*|ar.*|as.*",
        r"λz.*|λq[\s\S]*?zx",
    ] {
        let root = reduce(
            parse(pattern, RegexOptions::NONE)
                .expect("test fixture must compile or produce the expected match")
                .root,
            Dir::Forward,
        );
        assert!(
            repeated_alternation_prefixes(&root).is_none(),
            "{pattern}: {root:#?}"
        );
    }
}

#[test]
fn repeated_alternation_prefixes_extracts_mixed_lengths() {
    let root = reduce(
        parse(
            r"(?i)(sk-[a-z0-9]{8,}|sk_live_[a-z0-9]+|Bearer\s+[a-z0-9._-]+|(?:key|token)=[a-z0-9._-]+)",
            RegexOptions::NONE,
        )
        .expect("pattern should parse")
        .root,
        Dir::Forward,
    );
    assert_eq!(
        repeated_alternation_prefixes(&root),
        Some((
            vec![
                "sk-".to_owned(),
                "sk_live_".to_owned(),
                "bearer".to_owned(),
                "key".to_owned(),
                "token".to_owned(),
            ],
            true,
        ))
    );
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

fn unsound_set(root: &Node) -> FastHashSet<*const Node> {
    let mut out = FastHashSet::default();
    collect_memo_unsound(root, &FastHashSet::default(), &mut out);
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
        ptr::from_ref(child.as_ref())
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

#[test]
fn second_chars_bounds_the_second_character_of_every_match() {
    let admits = |pattern: &str, ch: char| {
        let root = parse(pattern, RegexOptions::NONE)
            .expect("test fixture must compile or produce the expected match")
            .root;
        second_chars(&root)
            .unwrap_or_else(|| panic!("{pattern} has a second character"))
            .iter()
            .any(|class| class.contains(ch))
    };
    let pattern = r"(?i)\b((xvid|[hx]\.?26[45]))\b";
    for ch in ['v', 'V', '.', '2'] {
        assert!(admits(pattern, ch), "{pattern} admits {ch:?} second");
    }
    for ch in ['x', 'i', '6', 'e', ' '] {
        assert!(!admits(pattern, ch), "{pattern} rejects {ch:?} second");
    }
    // A nullable prefix lets a later character reach the second position.
    assert!(admits(r"a?bc", 'c'));
    assert!(admits(r"a?bc", 'b'));
    assert!(!admits(r"a?bc", 'a'));
    // A loop's later iterations reach it too.
    assert!(admits(r"(?:ab)+", 'b'));
    assert!(!admits(r"(?:ab)+", 'a'));
    assert!(admits(r"(?:a|bc){2}", 'a'));
    assert!(admits(r"(?:a|bc){2}", 'c'));
    assert!(admits(r"(?:ab|cd)e", 'd'));
    assert!(!admits(r"(?:ab|cd)e", 'c'));
    assert!(!admits(r"(?:ab|cd)e", 'e'));
    assert!(admits(r"x(?:)*y{1,3}", 'y'));
}

#[test]
fn second_chars_declines_short_matches_and_opaque_second_positions() {
    for pattern in [
        r"a", r"ab?", r"(?:ab)*", r"a|bc", r"\w+\b", r"x?y", r"(a)\1",
    ] {
        let root = parse(pattern, RegexOptions::NONE)
            .expect("test fixture must compile or produce the expected match")
            .root;
        assert!(
            second_chars(&root).is_none(),
            "{pattern} has no known second character"
        );
    }
}
