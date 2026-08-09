#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::unwrap_used,
    clippy::panic,
    clippy::regex_creation_in_loops,
    dead_code,
    reason = "test/bench/example code"
)]
//! The reverse inner-literal prefilter finds a required literal with SIMD, then
//! walks the pattern's prefix backward from it to a candidate start. Before that
//! walk it runs a *forward pre-check* of the literal-and-everything-after, purely
//! to prune candidates the backward walk would reject anyway.
//!
//! That pre-check runs inside the candidate loop against a **fresh, all-unset**
//! capture array, because it is a filter and not the match. So anything in the
//! suffix that reads capture state set earlier in the match is answered from state
//! that does not exist yet:
//!
//! - under `UnsetBackref::Fail` (`Pcre`, `DotNet`, `Java`, `Python`, `Perl`) the
//!   backreference fails outright;
//! - under `MatchEmpty` (`JavaScript`) it matches empty, which is no better — it
//!   leaves everything after it reading from the wrong offset.
//!
//! Either way the pre-check `continue`s past a position at which a real match
//! begins, and if every occurrence of the literal is discarded the engine reports
//! no match at all. The prefix was already gated by `backward_safe`, which rejects
//! exactly these node kinds; the suffix was not gated at all.
//!
//! There is no in-process PCRE oracle in this workspace, so each case is pinned
//! explicitly *and* paired with a **twin** that cannot reach this prefilter. The
//! twin is the same pattern under a top-level alternation with a branch that can
//! never match, `P|\x00\x00\x00\x00`: `detect_reverse_inner` requires the root to
//! be a concatenation, so an alternation routes to a different front end entirely,
//! while leftmost-first preference keeps the first branch and the language, the
//! capture numbering and every offset identical.
//!
//! The current positional class/literal scanner can supersede that old backward
//! walk. It scans only required input and leaves the entire suffix to the real
//! matcher, so `ReverseInner { precheck: false }` remains sound even when the
//! suffix reads captures. Budgeted patterns cannot use the remaining CPS
//! pre-check route; the tests below distinguish the actual scanner from that
//! historical route rather than claiming to execute the latter.
//!
//! The twin is an independent check — it drives the same backtracking core without
//! the prefilter — so agreement is meaningful, and a mistake in a pinned
//! expectation alone cannot make the test pass.

use regexity::{Regex, regex};

include!("../../support/strategy.rs");

// A backreference after the inner literal: the reported case.
regex!(BackrefAfter, r"(a+)xyz\1", dialect = Pcre);
regex!(
    BackrefAfterTwin,
    "(?:(a+)xyz\\1|\u{0}\u{0}\u{0}\u{0})",
    dialect = Pcre
);

// A backreference *conditional* after the literal: the same unset-group read,
// reached through a different node kind.
regex!(CondAfter, r"(a+)xyz(?(1)q|z)", dialect = Pcre);
regex!(
    CondAfterTwin,
    "(?:(a+)xyz(?(1)q|z)|\u{0}\u{0}\u{0}\u{0})",
    dialect = Pcre
);

// `MatchEmpty` does not rescue it. Here the backreference is followed by more
// pattern, so matching empty leaves `q` tested against the wrong byte.
regex!(JsBackrefMidSuffix, r"(a+)xyz\1q", dialect = JavaScript);
regex!(
    JsBackrefMidSuffixTwin,
    "(?:(a+)xyz\\1q|\u{0}\u{0}\u{0}\u{0})",
    dialect = JavaScript
);

// A named backreference, to show the gate is on the node kind and not the syntax.
regex!(NamedBackrefAfter, r"(?<g>a+)xyz\k<g>", dialect = Pcre);

#[track_caller]
fn agree<A: Regex, B: Regex>(direct: &A, twin: &B, h: &str, label: &str) {
    let got = direct.find(h).map(|m| (m.start(), m.end()));
    let want = twin.find(h).map(|m| (m.start(), m.end()));
    assert_eq!(
        got, want,
        "{label}: the prefiltered form disagrees with its unprefiltered twin on {h:?}"
    );
    assert_eq!(
        direct
            .captures(h)
            .map(|c| c.get(1).map(|m| m.as_str().to_string())),
        twin.captures(h)
            .map(|c| c.get(1).map(|m| m.as_str().to_string())),
        "{label}: group 1 disagrees with the unprefiltered twin on {h:?}"
    );
}

#[test]
fn a_backreference_after_the_inner_literal_is_not_pruned_away() {
    for h in [
        "aaxyzaa",
        "axyza",
        "aaxyza",
        "axyzaa",
        "aaaxyzaaa",
        "xyz",
        "aaxyz",
    ] {
        agree(&BackrefAfter, &BackrefAfterTwin, h, r"(a+)xyz\1");
    }
    // The reported case: group 1 takes "aa", the literal matches, `\1` takes "aa".
    let c = BackrefAfter
        .captures("aaxyzaa")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        c.get(0)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "aaxyzaa"
    );
    assert_eq!(
        c.get(1)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "aa"
    );
    // Backtracking to a shorter group 1 is still reachable through the prefilter.
    assert_eq!(
        BackrefAfter.find("aaxyza").map(|m| (m.start(), m.end())),
        Some((1, 6))
    );
    assert!(!BackrefAfter.is_match("aaxyzbb"));
}

#[test]
fn a_backreference_conditional_after_the_literal_is_not_pruned_away() {
    for h in ["aaxyzq", "axyzq", "aaxyzz", "xyzq", "aaxyz"] {
        agree(&CondAfter, &CondAfterTwin, h, r"(a+)xyz(?(1)q|z)");
    }
    assert!(CondAfter.is_match("aaxyzq"));
    // Group 1 always participates here, so the `no` branch is unreachable and a
    // trailing `z` must not match.
    assert!(!CondAfter.is_match("aaxyzz"));
}

#[test]
fn matching_an_unset_group_as_empty_does_not_rescue_the_pre_check() {
    for h in ["aaxyzaaq", "axyzaq", "aaxyzq", "aaxyzaa", "xyzq"] {
        agree(
            &JsBackrefMidSuffix,
            &JsBackrefMidSuffixTwin,
            h,
            r"(a+)xyz\1q",
        );
    }
    assert!(JsBackrefMidSuffix.is_match("aaxyzaaq"));
    // The `MatchEmpty` reading: `\1` empty then `q` against 'a'. It must not be
    // what decides the answer.
    assert_eq!(
        JsBackrefMidSuffix
            .find("aaxyzaaq")
            .map(|m| (m.start(), m.end())),
        Some((0, 8))
    );
}

#[test]
fn the_gate_is_on_the_node_kind_not_the_syntax() {
    let c = NamedBackrefAfter
        .captures("aaxyzaa")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        c.get(0)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "aaxyzaa"
    );
    assert_eq!(
        c.name("g")
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "aa"
    );
    assert!(!NamedBackrefAfter.is_match("aaxyzbb"));
}

// These original capture-independent controls may use other primary lowerings.
// Keep their semantic expectations and their separately pinned route decisions.
regex!(PlainSuffix, r"[a-y]+xyzq", dialect = Pcre);
regex!(GroupSuffix, r"[a-y]+xyz(q|r)", dialect = Pcre);
regex!(LookaheadSuffix, r"[a-y]+xyz(?=q)", dialect = Pcre);

/// Capture-dependent suffixes must not be run against unset scratch captures.
/// The positional scanner still safely searches required input without doing
/// that pre-check. The DFA tier is disabled when asking about prefilter choices.
#[test]
fn only_the_suffixes_that_read_capture_state_lose_the_pre_check() {
    for (pat, dialect) in [
        (r"(a+)xyz\1", Dialect::Pcre),
        (r"(a+)xyz(?(1)q|z)", Dialect::Pcre),
        (r"(?<g>a+)xyz\k<g>", Dialect::Pcre),
        (r"(a+)xyz\1q", Dialect::JavaScript),
    ] {
        assert_prefilter_is(
            pat,
            dialect,
            SearchStrategy::ReverseInner { precheck: false },
        );
    }
    assert_prefilter_is(r"[a-y]+xyzq", Dialect::Pcre, SearchStrategy::None);
    assert_prefilter_is(r"[a-y]+xyz(q|r)", Dialect::Pcre, SearchStrategy::None);
    assert_prefilter_is(r"[a-y]+xyz(?=q)", Dialect::Pcre, SearchStrategy::FirstSet);
}

#[test]
fn a_suffix_that_reads_no_capture_state_keeps_its_pre_check() {
    for h in ["aaxyzq", "bxyzq", "aaxyzr", "xyzq", "aaxyz"] {
        let theirs = regex::Regex::new(r"[a-y]+xyzq")
            .expect("test fixture must compile or produce the expected match")
            .is_match(h);
        assert_eq!(PlainSuffix.is_match(h), theirs, "`[a-y]+xyzq` on {h:?}");
        let theirs = regex::Regex::new(r"[a-y]+xyz(q|r)")
            .expect("test fixture must compile or produce the expected match")
            .is_match(h);
        assert_eq!(GroupSuffix.is_match(h), theirs, "`[a-y]+xyz(q|r)` on {h:?}");
    }
    assert!(LookaheadSuffix.is_match("aaxyzq"));
    assert!(!LookaheadSuffix.is_match("aaxyzr"));
}

#[track_caller]
fn suffix_gate_audit_pinned<R: Regex>(
    matcher: &R,
    haystack: &str,
    expected: &[Option<(usize, usize)>],
    miss: &str,
) {
    assert_eq!(matcher.captures_len(), expected.len());
    let (first, last) =
        expected[0].expect("test fixture must compile or produce the expected match");
    let mut locations = matcher.capture_locations();
    for start in 0..=haystack.len() + 1 {
        let want = (start <= first).then_some((first, last));
        assert_eq!(
            matcher
                .find_at(haystack, start)
                .map(|m| (m.start(), m.end())),
            want,
            "find_at({haystack:?}, {start})"
        );
        assert_eq!(matcher.is_match_at(haystack, start), want.is_some());
        let captures = matcher.captures_at(haystack, start);
        assert_eq!(captures.is_some(), want.is_some());
        if let Some(captures) = captures {
            for (group, &span) in expected.iter().enumerate() {
                assert_eq!(
                    captures
                        .get(group)
                        .map(|m| (m.start(), m.end(), m.as_str())),
                    span.map(|(lo, hi)| (lo, hi, &haystack[lo..hi])),
                    "capture {group} at start {start}"
                );
            }
        }
        assert_eq!(
            matcher
                .captures_read_at(&mut locations, haystack, start)
                .map(|m| (m.start(), m.end())),
            want
        );
        if want.is_some() {
            for (group, &span) in expected.iter().enumerate() {
                assert_eq!(locations.get(group), span);
            }
        }
    }
    assert_eq!(matcher.count(haystack), 1);
    assert_eq!(matcher.count_span_bytes(haystack), last - first);
    assert_eq!(
        matcher
            .find_iter(haystack)
            .map(|m| (m.start(), m.end()))
            .collect::<Vec<_>>(),
        [(first, last)]
    );
    for absent in ["", "xyz", miss] {
        assert!(!matcher.is_match(absent), "{absent:?}");
        assert!(matcher.captures(absent).is_none(), "{absent:?}");
        assert_eq!(matcher.count(absent), 0, "{absent:?}");
    }
}

// The single-class prefix and disjoint `xyz` select the positional scanner.
// All suffix state is left to full verification, including capture-independent
// assertions. Every twin has identical captures and an unreachable NUL branch.
macro_rules! suffix_gate_audit_case {
    ($name:ident, $pattern:literal, $twin:literal, $precheck:literal,
     $haystack:literal, $expected:expr, $miss:literal) => {
        #[test]
        fn $name() {
            regex!(Direct, $pattern, dialect = Pcre);
            regex!(Twin, $twin, dialect = Pcre);
            assert_prefilter_is(
                $pattern,
                Dialect::Pcre,
                SearchStrategy::ReverseInner {
                    precheck: $precheck,
                },
            );
            let twin_strategy = RegexBuilder::new("TwinProbe", $twin.to_string())
                .dialect(Dialect::Pcre)
                .dfa(false)
                .codegen_facts()
                .expect("test fixture must compile or produce the expected match")
                .strategy;
            assert!(
                !matches!(twin_strategy, SearchStrategy::ReverseInner { .. }),
                "the twin must not use the reverse-inner prefilter"
            );
            suffix_gate_audit_pinned(&Direct, $haystack, $expected, $miss);
            suffix_gate_audit_pinned(&Twin, $haystack, $expected, $miss);
        }
    };
}

suffix_gate_audit_case!(
    suffix_gate_audit_capture_wrapped_backref,
    r"(a+)xyz(\1)",
    r"(?:(a+)xyz(\1)|\x00\x00\x00\x00)",
    false,
    "!axyza!",
    &[Some((1, 6)), Some((1, 2)), Some((5, 6))],
    "!axyzb!"
);

suffix_gate_audit_case!(
    suffix_gate_audit_atomic_wrapped_backref,
    r"(a+)xyz(?>\1)",
    r"(?:(a+)xyz(?>\1)|\x00\x00\x00\x00)",
    false,
    "!axyza!",
    &[Some((1, 6)), Some((1, 2))],
    "!axyzb!"
);

suffix_gate_audit_case!(
    suffix_gate_audit_loop_wrapped_backref,
    r"(a+)xyz(?:\1){1,2}q",
    r"(?:(a+)xyz(?:\1){1,2}q|\x00\x00\x00\x00)",
    false,
    "!axyzaaq!",
    &[Some((1, 8)), Some((1, 2))],
    "!axyzq!"
);

suffix_gate_audit_case!(
    suffix_gate_audit_positive_assertion_backref,
    r"(a+)xyz(?=\1q)\1q",
    r"(?:(a+)xyz(?=\1q)\1q|\x00\x00\x00\x00)",
    false,
    "!axyzaq!",
    &[Some((1, 7)), Some((1, 2))],
    "!axyza!"
);

suffix_gate_audit_case!(
    suffix_gate_audit_negative_assertion_backref,
    r"(a+)xyz(?!\1q)",
    r"(?:(a+)xyz(?!\1q)|\x00\x00\x00\x00)",
    false,
    "!axyzar!",
    &[Some((1, 5)), Some((1, 2))],
    "!axyzaq!"
);

suffix_gate_audit_case!(
    suffix_gate_audit_expression_conditional_backref,
    r"(a+)xyz(?(?=\1)\1|r)",
    r"(?:(a+)xyz(?(?=\1)\1|r)|\x00\x00\x00\x00)",
    false,
    "!axyza!",
    &[Some((1, 6)), Some((1, 2))],
    "!axyzb!"
);

suffix_gate_audit_case!(
    suffix_gate_audit_late_alternation_backref,
    r"(a+)xyzq(?:r|\1)",
    r"(?:(a+)xyzq(?:r|\1)|\x00\x00\x00\x00)",
    false,
    "!axyzqa!",
    &[Some((1, 7)), Some((1, 2))],
    "!axyzqb!"
);

suffix_gate_audit_case!(
    suffix_gate_audit_optional_backref,
    r"(a+)xyz(?:\1)?q",
    r"(?:(a+)xyz(?:\1)?q|\x00\x00\x00\x00)",
    false,
    "!axyzq!",
    &[Some((1, 6)), Some((1, 2))],
    "!axyza!"
);

suffix_gate_audit_case!(
    suffix_gate_audit_capture_without_dependency,
    r"(a+)xyz(q)(?=!)",
    r"(?:(a+)xyz(q)(?=!)|\x00\x00\x00\x00)",
    false,
    "!axyzq!",
    &[Some((1, 6)), Some((1, 2)), Some((5, 6))],
    "!axyzr!"
);

suffix_gate_audit_case!(
    suffix_gate_audit_loop_without_dependency,
    r"(a+)xyz(?:q|r){1,2}(?=!)",
    r"(?:(a+)xyz(?:q|r){1,2}(?=!)|\x00\x00\x00\x00)",
    false,
    "!axyzqr!",
    &[Some((1, 7)), Some((1, 2))],
    "!axyzb!"
);

suffix_gate_audit_case!(
    suffix_gate_audit_assertion_without_dependency,
    r"(a+)xyz(?=q)",
    r"(?:(a+)xyz(?=q)|\x00\x00\x00\x00)",
    false,
    "!axyzq!",
    &[Some((1, 5)), Some((1, 2))],
    "!axyzr!"
);

suffix_gate_audit_case!(
    suffix_gate_audit_expression_conditional_without_dependency,
    r"(a+)xyz(?(?=q)q|r)",
    r"(?:(a+)xyz(?(?=q)q|r)|\x00\x00\x00\x00)",
    false,
    "!axyzq!",
    &[Some((1, 6)), Some((1, 2))],
    "!axyzb!"
);

#[test]
fn suffix_gate_audit_retries_failed_literal_and_preserves_start() {
    fn check<R: Regex>(matcher: &R) {
        let haystack = "aaxyzbb!aaxyzaa!";
        for start in 0..=haystack.len() + 1 {
            let expected = match start {
                0..=8 => Some(((8, 15, "aaxyzaa"), (8, 10, "aa"))),
                9 => Some(((9, 14, "axyza"), (9, 10, "a"))),
                _ => None,
            };
            assert_eq!(
                matcher.captures_at(haystack, start).map(|c| {
                    let whole = c
                        .get(0)
                        .expect("test fixture must compile or produce the expected match");
                    let group = c
                        .get(1)
                        .expect("test fixture must compile or produce the expected match");
                    (
                        (whole.start(), whole.end(), whole.as_str()),
                        (group.start(), group.end(), group.as_str()),
                    )
                }),
                expected,
                "captures_at start {start}"
            );
            assert_eq!(
                matcher
                    .find_at(haystack, start)
                    .map(|m| (m.start(), m.end())),
                expected.map(|((lo, hi, _), _)| (lo, hi)),
                "find_at start {start}"
            );
        }
    }
    check(&BackrefAfter);
    check(&BackrefAfterTwin);
}

#[test]
fn suffix_gate_audit_javascript_pins_captures_at_every_start() {
    let expected = &[Some((1, 7)), Some((1, 2))];
    suffix_gate_audit_pinned(&JsBackrefMidSuffix, "!axyzaq!", expected, "!axyzq!");
    suffix_gate_audit_pinned(&JsBackrefMidSuffixTwin, "!axyzaq!", expected, "!axyzq!");
}
