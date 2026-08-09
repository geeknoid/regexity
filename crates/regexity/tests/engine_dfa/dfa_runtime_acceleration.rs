//! Independent semantic contracts for table skipping and public DFA operations.

#![allow(
    missing_docs,
    clippy::too_many_lines,
    reason = "focused differential test fixtures"
)]

use std::panic;
use std::panic::RefUnwindSafe;
use std::sync::Barrier;
use std::thread;

use regexity::_private::helpers::{
    DFA_MATCH_FLAG, DfaOutcome, DfaTables, find_byte_set, find_end_accelerated,
};
use regexity::{Regex, regex};

type Groups = Vec<Option<(usize, usize)>>;

/// An `accelerated_from` at or above every ordinary limit, for tables that
/// mark the entries into their accelerated states.
const NO_TAIL: u16 = u16::MAX;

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
        premultiplied: false,
        row_shift: 0,
        ordinary_limit: 0,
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
                    let result = find_end_accelerated::<false, false>(
                        &table,
                        text.as_bytes(),
                        at,
                        b'\n',
                        0,
                        NO_TAIL,
                        state,
                        |bytes, from| {
                            if state == 1 {
                                find_byte_set(bytes, from, b"a")
                            } else {
                                find_byte_set(bytes, from, b"XYZ")
                            }
                        },
                        None,
                    );
                    assert_eq!(result, expected, "state={state}, at={at}, {text:?}");
                    let early = find_end_accelerated::<true, false>(
                        &table,
                        text.as_bytes(),
                        at,
                        b'\n',
                        0,
                        NO_TAIL,
                        state,
                        |bytes, from| {
                            if state == 1 {
                                find_byte_set(bytes, from, b"a")
                            } else {
                                find_byte_set(bytes, from, b"XYZ")
                            }
                        },
                        None,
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
        premultiplied: false,
        row_shift: 0,
        ordinary_limit: 0,
    };
    let reference = regex::Regex::new(r"a[^XYZ]*\z").expect("oracle");
    for length in [0, 1, 31, 32, 33, 63, 64, 65, 257] {
        for tail in ["", "X", "Xa", "\u{e9}", "\n"] {
            let text = format!("a{}{tail}", "b".repeat(length));
            let expected = reference
                .find(&text)
                .map_or(DfaOutcome::NoMatch, |m| DfaOutcome::Found(m.end()));
            let actual = find_end_accelerated::<false, false>(
                &table,
                text.as_bytes(),
                0,
                b'\n',
                0,
                NO_TAIL,
                2,
                |bytes, from| find_byte_set(bytes, from, b"XYZ"),
                None,
            );
            assert_eq!(actual, expected, "{text:?}");
        }
    }
}

#[test]
fn accelerated_states_numbered_last_need_no_marks() {
    // a[^XYZ]*\z with the body numbered last and every entry into it unmarked.
    let classes = classes();
    let mut transitions = vec![0x4000, 0x4000, 0x4000, 1, 2, 1, 2, 2, 1];
    transitions.resize(2 * 3 + 256, 0x4000);
    let table = DfaTables {
        byte_classes: &classes,
        class_count: 3,
        trans: &transitions,
        eoi_match: &[false, false, true],
        starts: &[1; 4],
        quit_non_ascii: false,
        premultiplied: false,
        row_shift: 0,
        ordinary_limit: 3,
    };
    let reference = regex::Regex::new(r"a[^XYZ]*\z").expect("oracle");
    for length in [0, 1, 31, 32, 33, 63, 64, 65, 257] {
        for tail in ["", "X", "Xa", "\u{e9}", "\n"] {
            let text = format!("_a{}{tail}", "b".repeat(length));
            let expected = reference
                .find(&text)
                .map_or(DfaOutcome::NoMatch, |m| DfaOutcome::Found(m.end()));
            for (accelerated_from, scans) in [(2, true), (NO_TAIL, false)] {
                let mut visits = 0;
                let actual = find_end_accelerated::<false, false>(
                    &table,
                    text.as_bytes(),
                    0,
                    b'\n',
                    0,
                    accelerated_from,
                    2,
                    |bytes, from| {
                        visits += 1;
                        find_byte_set(bytes, from, b"XYZ")
                    },
                    None,
                );
                assert_eq!(actual, expected, "{text:?} from {accelerated_from}");
                // A body with under sixteen bytes left is walked, not scanned.
                let body_scanned = text.len() - 2 >= 16;
                assert_eq!(
                    visits > 0,
                    scans && body_scanned,
                    "{text:?} from {accelerated_from}"
                );
            }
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
        premultiplied: false,
        row_shift: 0,
        ordinary_limit: 0,
    };
    for length in [0, 1, 31, 32, 33, 63, 64, 65] {
        let text = format!("{}!", "x".repeat(length));
        let mut visits = 0;
        let actual = find_end_accelerated::<false, false>(
            &table,
            text.as_bytes(),
            0,
            b'\n',
            0,
            NO_TAIL,
            1,
            |_, from| {
                visits += 1;
                Some(from)
            },
            None,
        );
        assert_eq!(actual, DfaOutcome::Found(length));
        // A scanner that never skips a byte stops being consulted once it has
        // spent the walk's credit, without changing the result. Under sixteen
        // bytes are walked without consulting it.
        if length + 1 < 16 {
            assert_eq!(visits, 0);
        } else {
            assert!((1..=length + 1).contains(&visits));
        }
        if length >= 32 {
            assert!(visits < length + 1);
        }
        assert_eq!(
            find_end_accelerated::<true, false>(
                &table,
                text.as_bytes(),
                0,
                b'\n',
                0,
                NO_TAIL,
                1,
                |_, at| { Some(at) },
                None
            ),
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
        premultiplied: false,
        row_shift: 0,
        ordinary_limit: 0,
    };
    for (text, at, expected) in [
        ("\u{e9}", 0, DfaOutcome::Quit),
        ("\u{e9}", 2, DfaOutcome::Quit),
        ("\u{e9}", 3, DfaOutcome::NoMatch),
        ("", usize::MAX, DfaOutcome::NoMatch),
    ] {
        assert_eq!(
            find_end_accelerated::<false, false>(
                &table,
                text.as_bytes(),
                at,
                b'\n',
                0,
                NO_TAIL,
                1,
                |_, _| unreachable!("rejected input must not reach the scanner"),
                None,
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
public_case!(non_ascii_start, NonAsciiStart, r"[^\x00-\x7F]{2}[aX]");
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

fn reject_interior_offsets<R: Regex + RefUnwindSafe>(ours: &R, text: &str) {
    for at in [1, 3, 4, 5] {
        panic::catch_unwind(|| ours.find_at(text, at))
            .expect_err("find_at must reject an interior UTF-8 offset");
        panic::catch_unwind(|| ours.is_match_at(text, at))
            .expect_err("is_match_at must reject an interior UTF-8 offset");
        panic::catch_unwind(|| ours.captures_at(text, at))
            .expect_err("captures_at must reject an interior UTF-8 offset");
        let result = panic::catch_unwind(|| {
            let mut locations = ours.capture_locations();
            ours.captures_read_at(&mut locations, text, at);
        });
        result.expect_err("captures_read_at must reject an interior UTF-8 offset");
    }
}

#[test]
fn concurrent_public_searches_keep_capture_locations_independent() {
    let barrier = Barrier::new(4);
    let reference = regex::Regex::new(HybridCaptured.as_str()).expect("oracle");
    thread::scope(|scope| {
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

fn assert_like_oracle(matcher: &impl Regex, pattern: &str, text: &str) {
    let oracle = regex::Regex::new(pattern).expect("oracle");
    let expected: Vec<_> = oracle
        .find_iter(text)
        .map(|m| (m.start(), m.end()))
        .collect();
    let spans: Vec<_> = matcher
        .find_iter(text)
        .map(|m| (m.start(), m.end()))
        .collect();
    assert_eq!(spans, expected, "{pattern} {text:?}");
    assert_eq!(matcher.count(text), expected.len(), "{pattern} {text:?}");
    assert_eq!(
        matcher.is_match(text),
        !expected.is_empty(),
        "{pattern} {text:?}"
    );
}

#[test]
fn idle_start_state_skips_to_leading_literals_like_the_oracle() {
    const SEASON: &str = r"^(season (?<season>\d+))|(?<specials>specials)";
    const PATHS: &str = r"^/var/lib/(docker|rancher|kubelet)(/|$)|^/(boot|etc)(/|$)|/docker(/var)?/aufs(/|$)|/\.timemachine";
    const NUMBERS: &str = r"(?:foo|barn)\d+";
    regex!(
        SeasonOrSpecials,
        r"^(season (?<season>\d+))|(?<specials>specials)"
    );
    regex!(
        ContainerPaths,
        r"^/var/lib/(docker|rancher|kubelet)(/|$)|^/(boot|etc)(/|$)|/docker(/var)?/aufs(/|$)|/\.timemachine"
    );
    regex!(PrefixedNumbers, r"(?:foo|barn)\d+");
    let pieces = [
        "season 12",
        " season 3",
        "specials",
        "special",
        "spspecials",
        "/var/lib/docker/",
        "/boot",
        "/docker/var/aufs",
        "/docker/aufs/",
        "/.timemachine",
        "/dock",
        "foo7",
        "fo",
        "barn42",
        "bar1",
        "\u{e9}\u{1f980}",
        "\n",
    ];
    for (first, &head) in pieces.iter().enumerate() {
        for &tail in &pieces[first..] {
            for filler in [0, 1, 31, 300] {
                let text = format!(
                    "{head}{}{tail}{}{head}",
                    "s/".repeat(filler),
                    "\u{e9}".repeat(filler)
                );
                assert_like_oracle(&SeasonOrSpecials, SEASON, &text);
                assert_like_oracle(&ContainerPaths, PATHS, &text);
                assert_like_oracle(&PrefixedNumbers, NUMBERS, &text);
            }
        }
    }
}

#[test]
fn folded_start_literals_find_non_ascii_case_variants_like_the_oracle() {
    const SECRETS: &str = r"(?i)(password|secret|token)\s*[:=]\s*\S+";
    const BOUNDED: &str = r"(?i)\b(?:token|password|secret)\s*[=:]\s*\S+";
    const EXIT: &str = r"(?i)exit (?:code|status) (\d+)";
    const WORDS: &str = r"\b(?:then|also|into)\w*";
    regex!(Secrets, r"(?i)(password|secret|token)\s*[:=]\s*\S+");
    regex!(Bounded, r"(?i)\b(?:token|password|secret)\s*[=:]\s*\S+");
    regex!(Exit, r"(?i)exit (?:code|status) (\d+)");
    regex!(Words, r"\b(?:then|also|into)\w*");
    let pieces = [
        "password: x",
        "pa\u{17f}\u{17f}word=y",
        "to\u{212a}en = z",
        "SECRET:q",
        "secreT",
        "exit code 3",
        "EXIT \u{17f}tatus 12",
        "then also",
        "\u{2014}\u{142}",
    ];
    for (first, &head) in pieces.iter().enumerate() {
        for &tail in &pieces[first..] {
            for filler in [0, 1, 300, 4100] {
                // The fillers hold characters that share a lead byte with `ſ`
                // and the Kelvin sign without matching either.
                let text = format!(
                    "{head}{}{tail}{}{head}",
                    "s \u{2014}".repeat(filler),
                    "\u{142}k".repeat(filler)
                );
                assert_like_oracle(&Secrets, SECRETS, &text);
                assert_like_oracle(&Bounded, BOUNDED, &text);
                assert_like_oracle(&Exit, EXIT, &text);
                assert_like_oracle(&Words, WORDS, &text);
            }
        }
    }
}

#[test]
fn exit_pair_excursions_skip_like_the_oracle() {
    const DUMPS: &str = r"(--|#|\\|mysqldump|SHOW CREATE)[^\n]*\n";
    const CONSTANTS: &str = r"(pi|e)\s*(pi|e)";
    const ADDRESSES: &str = r"\w+@\w+";
    const TRAILING: &str = r"(foo|ba)[^\n]*$";
    const SUFFIXES: &str = r"[a-z]+ing\b";
    regex!(Dumps, r"(--|#|\\|mysqldump|SHOW CREATE)[^\n]*\n");
    regex!(Constants, r"(pi|e)\s*(pi|e)");
    regex!(Addresses, r"\w+@\w+");
    regex!(Trailing, r"(foo|ba)[^\n]*$");
    regex!(Suffixes, r"[a-z]+ing\b");
    let pieces = [
        "mysqldump x\n",
        "my",
        "mu",
        "m",
        "-",
        "--",
        "SHOW CREATE",
        "SHOW",
        "pi e",
        "p",
        "e",
        "ee",
        "e\tpi",
        "a\u{e9}@b",
        "@",
        "fo",
        "bar",
        "sing",
        "ing\u{e9}",
        "\u{d7}",
        "\u{4e2d}",
        "\u{1f980}",
        "\n",
    ];
    for (first, &head) in pieces.iter().enumerate() {
        for &tail in &pieces[first..] {
            for filler in [0, 40] {
                // The fillers hold first bytes of excursions followed by bytes
                // that undo them, both ASCII and the lead byte of `é`.
                let text = format!(
                    "{head}{}{tail}{}{head}",
                    "jumps over a\u{e9}x ".repeat(filler),
                    "m\u{e9}e,".repeat(filler)
                );
                assert_like_oracle(&Dumps, DUMPS, &text);
                assert_like_oracle(&Constants, CONSTANTS, &text);
                assert_like_oracle(&Addresses, ADDRESSES, &text);
                assert_like_oracle(&Trailing, TRAILING, &text);
                assert_like_oracle(&Suffixes, SUFFIXES, &text);
            }
        }
    }
}
