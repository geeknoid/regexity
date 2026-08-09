//! Independent public contracts for nullable searches and contextual capture guards.

#![allow(
    missing_docs,
    clippy::unwrap_used,
    reason = "independent differential integration tests"
)]

use std::thread;

use std::ops::Range;

use regexity::{Regex, regex};

type Groups = Vec<Option<Range<usize>>>;

fn groups(captures: &regexity::Captures<'_, str>) -> Groups {
    (0..captures.len())
        .map(|index| captures.get(index).map(|matched| matched.range()))
        .collect()
}

fn reference_groups(captures: &regex::Captures<'_>) -> Groups {
    captures
        .iter()
        .map(|matched| matched.map(|matched| matched.range()))
        .collect()
}

fn parity<R: Regex>(matcher: &R, text: &str) {
    let reference = regex::Regex::new(matcher.as_str())
        .expect("test fixture must compile or produce the expected match");
    let context = (matcher.as_str(), text);
    let expected: Vec<_> = reference.find_iter(text).map(|m| m.range()).collect();
    assert_eq!(
        matcher.is_match(text),
        reference.is_match(text),
        "{context:?}"
    );
    assert_eq!(
        matcher.find(text).map(|m| m.range()),
        expected.first().cloned(),
        "{context:?}"
    );
    assert_eq!(
        matcher
            .find_iter(text)
            .map(|m| m.range())
            .collect::<Vec<_>>(),
        expected,
        "{context:?}"
    );
    assert_eq!(matcher.count(text), expected.len(), "{context:?}");
    assert_eq!(
        matcher.count_span_bytes(text),
        expected.iter().map(Range::len).sum::<usize>(),
        "{context:?}"
    );
    assert_eq!(
        matcher.captures(text).as_ref().map(groups),
        reference.captures(text).as_ref().map(reference_groups),
        "{context:?}"
    );
    assert_eq!(
        matcher
            .captures_iter(text)
            .map(|captures| groups(&captures))
            .collect::<Vec<_>>(),
        reference
            .captures_iter(text)
            .map(|captures| reference_groups(&captures))
            .collect::<Vec<_>>(),
        "{context:?}"
    );
    assert_eq!(
        matcher.replace_all(text, "<$0>").as_ref(),
        reference.replace_all(text, "<$0>").as_ref(),
        "{context:?}"
    );
    assert_eq!(
        matcher.split(text).collect::<Vec<_>>(),
        reference.split(text).collect::<Vec<_>>(),
        "{context:?}"
    );

    let offsets: Vec<_> = text
        .char_indices()
        .map(|(at, _)| at)
        .chain([text.len()])
        .collect();
    let mut locations = matcher.capture_locations();
    for &at in offsets.iter().chain(offsets.iter().rev()) {
        let expected = reference.captures_at(text, at);
        let expected_span = reference.find_at(text, at).map(|m| m.range());
        assert_eq!(
            matcher.find_at(text, at).map(|m| m.range()),
            expected_span,
            "{context:?}, offset={at}"
        );
        assert_eq!(
            matcher.is_match_at(text, at),
            reference.is_match_at(text, at),
            "{context:?}, offset={at}"
        );
        assert_eq!(
            matcher.captures_at(text, at).as_ref().map(groups),
            expected.as_ref().map(reference_groups),
            "{context:?}, offset={at}"
        );
        let actual = matcher.captures_read_at(&mut locations, text, at);
        assert_eq!(
            actual.map(|m| m.range()),
            expected_span,
            "{context:?}, offset={at}"
        );
        if let Some(expected) = expected {
            assert_eq!(
                (0..locations.len())
                    .map(|index| locations.get(index).map(|(start, end)| start..end))
                    .collect::<Groups>(),
                reference_groups(&expected),
                "{context:?}, reused locations, offset={at}"
            );
        }
    }
}

const TEXTS: &[&str] = &[
    "",
    "!",
    "\n",
    "\r\n",
    "\r",
    "q",
    "qqq",
    "z",
    "pq",
    "pqr",
    "pqpq!",
    "!pqr\npq\n",
    "pq\r\npqr\r\n",
    "\u{e9}pq\u{4e2d} z\u{1f980}",
    "\u{1f980}\n\u{e9}\r\npq\n",
    "pq\u{301} z",
    "_pq_ pq!",
];

macro_rules! case {
    ($test:ident, $name:ident, $pattern:literal) => {
        regex!($name, $pattern, dialect = Rust);
        #[test]
        fn $test() {
            for text in TEXTS {
                parity(&$name, text);
            }
        }
    };
}

case!(nullable_greedy, NullableGreedy, r"(?P<run>[pq]*)");
case!(nullable_lazy, NullableLazy, r"(?P<run>[pq]*?)");
case!(
    nullable_line_alternation,
    NullableLineAlternation,
    r"(?m)^(\s*//.*|\s*)$"
);

#[test]
fn nullable_line_end_count_preserves_empty_suppression() {
    let reference = regex::Regex::new(NullableLineAlternation.as_str())
        .expect("test fixture must compile or produce the expected match");
    for text in [
        " ".repeat(8192),
        "\u{2003}".repeat(8192),
        " \n//comment\n\n x\n \u{2003}//last\n".repeat(32),
    ] {
        assert_eq!(
            NullableLineAlternation.count(&text),
            reference.find_iter(&text).count(),
            "{text:?}",
        );
    }
}

case!(nullable_alternative, NullableAlternative, r"(?P<run>pqr|)");
case!(optional_whole_capture, OptionalWhole, r"(?P<run>pq(r)?)?");
case!(
    absolute_start_optional,
    AbsoluteStart,
    r"\A(?P<run>pq(r)?)?"
);
case!(absolute_end_optional, AbsoluteEnd, r"(?P<run>pq(r)?)?\z");
case!(absolute_either_end, EitherEnd, r"\A|\z");
case!(
    multiline_optional_crlf,
    MultilineOptional,
    r"(?m)^(?P<run>pq(r)?)?\r?$"
);
case!(crlf_mode_optional, CrLfOptional, r"(?mR)^(?P<run>pq(r)?)?$");
case!(unicode_word_context, WordContext, r"\b(?P<run>pq(r)?)?\b");
case!(
    complemented_capture_union,
    Complemented,
    r"(?s)(?P<left>.)[^q]|(?P<right>z)"
);
case!(
    bounded_complemented_capture_union,
    BoundedComplemented,
    r"(?P<left>[a-m]{3})[^q]|(?P<right>z)"
);
case!(
    nullable_guard_must_not_reject_empty,
    NullableGuard,
    r"(?P<left>[a-m]{3})[^q]|(?P<empty>)"
);
case!(
    anchored_capture_must_keep_original_context,
    AnchoredGuard,
    r"\A(?:(?P<left>[a-m]{3})[^q]|(?P<right>z))"
);

case!(erased_nullable_alternation, ErasedNullable, r"(?:pq|rs)*");
case!(erased_end_alternation, ErasedEnd, r"(?:pq|rs)*\z");
case!(erased_either_anchor, ErasedAnchors, r"\A|\z");
case!(erased_crlf_nullable, ErasedCrLf, r"(?mR)^(?:pq|rs)*$");

regex!(
    AdmittedCaptureGuard,
    r"(?P<left>[a-m]{3})[^q]|(?P<right>z)()()()()()()()()()()()()()()()()()()()()()()()()",
    dialect = Rust
);
regex!(
    NullableCaptureGuard,
    r"(?P<left>[a-m]{3})[^q]|(?P<empty>)()()()()()()()()()()()()()()()()()",
    dialect = Rust
);
regex!(
    ForcedNullableNfa,
    r"(?:pq|rs)*",
    dialect = Rust,
    force_backend = Nfa
);
regex!(
    ForcedCrLfNfa,
    r"(?mR)^(?:pq|rs)*$",
    dialect = Rust,
    force_backend = Nfa
);

#[test]
fn admitted_cps_presence_guard_retains_nullable_and_capture_contracts() {
    for text in TEXTS {
        parity(&AdmittedCaptureGuard, text);
        parity(&NullableCaptureGuard, text);
    }
}

#[test]
fn forced_nfa_empty_span_guard_does_not_override_consuming_priority() {
    for text in TEXTS {
        parity(&ForcedNullableNfa, text);
        parity(&ForcedCrLfNfa, text);
    }
    assert_eq!(
        ForcedNullableNfa
            .find("pqpq!")
            .expect("test fixture must compile or produce the expected match")
            .range(),
        0..4
    );
}

#[test]
fn empty_after_nonempty_is_suppressed_but_later_empty_is_retained() {
    assert_eq!(
        NullableGreedy
            .find_iter("pq!\u{e9}")
            .map(|m| m.range())
            .collect::<Vec<_>>(),
        vec![0..2, 3..3, 5..5]
    );
    parity(&NullableGreedy, "pq!\u{e9}");
    parity(&OptionalWhole, "pqr!pq!\u{1f980}");
    parity(&NullableLazy, "pq!\u{e9}");
}

fn past_end<R: Regex>(matcher: &R) {
    for text in ["", "pq", "\u{e9}pq\r\n\u{1f980}"] {
        for at in [text.len() + 1, usize::MAX] {
            assert!(
                matcher.find_at(text, at).is_none(),
                "find_at {:?}, len={}, at={at}",
                matcher.as_str(),
                text.len()
            );
            assert!(!matcher.is_match_at(text, at));
            assert!(matcher.captures_at(text, at).is_none());
            let mut locations = matcher.capture_locations();
            assert!(matcher.captures_read_at(&mut locations, text, at).is_none());
        }
    }
}

#[test]
fn nullable_min_zero_past_end_is_none() {
    past_end(&NullableGreedy);
    past_end(&OptionalWhole);
}

#[test]
fn absolute_anchors_past_end_are_none() {
    past_end(&AbsoluteStart);
    past_end(&AbsoluteEnd);
    past_end(&EitherEnd);
}

#[test]
fn contextual_anchors_past_end_are_none() {
    past_end(&MultilineOptional);
    past_end(&CrLfOptional);
    past_end(&WordContext);
}

#[test]
fn erased_nullable_nfa_past_end_is_none() {
    past_end(&ForcedNullableNfa);
    past_end(&ForcedCrLfNfa);
    past_end(&ErasedNullable);
    past_end(&ErasedCrLf);
}

#[test]
fn mandatory_guard_respects_vector_edges_and_unicode_overapproximation() {
    for len in [15, 16, 17, 31, 32, 33, 63, 64, 65] {
        for tail in ["", "z", "abc!", "abcq", "\u{4e2d}!", "\u{1f980}z"] {
            let text = format!("{}{tail}", "q".repeat(len));
            parity(&Complemented, &text);
            parity(&BoundedComplemented, &text);
            parity(&NullableGuard, &text);
            parity(&AnchoredGuard, &text);
            parity(&AdmittedCaptureGuard, &text);
        }
    }
}

#[test]
fn shared_matchers_keep_search_and_capture_state_local_to_each_thread() {
    thread::scope(|scope| {
        let handles: Vec<_> = TEXTS
            .iter()
            .map(|text| {
                scope.spawn(move || {
                    parity(&AdmittedCaptureGuard, text);
                    parity(&NullableCaptureGuard, text);
                    parity(&ForcedNullableNfa, text);
                    parity(&ErasedCrLf, text);
                })
            })
            .collect();
        for handle in handles {
            handle.join().expect("independent matcher thread succeeds");
        }
    });
}

regex!(AtomicContext, r"(?>(pq|p))r", dialect = Pcre);
regex!(BackrefContext, r"(?<pair>pq|p)\k<pair>", dialect = Pcre);
regex!(ResetContext, r"(?<prefix>pq)\K(?<tail>r?)", dialect = Pcre);
regex!(LookbehindContext, r"(?<=q)(?<tail>p|z)", dialect = Pcre);

#[test]
fn atomic_commitment_must_not_retry_a_shorter_alternative() {
    assert!(AtomicContext.find("pqr").is_some());
    assert!(AtomicContext.find("pr").is_some());
    assert!(AtomicContext.find("pqqr").is_none());
    let caps = AtomicContext
        .captures("!pqr")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(groups(&caps), vec![Some(1..4), Some(1..3)]);
}

#[test]
fn backreference_uses_captured_text_not_a_presence_hint() {
    assert!(BackrefContext.find("pqqp").is_none());
    let caps = BackrefContext
        .captures("\u{e9}pqpq!pp")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(groups(&caps), vec![Some(2..6), Some(2..4)]);
    assert_eq!(
        BackrefContext
            .find_at("pqpq pp", 1)
            .expect("test fixture must compile or produce the expected match")
            .range(),
        5..7
    );
}

#[test]
fn reset_start_keeps_consumed_prefix_captures_and_adjacent_empty_reports() {
    const { assert!(ResetContext::MATCH_START_RESET) };
    let captures: Vec<_> = ResetContext
        .captures_iter("pqpqr!pq")
        .map(|caps| groups(&caps))
        .collect();
    assert_eq!(
        captures,
        vec![
            vec![Some(2..2), Some(0..2), Some(2..2)],
            vec![Some(4..5), Some(2..4), Some(4..5)],
            vec![Some(8..8), Some(6..8), Some(8..8)],
        ]
    );
    assert_eq!(ResetContext.count("pqpqr!pq"), 3);
    assert_eq!(ResetContext.count_span_bytes("pqpqr!pq"), 1);
    assert!(ResetContext.find_at("pqr", 1).is_none());
}

#[test]
fn lookbehind_retains_prefix_context_at_nonzero_offsets() {
    let text = "\u{e9}qp qz";
    for (at, expected) in [(0, Some(3..4)), (3, Some(3..4)), (4, Some(6..7)), (7, None)] {
        assert_eq!(
            LookbehindContext.find_at(text, at).map(|m| m.range()),
            expected
        );
    }
    assert_eq!(
        LookbehindContext
            .captures_at(text, 3)
            .expect("test fixture must compile or produce the expected match")
            .get(1)
            .expect("test fixture must compile or produce the expected match")
            .range(),
        3..4
    );
}
