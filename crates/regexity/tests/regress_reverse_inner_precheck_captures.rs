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
//! The twin is an independent check — it drives the same backtracking core without
//! the prefilter — so agreement is meaningful, and a mistake in a pinned
//! expectation alone cannot make the test pass.

use regexity::{Regex, regex};

include!("support/strategy.rs");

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
    let c = BackrefAfter.captures("aaxyzaa").unwrap();
    assert_eq!(c.get(0).unwrap().as_str(), "aaxyzaa");
    assert_eq!(c.get(1).unwrap().as_str(), "aa");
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
    let c = NamedBackrefAfter.captures("aaxyzaa").unwrap();
    assert_eq!(c.get(0).unwrap().as_str(), "aaxyzaa");
    assert_eq!(c.name("g").unwrap().as_str(), "aa");
    assert!(!NamedBackrefAfter.is_match("aaxyzbb"));
}

// Dropping the pre-check must cost only the patterns that need it dropped. These
// suffixes read no capture state, so the pre-check stays and these must keep
// matching exactly as before. That they still *have* it is asserted in
// `only_the_suffixes_that_read_capture_state_lose_the_pre_check`; a match result
// cannot tell, since the pre-check only prunes candidates.
regex!(PlainSuffix, r"[a-y]+xyzq", dialect = Pcre);
regex!(GroupSuffix, r"[a-y]+xyz(q|r)", dialect = Pcre);
regex!(LookaheadSuffix, r"[a-y]+xyz(?=q)", dialect = Pcre);

/// Whether the pre-check survives is the entire subject of this file, and it is
/// invisible to every assertion in it. Dropping the pre-check costs a candidate
/// filter, never an answer, so a fix that dropped it from *every* pattern would
/// pass the whole file -- including the controls below, which were written to
/// catch exactly that and, until this test, could not.
///
/// Note that all eight still choose the reverse inner-literal strategy. The gate
/// is on the pre-check alone, not on the prefilter, so a test that only asked
/// "is this still `ReverseInner`?" would also have missed it.
#[test]
fn only_the_suffixes_that_read_capture_state_lose_the_pre_check() {
    for (pat, dialect) in [
        (r"(a+)xyz\1", Dialect::Pcre),
        (r"(a+)xyz(?(1)q|z)", Dialect::Pcre),
        (r"(?<g>a+)xyz\k<g>", Dialect::Pcre),
        (r"(a+)xyz\1q", Dialect::JavaScript),
    ] {
        assert_compiles_to(
            pat,
            dialect,
            SearchStrategy::ReverseInner { precheck: false },
        );
    }
    for pat in [r"[a-y]+xyzq", r"[a-y]+xyz(q|r)", r"[a-y]+xyz(?=q)"] {
        assert_compiles_to(
            pat,
            Dialect::Pcre,
            SearchStrategy::ReverseInner { precheck: true },
        );
    }
}

#[test]
fn a_suffix_that_reads_no_capture_state_keeps_its_pre_check() {
    for h in ["aaxyzq", "bxyzq", "aaxyzr", "xyzq", "aaxyz"] {
        let theirs = regex::Regex::new(r"[a-y]+xyzq").unwrap().is_match(h);
        assert_eq!(PlainSuffix.is_match(h), theirs, "`[a-y]+xyzq` on {h:?}");
        let theirs = regex::Regex::new(r"[a-y]+xyz(q|r)").unwrap().is_match(h);
        assert_eq!(GroupSuffix.is_match(h), theirs, "`[a-y]+xyz(q|r)` on {h:?}");
    }
    assert!(LookaheadSuffix.is_match("aaxyzq"));
    assert!(!LookaheadSuffix.is_match("aaxyzr"));
}
