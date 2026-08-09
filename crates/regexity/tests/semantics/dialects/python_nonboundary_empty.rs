//! Python 3.12 non-boundaries reject an empty whole haystack, not an empty suffix.
//!
//! Scalar spans were checked with /usr/bin/python3.12 (3.12.15), using
//! re.finditer and re.search(pos) in Unicode and re.ASCII modes. Python 3.14
//! deliberately changed this rule and is not the reference for these fixtures.

#![allow(missing_docs, reason = "generated integration-test matcher types")]

use regexity::{Captures, Match, Regex, regex};

regex!(PythonUnicode, r"(\B)", dialect = Python);
regex!(PythonAscii, r"(?a)(\B)", dialect = Python);
regex!(
    FuzzUnicode,
    r"\B(?<!0)(?<!c)((?<!b))",
    multi_line,
    dialect = Python
);
regex!(
    FuzzAscii,
    r"(?a)\B(?<!0)(?<!c)((?<!b))",
    multi_line,
    dialect = Python
);
regex!(AheadUnicode, r"(?=(\B))", dialect = Python);
regex!(AheadAscii, r"(?a)(?=(\B))", dialect = Python);
regex!(BehindUnicode, r"(?<=\B)()", dialect = Python);
regex!(BehindAscii, r"(?a)(?<=\B)()", dialect = Python);
regex!(NotBoundaryUnicode, r"(?<!\b)(\B)", dialect = Python);
regex!(NotBoundaryAscii, r"(?a)(?<!\b)(\B)", dialect = Python);
regex!(NegativeUnicode, r"(?!\B)()", dialect = Python);
regex!(NegativeAscii, r"(?a)(?!\B)()", dialect = Python);
regex!(AnchoredUnicode, r"^((\B))$", dialect = Python);
regex!(AnchoredAscii, r"(?a)^((\B))$", dialect = Python);
regex!(ConditionalUnicode, r"()(?(1)\B|x)", dialect = Python);
regex!(ConditionalAscii, r"(?a)()(?(1)\B|x)", dialect = Python);
regex!(RustUnicode, r"(\B)");
regex!(RustAscii, r"(?-u:(\B))");
regex!(AsciiCps, r"(?a)(\B)", dialect = Python, force_backend = Cps);
regex!(AsciiNfa, r"(?a)(\B)", dialect = Python, force_backend = Nfa);
regex!(AsciiDfa, r"(?a)(\B)", dialect = Python, force_backend = Dfa);

type Field = (usize, usize, String);
type Fields = Vec<Option<Field>>;

// Bounded local adaptation of g_anchor_invocation.rs's snapshot: collect all
// actual operations before asserting, so the first bad Boolean hides no paths.
#[derive(Debug, PartialEq, Eq)]
struct Single {
    is_match: bool,
    find: Option<Field>,
    captures: Option<Fields>,
    read: Option<(Field, Fields)>,
}

#[derive(Debug, PartialEq, Eq)]
struct Snapshot {
    first: Single,
    at: Vec<(usize, Single)>,
    iter: Vec<Field>,
    captures_iter: Vec<Fields>,
    count: usize,
    count_span_bytes: usize,
    replacements: [String; 3],
    splits: [Vec<String>; 2],
}

fn field(m: Match<'_>) -> Field {
    (m.start(), m.end(), m.as_str().to_owned())
}

fn fields(c: &Captures<'_>) -> Fields {
    (0..c.len()).map(|i| c.get(i).map(field)).collect()
}

fn observe_single<R: Regex>(re: &R, text: &str, start: Option<usize>) -> Single {
    let mut locations = re.capture_locations();
    let (is_match, found, captures, read) = match start {
        None => (
            re.is_match(text),
            re.find(text),
            re.captures(text),
            re.captures_read(&mut locations, text),
        ),
        Some(start) => (
            re.is_match_at(text, start),
            re.find_at(text, start),
            re.captures_at(text, start),
            re.captures_read_at(&mut locations, text, start),
        ),
    };
    Single {
        is_match,
        find: found.map(field),
        captures: captures.as_ref().map(fields),
        read: read.map(|m| {
            (
                field(m),
                (0..locations.len())
                    .map(|i| locations.get(i).map(|(a, b)| (a, b, text[a..b].to_owned())))
                    .collect(),
            )
        }),
    }
}

fn observe<R: Regex>(re: &R, text: &str) -> Snapshot {
    Snapshot {
        first: observe_single(re, text, None),
        at: (0..=text.len())
            .filter(|&i| text.is_char_boundary(i))
            .map(|i| (i, observe_single(re, text, Some(i))))
            .collect(),
        iter: re.find_iter(text).map(field).collect(),
        captures_iter: re.captures_iter(text).map(|c| fields(&c)).collect(),
        count: re.count(text),
        count_span_bytes: re.count_span_bytes(text),
        replacements: [
            re.replace(text, "<${0}|${1}>").into_owned(),
            re.replace_all(text, "<${0}|${1}>").into_owned(),
            re.replacen(text, 2, "<${0}|${1}>").into_owned(),
        ],
        splits: [
            re.split(text).map(str::to_owned).collect(),
            re.splitn(text, 3).map(str::to_owned).collect(),
        ],
    }
}

fn empty_fields(at: usize, groups: usize) -> Fields {
    vec![Some((at, at, String::new())); groups]
}

fn expected_single(at: Option<usize>, groups: usize) -> Single {
    let found = at.map(|i| (i, i, String::new()));
    let captures = at.map(|i| empty_fields(i, groups));
    Single {
        is_match: at.is_some(),
        find: found.clone(),
        read: found.zip(captures.clone()),
        captures,
    }
}

#[track_caller]
fn assert_zero_matches<R: Regex>(re: &R, text: &str, positions: &[usize], groups: usize) {
    let actual = observe(re, text);
    let replace = |limit| {
        let mut output = String::new();
        let mut previous = 0;
        for &at in positions.iter().take(limit) {
            output.push_str(&text[previous..at]);
            output.push_str("<|>");
            previous = at;
        }
        output.push_str(&text[previous..]);
        output
    };
    let split = |limit| {
        let mut pieces = Vec::new();
        let mut previous = 0;
        for &at in positions.iter().take(limit) {
            pieces.push(text[previous..at].to_owned());
            previous = at;
        }
        pieces.push(text[previous..].to_owned());
        pieces
    };
    let expected = Snapshot {
        first: expected_single(positions.first().copied(), groups),
        at: (0..=text.len())
            .filter(|&i| text.is_char_boundary(i))
            .map(|start| {
                (
                    start,
                    expected_single(positions.iter().copied().find(|&at| at >= start), groups),
                )
            })
            .collect(),
        iter: positions
            .iter()
            .map(|&at| (at, at, String::new()))
            .collect(),
        captures_iter: positions
            .iter()
            .map(|&at| empty_fields(at, groups))
            .collect(),
        count: positions.len(),
        count_span_bytes: 0,
        replacements: [replace(1), replace(usize::MAX), replace(2)],
        splits: [split(usize::MAX), split(2)],
    };
    assert_eq!(actual, expected, "{} on {text:?}", re.as_str());
}

#[test]
fn python_unicode_rejects_the_empty_whole_haystack() {
    assert_zero_matches(&PythonUnicode, "", &[], 2);
}

#[test]
fn python_ascii_rejects_the_empty_whole_haystack() {
    assert_zero_matches(&PythonAscii, "", &[], 2);
}

#[test]
fn original_unicode_fuzz_regression() {
    assert_zero_matches(&FuzzUnicode, "", &[], 2);
    assert_zero_matches(&FuzzUnicode, "!!", &[0, 1, 2], 2);
    assert_zero_matches(&FuzzUnicode, "ab", &[1], 2);
    assert_zero_matches(&FuzzUnicode, "bc0", &[], 2);
}

#[test]
fn original_ascii_fuzz_regression() {
    assert_zero_matches(&FuzzAscii, "", &[], 2);
    assert_zero_matches(&FuzzAscii, "!!", &[0, 1, 2], 2);
    assert_zero_matches(&FuzzAscii, "ab", &[1], 2);
    assert_zero_matches(&FuzzAscii, "bc0", &[], 2);
}

#[test]
fn unicode_nonempty_end_offsets_are_not_empty_haystacks() {
    for (text, positions) in [
        ("!", &[0, 1][..]),
        ("!!", &[0, 1, 2]),
        ("a", &[]),
        ("ab", &[1]),
        ("\u{e9}", &[]),
        ("\u{e9}!", &[3]),
        ("!\u{e9}", &[0]),
        ("\u{1f642}", &[0, 4]),
    ] {
        assert_zero_matches(&PythonUnicode, text, positions, 2);
    }
}

#[test]
fn ascii_nonempty_end_offsets_keep_ascii_word_classification() {
    for (text, positions) in [
        ("!", &[0, 1][..]),
        ("!!", &[0, 1, 2]),
        ("a", &[]),
        ("ab", &[1]),
        ("\u{e9}", &[0, 2]),
        ("\u{e9}!", &[0, 2, 3]),
        ("!\u{e9}", &[0, 1, 3]),
        ("\u{1f642}", &[0, 4]),
    ] {
        assert_zero_matches(&PythonAscii, text, positions, 2);
    }
}

#[test]
fn nested_positive_assertions_reject_empty_but_keep_nonempty_context() {
    macro_rules! check {
        ($($re:expr),+ $(,)?) => {$(
            assert_zero_matches(&$re, "", &[], 2);
            assert_zero_matches(&$re, "!!", &[0, 1, 2], 2);
            assert_zero_matches(&$re, "ab", &[1], 2);
        )+};
    }
    check!(
        AheadUnicode,
        AheadAscii,
        BehindUnicode,
        BehindAscii,
        NotBoundaryUnicode,
        NotBoundaryAscii
    );
}

#[test]
fn negative_nonboundary_is_true_on_empty_in_both_python_modes() {
    assert_zero_matches(&NegativeUnicode, "", &[0], 2);
    assert_zero_matches(&NegativeAscii, "", &[0], 2);
    assert_zero_matches(&NegativeUnicode, "!", &[], 2);
    assert_zero_matches(&NegativeAscii, "!", &[], 2);
    assert_zero_matches(&NegativeUnicode, "\u{e9}", &[0, 2], 2);
    assert_zero_matches(&NegativeAscii, "\u{e9}", &[], 2);
}

#[test]
fn anchored_nonboundary_cannot_match_an_empty_python_haystack() {
    for text in ["", "!", "ab", "\u{e9}"] {
        assert_zero_matches(&AnchoredUnicode, text, &[], 3);
        assert_zero_matches(&AnchoredAscii, text, &[], 3);
    }
}

#[test]
fn completed_empty_capture_condition_does_not_bypass_nonboundary() {
    assert_zero_matches(&ConditionalUnicode, "", &[], 2);
    assert_zero_matches(&ConditionalAscii, "", &[], 2);
    assert_zero_matches(&ConditionalUnicode, "!!", &[0, 1, 2], 2);
    assert_zero_matches(&ConditionalAscii, "\u{e9}", &[0, 2], 2);
}

#[test]
fn forced_ascii_cps_keeps_python_empty_and_nonempty_semantics() {
    assert_zero_matches(&AsciiCps, "", &[], 2);
    assert_zero_matches(&AsciiCps, "!!", &[0, 1, 2], 2);
    assert_zero_matches(&AsciiCps, "\u{e9}", &[0, 2], 2);
}

#[test]
fn forced_ascii_nfa_pike_keeps_python_empty_and_nonempty_semantics() {
    assert_zero_matches(&AsciiNfa, "", &[], 2);
    assert_zero_matches(&AsciiNfa, "!!", &[0, 1, 2], 2);
    assert_zero_matches(&AsciiNfa, "\u{e9}", &[0, 2], 2);
}

#[test]
fn forced_ascii_dfa_keeps_python_empty_and_nonempty_semantics() {
    assert_zero_matches(&AsciiDfa, "", &[], 2);
    assert_zero_matches(&AsciiDfa, "!!", &[0, 1, 2], 2);
    assert_zero_matches(&AsciiDfa, "\u{e9}", &[0, 2], 2);
}

#[test]
fn rust_empty_nonboundary_remains_true_against_the_actual_rust_oracle() {
    let reference_unicode = regex::Regex::new(r"(\B)").expect("valid Rust regex");
    let reference_ascii = regex::Regex::new(r"(?-u:(\B))").expect("valid Rust regex");
    for text in ["", "!", "ab", "\u{e9}", "\u{1f642}"] {
        let unicode: Vec<_> = reference_unicode
            .find_iter(text)
            .map(|m| m.start())
            .collect();
        let ascii: Vec<_> = reference_ascii.find_iter(text).map(|m| m.start()).collect();
        assert_zero_matches(&RustUnicode, text, &unicode, 2);
        assert_zero_matches(&RustAscii, text, &ascii, 2);
    }
    assert!(reference_unicode.is_match(""));
    assert!(reference_ascii.is_match(""));
}
