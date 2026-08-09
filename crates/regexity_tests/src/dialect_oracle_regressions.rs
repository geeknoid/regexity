//! Dialect divergences found by the Node and Python differential oracles.
//!
//! Every one of these compiled before and silently produced a different answer
//! from the engine the dialect claims to model, which is why each is pinned
//! here with the live-verified expectation rather than left to the sweep.

use regexity::regex;

/// JavaScript ends a line at `\r`, `\u{2028}` and `\u{2029}` as well as at
/// `\n`; `regex`, PCRE and Python end one only at `\n`.
///
/// Verified: `"a\u{2028}b".match(/./g)` is `["a", "b"]` in Node, while
/// `python3 -c "import re; re.findall('.', 'a\u2028b')"` keeps the
/// separator.
mod dot_line_terminators {
    use super::regex;

    regex!(JsDot, r".", dialect = JavaScript);
    regex!(PyDot, r".", dialect = Python);
    regex!(RustDot, r".");

    #[test]
    fn javascript_dot_excludes_the_whole_terminator_set() {
        use regexity::Regex as _;

        for c in ["\n", "\r", "\u{2028}", "\u{2029}"] {
            assert!(!JsDot.is_match(c), "{c:?}");
        }
        // U+0085 is a Java terminator but not a JavaScript one.
        assert!(JsDot.is_match("\u{85}"));
        assert!(JsDot.is_match("a"));
    }

    #[test]
    fn other_dialects_exclude_only_the_newline() {
        use regexity::Regex as _;

        for c in ["\r", "\u{2028}", "\u{2029}", "\u{85}"] {
            assert!(PyDot.is_match(c), "python {c:?}");
            assert!(RustDot.is_match(c), "rust {c:?}");
        }
        assert!(!PyDot.is_match("\n"));
        assert!(!RustDot.is_match("\n"));
    }
}

/// The same terminator set governs multi-line `^` and `$`.
///
/// Verified: `[..."a\u{2028}b".matchAll(/^/gm)].map(m => m.index)` is
/// `[0, 2]` in Node, i.e. the separator starts a new line.
mod multiline_anchors {
    use super::regex;

    regex!(JsBol, r"(?m)^.", dialect = JavaScript);
    regex!(RustBol, r"(?m)^.");

    #[test]
    fn javascript_starts_a_line_after_a_paragraph_separator() {
        use regexity::Regex as _;

        let h = "a\u{2028}b";
        let starts: Vec<_> = JsBol.find_iter(h).map(|m| m.start()).collect();
        // 'a' is one byte and the separator three, so the second line
        // starts at byte 4.
        assert_eq!(starts, vec![0, 4]);
        assert_eq!(
            RustBol.find_iter(h).map(|m| m.start()).collect::<Vec<_>>(),
            vec![0]
        );
    }
}

/// POSIX bracket classes exist in Rust, RE2 and PCRE only. A dialect
/// without them reads `[[:alpha:]]` as an ordinary set, so accepting the
/// syntax there would silently match something else.
///
/// The rejection itself is a compile error, pinned by the `parse_errors`
/// snapshots; here we only confirm the capable dialects still work.
mod posix_classes {
    use super::regex;

    regex!(RustPosix, r"[[:alpha:]]+");
    regex!(PcrePosix, r"[[:alpha:]]+", dialect = Pcre);

    #[test]
    fn capable_dialects_still_accept_them() {
        use regexity::Regex as _;

        assert!(RustPosix.is_match("abc"));
        assert!(PcrePosix.is_match("abc"));
        assert!(!RustPosix.is_match("123"));
    }
}

/// A backreference to a group that exists but did not participate matches
/// the empty string in JavaScript and fails everywhere else.
///
/// Verified: `/^(?:(a)|b)\1c$/.test("bc")` is `true` in Node, while the
/// same pattern fails under `python3` and `grep -P`.
mod unset_backreference {
    use super::regex;

    regex!(JsUnset, r"^(?:(a)|b)\1c$", dialect = JavaScript);
    regex!(PyUnset, r"^(?:(a)|b)\1c$", dialect = Python);
    regex!(PcreUnset, r"^(?:(a)|b)\1c$", dialect = Pcre);

    #[test]
    fn only_javascript_treats_it_as_empty() {
        use regexity::Regex as _;

        assert!(JsUnset.is_match("bc"));
        assert!(!PyUnset.is_match("bc"));
        assert!(!PcreUnset.is_match("bc"));
        // A participating group still has to match its text everywhere.
        assert!(JsUnset.is_match("aac"));
        assert!(PyUnset.is_match("aac"));
    }
}

/// Python's `\w` is `str.isalnum() or c == '_'`, which is neither the
/// UTS#18 set nor ASCII: it excludes combining marks and includes `No`.
///
/// Verified: `re.match(r"\w", "\u0301")` is `None` while
/// `re.match(r"\w", "\u00bd")` matches; the Rust `regex` crate is the
/// other way round on both.
mod python_word_characters {
    use super::regex;

    regex!(PyWord, r"^\w$", dialect = Python);
    regex!(RustWord, r"^\w$");
    regex!(PySpace, r"^\s$", dialect = Python);
    regex!(RustSpace, r"^\s$");
    regex!(PyBoundary, r"\B", dialect = Python);
    regex!(RustBoundary, r"\B");

    #[test]
    fn marks_are_word_characters_only_outside_python() {
        use regexity::Regex as _;

        assert!(!PyWord.is_match("\u{0301}"));
        assert!(RustWord.is_match("\u{0301}"));
    }

    #[test]
    fn other_numbers_are_word_characters_only_in_python() {
        use regexity::Regex as _;

        assert!(PyWord.is_match("\u{00BD}")); // ½
        assert!(!RustWord.is_match("\u{00BD}"));
    }

    #[test]
    fn information_separators_are_whitespace_only_in_python() {
        use regexity::Regex as _;

        for c in ["\u{1C}", "\u{1D}", "\u{1E}", "\u{1F}"] {
            assert!(PySpace.is_match(c), "{c:?}");
            assert!(!RustSpace.is_match(c), "{c:?}");
        }
        for c in [" ", "\t", "\u{85}", "\u{3000}"] {
            assert!(PySpace.is_match(c) && RustSpace.is_match(c), "{c:?}");
        }
    }

    #[test]
    fn word_boundaries_follow_the_same_set() {
        use regexity::Regex as _;

        // "e" + combining acute. Python sees a boundary between them
        // (letter then non-word) and none at the end; the `regex` crate
        // counts the mark as a word character and sees the reverse.
        let h = "e\u{0301}";
        let py: Vec<_> = PyBoundary.find_iter(h).map(|m| m.start()).collect();
        let rust: Vec<_> = RustBoundary.find_iter(h).map(|m| m.start()).collect();
        assert_eq!(py, vec![3]);
        assert_eq!(rust, vec![1]);
    }
}
