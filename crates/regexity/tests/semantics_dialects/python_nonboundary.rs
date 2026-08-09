#![allow(
    missing_docs,
    clippy::unwrap_used,
    reason = "independent regressions with fixed Python 3.12 boundary expectations"
)]

use regexity::{Captures, Match, Regex, regex};
use regexity_macros_impl::dialect::Dialect;
use regexity_macros_impl::{PlanBackend, RegexBuilder};

regex!(FuzzUnicode, r"\B(?<!0)(?<!c)((?<!b))", dialect = Python);
regex!(FuzzAscii, r"(?a)\B(?<!0)(?<!c)((?<!b))", dialect = Python);
regex!(Unicode, r"(\B)", dialect = Python);
regex!(Ascii, r"(?a)(\B)", dialect = Python);
regex!(AsciiCps, r"(?a)(\B)", dialect = Python, force_backend = Cps);
regex!(AsciiDfa, r"(?a)\B", dialect = Python, force_backend = Dfa);
regex!(
    AsciiOnePass,
    r"(?a)(\B)",
    dialect = Python,
    force_backend = OnePass
);
regex!(
    AsciiDirect,
    r"(?a)(\B)",
    dialect = Python,
    force_backend = Nfa
);
regex!(
    UnicodeDirect,
    r"(\B)",
    dialect = Python,
    force_backend = Nfa
);
regex!(
    AsciiPacked,
    r"(?a)(\B)(a?b?c?d?e?f?g?h?)",
    dialect = Python,
    force_backend = Nfa
);
regex!(
    UnicodePacked,
    r"(\B)(a?b?c?d?e?f?g?h?)",
    dialect = Python,
    force_backend = Nfa
);
regex!(RustControl, r"(\B)", dialect = Rust);
regex!(JsControl, r"(\B)", dialect = JavaScript);
regex!(DotNetControl, r"(\B)", dialect = DotNet);

type Span = (usize, usize);
type Groups = Vec<Option<Span>>;

fn span(matched: Match<'_>) -> Span {
    (matched.start(), matched.end())
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "the fixture helper accepts owned inputs to keep matcher and builder call sites uniform"
)]
fn groups(captures: Captures<'_>) -> Groups {
    (0..captures.len())
        .map(|group| captures.get(group).map(span))
        .collect()
}

type BoundaryCase = (
    &'static str,
    &'static [usize],
    &'static [usize],
    &'static [usize],
    &'static [usize],
);

// Byte offsets, not character offsets. Python 3.12 excludes empty input for \B.
// The four columns pin Unicode, ASCII, and their negative-lookbehind variants.
const CASES: &[BoundaryCase] = &[
    ("", &[], &[], &[], &[]),
    ("!", &[0, 1], &[0, 1], &[0, 1], &[0, 1]),
    ("!!", &[0, 1, 2], &[0, 1, 2], &[0, 1, 2], &[0, 1, 2]),
    ("!a", &[0], &[0], &[0], &[0]),
    ("a!", &[2], &[2], &[2], &[2]),
    ("ab", &[1], &[1], &[1], &[1]),
    ("a", &[], &[], &[], &[]),
    ("_", &[], &[], &[], &[]),
    ("0", &[], &[], &[], &[]),
    ("c", &[], &[], &[], &[]),
    ("b", &[], &[], &[], &[]),
    ("0!", &[2], &[2], &[2], &[2]),
    ("c!", &[2], &[2], &[2], &[2]),
    ("b!", &[2], &[2], &[2], &[2]),
    ("\u{e9}", &[], &[0, 2], &[], &[0, 2]),
    ("\u{e9}!", &[3], &[0, 2, 3], &[3], &[0, 2, 3]),
    ("!\u{e9}", &[0], &[0, 1, 3], &[0], &[0, 1, 3]),
    ("\u{301}", &[0, 2], &[0, 2], &[0, 2], &[0, 2]),
    ("\u{bd}", &[], &[0, 2], &[], &[0, 2]),
    ("\u{1f600}", &[0, 4], &[0, 4], &[0, 4], &[0, 4]),
    (
        "a\u{e9}\u{301}!\u{1f600}b",
        &[1, 5, 6],
        &[3, 5, 6],
        &[1, 5, 6],
        &[3, 5, 6],
    ),
    ("\n", &[0, 1], &[0, 1], &[0, 1], &[0, 1]),
    ("\0", &[0, 1], &[0, 1], &[0, 1], &[0, 1]),
    ("x", &[], &[], &[], &[]),
    ("00", &[1], &[1], &[], &[]),
    ("cc", &[1], &[1], &[], &[]),
    ("bb", &[1], &[1], &[], &[]),
    ("0a", &[1], &[1], &[], &[]),
    ("ca", &[1], &[1], &[], &[]),
    ("ba", &[1], &[1], &[], &[]),
    ("aa", &[1], &[1], &[1], &[1]),
    ("a0", &[1], &[1], &[1], &[1]),
];

#[expect(
    clippy::panic,
    reason = "a missing or invalid test witness must fail explicitly"
)]
fn expected_captures(pattern: &str, haystack: &str) -> Vec<Groups> {
    let &(_, unicode, ascii, fuzz_unicode, fuzz_ascii) = CASES
        .iter()
        .find(|case| case.0 == haystack)
        .expect("haystack has independent boundary expectations");
    let (positions, slots) = match pattern {
        r"\B(?<!0)(?<!c)((?<!b))" => (fuzz_unicode, 2),
        r"(?a)\B(?<!0)(?<!c)((?<!b))" => (fuzz_ascii, 2),
        r"(\B)" => (unicode, 2),
        r"(?a)(\B)" => (ascii, 2),
        r"(?a)\B" => (ascii, 1),
        r"(?a)(\B)(a?b?c?d?e?f?g?h?)" => (ascii, 3),
        r"(\B)(a?b?c?d?e?f?g?h?)" => (unicode, 3),
        _ => panic!("pattern has no independent capture expectations: {pattern}"),
    };
    positions
        .iter()
        .map(|&position| vec![Some((position, position)); slots])
        .collect()
}

#[track_caller]
fn assert_public<R: Regex>(matcher: &R, haystack: &str) {
    let expected = expected_captures(matcher.as_str(), haystack);
    let spans: Vec<_> = expected
        .iter()
        .map(|capture| capture[0].expect("test fixture must compile or produce the expected match"))
        .collect();
    let first = spans.first().copied();
    assert_eq!(matcher.is_match(haystack), first.is_some(), "{haystack:?}");
    assert_eq!(matcher.find(haystack).map(span), first, "{haystack:?}");
    assert_eq!(matcher.count(haystack), expected.len(), "{haystack:?}");
    assert_eq!(
        matcher.captures(haystack).map(groups),
        expected.first().cloned()
    );
    assert_eq!(
        matcher.find_iter(haystack).map(span).collect::<Vec<_>>(),
        spans
    );
    assert_eq!(
        matcher
            .captures_iter(haystack)
            .map(groups)
            .collect::<Vec<_>>(),
        expected
    );
    let mut locations = matcher.capture_locations();
    assert_eq!(
        matcher.captures_read(&mut locations, haystack).map(span),
        first
    );
    if let Some(capture) = expected.first() {
        for (group, expected_span) in capture.iter().enumerate() {
            assert_eq!(locations.get(group), *expected_span);
        }
    }
    for start in 0..=haystack.len() {
        if !haystack.is_char_boundary(start) {
            continue;
        }
        // These fixtures match empty strings only on the tested haystacks.
        let expected_capture = expected.iter().find(|capture| {
            capture[0]
                .expect("test fixture must compile or produce the expected match")
                .0
                >= start
        });
        let expected_span = expected_capture.map(|capture| {
            capture[0].expect("test fixture must compile or produce the expected match")
        });
        assert_eq!(
            matcher.find_at(haystack, start).map(span),
            expected_span,
            "{haystack:?} at {start}"
        );
        assert_eq!(
            matcher.is_match_at(haystack, start),
            expected_span.is_some()
        );
        assert_eq!(
            matcher.captures_at(haystack, start).map(groups),
            expected_capture.cloned()
        );
        assert_eq!(
            matcher
                .captures_read_at(&mut locations, haystack, start)
                .map(span),
            expected_span
        );
        if let Some(capture) = expected_capture {
            for (group, expected_span) in capture.iter().enumerate() {
                assert_eq!(locations.get(group), *expected_span);
            }
        }
    }
    assert!(matcher.find_at(haystack, haystack.len() + 1).is_none());
    assert!(matcher.captures_at(haystack, haystack.len() + 1).is_none());
}

#[test]
fn original_fuzz_failure_has_no_empty_input_match_or_capture() {
    assert!(expected_captures(r"\B(?<!0)(?<!c)((?<!b))", "").is_empty());
    assert_public(&FuzzUnicode, "");
    assert_public(&FuzzAscii, "");
    for &(haystack, ..) in CASES {
        assert_public(&FuzzUnicode, haystack);
        assert_public(&FuzzAscii, haystack);
    }
}

#[test]
fn unicode_and_ascii_boundaries_keep_absolute_context_at_every_utf8_position() {
    for &(haystack, ..) in CASES {
        assert_public(&Unicode, haystack);
        assert_public(&Ascii, haystack);
    }
    assert_eq!(Unicode.find_at("!", 1).map(span), Some((1, 1)));
    assert_eq!(Ascii.find_at("!", 1).map(span), Some((1, 1)));
    assert_eq!(Unicode.find_at("!a", 0).map(span), Some((0, 0)));
    assert_eq!(Unicode.find_at("ab", 1).map(span), Some((1, 1)));
    assert!(Unicode.find("a").is_none());
    assert!(Ascii.find("a").is_none());
    assert!(Unicode.find("\u{e9}").is_none());
    assert_eq!(Ascii.find("\u{e9}").map(span), Some((0, 0)));
}

#[test]
fn supported_forced_backends_match_python312_boundary_expectations() {
    for &(haystack, ..) in CASES {
        assert_public(&AsciiCps, haystack);
        assert_public(&AsciiDfa, haystack);
        assert_public(&AsciiOnePass, haystack);
        assert_public(&AsciiDirect, haystack);
        assert_public(&UnicodeDirect, haystack);
    }
    for haystack in ["", "!", "!!", "\u{1f600}", "\n", "\0", "x"] {
        assert_public(&AsciiPacked, haystack);
        assert_public(&UnicodePacked, haystack);
    }
}

#[test]
fn forcing_really_selects_the_requested_backend_and_pike_lowering() {
    for (pattern, backend, lowering) in [
        (r"(?a)(\B)", PlanBackend::Cps, None),
        (r"(?a)\B", PlanBackend::Dfa, None),
        (r"(?a)(\B)", PlanBackend::OnePass, None),
        (
            r"(?a)(\B)",
            PlanBackend::Nfa,
            Some("direct_find_span_captures"),
        ),
        (r"(\B)", PlanBackend::Nfa, Some("direct_find_span_captures")),
        (
            r"(?a)(\B)(a?b?c?d?e?f?g?h?)",
            PlanBackend::Nfa,
            Some("direct_find_span_captures"),
        ),
        (
            r"(\B)(a?b?c?d?e?f?g?h?)",
            PlanBackend::Nfa,
            Some("direct_find_span_captures"),
        ),
    ] {
        let (tokens, facts) = RegexBuilder::new("PythonBoundaryPlan", pattern)
            .dialect(Dialect::Python)
            .force_backend(backend)
            .build_reporting()
            .expect("supported Python boundary fixture compiles");
        assert_eq!(facts.backends.chosen, backend, "{pattern}");
        if let Some(lowering) = lowering {
            assert!(
                tokens.to_string().contains(lowering),
                "{pattern} must use {lowering}"
            );
            assert!(!tokens.to_string().contains("PikeTables"), "{pattern}");
        }
    }
}

#[test]
fn empty_input_nonboundary_semantics_are_not_changed_for_other_dialects() {
    fn control<R: Regex>(matcher: &R) {
        assert!(matcher.is_match(""));
        assert_eq!(matcher.find("").map(span), Some((0, 0)));
        assert_eq!(matcher.count(""), 1);
        assert_eq!(
            matcher.captures("").map(groups),
            Some(vec![Some((0, 0)); 2])
        );
        assert_eq!(
            matcher.find_iter("").map(span).collect::<Vec<_>>(),
            [(0, 0)]
        );
        assert_eq!(matcher.captures_iter("").count(), 1);
    }
    control(&RustControl);
    control(&JsControl);
    control(&DotNetControl);
}
