#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::unwrap_used,
    clippy::panic,
    reason = "test code"
)]
//! Runtime tests for the dialect-dependent *semantics*, as opposed to the
//! syntax gating covered by `regexity_macros_impl/tests/syntax/dialects.rs`.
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

// ---- nested vs possessive quantifiers ----------------------------------
//
// `a{2}+` is three tokens two engines read differently. Measured:
//   regex 1.13: `^a{2}+$` matches "aaaa" and "aa" but not "aaa";
//               `^a?+$` matches "aaa".
//   perl -e '"aaaa" =~ /^a{2}+$/'      -> no match
//   python3 -c 're.search(r"^a?+$","aaa")' -> None
// So the same pattern text must give opposite answers under the two dialects,
// and a test that only checked "it compiles" would not see it.

regex!(RustNestedCount, r"^a{2}+$");
regex!(RustNestedOpt, r"^a?+$");
regex!(RustNestedPlus, r"^a++$");
regex!(PcrePossessiveCount, r"^a{2}+$", dialect = Pcre);
regex!(PcrePossessiveOpt, r"^a?+$", dialect = Pcre);
regex!(PythonPossessiveOpt, r"^a?+$", dialect = Python);

#[test]
fn the_rust_dialect_reads_a_second_quantifier_as_a_nested_repeat() {
    assert_eq!(spans(&RustNestedCount, "aaaa"), Some((0, 4)));
    assert_eq!(spans(&RustNestedCount, "aa"), Some((0, 2)));
    // An odd count cannot be built from repeats of exactly two.
    assert_eq!(RustNestedCount.find("aaa"), None);
    assert_eq!(spans(&RustNestedOpt, "aaa"), Some((0, 3)));
    assert_eq!(spans(&RustNestedPlus, "aaa"), Some((0, 3)));
}

#[test]
fn the_possessive_dialects_read_it_as_one_un_backtrackable_repeat() {
    assert_eq!(spans(&PcrePossessiveCount, "aa"), Some((0, 2)));
    assert_eq!(PcrePossessiveCount.find("aaaa"), None);
    assert_eq!(PcrePossessiveCount.find("aaa"), None);
    assert_eq!(spans(&PcrePossessiveOpt, "a"), Some((0, 1)));
    assert_eq!(PcrePossessiveOpt.find("aaa"), None);
    // Python's `re` grew possessive quantifiers in 3.11 and agrees with Perl.
    assert_eq!(spans(&PythonPossessiveOpt, "a"), Some((0, 1)));
    assert_eq!(PythonPossessiveOpt.find("aaa"), None);
}

// ---- Python's atomic groups --------------------------------------------
//
// `python3 -c 're.search(r"(?m)^<!--(?>(?:.|\n)*?-->)\n+", "<!--x-->\n")'`
// matches, so `(?>...)` is Python syntax as of 3.11 and not only the
// third-party `regex` module's.

regex!(
    PythonAtomic,
    r"(?m)^<!--(?>(?:.|\n)*?-->)\n+",
    dialect = Python
);

#[test]
fn python_has_atomic_groups() {
    assert_eq!(spans(&PythonAtomic, "<!--x-->\n"), Some((0, 9)));
}

// ---- braced hexadecimal escapes ----------------------------------------

regex!(RustBracedHex, r"^\x{1F600}$");
regex!(RustBracedUnicode, r"^\u{1F600}$");
regex!(GoBracedHex, r"^[\x{4E00}-\x{9FFF}]$", dialect = Go);
regex!(
    JsBracedUnicode,
    r"^[\u{FDD0}-\u{FDEF}]$",
    dialect = JavaScript
);
regex!(JavaBracedHex, r"^\x{1F600}$", dialect = Java);

#[test]
fn a_braced_escape_names_the_code_point_it_spells() {
    assert_eq!(spans(&RustBracedHex, "\u{1F600}"), Some((0, 4)));
    assert_eq!(spans(&RustBracedUnicode, "\u{1F600}"), Some((0, 4)));
    assert_eq!(spans(&JavaBracedHex, "\u{1F600}"), Some((0, 4)));
    assert!(!RustBracedHex.is_match("x"));
    // An astral range, which the two-digit `\xNN` form cannot express at all.
    assert_eq!(spans(&GoBracedHex, "\u{4E2D}"), Some((0, 3)));
    assert!(!GoBracedHex.is_match("\u{3400}"));
    assert_eq!(spans(&JsBracedUnicode, "\u{FDD0}"), Some((0, 3)));
    assert!(!JsBracedUnicode.is_match("\u{FDF0}"));
}

// ---- lone surrogates in a UTF-16 dialect --------------------------------
//
// These are the .NET patterns that look for malformed UTF-16. `regexity`
// searches a `str`, which cannot hold a lone surrogate, so the surrogate half
// of each class is empty and the alternatives that need one can never fire.
// That is the answer those patterns are asking for, not an approximation of it.

regex!(DotNetSurrogateHigh, r"[\uD800-\uDBFF]", dialect = DotNet);
regex!(DotNetNotSurrogate, r"[^\uD800-\uDBFF]", dialect = DotNet);
regex!(
    DotNetInvalidXml,
    r"(?<![\uD800-\uDBFF])[\uDC00-\uDFFF]|[\uD800-\uDBFF](?![\uDC00-\uDFFF])|[\x00-\x08\x0B\x0C\x0E-\x1F\x7F-\x9F\uFEFF\uFFFE\uFFFF]",
    dialect = DotNet
);
regex!(DotNetSurrogateSpan, r"[\u0041-\uDBFF]", dialect = DotNet);

#[test]
fn a_surrogate_class_matches_nothing_over_scalar_values() {
    for h in ["a", "\u{1F600}", "\u{FFFD}", ""] {
        assert_eq!(DotNetSurrogateHigh.find(h), None, "{h:?}");
    }
    // ...and its complement matches every character there is.
    assert_eq!(spans(&DotNetNotSurrogate, "a"), Some((0, 1)));
    assert_eq!(spans(&DotNetNotSurrogate, "\u{1F600}"), Some((0, 4)));
}

#[test]
fn the_dotnet_invalid_xml_pattern_keeps_its_reachable_alternative() {
    // The two surrogate alternatives are dead, so only the control-character
    // class can match -- which is exactly what the pattern means here.
    assert_eq!(spans(&DotNetInvalidXml, "a\u{0}b"), Some((1, 2)));
    assert_eq!(spans(&DotNetInvalidXml, "a\u{FEFF}b"), Some((1, 4)));
    assert_eq!(DotNetInvalidXml.find("abc"), None);
    assert_eq!(DotNetInvalidXml.find("\u{1F600}"), None);
}

#[test]
fn a_range_reaching_into_the_surrogate_block_keeps_its_scalar_half() {
    // U+0041..U+DBFF is clipped at U+D7FF, so `A` is in and U+E000 is out.
    assert_eq!(spans(&DotNetSurrogateSpan, "A"), Some((0, 1)));
    assert_eq!(spans(&DotNetSurrogateSpan, "\u{D7FF}"), Some((0, 3)));
    assert_eq!(DotNetSurrogateSpan.find("\u{E000}"), None);
    assert_eq!(DotNetSurrogateSpan.find("\u{40}"), None);
}

// ---- JavaScript's empty classes -----------------------------------------
//
// Node: `/[^]/.test("\n")` is true, `/[]/.test("a")` is false.

regex!(JsAnyClass, r"[^]", dialect = JavaScript);
regex!(JsEmptyClass, r"[]", dialect = JavaScript);
regex!(JsEmptyThenLiteral, r"a[]b", dialect = JavaScript);

#[test]
fn javascript_empty_classes_are_nothing_and_everything() {
    for h in ["\n", "a", "\u{1F600}", "\u{2028}"] {
        assert!(JsAnyClass.is_match(h), "[^] should match {h:?}");
    }
    for h in ["a", "\n", "", "\u{1F600}"] {
        assert_eq!(JsEmptyClass.find(h), None, "[] should not match {h:?}");
    }
    assert_eq!(JsEmptyThenLiteral.find("ab"), None);
}

// ---- Go's `\Q...\E` ------------------------------------------------------
//
// RE2 kept Perl's literal quoting; the `regex` crate dropped it. `go doc
// regexp/syntax` lists `\Q...\E` under "Escape sequences".

regex!(GoQuoted, r"^\Q{{\E[a-zA-Z]+\Q}}/\E", dialect = Go);

#[test]
fn go_has_literal_quoting() {
    assert_eq!(spans(&GoQuoted, "{{name}}/"), Some((0, 9)));
    // The quoted braces are literal, not a repetition count.
    assert!(!GoQuoted.is_match("name"));
}

// ---- .NET class subtraction ---------------------------------------------
//
// `[\W_-[·]]` is "a non-word character or `_`, minus U+00B7". The `-[` is a
// subtraction operator, not a range from `_` to `[`.

regex!(DotNetSubtractMiddleDot, r"[\W_-[·]]+", dialect = DotNet);
regex!(DotNetSubtractVowels, r"[a-z-[aeiou]]", dialect = DotNet);

#[test]
fn dotnet_subtraction_removes_the_trailing_class() {
    assert_eq!(spans(&DotNetSubtractMiddleDot, " _-"), Some((0, 3)));
    // U+00B7 is subtracted, so the run stops there.
    assert_eq!(spans(&DotNetSubtractMiddleDot, " ·"), Some((0, 1)));
    assert_eq!(DotNetSubtractMiddleDot.find("·"), None);
    assert_eq!(spans(&DotNetSubtractVowels, "b"), Some((0, 1)));
    assert_eq!(DotNetSubtractVowels.find("aeiou"), None);
}

// ---- the `regex` crate's directed word boundaries ------------------------
//
// Measured against regex 1.13: `\<` first matches " abc" at offset 1 and `\>`
// first matches "abc " at offset 3.

regex!(RustWordStart, r"\<");
regex!(RustWordEnd, r"\>");
regex!(RustWordBounded, r"^\<([0-9]+)\>(.*)$");
regex!(PcreLiteralAngle, r"\<abc\>", dialect = Pcre);

#[test]
fn directed_word_boundaries_are_not_symmetric() {
    assert_eq!(bols(&RustWordStart, " abc "), vec![1]);
    assert_eq!(bols(&RustWordEnd, " abc "), vec![4]);
    // At the very edges of the haystack.
    assert_eq!(bols(&RustWordStart, "abc"), vec![0]);
    assert_eq!(bols(&RustWordEnd, "abc"), vec![3]);
    // Neither fires where there is no word at all.
    assert_eq!(bols(&RustWordStart, "   "), Vec::<usize>::new());
    assert_eq!(bols(&RustWordEnd, "   "), Vec::<usize>::new());
    // The word set is Unicode in the Rust dialect, as `\b`'s is.
    assert_eq!(bols(&RustWordStart, " é "), vec![1]);
    assert_eq!(spans(&RustWordBounded, "42 rest"), Some((0, 7)));
}

#[test]
fn other_dialects_read_the_angle_escapes_as_literals() {
    assert_eq!(spans(&PcreLiteralAngle, "x<abc>y"), Some((1, 6)));
    assert!(!PcreLiteralAngle.is_match("abc"));
}

// ---- `\p{...}` name spaces ----------------------------------------------
//
// `\p{Punct}` is the Unicode `P` category in the `regex` crate and in Perl
// (`perl -CS -e '"\x{2013}" =~ /\p{Punct}/'` matches) but the ASCII set in
// Java, whose javadoc spells it out as `!"#$%&'()*+,-./:;<=>?@[\]^_`{|}~`.

regex!(RustPunct, r"^\p{Punct}$");
regex!(JavaPunct, r"^\p{Punct}$", dialect = Java);
regex!(RustCntrl, r"^\p{Cntrl}$");
regex!(JavaCntrl, r"^\p{Cntrl}$", dialect = Java);
regex!(PcreXDigit, r"^\p{XDigit}$", dialect = Pcre);
regex!(JavaXDigit, r"^\p{XDigit}$", dialect = Java);
regex!(JavaLatin1, r"^\p{L1}$", dialect = Java);

#[test]
fn punct_and_cntrl_differ_between_java_and_the_ucd_reading() {
    // U+2013 EN DASH is `Pd`, so it is punctuation to the UCD and not to Java.
    assert_eq!(spans(&RustPunct, "\u{2013}"), Some((0, 3)));
    assert_eq!(JavaPunct.find("\u{2013}"), None);
    // Both agree on ASCII punctuation.
    assert_eq!(spans(&RustPunct, "!"), Some((0, 1)));
    assert_eq!(spans(&JavaPunct, "!"), Some((0, 1)));
    // `Cc` reaches U+009F; Java's `\p{Cntrl}` stops at U+007F.
    assert_eq!(spans(&RustCntrl, "\u{9F}"), Some((0, 2)));
    assert_eq!(JavaCntrl.find("\u{9F}"), None);
    assert_eq!(spans(&JavaCntrl, "\u{7F}"), Some((0, 1)));
}

#[test]
fn xdigit_is_unicode_in_perl_and_ascii_in_java() {
    // U+FF10 FULLWIDTH DIGIT ZERO is `Hex_Digit`; `perl -CS` matches it.
    assert_eq!(spans(&PcreXDigit, "\u{FF10}"), Some((0, 3)));
    assert_eq!(JavaXDigit.find("\u{FF10}"), None);
    for both in ["0", "a", "F"] {
        assert!(PcreXDigit.is_match(both), "{both}");
        assert!(JavaXDigit.is_match(both), "{both}");
    }
}

#[test]
fn java_latin1_is_the_first_256_code_points() {
    assert_eq!(spans(&JavaLatin1, "\u{FF}"), Some((0, 2)));
    assert_eq!(JavaLatin1.find("\u{100}"), None);
}

regex!(RustUppercaseLetter, r"^\p{Uppercase_Letter}$");
regex!(RustSpaceSeparator, r"^\p{Space_Separator}$");
regex!(
    JsNonspacingMark,
    r"^\p{Nonspacing_Mark}$",
    dialect = JavaScript
);
regex!(RustAscii, r"^\p{ASCII}$");

#[test]
fn ucd_long_aliases_name_the_category_they_alias() {
    assert!(RustUppercaseLetter.is_match("A"));
    assert!(!RustUppercaseLetter.is_match("a"));
    assert!(RustSpaceSeparator.is_match("\u{2003}"));
    // A tab is whitespace but not a space *separator*.
    assert!(!RustSpaceSeparator.is_match("\t"));
    assert!(JsNonspacingMark.is_match("\u{301}"));
    assert!(!JsNonspacingMark.is_match("a"));
    assert!(RustAscii.is_match("\u{7F}"));
    assert!(!RustAscii.is_match("\u{80}"));
}

regex!(RustIsLatin, r"^\p{IsLatin}$");
regex!(RustIsWhiteSpace, r"^\p{IsWhite_Space}$");
regex!(
    JavaInCombiningMarks,
    r"^\p{InCombiningDiacriticalMarks}$",
    dialect = Java
);
regex!(
    JavaInSpacingModifiers,
    r"^\p{InSpacing_Modifier_Letters}$",
    dialect = Java
);

#[test]
fn the_is_prefix_names_a_script_or_property() {
    assert!(RustIsLatin.is_match("a"));
    assert!(!RustIsLatin.is_match("\u{3B1}"));
    assert!(RustIsWhiteSpace.is_match("\u{2003}"));
    assert!(!RustIsWhiteSpace.is_match("a"));
}

#[test]
fn the_java_in_prefix_names_a_block() {
    assert!(JavaInCombiningMarks.is_match("\u{301}"));
    assert!(!JavaInCombiningMarks.is_match("a"));
    assert!(JavaInSpacingModifiers.is_match("\u{2B0}"));
    assert!(!JavaInSpacingModifiers.is_match("\u{301}"));
}

regex!(JavaWhitespaceProp, r"^\p{javaWhitespace}$", dialect = Java);
regex!(JavaDigitProp, r"^\p{javaDigit}$", dialect = Java);
regex!(JavaLowerCaseProp, r"^\p{javaLowerCase}$", dialect = Java);
regex!(
    JavaIdStartProp,
    r"^\p{javaJavaIdentifierStart}$",
    dialect = Java
);
regex!(
    JavaNotIdStartProp,
    r"^\P{javaJavaIdentifierStart}$",
    dialect = Java
);

#[test]
fn the_java_character_predicates_follow_their_javadoc() {
    // `Character.isWhitespace` excludes the three non-breaking space
    // separators, which is what makes it different from `\p{Z}`.
    for yes in ["\u{2003}", " ", "\t", "\n", "\u{1C}", "\u{2028}"] {
        assert!(JavaWhitespaceProp.is_match(yes), "{yes:?}");
    }
    for no in ["\u{A0}", "\u{2007}", "\u{202F}", "a"] {
        assert!(!JavaWhitespaceProp.is_match(no), "{no:?}");
    }
    // isDigit is `Nd`, not `[0-9]`.
    assert!(JavaDigitProp.is_match("\u{660}"));
    assert!(JavaDigitProp.is_match("7"));
    assert!(!JavaDigitProp.is_match("a"));
    // isLowerCase is the Unicode `Lowercase` property.
    assert!(JavaLowerCaseProp.is_match("\u{3B1}"));
    assert!(!JavaLowerCaseProp.is_match("A"));
    // isJavaIdentifierStart is letters, letter-numbers, currency symbols and
    // connector punctuation -- `$` and `_` are famously in.
    for yes in ["a", "$", "_", "\u{3B1}", "\u{16EE}"] {
        assert!(JavaIdStartProp.is_match(yes), "{yes:?}");
    }
    for no in ["1", "-", " "] {
        assert!(!JavaIdStartProp.is_match(no), "{no:?}");
        assert!(JavaNotIdStartProp.is_match(no), "{no:?}");
    }
    assert!(!JavaNotIdStartProp.is_match("a"));
}

// ---- the `a` (ASCII) inline flag ----------------------------------------
//
// `python3 -c 're.match(r"(?a:\w)", "é")'` is None while a bare `\w` matches,
// so the flag narrows the shorthands and nothing else.

regex!(PythonScopedAscii, r"^(?a:\w)\w$", dialect = Python);
regex!(PcreScopedAscii, r"^(?a:\w)$", dialect = Pcre);
regex!(PcreScopedAsciiProp, r"^(?a:\p{L})$", dialect = Pcre);

#[test]
fn the_ascii_flag_narrows_only_the_shorthands_and_only_in_scope() {
    // The first `\w` is ASCII-only, the second is not, so a non-ASCII letter is
    // accepted in the second position and refused in the first.
    assert_eq!(spans(&PythonScopedAscii, "aé"), Some((0, 3)));
    assert_eq!(PythonScopedAscii.find("éa"), None);
    assert!(PcreScopedAscii.is_match("a"));
    assert!(!PcreScopedAscii.is_match("é"));
    // `\p{...}` is untouched by the flag.
    assert!(PcreScopedAsciiProp.is_match("é"));
}
