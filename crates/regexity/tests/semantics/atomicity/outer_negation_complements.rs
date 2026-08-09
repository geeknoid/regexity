#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::unwrap_used,
    clippy::panic,
    reason = "test code"
)]
//! Outer class negation must not turn overlapping loop/follower sets into an
//! atomicity proof. Expected captures require the greedy loop to give back.

use regexity::{Regex, regex};

regex!(Reported, r"[^\d]+\D\z");
regex!(PositivePositive, r"\A(\d+)(\D)\z");
regex!(PositiveNegative, r"\A(\d+)([^\D])\z");
regex!(NegativePositive, r"\A([^\d]+)(\D)\z");
regex!(NegativeNegative, r"\A([^\d]+)([^\D])\z");
regex!(AsciiOverlap, r"(?-u:\A([^\d]+)(\D)\z)");
regex!(CategoryOverlap, r"\A([^\p{Lu}]+)(\P{Lu})\z");
regex!(FoldedOverlap, r"(?i:\A([^\p{Lu}]+)(\P{Lu})\z)");
regex!(PythonWordOverlap, r"\A([^\W]+)(\w)\Z", dialect = Python);
regex!(PythonSpaceOverlap, r"\A([^\S]+)(\s)\Z", dialect = Python);
regex!(DotNetWordOverlap, r"\A([^\W]+)(\w)\z", dialect = DotNet);

#[track_caller]
fn assert_match<R: Regex>(re: &R, text: &str, groups: Option<(&str, &str)>) {
    let expected = groups.map(|_| (0, text.len()));
    assert_eq!(re.is_match(text), expected.is_some(), "{text:?}");
    assert_eq!(
        re.find(text).map(|m| (m.start(), m.end())),
        expected,
        "{text:?}",
    );
    assert_eq!(re.count(text), usize::from(expected.is_some()), "{text:?}");
    assert_eq!(
        re.find_iter(text)
            .map(|m| (m.start(), m.end()))
            .collect::<Vec<_>>(),
        expected.into_iter().collect::<Vec<_>>(),
        "{text:?}",
    );
    let captures = re.captures(text);
    assert_eq!(captures.is_some(), groups.is_some(), "{text:?}");
    if let Some((first, last)) = groups {
        let captures = captures.expect("test fixture must compile or produce the expected match");
        assert_eq!(
            captures
                .get(0)
                .expect("test fixture must compile or produce the expected match")
                .as_str(),
            text
        );
        assert_eq!(
            captures
                .get(1)
                .expect("test fixture must compile or produce the expected match")
                .as_str(),
            first
        );
        assert_eq!(
            captures
                .get(2)
                .expect("test fixture must compile or produce the expected match")
                .as_str(),
            last
        );
    }
}

#[test]
fn outer_negation_reported_fullmatch_requires_giveback() {
    for text in ["aa", "aaa", "\u{00e9}\u{00e9}", "\0\0", "\n\n"] {
        assert!(Reported.is_match(text), "{text:?}");
        assert_eq!(
            Reported.find(text).map(|m| (m.start(), m.end())),
            Some((0, text.len())),
        );
        assert_eq!(Reported.count(text), 1);
    }
    for text in ["", "a", "a1", "11"] {
        assert!(!Reported.is_match(text), "{text:?}");
    }
}

#[test]
fn outer_negation_digit_quadrants_preserve_spans_and_captures() {
    assert_match(&PositivePositive, "12a", Some(("12", "a")));
    assert_match(&PositiveNegative, "123", Some(("12", "3")));
    assert_match(&NegativePositive, "abc", Some(("ab", "c")));
    assert_match(&NegativeNegative, "ab3", Some(("ab", "3")));
    assert_match(
        &NegativePositive,
        "\u{00e9}\u{00e9}",
        Some(("\u{00e9}", "\u{00e9}")),
    );
    for text in ["", "a", "1"] {
        assert_match(&PositivePositive, text, None);
        assert_match(&PositiveNegative, text, None);
        assert_match(&NegativePositive, text, None);
        assert_match(&NegativeNegative, text, None);
    }
    assert_match(&PositivePositive, "123", None);
    assert_match(&PositiveNegative, "12a", None);
    assert_match(&NegativePositive, "ab3", None);
    assert_match(&NegativeNegative, "abc", None);
}

#[test]
fn outer_negation_ascii_digits_do_not_absorb_unicode_digit_semantics() {
    assert_match(&AsciiOverlap, "aa", Some(("a", "a")));
    assert_match(
        &AsciiOverlap,
        "\u{0665}\u{0665}",
        Some(("\u{0665}", "\u{0665}")),
    );
    assert_match(&NegativePositive, "\u{0665}\u{0665}", None);
    assert_match(&AsciiOverlap, "a5", None);
}

#[test]
fn outer_negation_category_and_folded_closure_keep_giveback() {
    assert_match(&CategoryOverlap, "aa", Some(("a", "a")));
    assert_match(&CategoryOverlap, "AA", None);
    assert_match(&FoldedOverlap, "11", Some(("1", "1")));
    assert_match(&FoldedOverlap, "aa", None);
    assert_match(&FoldedOverlap, "AA", None);
    assert_match(&FoldedOverlap, "\u{212a}\u{212a}", None);
}

#[test]
fn outer_negation_dialect_word_and_space_predicates_keep_giveback() {
    // Python includes numeric letters, whereas .NET includes combining marks.
    assert_match(
        &PythonWordOverlap,
        "\u{00b2}\u{00b2}",
        Some(("\u{00b2}", "\u{00b2}")),
    );
    assert_match(&PythonWordOverlap, "\u{0301}\u{0301}", None);
    assert_match(
        &DotNetWordOverlap,
        "\u{0301}\u{0301}",
        Some(("\u{0301}", "\u{0301}")),
    );
    assert_match(&DotNetWordOverlap, "\u{00b2}\u{00b2}", None);
    assert_match(
        &PythonSpaceOverlap,
        "\u{001c}\u{001c}",
        Some(("\u{001c}", "\u{001c}")),
    );
    assert_match(&PythonSpaceOverlap, "aa", None);
}
