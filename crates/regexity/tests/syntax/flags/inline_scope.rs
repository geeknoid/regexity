#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::unwrap_used,
    clippy::panic,
    reason = "test/bench/example code"
)]
//! A bare inline flag such as `(?i)` used to escape the group it was written in.
//!
//! `parse_options_group` saved and restored `self.options` for the `(?i:…)` form
//! and not for the bare `(?i)` form, and nothing further up restored it either —
//! not the capture path, not the lookarounds, not the atomic group. The change
//! therefore outlived the `)` that closed the group the flag appeared in, and
//! applied to the rest of the pattern.
//!
//! The behaviour was internally inconsistent, which is what settles it as a bug
//! rather than a choice: `(?:…)` falls through to the same options path and so
//! already scoped correctly, while `(…)`, `(?>…)` and the lookarounds did not.
//! Every dialect the crate models scopes the flag, and so does the `regex` crate,
//! which is the differential oracle for the shapes it can express.
//!
//! The scope boundary is the group, not the alternation: PCRE and the `regex`
//! crate both carry the change into later branches of the same group, so
//! `(a(?i)b|c)` matches `"C"`.

use regexity::{Regex, regex};

regex!(Capture, r"((?i)a)b", dialect = Pcre);
regex!(NonCapture, r"(?:(?i)a)b", dialect = Pcre);
regex!(Atomic, r"(?>(?i)a)b", dialect = Pcre);
// The assertions use an uppercase `A` inside, so that the flag being in force
// *within* the group is what makes the lowercase haystack match at all.
regex!(Lookahead, r"(?=(?i)A)ab", dialect = Pcre);
regex!(Lookbehind, r"a(?<=(?i)A)b", dialect = Pcre);
regex!(Nested, r"((?i)((?s).))b", dialect = Pcre);

// The scope reaches to the group's close, not to the next `|`.
regex!(AcrossBranches, r"(a(?i)b|c)", dialect = Pcre);
// Written outside any group it applies to the rest of the pattern.
regex!(TopLevel, r"a(?i)b", dialect = Pcre);
// The explicitly scoped form, which always behaved this way.
regex!(ScopedForm, r"(?i:a)b", dialect = Pcre);
// `x` is the flag whose leak is worst, because it changes how the rest of the
// pattern is *read*. Scoped, the `#` after the group is a literal.
regex!(Extended, r"((?x)a)#b", dialect = Pcre);

/// The defect, across every group kind that parses a body.
#[test]
fn a_bare_inline_flag_ends_at_the_enclosing_groups_close() {
    assert!(!Capture.is_match("aB"));
    assert!(!NonCapture.is_match("aB"));
    assert!(!Atomic.is_match("aB"));
    assert!(!Lookahead.is_match("aB"));
    assert!(!Lookbehind.is_match("aB"));

    // Not vacuous: inside the group the flag is in force, so the assertion still
    // matches a differently cased character there.
    assert!(Capture.is_match("Ab"));
    assert!(NonCapture.is_match("Ab"));
    assert!(Atomic.is_match("Ab"));
    assert!(Lookahead.is_match("ab"));
    assert!(Lookbehind.is_match("ab"));
}

/// Restoring at each group close has to restore the *enclosing* group's options,
/// not the pattern's, or a flag set two levels out would be lost at the inner
/// close.
#[test]
fn nesting_restores_one_level_at_a_time() {
    // `(?s)` is scoped to the inner group; `(?i)` is still in force for the `.`
    // and stops at the outer close, so the trailing `b` is case-sensitive.
    assert!(Nested.is_match("A\nb"));
    assert!(!Nested.is_match("A\nB"));
}

/// The boundary is the group's `)`, not the `|`. Both PCRE and the `regex` crate
/// carry the change into the later branches of the same group.
#[test]
fn the_scope_crosses_alternation_within_the_group() {
    assert!(AcrossBranches.is_match("C"));
    assert!(AcrossBranches.is_match("aB"));
    // But it never reached outside, so a bare `c` before the group is unaffected.
    assert!(!AcrossBranches.is_match("z"));
}

/// The controls: the forms that were already correct must stay correct.
#[test]
fn top_level_and_explicitly_scoped_forms_are_unchanged() {
    // No enclosing group, so `(?i)` runs to the end of the pattern.
    assert!(TopLevel.is_match("aB"));
    assert!(!TopLevel.is_match("Ab"));
    // `(?i:…)` scopes to its own body, as it always did.
    assert!(ScopedForm.is_match("Ab"));
    assert!(!ScopedForm.is_match("aB"));
}

/// `x` changes how the pattern text itself is read, so its scope also has to
/// agree with the capture pre-scan — a divergence there shifts capture numbers.
#[test]
fn extended_mode_stops_at_the_group_close() {
    // Scoped, the `#` after the group is a literal to be matched.
    assert!(Extended.is_match("a#b"));
    assert!(!Extended.is_match("ab"));
}
