#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::unwrap_used,
    clippy::panic,
    clippy::unreadable_literal,
    clippy::field_reassign_with_default,
    clippy::too_long_first_doc_paragraph,
    clippy::missing_panics_doc,
    reason = "test/bench/example code"
)]
//! Intentional, by-design semantic differences from the `regex` crate. These are
//! the cases deliberately excluded from the differential parity corpus. Each one
//! is pinned against a *named reference engine* rather than against whatever
//! `regexity` happens to do, so that a change of behaviour here reads as a
//! divergence from the engines the crate models and not merely as a diff.

use regexity::{Regex, regex};

// `$` and `\Z` match at the end of the haystack *or* just before a trailing
// line terminator (.NET semantics). `\z` matches only at the very end.
regex!(EndDollar, r"foo$", dialect = DotNet);
// The same pattern under the default dialect, where `$` is a true end anchor.
regex!(EndDollarRust, r"foo$");
regex!(EndZUpper, r"foo\Z", dialect = DotNet);
regex!(EndZLower, r"foo\z");

// An empty-capable alternation under `+`: the captured span of the final
// (empty) iteration follows backtracking semantics, as Python, PCRE and .NET do.
regex!(EmptyAlt, r"(a|b|)+", dialect = DotNet);

// Unicode case-insensitivity uses simple case *folding*, not case *mapping*, so
// all three sigmas are equivalent.
regex!(CiSigma, r"(?i)Σ");

#[test]
fn dollar_matches_before_trailing_newline() {
    assert_eq!(
        EndDollar.find("foo").map(|m| (m.start(), m.end())),
        Some((0, 3))
    );
    // Unlike the regex crate, `$` matches before the trailing '\n'.
    assert_eq!(
        EndDollar.find("foo\n").map(|m| (m.start(), m.end())),
        Some((0, 3))
    );
    // ...and that really is the dialect talking: the default dialect follows
    // the regex crate and anchors at the true end.
    assert_eq!(
        EndDollarRust.find("foo").map(|m| (m.start(), m.end())),
        Some((0, 3))
    );
    assert_eq!(EndDollarRust.find("foo\n"), None);
    assert!(!EndDollar.is_match("foo\nbar"));
}

#[test]
fn upper_z_matches_before_trailing_newline_lower_z_does_not() {
    assert!(EndZUpper.is_match("foo"));
    assert!(EndZUpper.is_match("foo\n"));

    assert!(EndZLower.is_match("foo"));
    // `\z` is the absolute end, so a trailing newline blocks the match.
    assert!(!EndZLower.is_match("foo\n"));
}

/// The final iteration of an empty-capable quantified group captures the empty
/// span it matched.
///
/// This is what a backtracking engine reports, and it is checked here against
/// the engines that have one rather than against `regexity` itself: Python
/// answers `span(1) == (2, 2)` for `re.match(r"(a|b|)+", "ab")`, and PCRE and
/// .NET agree. JavaScript is the outlier — ECMAScript forbids an iteration that
/// consumes nothing once the minimum is met, so the loop stops one iteration
/// earlier and group 1 stays `"b"` — which is why `Dialect::JavaScript` is not
/// the tiebreaker here.
///
/// The `regex` crate reports the *previous* iteration's span, being an automaton
/// rather than a backtracker; that is the sanctioned parity divergence recorded
/// in `docs/DESIGN.md` under "Differential parity testing", and the reason this
/// case lives in this file instead of the corpus.
#[test]
fn empty_capable_plus_final_capture() {
    // The whole match spans the input; group 1's last iteration is empty and is
    // captured as a zero-width span at the end.
    let c = EmptyAlt
        .captures("ab")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(c.get(0).map(|m| (m.start(), m.end())), Some((0, 2)));
    assert_eq!(c.get(1).map(|m| (m.start(), m.end())), Some((2, 2)));
}

/// Simple case folding puts `Σ`, `σ` and `ς` in one equivalence class, which is
/// what the `regex` crate, PCRE and Python all do. .NET, which folds via
/// `ToLower`, excludes the final sigma; if a `DotNet` dialect is added this case
/// moves back here as a genuine divergence.
#[test]
fn case_folding_includes_final_sigma() {
    assert!(CiSigma.is_match("Σ"));
    assert!(CiSigma.is_match("σ")); // lowercase sigma
    assert!(CiSigma.is_match("ς")); // final sigma folds too
    assert!(!CiSigma.is_match("s"));
}
