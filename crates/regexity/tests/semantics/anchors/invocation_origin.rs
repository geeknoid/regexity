//! Invocation-relative anchors, independently checked with PCRE2 and .NET.

#![allow(missing_docs, reason = "generated test matcher types")]

use regexity::{Captures, Match, Regex, regex};

regex!(Contiguous, r"\G([a-z])", dialect = Pcre);
regex!(Ahead, r"(?=(\G[a-z]))([a-z])", dialect = Pcre);
regex!(Behind, r"(?<=\G)([a-z])", dialect = Pcre);
regex!(Negative, r"(?!(?:\Gx))([a-z])", dialect = Pcre);
regex!(Retry, r"(?:(a)\G|(b))", dialect = Pcre);
regex!(OptionalPrefix, r"a?\G(b)", dialect = Pcre);
regex!(ResetStart, r"\G(a)\K(b)", dialect = Pcre);
regex!(Unicode, r"\G(.)", dialect = Pcre);
regex!(Backward, r"([a-z])\G", right_to_left, dialect = DotNet);

type Span = (usize, usize);
type Field = (usize, usize, String);
type Fields = Vec<Option<Field>>;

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
    iter: Vec<Field>,
    captures_iter: Vec<Fields>,
    count: usize,
    count_span_bytes: usize,
    at: Vec<(usize, Single)>,
    replacements: [String; 3],
    splits: [Vec<String>; 2],
}

fn field(m: Match<'_>) -> Field {
    (m.start(), m.end(), m.as_str().to_owned())
}

fn fields(c: &Captures<'_>) -> Fields {
    (0..c.len()).map(|i| c.get(i).map(field)).collect()
}

fn expected_fields(haystack: &str, groups: &[Option<Span>]) -> Fields {
    groups
        .iter()
        .map(|group| group.map(|(a, b)| (a, b, haystack[a..b].to_owned())))
        .collect()
}

fn observe_single<R: Regex>(matcher: &R, haystack: &str, start: Option<usize>) -> Single {
    let mut locations = matcher.capture_locations();
    let (is_match, found, captures, read) = match start {
        Some(start) => (
            matcher.is_match_at(haystack, start),
            matcher.find_at(haystack, start),
            matcher.captures_at(haystack, start),
            matcher.captures_read_at(&mut locations, haystack, start),
        ),
        None => (
            matcher.is_match(haystack),
            matcher.find(haystack),
            matcher.captures(haystack),
            matcher.captures_read(&mut locations, haystack),
        ),
    };
    Single {
        is_match,
        find: found.map(field),
        captures: captures.as_ref().map(fields),
        read: read.map(|m| {
            (
                field(m),
                expected_fields(
                    haystack,
                    &(0..matcher.captures_len())
                        .map(|i| locations.get(i))
                        .collect::<Vec<_>>(),
                ),
            )
        }),
    }
}

fn expected_single(haystack: &str, groups: Option<&[Option<Span>]>) -> Single {
    let captures = groups.map(|groups| expected_fields(haystack, groups));
    let find = captures.as_ref().and_then(|groups| groups[0].clone());
    Single {
        is_match: groups.is_some(),
        find: find.clone(),
        read: find.zip(captures.clone()),
        captures,
    }
}

#[track_caller]
fn assert_operations<R: Regex>(
    matcher: &R,
    haystack: &str,
    expected_iter: &[&[Option<Span>]],
    expected_at: &[Option<&[Option<Span>]>],
    replacements: [&str; 3],
    splits: [&[&str]; 2],
) {
    let starts: Vec<_> = (0..=haystack.len())
        .filter(|&i| haystack.is_char_boundary(i))
        .collect();
    assert_eq!(starts.len(), expected_at.len());
    let actual = Snapshot {
        first: observe_single(matcher, haystack, None),
        iter: matcher.find_iter(haystack).map(field).collect(),
        captures_iter: matcher
            .captures_iter(haystack)
            .map(|c| fields(&c))
            .collect(),
        count: matcher.count(haystack),
        count_span_bytes: matcher.count_span_bytes(haystack),
        at: starts
            .iter()
            .map(|&start| (start, observe_single(matcher, haystack, Some(start))))
            .collect(),
        replacements: [
            matcher.replace(haystack, "X").into_owned(),
            matcher.replace_all(haystack, "X").into_owned(),
            matcher.replacen(haystack, 2, "X").into_owned(),
        ],
        splits: [
            matcher.split(haystack).map(str::to_owned).collect(),
            matcher.splitn(haystack, 3).map(str::to_owned).collect(),
        ],
    };
    let default_groups = if R::RIGHT_TO_LEFT {
        expected_at.last()
    } else {
        expected_at.first()
    };
    let expected = Snapshot {
        first: expected_single(haystack, default_groups.copied().flatten()),
        iter: expected_iter
            .iter()
            .filter_map(|groups| expected_fields(haystack, groups)[0].clone())
            .collect(),
        captures_iter: expected_iter
            .iter()
            .map(|groups| expected_fields(haystack, groups))
            .collect(),
        count: expected_iter.len(),
        count_span_bytes: expected_iter
            .iter()
            .filter_map(|groups| groups[0])
            .map(|(a, b)| b - a)
            .sum(),
        at: starts
            .into_iter()
            .zip(expected_at.iter())
            .map(|(start, groups)| (start, expected_single(haystack, *groups)))
            .collect(),
        replacements: replacements.map(str::to_owned),
        splits: splits.map(|pieces| pieces.iter().map(|piece| (*piece).to_owned()).collect()),
    };
    assert_eq!(actual, expected, "{} on {haystack:?}", matcher.as_str());
}

// PCRE2 /utf,g supplies iteration/capture expectations; /utf with offset=N
// independently supplies each invocation's result, including offsets after gaps.
#[test]
fn each_public_operation_uses_its_own_invocation_origin() {
    let a = &[Some((0, 1)), Some((0, 1))][..];
    let b = &[Some((1, 2)), Some((1, 2))][..];
    let c = &[Some((3, 4)), Some((3, 4))][..];
    let d = &[Some((4, 5)), Some((4, 5))][..];
    assert_operations(
        &Contiguous,
        "ab cd",
        &[a, b],
        &[Some(a), Some(b), None, Some(c), Some(d), None],
        ["Xb cd", "XX cd", "XX cd"],
        [&["", "", " cd"], &["", "", " cd"]],
    );
}

#[test]
fn failed_invocation_does_not_contaminate_later_calls() {
    let a = &[Some((1, 2)), Some((1, 2))][..];
    for _ in 0..3 {
        assert_operations(
            &Contiguous,
            "!a",
            &[],
            &[None, Some(a), None],
            ["!a"; 3],
            [&["!a"], &["!a"]],
        );
    }
}

#[test]
fn nested_lookahead_keeps_the_outer_invocation_origin() {
    let a = &[Some((0, 1)), Some((0, 1)), Some((0, 1))][..];
    let b = &[Some((1, 2)), Some((1, 2)), Some((1, 2))][..];
    assert_operations(
        &Ahead,
        "ab!",
        &[a, b],
        &[Some(a), Some(b), None, None],
        ["Xb!", "XX!", "XX!"],
        [&["", "", "!"], &["", "", "!"]],
    );
}

#[test]
fn nested_lookbehind_keeps_the_outer_invocation_origin() {
    let a = &[Some((0, 1)), Some((0, 1))][..];
    let b = &[Some((1, 2)), Some((1, 2))][..];
    assert_operations(
        &Behind,
        "ab!",
        &[a, b],
        &[Some(a), Some(b), None, None],
        ["Xb!", "XX!", "XX!"],
        [&["", "", "!"], &["", "", "!"]],
    );
}

#[test]
fn negative_assertion_does_not_rebase_origin_at_each_search_candidate() {
    let x = &[Some((1, 2)), Some((1, 2))][..];
    assert_operations(
        &Negative,
        "!x",
        &[x],
        &[Some(x), None, None],
        ["!X"; 3],
        [&["!", ""], &["!", ""]],
    );
}

#[test]
fn failing_anchor_branch_rolls_back_its_capture_before_retry() {
    let b = &[Some((1, 2)), None, Some((1, 2))][..];
    assert_operations(
        &Retry,
        "ab",
        &[b],
        &[Some(b), Some(b), None],
        ["aX"; 3],
        [&["a", ""], &["a", ""]],
    );
}

#[test]
fn optional_prefix_cannot_move_anchor_origin_forward() {
    let b = &[Some((1, 2)), Some((1, 2))][..];
    assert_operations(
        &OptionalPrefix,
        "ab",
        &[],
        &[None, Some(b), None],
        ["ab"; 3],
        [&["ab"], &["ab"]],
    );
}

#[test]
fn resetting_match_start_does_not_reset_the_invocation_origin() {
    let first = &[Some((1, 2)), Some((0, 1)), Some((1, 2))][..];
    let second = &[Some((3, 4)), Some((2, 3)), Some((3, 4))][..];
    let after_gap = &[Some((6, 7)), Some((5, 6)), Some((6, 7))][..];
    assert_operations(
        &ResetStart,
        "abab!ab",
        &[first, second],
        &[
            Some(first),
            None,
            Some(second),
            None,
            None,
            Some(after_gap),
            None,
            None,
        ],
        ["aXab!ab", "aXaX!ab", "aXaX!ab"],
        [&["a", "a", "!ab"], &["a", "a", "!ab"]],
    );
}

#[test]
fn invocation_offsets_and_capture_strings_use_utf8_byte_boundaries() {
    let first = &[Some((0, 2)), Some((0, 2))][..];
    let second = &[Some((2, 3)), Some((2, 3))][..];
    assert_operations(
        &Unicode,
        "\u{e9}a",
        &[first, second],
        &[Some(first), Some(second), None],
        ["Xa", "XX", "XX"],
        [&["", "", ""], &["", "", ""]],
    );
    assert_operations(&Unicode, "", &[], &[None], [""; 3], [&[""], &[""]]);
}

// Measured with .NET Regex(@"([a-z])\G", RegexOptions.RightToLeft):
// Matches("ab cd") reports d then c; Match(h, start) admits a/b/c/d at 1/2/4/5.
// Regexity documents its public iterators in left-to-right text order.
#[test]
fn dotnet_right_to_left_anchor_uses_the_invocation_end() {
    let a = &[Some((0, 1)), Some((0, 1))][..];
    let b = &[Some((1, 2)), Some((1, 2))][..];
    let c = &[Some((3, 4)), Some((3, 4))][..];
    let d = &[Some((4, 5)), Some((4, 5))][..];
    assert_operations(
        &Backward,
        "ab cd",
        &[c, d],
        &[None, Some(a), Some(b), None, Some(c), Some(d)],
        ["ab cX", "ab XX", "ab XX"],
        [&["ab ", "", ""], &["ab ", "", ""]],
    );
}
