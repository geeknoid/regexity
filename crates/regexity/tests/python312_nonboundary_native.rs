#![allow(
    missing_docs,
    clippy::unwrap_used,
    reason = "independent native regressions with a pinned live Python oracle"
)]

use regexity::{Captures, Match, Regex, regex};
use regexity_macros_impl::dialect::Dialect;
use regexity_macros_impl::{PlanBackend, RegexBuilder};
use std::io::Write;
use std::process::{Command, Stdio};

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

fn groups(captures: Captures<'_>) -> Groups {
    (0..captures.len())
        .map(|group| captures.get(group).map(span))
        .collect()
}

// Python accepts character offsets; the public Rust API accepts byte offsets.
// Only the oracle converts coordinates, without slicing away boundary context.
fn oracle(pattern: &str, haystack: &str) -> Vec<Groups> {
    let mut child = Command::new("/usr/bin/python3")
        .args([
            "-c",
            r#"import re, sys
assert sys.version_info[:3] == (3, 12, 15), sys.version
pattern, text = sys.argv[1], sys.stdin.read()
def byte_offset(pos):
    return len(text[:pos].encode("utf-8"))
for m in re.finditer(pattern, text):
    print(";".join("-" if m.start(g) < 0 else
          f"{byte_offset(m.start(g))},{byte_offset(m.end(g))}"
          for g in range(len(m.groups()) + 1)))
"#,
            pattern,
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the Python 3.12.15 reference interpreter must be available");
    child
        .stdin
        .take()
        .unwrap()
        .write_all(haystack.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout)
        .unwrap()
        .lines()
        .map(|line| {
            line.split(';')
                .map(|field| {
                    if field == "-" {
                        None
                    } else {
                        let (start, end) = field.split_once(',').unwrap();
                        Some((start.parse().unwrap(), end.parse().unwrap()))
                    }
                })
                .collect()
        })
        .collect()
}

#[track_caller]
fn assert_public<R: Regex>(matcher: &R, haystack: &str) {
    let expected = oracle(matcher.as_str(), haystack);
    let spans: Vec<_> = expected.iter().map(|capture| capture[0].unwrap()).collect();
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
        let expected_capture = expected
            .iter()
            .find(|capture| capture[0].unwrap().0 >= start);
        let expected_span = expected_capture.map(|capture| capture[0].unwrap());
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

const HAYSTACKS: &[&str] = &[
    "",
    "!",
    "!!",
    "!a",
    "a!",
    "ab",
    "a",
    "_",
    "0",
    "c",
    "b",
    "0!",
    "c!",
    "b!",
    "\u{e9}",
    "\u{e9}!",
    "!\u{e9}",
    "\u{301}",
    "\u{bd}",
    "\u{1f600}",
    "a\u{e9}\u{301}!\u{1f600}b",
    "\n",
    "\0",
];

#[test]
fn original_fuzz_failure_has_no_empty_input_match_or_capture() {
    assert!(oracle(r"\B(?<!0)(?<!c)((?<!b))", "").is_empty());
    assert_public(&FuzzUnicode, "");
    assert_public(&FuzzAscii, "");
    for haystack in HAYSTACKS {
        assert_public(&FuzzUnicode, haystack);
        assert_public(&FuzzAscii, haystack);
    }
}

#[test]
fn unicode_and_ascii_boundaries_keep_absolute_context_at_every_utf8_position() {
    for haystack in HAYSTACKS {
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
fn supported_forced_backends_match_the_live_python_oracle() {
    for haystack in HAYSTACKS {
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
            Some("pike_find_span_captures"),
        ),
        (
            r"(\B)(a?b?c?d?e?f?g?h?)",
            PlanBackend::Nfa,
            Some("pike_find_span_captures"),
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
            if lowering == "pike_find_span_captures" {
                assert!(
                    !tokens.to_string().contains("direct_find_span_captures"),
                    "{pattern} must exercise packed rather than direct Pike"
                );
            }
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
