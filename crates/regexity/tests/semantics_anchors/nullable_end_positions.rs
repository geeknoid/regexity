//! Ordered soft-end contracts, with an independent oracle for newline-free bodies.

use std::sync::Barrier;
use std::thread;

use regexity::{Regex, regex};

type Span = (usize, usize);
type Groups = Vec<Option<Span>>;

#[derive(Debug, PartialEq, Eq)]
struct PublicSnapshot {
    find: Option<Span>,
    find_at_zero: Option<Span>,
    count: usize,
    spans: Vec<Span>,
    captures: Vec<Groups>,
}

fn snapshot<R: Regex>(matcher: &R, text: &str) -> PublicSnapshot {
    PublicSnapshot {
        find: matcher.find(text).map(|m| (m.start(), m.end())),
        find_at_zero: matcher.find_at(text, 0).map(|m| (m.start(), m.end())),
        count: matcher.count(text),
        spans: matcher
            .find_iter(text)
            .map(|m| (m.start(), m.end()))
            .collect(),
        captures: matcher
            .captures_iter(text)
            .map(|caps| {
                (0..matcher.captures_len())
                    .map(|index| caps.get(index).map(|m| (m.start(), m.end())))
                    .collect()
            })
            .collect(),
    }
}

fn expected_snapshot(spans: &[Span], captures: Vec<Groups>) -> PublicSnapshot {
    PublicSnapshot {
        find: spans.first().copied(),
        find_at_zero: spans.first().copied(),
        count: spans.len(),
        spans: spans.to_vec(),
        captures,
    }
}

fn groups(caps: &regex::Captures<'_>) -> Groups {
    caps.iter()
        .map(|matched| matched.map(|m| (m.start(), m.end())))
        .collect()
}

// None of these bodies can consume a line terminator or inspect following text.
// PCRE \Z therefore admits precisely the strict-EOI matches on the whole input
// and on the prefix before its single final LF. Rust never parses PCRE's \Z.
fn reference_at(strict: &regex::Regex, text: &str, start: usize, soft: bool) -> Option<Groups> {
    if start > text.len() {
        return None;
    }
    let whole = strict.captures_at(text, start).map(|caps| groups(&caps));
    let prefix = soft
        .then(|| text.strip_suffix('\n'))
        .flatten()
        .filter(|prefix| start <= prefix.len())
        .and_then(|prefix| strict.captures_at(prefix, start))
        .map(|caps| groups(&caps));
    [prefix, whole]
        .into_iter()
        .flatten()
        .min_by_key(|caps| caps[0].expect("group zero").0)
}

fn reference_iter(strict: &regex::Regex, text: &str, soft: bool) -> Vec<Groups> {
    let mut result = Vec::new();
    let mut start = 0;
    let mut previous_end = None;
    while let Some(caps) = reference_at(strict, text, start, soft) {
        let (begin, end) = caps[0].expect("group zero");
        if begin != end || previous_end != Some(end) {
            result.push(caps);
            previous_end = Some(end);
        }
        if begin == end {
            let Some(next) = text[end..].chars().next() else {
                break;
            };
            start = end + next.len_utf8();
        } else {
            start = end;
        }
    }
    result
}

fn samples() -> Vec<String> {
    let mut texts = [
        "",
        "\n",
        "\n\n",
        "ab",
        "abab",
        "ab\n",
        "abab\n",
        "ab\n\n",
        "ab\r\n",
        "\r",
        "\r\n",
        "baab\n",
        "\u{e9}ab\n",
        "\u{1f980}\n",
        "\u{e9}\u{e9}\n",
        "aba\n",
        "aab\n",
        "abx",
        "ab\u{2028}",
    ]
    .map(str::to_owned)
    .to_vec();
    let alphabet = ["a", "b", "\n", "\r", "\u{e9}"];
    for length in 1..=3 {
        for mut ordinal in 0..alphabet.len().pow(length) {
            let mut text = String::new();
            for _ in 0..length {
                text.push_str(alphabet[ordinal % alphabet.len()]);
                ordinal /= alphabet.len();
            }
            texts.push(text);
        }
    }
    for length in [191, 192, 193, 255, 256, 257, 1024] {
        texts.push(format!("{}\n", "ab".repeat(length)));
        texts.push(format!("\u{1f980}{}\n\n", "ab".repeat(length)));
    }
    texts
}

fn parity<R: Regex>(matcher: &R, body: &str, soft: bool) {
    let strict = regex::Regex::new(&format!("{body}\\z")).expect("shared body compiles");
    let mut locations = matcher.capture_locations();
    for text in samples() {
        let expected = reference_iter(&strict, &text, soft);
        let spans: Vec<_> = expected
            .iter()
            .map(|caps| caps[0].expect("group zero"))
            .collect();
        let actual: Vec<_> = matcher
            .find_iter(&text)
            .map(|m| (m.start(), m.end()))
            .collect();
        assert_eq!(actual, spans, "iteration: {}, {text:?}", matcher.as_str());
        assert_eq!(
            matcher.count(&text),
            spans.len(),
            "Count: {}, {text:?}",
            matcher.as_str()
        );
        assert_eq!(matcher.count(&text), spans.len(), "reused Count");
        assert_eq!(
            matcher.find(&text).map(|m| (m.start(), m.end())),
            spans.first().copied()
        );
        assert_eq!(matcher.is_match(&text), !spans.is_empty());
        let captures: Vec<Groups> = matcher
            .captures_iter(&text)
            .map(|caps| {
                (0..matcher.captures_len())
                    .map(|index| caps.get(index).map(|m| (m.start(), m.end())))
                    .collect()
            })
            .collect();
        assert_eq!(
            captures,
            expected,
            "captures: {}, {text:?}",
            matcher.as_str()
        );
        assert_eq!(
            matcher.captures(&text).map(|caps| {
                (0..matcher.captures_len())
                    .map(|index| caps.get(index).map(|m| (m.start(), m.end())))
                    .collect::<Groups>()
            }),
            expected.first().cloned()
        );
        for start in text.char_indices().map(|(at, _)| at).chain([text.len()]) {
            let expected = reference_at(&strict, &text, start, soft);
            let span = expected.as_ref().and_then(|caps| caps[0]);
            assert_eq!(
                matcher.find_at(&text, start).map(|m| (m.start(), m.end())),
                span,
                "FindAt: {}, {text:?}, {start}",
                matcher.as_str()
            );
            assert_eq!(
                matcher.captures_at(&text, start).map(|caps| {
                    (0..matcher.captures_len())
                        .map(|index| caps.get(index).map(|m| (m.start(), m.end())))
                        .collect::<Groups>()
                }),
                expected,
                "CapturesAt: {}, {text:?}, {start}",
                matcher.as_str()
            );
            assert_eq!(
                matcher
                    .captures_read_at(&mut locations, &text, start)
                    .map(|m| (m.start(), m.end())),
                span
            );
            if let Some(expected) = expected {
                for (index, group) in expected.into_iter().enumerate() {
                    assert_eq!(
                        locations.get(index),
                        group,
                        "location {index}: {text:?}, {start}"
                    );
                }
            }
        }
    }
}

macro_rules! case {
    ($test:ident, $matcher:ident, $pattern:literal, $body:literal, $soft:literal) => {
        regex!($matcher, $pattern, dialect = Pcre);
        #[test]
        fn $test() {
            parity(&$matcher, $body, $soft);
        }
    };
}

case!(greedy_nullable, Greedy, r"((?:ab)*)\Z", r"((?:ab)*)", true);
case!(lazy_nullable, Lazy, r"((?:ab)*?)\Z", r"((?:ab)*?)", true);
case!(repeated_capture, Repeated, r"(ab)*\Z", r"(ab)*", true);
case!(optional_capture, Optional, r"((ab)?)\Z", r"((ab)?)", true);
case!(
    nested_optional,
    Nested,
    r"(((ab)*)?)\Z",
    r"(((ab)*)?)",
    true
);
case!(
    empty_first_branch,
    EmptyFirst,
    r"((?:|ab)*)\Z",
    r"((?:|ab)*)",
    true
);
case!(
    ordered_alternation,
    Ordered,
    r"((?:a|ab)*)(b?)\Z",
    r"((?:a|ab)*)(b?)",
    true
);
case!(
    lazy_optional_tail,
    LazyTail,
    r"((?:ab)*?)(ab)?\Z",
    r"((?:ab)*?)(ab)?",
    true
);
case!(
    unicode_nullable,
    Unicode,
    r"((?:ab|\x{e9})*)\Z",
    r"((?:ab|\x{e9})*)",
    true
);
case!(
    nonnullable_soft_end,
    Nonempty,
    r"((?:ab)+)\Z",
    r"((?:ab)+)",
    true
);
case!(
    nonnullable_lazy_soft_end,
    NonemptyLazy,
    r"((?:ab)+?)\Z",
    r"((?:ab)+?)",
    true
);
case!(strict_nullable, Strict, r"((?:ab)*)\z", r"((?:ab)*)", false);

#[test]
fn strict_nullable_count_is_one_even_when_only_eof_can_match() {
    for text in ["", "ab", "abab", "x", "\n", "\u{e9}", "\u{1f980}x"] {
        assert_eq!(Strict.count(text), 1, "{text:?}");
        assert_eq!(Strict.find_iter(text).count(), 1, "{text:?}");
        assert_eq!(
            Strict
                .find_at(text, text.len())
                .map(|m| (m.start(), m.end())),
            Some((text.len(), text.len())),
            "{text:?}"
        );
        assert!(Strict.find_at(text, text.len() + 1).is_none());
        assert!(Strict.find_at(text, usize::MAX).is_none());
    }
}

case!(
    strict_nonnullable,
    StrictNonempty,
    r"((?:ab)+)\z",
    r"((?:ab)+)",
    false
);

#[test]
fn mandatory_newline_witness_preserves_both_empty_matches() {
    assert_eq!(
        Greedy.find("\n").map(|m| (m.start(), m.end())),
        Some((0, 0))
    );
    assert_eq!(
        Greedy.find_at("\n", 0).map(|m| (m.start(), m.end())),
        Some((0, 0))
    );
    assert_eq!(
        Greedy
            .find_iter("\n")
            .map(|m| (m.start(), m.end()))
            .collect::<Vec<_>>(),
        [(0, 0), (1, 1)]
    );
    assert_eq!(Greedy.count("\n"), 2);
    assert_eq!(
        Greedy
            .captures_iter("\n")
            .map(|caps| {
                (0..2)
                    .map(|index| caps.get(index).map(|m| (m.start(), m.end())))
                    .collect::<Groups>()
            })
            .collect::<Vec<_>>(),
        [
            vec![Some((0, 0)), Some((0, 0))],
            vec![Some((1, 1)), Some((1, 1))]
        ]
    );
}

#[test]
fn optional_capture_iteration_and_offsets_are_independent_of_count() {
    let strict = regex::Regex::new(r"((ab)?)\z").expect("shared body");
    for text in ["", "\n", "\n\n", "ab\n", "\u{e9}ab\n", "ab\r\n"] {
        let expected = reference_iter(&strict, text, true);
        let actual: Vec<Groups> = Optional
            .captures_iter(text)
            .map(|caps| {
                (0..3)
                    .map(|index| caps.get(index).map(|m| (m.start(), m.end())))
                    .collect()
            })
            .collect();
        assert_eq!(actual, expected, "{text:?}");
        let mut locations = Optional.capture_locations();
        for start in text.char_indices().map(|(at, _)| at).chain([text.len()]) {
            let expected = reference_at(&strict, text, start, true);
            let span = expected.as_ref().and_then(|caps| caps[0]);
            assert_eq!(
                Optional.find_at(text, start).map(|m| (m.start(), m.end())),
                span
            );
            assert_eq!(
                Optional.captures_at(text, start).map(|caps| {
                    (0..3)
                        .map(|index| caps.get(index).map(|m| (m.start(), m.end())))
                        .collect::<Groups>()
                }),
                expected
            );
            assert_eq!(
                Optional
                    .captures_read_at(&mut locations, text, start)
                    .map(|m| (m.start(), m.end())),
                span
            );
            if let Some(expected) = expected {
                for (index, span) in expected.into_iter().enumerate() {
                    assert_eq!(locations.get(index), span);
                }
            }
        }
    }
}

#[test]
fn optional_newline_public_snapshot() {
    assert_eq!(
        snapshot(&Optional, "\n"),
        expected_snapshot(
            &[(0, 0), (1, 1)],
            vec![
                vec![Some((0, 0)), Some((0, 0)), None],
                vec![Some((1, 1)), Some((1, 1)), None],
            ],
        )
    );
}

#[test]
fn strict_and_soft_end_are_not_interchangeable() {
    assert_eq!(
        Greedy.find("\n").map(|m| (m.start(), m.end())),
        Some((0, 0))
    );
    assert_eq!(
        Strict.find("\n").map(|m| (m.start(), m.end())),
        Some((1, 1))
    );
    assert_eq!(Greedy.count("ab\n"), 2);
    assert_eq!(Strict.count("ab\n"), 1);
    assert_eq!(Nonempty.count("ab\n"), 1);
    assert_eq!(StrictNonempty.count("ab\n"), 0);
}

#[test]
fn documented_past_end_offsets_nullable_forward() {
    for text in ["", "\n", "ab\n", "\u{e9}ab\n"] {
        for start in [text.len() + 1, usize::MAX] {
            assert!(Greedy.find_at(text, start).is_none(), "{text:?}, {start}");
            assert!(
                Greedy.captures_at(text, start).is_none(),
                "{text:?}, {start}"
            );
            let mut locations = Greedy.capture_locations();
            assert!(
                Greedy
                    .captures_read_at(&mut locations, text, start)
                    .is_none()
            );
        }
    }
}

#[test]
fn documented_past_end_offsets_nonnullable_reverse() {
    for text in ["", "\n", "ab\n", "\u{e9}ab\n"] {
        for start in [text.len() + 1, usize::MAX] {
            assert!(Nonempty.find_at(text, start).is_none(), "{text:?}, {start}");
            assert!(
                Nonempty.captures_at(text, start).is_none(),
                "{text:?}, {start}"
            );
        }
    }
}

#[test]
fn documented_nullable_past_end_captures_at() {
    assert!(Greedy.captures_at("", 1).is_none());
}

#[test]
fn documented_nullable_past_end_captures_read_at() {
    let mut locations = Greedy.capture_locations();
    assert!(Greedy.captures_read_at(&mut locations, "", 1).is_none());
}

#[test]
fn documented_nullable_maximum_find_offset() {
    assert!(Greedy.find_at("\n", usize::MAX).is_none());
}

#[test]
#[should_panic(expected = "boundary")]
fn mid_scalar_find_start_is_rejected() {
    let _ = Greedy.find_at("\u{e9}\n", 1);
}

#[test]
#[should_panic(expected = "boundary")]
fn mid_scalar_capture_start_is_rejected() {
    let _ = Greedy.captures_at("\u{e9}\n", 1);
}

#[test]
fn concurrent_nullable_searches_preserve_independent_progress() {
    let barrier = Barrier::new(4);
    thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                barrier.wait();
                for length in 0..32 {
                    let text = format!("{}\n", "ab".repeat(length));
                    assert_eq!(Greedy.count(&text), 2);
                    assert_eq!(Greedy.find_iter(&text).count(), 2);
                    assert_eq!(Greedy.captures_iter(&text).count(), 2);
                }
            });
        }
    });
}

regex!(JavaGreedy, r"((?:ab)*)\Z", dialect = Java);
regex!(JavaLazy, r"((?:ab)*?)\Z", dialect = Java);
regex!(JavaOptional, r"((ab)?)\Z", dialect = Java);
regex!(NewlineSoftEnd, r"\n\Z", dialect = Pcre);
regex!(OrderedConsumingTerminator, r"(a|a\n)\Z", dialect = Pcre);
regex!(
    ForcedNewlineSoftEnd,
    r"\n\Z",
    dialect = Pcre,
    force_backend = Reverse
);
regex!(
    ForcedOrderedConsumingTerminator,
    r"(a|a\n)\Z",
    dialect = Pcre,
    force_backend = Reverse
);

#[test]
fn java_crlf_public_snapshot() {
    assert_eq!(
        snapshot(&JavaGreedy, "\r\n"),
        expected_snapshot(
            &[(0, 0), (2, 2)],
            vec![
                vec![Some((0, 0)), Some((0, 0))],
                vec![Some((2, 2)), Some((2, 2))],
            ],
        )
    );
}

#[test]
fn nonnullable_newline_body_can_match_both_soft_end_positions() {
    assert_eq!(
        snapshot(&NewlineSoftEnd, "\n\n"),
        expected_snapshot(
            &[(0, 1), (1, 2)],
            vec![vec![Some((0, 1))], vec![Some((1, 2))]],
        )
    );
}

#[test]
fn nonnullable_branch_priority_precedes_end_position_preference() {
    assert_eq!(
        snapshot(&OrderedConsumingTerminator, "a\n"),
        expected_snapshot(&[(0, 1)], vec![vec![Some((0, 1)), Some((0, 1))]],)
    );
}

#[test]
fn admitted_reverse_newline_body_preserves_both_soft_end_positions() {
    assert_eq!(
        snapshot(&ForcedNewlineSoftEnd, "\n\n"),
        expected_snapshot(
            &[(0, 1), (1, 2)],
            vec![vec![Some((0, 1))], vec![Some((1, 2))]],
        )
    );
}

#[test]
fn admitted_reverse_branch_priority_precedes_end_position_preference() {
    assert_eq!(
        snapshot(&ForcedOrderedConsumingTerminator, "a\n"),
        expected_snapshot(&[(0, 1)], vec![vec![Some((0, 1)), Some((0, 1))]],)
    );
}

fn java_terminators<R: Regex>(matcher: &R) {
    for terminator in ["\n", "\r", "\r\n", "\u{85}", "\u{2028}", "\u{2029}"] {
        for prefix in ["", "ab", "\u{e9}ab"] {
            let text = format!("{prefix}{terminator}");
            let begin = usize::from(prefix.starts_with('\u{e9}')) * '\u{e9}'.len_utf8();
            let expected = [(begin, prefix.len()), (text.len(), text.len())];
            assert_eq!(
                matcher
                    .find_iter(&text)
                    .map(|m| (m.start(), m.end()))
                    .collect::<Vec<_>>(),
                expected,
                "Java ordered soft end: {text:?}"
            );
            assert_eq!(matcher.count(&text), 2, "{text:?}");
            assert_eq!(
                matcher
                    .captures_iter(&text)
                    .map(|caps| {
                        (0..2)
                            .map(|index| caps.get(index).map(|m| (m.start(), m.end())))
                            .collect::<Groups>()
                    })
                    .collect::<Vec<_>>(),
                expected.map(|span| vec![Some(span), Some(span)])
            );
            assert_eq!(
                matcher.find(&text).map(|m| (m.start(), m.end())),
                Some(expected[0])
            );
            assert_eq!(
                matcher
                    .find_at(&text, prefix.len())
                    .map(|m| (m.start(), m.end())),
                Some((prefix.len(), prefix.len()))
            );
            assert_eq!(
                matcher
                    .find_at(&text, text.len())
                    .map(|m| (m.start(), m.end())),
                Some((text.len(), text.len()))
            );
        }
    }
}

#[test]
fn java_any_terminator_greedy_empty_ordering() {
    java_terminators(&JavaGreedy);
}

#[test]
fn java_any_terminator_lazy_empty_ordering() {
    java_terminators(&JavaLazy);
}

#[test]
fn java_any_terminator_optional_empty_ordering() {
    java_terminators(&JavaOptional);
}
