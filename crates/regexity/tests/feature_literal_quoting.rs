#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::unwrap_used,
    clippy::panic,
    reason = "test code"
)]
//! Runtime behaviour of `\Q…\E` literal quoting, which PCRE and Java have.
//!
//! Every expectation here was checked against real PCRE2 — `grep -P` — rather
//! than against documentation, because the interesting cases are exactly the
//! ones documentation is vaguest about: what a quantifier after `\E` binds to,
//! what an unterminated `\Q` means, and whether `x` mode reaches inside a span.
//!
//! Perl is *not* the reference, and the difference is worth knowing. Perl's
//! `\Q` is `quotemeta` applied while the pattern string is interpolated, not a
//! regex construct; `qr/\Qa b # c\E/x` compiles to `a\ b\ \#\ c\\E`, quoting the
//! terminator away rather than honouring it. PCRE2's `\Q` is handled by the
//! pattern compiler, and that is the one the `Pcre` dialect names.

use regexity::{Regex, regex};

// The whole point: a metacharacter inside the span is a literal.
regex!(Dotted, r"\Qa.b\E", dialect = Pcre);
// And so is a backslash. `\.` inside the span is two literal characters, not an
// escape, so this matches `a\.b` and not `a.b`.
regex!(Backslashed, r"\Qa\.b\E", dialect = Pcre);
// A `(` inside the span opens no group. If the pre-scan disagreed with the
// parser about that, this would not build at all.
regex!(Parenthesised, r"\Q(x)\E", dialect = Pcre);
// Quoting stops at `\E`; the `+` after it is a real quantifier.
regex!(QuotedThenLive, r"\Qa.\E.+", dialect = Pcre);
// A quantifier immediately after `\E` binds to the last quoted character alone.
regex!(TrailingPlus, r"\Qab\E+", dialect = Pcre);
// An unterminated span runs to the end of the pattern.
regex!(Unterminated, r"x\Qa.b", dialect = Pcre);
// A `\E` closing nothing is ignored.
regex!(StrayEnd, r"a\Eb", dialect = Pcre);
// Java has it too, on the same terms.
regex!(JavaDotted, r"\Qa.b\E", dialect = Java);

// In `x` mode whitespace and `#` are insignificant — except inside the span,
// where quoting means quoting.
regex!(
    ExtendedOutside,
    r"a b # this is a comment
      c",
    dialect = Pcre,
    ignore_whitespace
);
regex!(
    ExtendedInside,
    r"\Qa b # c\E",
    dialect = Pcre,
    ignore_whitespace
);
// ...and resumes immediately after it: `grep -cP '(?x)\Qa b\E#z'` counts the
// line `a b`, so the `#z` is a comment even though the span ended a byte earlier.
regex!(
    ExtendedResumes,
    r"\Qa b\E#z",
    dialect = Pcre,
    ignore_whitespace
);

// Quoting composes with the other flags rather than bypassing them: `(?i)`
// still folds the quoted characters.
regex!(FoldedQuote, r"\Qa.B\E", dialect = Pcre, case_insensitive);

#[track_caller]
fn spans<R: Regex>(re: &R, haystack: &str) -> Option<(usize, usize)> {
    re.find(haystack).map(|m| (m.start(), m.end()))
}

#[test]
fn a_metacharacter_inside_the_span_is_literal() {
    assert_eq!(spans(&Dotted, "a.b"), Some((0, 3)));
    assert_eq!(Dotted.find("axb"), None, "`.` must not match any character");
    assert_eq!(spans(&JavaDotted, "a.b"), Some((0, 3)));
    assert_eq!(JavaDotted.find("axb"), None);
}

#[test]
fn a_backslash_inside_the_span_is_literal_too() {
    assert_eq!(spans(&Backslashed, r"a\.b"), Some((0, 4)));
    assert_eq!(
        Backslashed.find("a.b"),
        None,
        "`\\.` inside the span is two characters, not an escape"
    );
}

#[test]
fn a_paren_inside_the_span_opens_no_group() {
    assert_eq!(spans(&Parenthesised, "(x)"), Some((0, 3)));
    assert_eq!(
        Parenthesised.captures_len(),
        1,
        "no capture group was opened"
    );
}

#[test]
fn quoting_stops_at_the_end_marker() {
    assert_eq!(spans(&QuotedThenLive, "a.xy"), Some((0, 4)));
    assert_eq!(
        QuotedThenLive.find("a?xy"),
        None,
        "the quoted `.` stayed literal"
    );
}

#[test]
fn a_quantifier_after_the_end_marker_binds_to_the_last_quoted_character() {
    assert_eq!(spans(&TrailingPlus, "abbb"), Some((0, 4)));
    assert_eq!(
        spans(&TrailingPlus, "ababab"),
        Some((0, 2)),
        "`\\Qab\\E+` is `a` then `b+`, not `(?:ab)+`"
    );
}

#[test]
fn an_unterminated_span_runs_to_the_end_of_the_pattern() {
    assert_eq!(spans(&Unterminated, "xa.b"), Some((0, 4)));
    assert_eq!(Unterminated.find("xayb"), None);
}

#[test]
fn a_stray_end_marker_is_ignored() {
    assert_eq!(spans(&StrayEnd, "ab"), Some((0, 2)));
}

#[test]
fn extended_mode_stops_at_the_span() {
    // Outside: whitespace dropped, `#` starts a comment.
    assert_eq!(spans(&ExtendedOutside, "abc"), Some((0, 3)));
    // Inside: every character counts, including the space and the `#`.
    assert_eq!(spans(&ExtendedInside, "a b # c"), Some((0, 7)));
    assert_eq!(
        ExtendedInside.find("ac"),
        None,
        "x mode must not eat the quoted whitespace"
    );
    // And resumes: the `#z` after `\E` is a comment, so this is just `a b`.
    assert_eq!(spans(&ExtendedResumes, "a b"), Some((0, 3)));
}

#[test]
fn quoting_does_not_bypass_case_folding() {
    assert_eq!(spans(&FoldedQuote, "A.b"), Some((0, 3)));
    assert_eq!(FoldedQuote.find("AxB"), None);
}
