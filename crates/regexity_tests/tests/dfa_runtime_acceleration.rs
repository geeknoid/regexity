//! Independent semantic contracts for table skipping and public DFA operations.

#![allow(
    missing_docs,
    clippy::too_many_lines,
    reason = "focused differential test fixtures"
)]

use regexity::helpers::{
    DFA_MATCH_FLAG, DfaOutcome, DfaTables, find_byte_set, find_end_accelerated,
};
use regexity::{Regex, regex};

type Groups = Vec<Option<(usize, usize)>>;

#[test]
fn ua_parser_bounded_rule_retains_matches_after_dfa_size_decline() {
    regex!(UaParserCeilingRule, r"Mozilla.{1,200}(DuckDuckGo)/(\d+)");
    for width in [0, 1, 200, 201] {
        let text = format!("!Mozilla{}DuckDuckGo/42!", "x".repeat(width));
        let expected = (1..=200).contains(&width).then_some((1, text.len() - 1));
        let spans: Vec<_> = UaParserCeilingRule
            .find_iter(&text)
            .map(|m| (m.start(), m.end()))
            .collect();
        assert_eq!(spans, expected.into_iter().collect::<Vec<_>>(), "{width}");
        assert_eq!(
            UaParserCeilingRule.count(&text),
            usize::from(expected.is_some())
        );
        if let Some((start, end)) = expected {
            let captures = UaParserCeilingRule
                .captures(&text)
                .expect("bounded rule matches");
            assert_eq!(
                captures.get(0).map(|m| (m.start(), m.end())),
                Some((start, end))
            );
            assert_eq!(captures.get(1).map(|m| m.as_str()), Some("DuckDuckGo"));
            assert_eq!(captures.get(2).map(|m| m.as_str()), Some("42"));
        } else {
            assert!(UaParserCeilingRule.captures(&text).is_none());
        }
    }
}

#[test]
fn yara_bounded_rule_retains_matches_after_dfa_size_decline() {
    regex!(
        YaraCeilingRule,
        r"Email=autodiscover\/autodiscover\.json[^\n]{1,400}200 0 0"
    );
    for width in [0, 1, 400, 401] {
        let text = format!(
            "!Email=autodiscover/autodiscover.json{}200 0 0!",
            "x".repeat(width)
        );
        let expected = (1..=400).contains(&width).then_some((1, text.len() - 1));
        let spans: Vec<_> = YaraCeilingRule
            .find_iter(&text)
            .map(|m| (m.start(), m.end()))
            .collect();
        assert_eq!(spans, expected.into_iter().collect::<Vec<_>>(), "{width}");
        assert_eq!(
            YaraCeilingRule.count(&text),
            usize::from(expected.is_some())
        );
    }
    assert!(!YaraCeilingRule.is_match("!Email=autodiscover/autodiscover.json\n200 0 0!"));
}

fn classes() -> [u8; 256] {
    let mut classes = [0; 256];
    classes[usize::from(b'a')] = 1;
    for byte in b"XYZ" {
        classes[usize::from(*byte)] = 2;
    }
    classes
}

#[test]
fn start_and_inner_state_scanners_preserve_first_stop_byte() {
    // The documented table format encodes a[^XYZ]*[XYZ], independently of codegen.
    let classes = classes();
    let transitions = [
        0,
        0,
        0, // dead
        1,
        2,
        1, // unanchored start
        2,
        2,
        3, // body
        DFA_MATCH_FLAG,
        DFA_MATCH_FLAG,
        DFA_MATCH_FLAG, // accepting source
    ];
    let table = DfaTables {
        byte_classes: &classes,
        class_count: 3,
        trans: &transitions,
        eoi_match: &[false, false, false, true],
        starts: &[1; 4],
        quit_non_ascii: false,
    };
    let reference = regex::Regex::new(r"a[^XYZ]*[XYZ]").expect("oracle");
    for boundary in [0, 1, 2, 15, 16, 17, 31, 32, 33, 63, 64, 65, 127, 129] {
        for stop in ["X", "Y", "Z", "", "XY", "YaZ"] {
            let text = format!(
                "{}a{}\u{e9}{}\u{1f980}{}",
                "_".repeat(boundary),
                "b".repeat(boundary),
                stop,
                "_".repeat(boundary)
            );
            for state in [1, 2] {
                for at in text.char_indices().map(|(at, _)| at).chain([
                    text.len(),
                    text.len() + 1,
                    usize::MAX,
                ]) {
                    let expected = reference
                        .find_at(&text, at.min(text.len() + 1))
                        .map_or(DfaOutcome::NoMatch, |m| DfaOutcome::Found(m.end()));
                    let result = find_end_accelerated::<false>(
                        &table,
                        text.as_bytes(),
                        at,
                        b'\n',
                        state,
                        |bytes, from| {
                            if state == 1 {
                                find_byte_set(bytes, from, b"a")
                            } else {
                                find_byte_set(bytes, from, b"XYZ")
                            }
                        },
                    );
                    assert_eq!(result, expected, "state={state}, at={at}, {text:?}");
                    let early = find_end_accelerated::<true>(
                        &table,
                        text.as_bytes(),
                        at,
                        b'\n',
                        state,
                        |bytes, from| {
                            if state == 1 {
                                find_byte_set(bytes, from, b"a")
                            } else {
                                find_byte_set(bytes, from, b"XYZ")
                            }
                        },
                    );
                    assert_eq!(
                        matches!(early, DfaOutcome::Found(_)),
                        matches!(expected, DfaOutcome::Found(_)),
                        "early state={state}, at={at}, {text:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn skipped_suffix_still_evaluates_end_of_input_acceptance() {
    // a[^XYZ]*\z: the body is accepting only at EOI, never on a byte transition.
    let classes = classes();
    let table = DfaTables {
        byte_classes: &classes,
        class_count: 3,
        trans: &[0, 0, 0, 1, 2, 1, 2, 2, 1],
        eoi_match: &[false, false, true],
        starts: &[1; 4],
        quit_non_ascii: false,
    };
    let reference = regex::Regex::new(r"a[^XYZ]*\z").expect("oracle");
    for length in [0, 1, 31, 32, 33, 63, 64, 65, 257] {
        for tail in ["", "X", "Xa", "\u{e9}", "\n"] {
            let text = format!("a{}{tail}", "b".repeat(length));
            let expected = reference
                .find(&text)
                .map_or(DfaOutcome::NoMatch, |m| DfaOutcome::Found(m.end()));
            let actual = find_end_accelerated::<false>(
                &table,
                text.as_bytes(),
                0,
                b'\n',
                2,
                |bytes, from| find_byte_set(bytes, from, b"XYZ"),
            );
            assert_eq!(actual, expected, "{text:?}");
        }
    }
}

#[test]
fn flagged_self_transitions_are_not_skippable() {
    let mut classes = [0; 256];
    classes[usize::from(b'x')] = 1;
    let table = DfaTables {
        byte_classes: &classes,
        class_count: 2,
        trans: &[0, 0, DFA_MATCH_FLAG, DFA_MATCH_FLAG | 1],
        eoi_match: &[false, true],
        starts: &[1; 4],
        quit_non_ascii: false,
    };
    for length in [0, 1, 31, 32, 33, 63, 64, 65] {
        let text = format!("{}!", "x".repeat(length));
        let mut visits = 0;
        let actual =
            find_end_accelerated::<false>(&table, text.as_bytes(), 0, b'\n', 1, |_, from| {
                visits += 1;
                Some(from)
            });
        assert_eq!(actual, DfaOutcome::Found(length));
        assert_eq!(visits, length + 1);
        assert_eq!(
            find_end_accelerated::<true>(&table, text.as_bytes(), 0, b'\n', 1, |_, at| {
                Some(at)
            }),
            DfaOutcome::Found(0)
        );
    }
}

#[test]
fn quit_and_invalid_offsets_do_not_invoke_the_skip_callback() {
    let classes = [0; 256];
    let table = DfaTables {
        byte_classes: &classes,
        class_count: 1,
        trans: &[0, 1],
        eoi_match: &[false, true],
        starts: &[1; 4],
        quit_non_ascii: true,
    };
    for (text, at, expected) in [
        ("\u{e9}", 0, DfaOutcome::Quit),
        ("\u{e9}", 2, DfaOutcome::Quit),
        ("\u{e9}", 3, DfaOutcome::NoMatch),
        ("", usize::MAX, DfaOutcome::NoMatch),
    ] {
        assert_eq!(
            find_end_accelerated::<false>(
                &table,
                text.as_bytes(),
                at,
                b'\n',
                1,
                |_, _| unreachable!("rejected input must not reach the scanner"),
            ),
            expected
        );
    }
}

fn parity<R: Regex>(ours: &R, reference: &regex::Regex, text: &str) {
    let context = (ours.as_str(), text.len());
    let expected: Vec<_> = reference
        .find_iter(text)
        .map(|m| (m.start(), m.end()))
        .collect();
    assert_eq!(
        ours.find_iter(text)
            .map(|m| (m.start(), m.end()))
            .collect::<Vec<_>>(),
        expected,
        "{context:?}"
    );
    assert_eq!(ours.count(text), expected.len(), "{context:?}");
    assert_eq!(
        ours.count_span_bytes(text),
        expected.iter().map(|(start, end)| end - start).sum(),
        "{context:?}"
    );
    assert_eq!(ours.is_match(text), reference.is_match(text), "{context:?}");
    let expected_groups: Vec<Groups> = reference
        .captures_iter(text)
        .map(|caps| {
            caps.iter()
                .map(|m| m.map(|m| (m.start(), m.end())))
                .collect()
        })
        .collect();
    assert_eq!(
        ours.captures_iter(text)
            .map(|caps| {
                (0..caps.len())
                    .map(|i| caps.get(i).map(|m| (m.start(), m.end())))
                    .collect::<Groups>()
            })
            .collect::<Vec<_>>(),
        expected_groups,
        "{context:?}"
    );
    assert_eq!(
        ours.capture_names().collect::<Vec<_>>(),
        reference.capture_names().collect::<Vec<_>>()
    );
    let mut locations = ours.capture_locations();
    let offsets: Vec<_> = text
        .char_indices()
        .map(|(at, _)| at)
        .chain([text.len(), text.len() + 1, usize::MAX])
        .collect();
    for at in offsets.iter().chain(offsets.iter().rev()).copied() {
        let expected_span = reference
            .find_at(text, at.min(text.len() + 1))
            .map(|m| (m.start(), m.end()));
        assert_eq!(
            ours.find_at(text, at).map(|m| (m.start(), m.end())),
            expected_span,
            "{context:?}, at={at}"
        );
        assert_eq!(
            ours.is_match_at(text, at),
            expected_span.is_some(),
            "{context:?}, at={at}"
        );
        let expected_caps = reference
            .captures_at(text, at.min(text.len() + 1))
            .map(|caps| {
                caps.iter()
                    .map(|m| m.map(|m| (m.start(), m.end())))
                    .collect::<Groups>()
            });
        assert_eq!(
            ours.captures_at(text, at).map(|caps| {
                (0..caps.len())
                    .map(|i| caps.get(i).map(|m| (m.start(), m.end())))
                    .collect::<Groups>()
            }),
            expected_caps,
            "{context:?}, at={at}"
        );
        let read = ours
            .captures_read_at(&mut locations, text, at)
            .map(|m| (m.start(), m.end()));
        assert_eq!(read, expected_span, "{context:?}, at={at}");
        if read.is_some() {
            assert_eq!(
                Some(
                    (0..locations.len())
                        .map(|i| locations.get(i))
                        .collect::<Groups>()
                ),
                expected_caps,
                "{context:?}, reused locations at={at}"
            );
        }
    }
}

fn public_cases<R: Regex>(ours: &R) {
    let reference = regex::Regex::new(ours.as_str()).expect("shared Rust syntax");
    for text in [
        "", "a", "aa", "aaa", "X", "aX", "aaaY", "aaaYZ", "\n", "\u{e9}",
    ] {
        parity(ours, &reference, text);
    }
    for length in [0, 1, 2, 3, 31, 32, 33, 63, 64, 65, 97, 98, 99, 129] {
        for tail in ["X", "XYZ", "YZ", "Y", "", "XX", "XaaaYZ", "XaaaX"] {
            let body = format!("{}{}", "ab".repeat(length / 2), "a".repeat(length % 2));
            let text = format!(
                "{}\u{e9}{body}{tail}\u{1f980}{}aaaX\n",
                "_".repeat(length),
                "a".repeat(98)
            );
            parity(ours, &reference, &text);
        }
        parity(
            ours,
            &reference,
            &format!("{}\u{e9}a\u{e9}X\u{e9}\u{e9}\u{e9}YZ", "_".repeat(length)),
        );
    }
}

macro_rules! public_case {
    ($test:ident, $name:ident, $pattern:literal) => {
        regex!($name, $pattern, dialect = Rust, force_backend = Dfa);
        #[test]
        fn $test() {
            public_cases(&$name);
        }
    };
}

public_case!(wide_fixed_run, WideFixedRun, r"(?-u:[ab]{98})[XYZ]");
public_case!(
    wide_captured_run,
    WideCapturedRun,
    r"(?P<body>[ab]{98})(?P<tail>X|YZ)"
);
public_case!(
    unicode_three_scalar_run,
    UnicodeThreeScalarRun,
    r"(?:\x{e9}|a){3}[XYZ]"
);
public_case!(
    unicode_fixed_byte_width,
    UnicodeFixedByteWidth,
    r"(?:\x{e9}[aX]|\x{3bb}[bY])"
);
public_case!(
    unicode_captured_run,
    UnicodeCapturedRun,
    r"(?P<body>(?:\x{e9}|a){3})(?P<tail>X|YZ)"
);
public_case!(greedy_priority, GreedyPriority, r"a[^XYZ]*(?:XYZ|X|YZ)");
public_case!(lazy_priority, LazyPriority, r"a[^XYZ]*?(?:X|XYZ|YZ)");
public_case!(greedy_accepting_loop, GreedyAcceptingLoop, r"a[abX]*X");
public_case!(lazy_accepting_loop, LazyAcceptingLoop, r"a[abX]*?X");
public_case!(nullable_iteration, NullableIteration, r"(?-u:a{0,98})");

regex!(HybridCaptured, r"(a(b|bc)+)z", dialect = Rust);
regex!(HybridOverlap, r"((a|aa)+)z", dialect = Rust);
public_case!(ascii_word_context, AsciiWordContext, r"(?-u:\b)a[abX]*X");
public_case!(line_context, LineContext, r"(?m:^a[abX]*X$)");
public_case!(unicode_word_context, UnicodeWordContext, r"\ba[abX]*X\b");

#[test]
fn hybrid_span_operations_preserve_capture_priority_and_raw_count_answers() {
    let first = regex::Regex::new(HybridCaptured.as_str()).expect("oracle");
    let second = regex::Regex::new(HybridOverlap.as_str()).expect("oracle");
    for length in [0, 1, 31, 32, 33, 63, 64, 65, 128] {
        for body in [
            "",
            "abz",
            "abcbcz",
            "abczabz",
            "abcbcxabz",
            "aaaazaaaz",
            "aazaz",
            "aaaay",
        ] {
            let text = format!(
                "{}\u{e9}{body}\u{1f980}abcbcz\n{}z",
                "_".repeat(length),
                "a".repeat(length)
            );
            parity(&HybridCaptured, &first, &text);
            parity(&HybridOverlap, &second, &text);
        }
    }
}

#[test]
fn look_context_is_preserved_at_each_supplied_start() {
    let ascii = regex::Regex::new(AsciiWordContext.as_str()).expect("oracle");
    let unicode = regex::Regex::new(UnicodeWordContext.as_str()).expect("oracle");
    let line = regex::Regex::new(LineContext.as_str()).expect("oracle");
    for text in [
        "aXX",
        "_aXX",
        "!aXX!",
        "\naXX\n",
        "baXX aX",
        "\u{e9}aXX\u{e9}",
        "\u{1f980}aXX\n",
        "\u{e9}\naX\n_aX\n!aX!",
    ] {
        parity(&AsciiWordContext, &ascii, text);
        parity(&UnicodeWordContext, &unicode, text);
        parity(&LineContext, &line, text);
    }
}

#[test]
fn exhaustive_short_inputs_preserve_accepting_loops_and_empty_iteration() {
    let greedy = regex::Regex::new(GreedyAcceptingLoop.as_str()).expect("oracle");
    let lazy = regex::Regex::new(LazyAcceptingLoop.as_str()).expect("oracle");
    let nullable = regex::Regex::new(NullableIteration.as_str()).expect("oracle");
    let overlapping = regex::Regex::new(HybridOverlap.as_str()).expect("oracle");
    let mut level = vec![String::new()];
    for _ in 0..=4 {
        for text in &level {
            parity(&GreedyAcceptingLoop, &greedy, text);
            parity(&LazyAcceptingLoop, &lazy, text);
            parity(&NullableIteration, &nullable, text);
            parity(&HybridOverlap, &overlapping, text);
        }
        level = level
            .iter()
            .flat_map(|prefix| {
                ["a", "b", "X", "z", "\u{e9}", "\n"].map(|suffix| format!("{prefix}{suffix}"))
            })
            .collect();
    }
}

#[test]
fn public_capture_wrappers_reject_interior_utf8_offsets() {
    let text = "\u{e9}\u{1f980}aaaX";
    reject_interior_offsets(&UnicodeCapturedRun, text);
    reject_interior_offsets(&HybridCaptured, text);
    reject_interior_offsets(&HybridOverlap, text);
}

fn reject_interior_offsets<R: Regex + std::panic::RefUnwindSafe>(ours: &R, text: &str) {
    for at in [1, 3, 4, 5] {
        std::panic::catch_unwind(|| ours.find_at(text, at))
            .expect_err("find_at must reject an interior UTF-8 offset");
        std::panic::catch_unwind(|| ours.is_match_at(text, at))
            .expect_err("is_match_at must reject an interior UTF-8 offset");
        std::panic::catch_unwind(|| ours.captures_at(text, at))
            .expect_err("captures_at must reject an interior UTF-8 offset");
        let result = std::panic::catch_unwind(|| {
            let mut locations = ours.capture_locations();
            ours.captures_read_at(&mut locations, text, at);
        });
        result.expect_err("captures_read_at must reject an interior UTF-8 offset");
    }
}

#[test]
fn concurrent_public_searches_keep_capture_locations_independent() {
    let barrier = std::sync::Barrier::new(4);
    let reference = regex::Regex::new(HybridCaptured.as_str()).expect("oracle");
    std::thread::scope(|scope| {
        for length in [31, 32, 63, 65] {
            let barrier = &barrier;
            let reference = &reference;
            scope.spawn(move || {
                let text = format!("{}\u{e9}abcbcz\u{1f980}abzabcz", "_".repeat(length));
                barrier.wait();
                parity(&HybridCaptured, reference, &text);
            });
        }
    });
}
