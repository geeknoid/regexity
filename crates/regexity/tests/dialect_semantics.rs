#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::unwrap_used,
    clippy::panic,
    reason = "test code"
)]
//! Runtime tests for the dialect-dependent *semantics*, as opposed to the
//! syntax gating covered by `regexity_macros_impl/tests/dialects.rs`.
//!
//! Every expectation here was verified against the live engine — Node 22 for
//! JavaScript, Perl 5.40 for PCRE, Python 3.14 for `re` — rather than derived
//! from documentation, because the documentation is frequently wrong about
//! exactly these corners.

use regexity::{Regex, regex};

/// Each generated matcher is its own zero-sized type, so the shared
/// expectations are written as generic helpers rather than looped over `dyn`.
#[track_caller]
fn spans<R: Regex>(re: &R, haystack: &str) -> Option<(usize, usize)> {
    re.find(haystack).map(|m| (m.start(), m.end()))
}

/// `$` (or `\z`) anchored at the true end: no trailing terminator allowed.
#[track_caller]
fn assert_strict_end<R: Regex>(re: &R) {
    assert_eq!(spans(re, "foo"), Some((0, 3)));
    assert_eq!(re.find("foo\n"), None);
}

/// `$` (or `\Z`) that also matches just before one trailing terminator.
#[track_caller]
fn assert_lenient_end<R: Regex>(re: &R) {
    assert_eq!(spans(re, "foo"), Some((0, 3)));
    assert_eq!(spans(re, "foo\n"), Some((0, 3)));
    // Only a *trailing* terminator, and only one.
    assert_eq!(re.find("foo\nbar"), None);
    assert_eq!(re.find("foo\n\n"), None);
}

// ---- backreference to a still-open group -------------------------------
//
// `(a\1)` can never see a completed group 1. Verified:
//   node  -e '/(a\1)/.exec("a")'   -> ["a", "a"]        (matches empty)
//   perl  -e '"a" =~ /(a\1)/'      -> no match
//   python3 -c 're.compile(r"(a\1)")' -> error: cannot refer to an open group
//
// The Python case is a compile error, so it can only be tested in the macro
// crate; see `python_rejects_a_backreference_to_an_enclosing_group`.

regex!(JsSelfRef, r"(a\1)", dialect = JavaScript);
regex!(JsSelfRefLoop, r"(\1a)+", dialect = JavaScript);
regex!(PcreSelfRef, r"(a\1)", dialect = Pcre);
regex!(PcreSelfRefLoop, r"(\1a)+", dialect = Pcre);
regex!(DotNetSelfRef, r"(a\1)", dialect = DotNet);

#[test]
fn javascript_matches_empty_for_a_backreference_to_an_open_group() {
    assert_eq!(spans(&JsSelfRef, "a"), Some((0, 1)));
    assert_eq!(spans(&JsSelfRefLoop, "aa"), Some((0, 2)));
}

#[test]
fn pcre_and_dotnet_fail_a_backreference_to_an_open_group() {
    assert_eq!(PcreSelfRef.find("a"), None);
    assert_eq!(PcreSelfRefLoop.find("aa"), None);
    assert_eq!(DotNetSelfRef.find("a"), None);
}

// A reference that can never succeed kills only its own branch, not the whole
// alternation. Verified: perl `"a" =~ /(a|\1b)/` matches "a".

regex!(PcreDeadBranchFirst, r"(a|\1b)", dialect = Pcre);
regex!(PcreDeadBranchSecond, r"(\1b|a)", dialect = Pcre);
regex!(PcreNestedDead, r"((\1)|c)", dialect = Pcre);
regex!(JsNestedDead, r"((\1)|c)", dialect = JavaScript);

#[test]
fn a_dead_backreference_branch_does_not_kill_the_alternation() {
    assert_eq!(spans(&PcreDeadBranchFirst, "a"), Some((0, 1)));
    assert_eq!(spans(&PcreDeadBranchSecond, "a"), Some((0, 1)));
    // Perl prefers the live `c` branch; JavaScript takes the first branch,
    // where the open-group reference matches empty.
    assert_eq!(spans(&PcreNestedDead, "c"), Some((0, 1)));
    assert_eq!(spans(&JsNestedDead, "c"), Some((0, 0)));
}

// ---- `$` before a final line terminator --------------------------------
//
// Verified: perl and python3 match /c$/ against "abc\n"; node does not.

regex!(RustDollar, r"foo$");
regex!(JsDollar, r"foo$", dialect = JavaScript);
regex!(PcreDollar, r"foo$", dialect = Pcre);
regex!(PythonDollar, r"foo$", dialect = Python);
regex!(DotNetDollar, r"foo$", dialect = DotNet);

#[test]
fn dollar_ignores_a_trailing_terminator_in_rust_and_javascript() {
    assert_strict_end(&RustDollar);
    assert_strict_end(&JsDollar);
}

#[test]
fn dollar_allows_a_trailing_terminator_in_pcre_python_and_dotnet() {
    assert_lenient_end(&PcreDollar);
    assert_lenient_end(&PythonDollar);
    assert_lenient_end(&DotNetDollar);
}

// `\z` always means the true end. `\Z` does not: Perl matches `/foo\Z/`
// against "foo\n" but Python does not, and the `regex` crate rejects `\Z`
// outright as an unrecognised escape.

regex!(RustEndZ, r"foo\z");
regex!(PcreEndZ, r"foo\z", dialect = Pcre);
regex!(PythonEndZ, r"foo\z", dialect = Python);
regex!(PcreEndCapZ, r"foo\Z", dialect = Pcre);
regex!(DotNetEndCapZ, r"foo\Z", dialect = DotNet);
regex!(PythonEndCapZ, r"foo\Z", dialect = Python);

#[test]
fn lowercase_z_is_the_true_end_in_every_dialect() {
    assert_strict_end(&RustEndZ);
    assert_strict_end(&PcreEndZ);
    assert_strict_end(&PythonEndZ);
}

#[test]
fn capital_z_means_different_things_in_different_dialects() {
    // Perl/PCRE, .NET and Java: the end, or just before a final terminator.
    assert_lenient_end(&PcreEndCapZ);
    assert_lenient_end(&DotNetEndCapZ);
    // Python: `\Z` is what everyone else spells `\z`.
    assert_strict_end(&PythonEndCapZ);
}

// ---- ASCII word classes in the JavaScript dialect ----------------------
//
// A JavaScript `RegExp` without the `u` flag treats `\w`, `\d` and `\s` as
// ASCII. Verified: node -e '/\w/.test("é")' -> false.

regex!(RustWord, r"\w+");
regex!(JsWord, r"\w+", dialect = JavaScript);

#[test]
fn javascript_word_classes_are_ascii_only() {
    assert_eq!(JsWord.find("é"), None);
    assert_eq!(spans(&JsWord, "abé"), Some((0, 2)));
    // The default dialect is Unicode-aware, so it takes the whole thing.
    assert_eq!(spans(&RustWord, "abé"), Some((0, 4)));
}

// `\p{...}` written out in full still means the Unicode property, even in the
// dialect whose shorthands are ASCII. Verified: node -e '/\p{L}/u' works, and
// the ASCII-ness of `\w` is a separate switch from Unicode support.

regex!(JsProperty, r"\p{L}+", dialect = JavaScript);

#[test]
fn javascript_still_understands_explicit_unicode_properties() {
    assert_eq!(spans(&JsProperty, "é"), Some((0, 2)));
}

// ---- ASCII word classes in the Java dialect ----------------------------
//
// `java.util.regex` is ASCII-only for `\w`, `\d`, `\s` and `\b` unless
// `UNICODE_CHARACTER_CLASS` (inline `(?U)`) is set, which `Dialect::Java` does
// not model. Verified by classifying every scalar value with JDK 21:
// `Pattern.compile("\\w")` matches exactly `[0-9A-Za-z_]`, `\d` exactly `[0-9]`
// and `\s` exactly `[\t\n\x0B\f\r ]`. Under `UNICODE_CHARACTER_CLASS` the same
// sweep gives 139612 word characters instead of 63.

regex!(JavaWord, r"\w+", dialect = Java);
regex!(JavaDigit, r"\d+", dialect = Java);

#[test]
fn java_word_classes_are_ascii_only() {
    assert_eq!(JavaWord.find("é"), None);
    assert_eq!(spans(&JavaWord, "abé"), Some((0, 2)));
    // Arabic-Indic digit U+0661: `\p{Nd}`, so Unicode `\d` takes it.
    assert_eq!(JavaDigit.find("\u{0661}"), None);
    assert_eq!(spans(&RustDigit, "\u{0661}"), Some((0, 2)));
}

// ---- .NET word characters ----------------------------------------------
//
// .NET's `\w` is `[\p{L}\p{Mn}\p{Nd}\p{Pc}]`, confirmed by classifying every
// scalar value with `Regex.IsMatch(s, @"^\w$")` on .NET 8. It is narrower than
// UTS#18 (no `Mc`, `Me`, `Nl`, and no join controls) and wider than Python's
// (which has no `Mn` and no `Pc` beyond `_`). `\d` and `\s` agree with UTS#18,
// so only `\w` and `\b` are affected.

regex!(RustDigit, r"\d+");
regex!(DotNetWord, r"^\w$", dialect = DotNet);
regex!(DotNetDigit, r"^\d$", dialect = DotNet);
regex!(RustWordOne, r"^\w$");

#[test]
fn dotnet_word_includes_nonspacing_marks() {
    // U+0301 COMBINING ACUTE ACCENT is `Mn`: in for .NET and UTS#18, out for
    // Python.
    assert!(DotNetWord.is_match("\u{0301}"));
    assert!(RustWordOne.is_match("\u{0301}"));
}

#[test]
fn dotnet_word_excludes_letter_and_other_numbers() {
    // U+2160 ROMAN NUMERAL ONE is `Nl`, U+00BD VULGAR FRACTION ONE HALF is `No`.
    // UTS#18 takes `Nl` via `\p{Alphabetic}`; .NET takes neither.
    assert!(!DotNetWord.is_match("\u{2160}"));
    assert!(RustWordOne.is_match("\u{2160}"));
    assert!(!DotNetWord.is_match("\u{00BD}"));
}

#[test]
fn dotnet_word_excludes_spacing_and_enclosing_marks() {
    // U+0903 DEVANAGARI SIGN VISARGA is `Mc`; U+20DD COMBINING ENCLOSING CIRCLE
    // is `Me`. Both are in `\p{M}` and so in UTS#18's `\w`, but not in .NET's.
    assert!(!DotNetWord.is_match("\u{0903}"));
    assert!(RustWordOne.is_match("\u{0903}"));
    assert!(!DotNetWord.is_match("\u{20DD}"));
}

#[test]
fn dotnet_word_excludes_join_controls() {
    // ZWNJ and ZWJ are in UTS#18's `\w` but match nothing in .NET.
    assert!(!DotNetWord.is_match("\u{200C}"));
    assert!(!DotNetWord.is_match("\u{200D}"));
}

#[test]
fn dotnet_digits_stay_unicode() {
    assert!(DotNetDigit.is_match("\u{0661}"));
}

// `\b` follows whichever `\w` the dialect defines.

regex!(DotNetBoundary, r"a\b", dialect = DotNet);
regex!(RustBoundaryAfterA, r"a\b");

#[test]
fn dotnet_boundary_follows_dotnet_word_set() {
    // A following `Nl` is a non-word character in .NET, so `a` ends a word
    // there but not under UTS#18.
    assert_eq!(spans(&DotNetBoundary, "a\u{2160}"), Some((0, 1)));
    assert_eq!(RustBoundaryAfterA.find("a\u{2160}"), None);
}

// ---- Java's line terminators, member by member -------------------------
//
// `Dialect::Java`'s terminator set is asserted one character at a time rather
// than in bulk, so dropping any single member from the profile fails a test
// that names it. Measured on JDK 21 by running a multiline `^` over `"aXb"`
// for each candidate `X`: `\n`, `\r`, `U+0085`, `U+2028` and `U+2029` all
// start a new line, while the vertical tab and the form feed -- both of which
// `\s` matches -- do not.

regex!(JavaBol, r"(?m)^", dialect = Java);
regex!(JavaEol, r"(?m)$", dialect = Java);
regex!(JavaSpace, r"^\s$", dialect = Java);

/// Every offset a zero-width pattern reports, as byte offsets.
#[track_caller]
fn bols<R: Regex>(re: &R, haystack: &str) -> Vec<usize> {
    re.find_iter(haystack).map(|m| m.start()).collect()
}

#[test]
fn java_line_terminators_are_exactly_the_documented_five() {
    for t in ['\n', '\r', '\u{0085}', '\u{2028}', '\u{2029}'] {
        let h = format!("a{t}b");
        let after = 1 + t.len_utf8();
        assert_eq!(
            bols(&JavaBol, &h),
            vec![0, after],
            "U+{:04X} should start a line in Java",
            t as u32
        );
    }
    // `\s` matches both of these, so a `\s`-derived terminator set would let
    // them through.
    for t in ['\u{000B}', '\u{000C}'] {
        let h = format!("a{t}b");
        assert_eq!(
            bols(&JavaBol, &h),
            vec![0],
            "U+{:04X} should not start a line in Java",
            t as u32
        );
        assert!(JavaSpace.is_match(t.to_string().as_str()));
    }
}

#[test]
fn java_multiline_caret_declines_the_end_of_input() {
    // The `Pattern` javadoc: in multiline mode `^` matches "at the beginning of
    // input and after any line terminator except at the end of input". Every
    // other dialect here reports the trailing position too.
    assert_eq!(bols(&JavaBol, ""), Vec::<usize>::new());
    assert_eq!(bols(&JavaBol, "\n"), vec![0]);
    assert_eq!(bols(&JavaBol, "x\n"), vec![0]);
    assert_eq!(bols(&JavaBol, "x\ny"), vec![0, 2]);
    // `$` is unaffected: it still matches at the end of input.
    assert_eq!(bols(&JavaEol, ""), vec![0]);
    assert_eq!(bols(&JavaEol, "x\n"), vec![1, 2]);
}

#[test]
fn java_pairs_crlf_into_one_terminator() {
    // JDK 21 over `"a\r\nb"` reports `^` at 0 and 3 and `$` at 1 and 4. Offset
    // 2, between the two bytes, is neither -- unlike JavaScript, which reports
    // it as both.
    assert_eq!(bols(&JavaBol, "a\r\nb"), vec![0, 3]);
    assert_eq!(bols(&JavaEol, "a\r\nb"), vec![1, 4]);
    assert_eq!(bols(&JsBol, "a\r\nb"), vec![0, 2, 3]);
    assert_eq!(bols(&JsEol, "a\r\nb"), vec![1, 2, 4]);
    // A lone `\r` and a lone `\n` still each end a line in Java.
    assert_eq!(bols(&JavaBol, "a\n\rb"), vec![0, 2, 3]);
}

regex!(JsBol, r"(?m)^", dialect = JavaScript);
regex!(JsEol, r"(?m)$", dialect = JavaScript);

// ---- Java's `\b` is not derived from Java's `\w` ------------------------
//
// `java.util.regex` starts `\b` from the same ASCII word set as `\w`, then adds
// one rule `\w` does not have: a non-spacing mark counts as a word character
// when the character it sits on -- skipping any further non-spacing marks -- is
// a Unicode letter or digit. The base test is full Unicode even though the
// direct test is ASCII. Measured on JDK 21.

regex!(JavaBoundary, r"\b", dialect = Java);
regex!(JavaWordOne, r"\w", dialect = Java);

#[test]
fn java_boundary_counts_combining_marks_as_word_characters() {
    // `\b` on "e\u{301}" reports 0 and 2 (byte offsets 0 and 3), so the mark is
    // inside the word -- while `\w` matches only the `e`.
    assert_eq!(bols(&JavaBoundary, "e\u{301}"), vec![0, 3]);
    assert_eq!(bols(&JavaWordOne, "e\u{301}"), vec![0]);
    // A mark with no base character is not a word character.
    assert_eq!(bols(&JavaBoundary, "\u{301}"), Vec::<usize>::new());
    assert_eq!(bols(&JavaBoundary, " \u{301} "), Vec::<usize>::new());
    // The base test is Unicode: `é` is not a word character under Java's ASCII
    // `\w`, yet it is a base, so the mark after it *is* a word character.
    assert_eq!(bols(&JavaBoundary, "\u{e9}\u{301}"), vec![2, 4]);
    assert_eq!(bols(&JavaBoundary, "\u{4e2d}\u{301}"), vec![3, 5]);
    // Marks chain.
    assert_eq!(bols(&JavaBoundary, "a\u{301}\u{301}b"), vec![0, 6]);
    // Only `Mn` counts: U+0903 is `Mc` and U+20E0 is `Me`.
    assert_eq!(bols(&JavaBoundary, "a\u{903}"), vec![0, 1]);
    assert_eq!(bols(&JavaBoundary, "a\u{20e0}"), vec![0, 1]);
}

// ---- Java's `&&` class intersection ------------------------------------
//
// Java is the only dialect here that spells set intersection inside a class.
// `[a-z&&[^bc]]` is "a lowercase letter that is not `b` or `c`", confirmed on
// JDK 21.

regex!(JavaIntersect, r"[a-z&&[^bc]]", dialect = Java);
regex!(JavaIntersectRanges, r"[a-m&&[k-z]]", dialect = Java);

#[test]
fn java_class_intersection_narrows_the_set() {
    assert!(!JavaIntersect.is_match("b"));
    assert!(!JavaIntersect.is_match("c"));
    assert!(JavaIntersect.is_match("d"));
    assert!(!JavaIntersect.is_match("A"));
    assert_eq!(spans(&JavaIntersectRanges, "k"), Some((0, 1)));
    assert!(!JavaIntersectRanges.is_match("j"));
    assert!(!JavaIntersectRanges.is_match("n"));
}
