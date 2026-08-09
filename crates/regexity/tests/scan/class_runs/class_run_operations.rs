//! Operation parity for repeated alternatives with a single-character fallback.

#![allow(missing_docs, clippy::unwrap_used, reason = "differential test code")]

use std::ops::Range;
use std::panic::{AssertUnwindSafe, catch_unwind};

use regexity::{Regex, regex};
use std::iter;

regex!(Assignments, r#"(?:\w="[^"]*"|\w=\w|\w)+"#, dialect = Rust);
regex!(ColonWords, r"(?:\w+:\w+|\w)+", dialect = Rust);
regex!(
    WideAlternatives,
    r#"(?:[^;"]+="[^"]*"|[^;"])+"#,
    dialect = Rust
);
regex!(
    CapturedAssignments,
    r#"(?<run>(?:(\w)="([^"]*)"|(\w)=(\w)|(\w))+)"#,
    dialect = Rust
);
regex!(RequiredTail, r#"(?:\w="[^"]*"|\w=\w|\w)+;"#, dialect = Rust);
regex!(RequiredColonTail, r"(?:\w+:\w+|\w)+!", dialect = Rust);
regex!(OptionalRun, r#"(?:\w="[^"]*"|\w=\w|\w)*"#, dialect = Rust);
regex!(NullableBranch, r"(?:\w+:\w+|\w?)+", dialect = Rust);
regex!(
    AnchoredAssignments,
    r#"\A(?:\w="[^"]*"|\w=\w|\w)+"#,
    dialect = Rust
);
regex!(
    LineAssignments,
    r#"(?m)^(?:\w="[^"]*"|\w=\w|\w)+"#,
    dialect = Rust
);
regex!(
    LazyAssignments,
    r#"(?:\w="[^"]*"|\w=\w|\w)+?"#,
    dialect = Rust
);
regex!(
    ReverseColon,
    r"(?:[a-z]|[0-9]|:)+",
    dialect = DotNet,
    right_to_left
);
regex!(BareFirst, r#"(?:\w|\w=\w|\w="[^"]*")+"#, dialect = Rust);
regex!(HexMarker, r"(?:[a-f]#[a-f]*|[a-f])+", dialect = Rust);
regex!(WideMarker, r#"(?:[^;="]="[^"]*"|[^;="])+"#, dialect = Rust);
regex!(
    ResidualAnchor,
    r"(?:[a-f]#(?:[a-f]*\z)|[a-f])+",
    dialect = Rust
);
regex!(
    RequiredQuoted,
    r#"(?:\w="[^"]*"|\w=\w|\w)+"[^"]*""#,
    dialect = Rust
);

type Groups = Vec<Option<Range<usize>>>;

fn groups(captures: &regexity::Captures<'_, str>) -> Groups {
    (0..captures.len())
        .map(|index| captures.get(index).map(|matched| matched.range()))
        .collect()
}

fn reference_groups(captures: &regex::Captures<'_>) -> Groups {
    captures
        .iter()
        .map(|matched| matched.map(|matched| matched.range()))
        .collect()
}

#[expect(
    clippy::too_many_lines,
    reason = "the test keeps its table fixture and all dependent assertions together"
)]
fn assert_operations<R: Regex>(matcher: &R, haystack: &str, offsets: &[usize]) {
    let reference = regex::Regex::new(matcher.as_str())
        .expect("test fixture must compile or produce the expected match");
    let context = || format!("pattern={:?}, len={}", matcher.as_str(), haystack.len());
    let expected: Vec<_> = reference
        .find_iter(haystack)
        .map(|matched| matched.range())
        .collect();
    assert_eq!(
        matcher.is_match(haystack),
        reference.is_match(haystack),
        "IsMatch {}",
        context()
    );
    assert_eq!(
        matcher.find(haystack).map(|matched| matched.range()),
        reference.find(haystack).map(|matched| matched.range()),
        "Find {}",
        context()
    );
    assert_eq!(
        matcher.count(haystack),
        expected.len(),
        "Count {}",
        context()
    );
    assert_eq!(
        matcher
            .find_iter(haystack)
            .map(|matched| matched.range())
            .collect::<Vec<_>>(),
        expected,
        "full spans {}",
        context()
    );
    assert_eq!(
        matcher.count_span_bytes(haystack),
        expected.iter().map(Range::len).sum::<usize>(),
        "span bytes {}",
        context()
    );
    assert_eq!(
        matcher.captures(haystack).as_ref().map(groups),
        reference.captures(haystack).as_ref().map(reference_groups),
        "Captures {}",
        context()
    );
    assert_eq!(
        matcher
            .captures_iter(haystack)
            .map(|captures| groups(&captures))
            .collect::<Vec<_>>(),
        reference
            .captures_iter(haystack)
            .map(|captures| reference_groups(&captures))
            .collect::<Vec<_>>(),
        "capture iteration {}",
        context()
    );

    let mut locations = matcher.capture_locations();
    assert_eq!(
        matcher
            .captures_read(&mut locations, haystack)
            .map(|matched| matched.range()),
        expected.first().cloned(),
        "captures_read {}",
        context()
    );
    if let Some(captures) = reference.captures(haystack) {
        assert_eq!(
            (0..locations.len())
                .map(|index| locations.get(index).map(|(start, end)| start..end))
                .collect::<Groups>(),
            reference_groups(&captures),
            "capture locations {}",
            context()
        );
    }

    for &at in offsets {
        assert!(haystack.is_char_boundary(at));
        let expected = reference
            .find_at(haystack, at)
            .map(|matched| matched.range());
        assert_eq!(
            matcher.is_match_at(haystack, at),
            reference.is_match_at(haystack, at),
            "IsMatch at={at} {}",
            context()
        );
        assert_eq!(
            matcher.find_at(haystack, at).map(|matched| matched.range()),
            expected,
            "Find at={at} {}",
            context()
        );
        let captures = reference.captures_at(haystack, at);
        assert_eq!(
            matcher.captures_at(haystack, at).as_ref().map(groups),
            captures.as_ref().map(reference_groups),
            "Captures at={at} {}",
            context()
        );
        assert_eq!(
            matcher
                .captures_read_at(&mut locations, haystack, at)
                .map(|matched| matched.range()),
            expected,
            "captures_read at={at} {}",
            context()
        );
        if let Some(captures) = captures {
            assert_eq!(
                (0..locations.len())
                    .map(|index| locations.get(index).map(|(start, end)| start..end))
                    .collect::<Groups>(),
                reference_groups(&captures),
                "reused capture locations at={at} {}",
                context()
            );
        }
    }
}

fn assert_small<R: Regex>(matcher: &R, haystacks: &[&str]) {
    for &haystack in haystacks {
        let offsets: Vec<_> = haystack
            .char_indices()
            .map(|(at, _)| at)
            .chain(iter::once(haystack.len()))
            .collect();
        assert_operations(matcher, haystack, &offsets);
    }
}

#[test]
fn assignment_alternatives_preserve_greedy_spans_and_ambiguous_tails() {
    assert_small(
        &Assignments,
        &[
            "",
            "!",
            "a",
            "abc",
            "a=b",
            "a=",
            "a=\"",
            "a=\"\"",
            "a=\"value\"",
            "abc=\"value\"tail",
            "abc=\"unclosed",
            "abc=bare",
            "abc=",
            "a=b=c",
            "a=\"one\"b=\"two\"",
            "!a=b!c=\"d\"!xyz!",
            "\u{e9}=\"\u{1f642}\"tail",
            "abc=\"\u{e9}",
            "\u{4e2d}=\u{e9}!",
            "a\nb=\"line\nbreak\"c",
            "a=\"\"b=c_d",
        ],
    );
}

#[test]
fn unseen_colon_alternation_preserves_priority_and_complete_spans() {
    assert_small(
        &ColonWords,
        &[
            "",
            ":",
            "a",
            "abc",
            "a:",
            ":b",
            "a:b",
            "abc:defghi",
            "a:b:c",
            "abc:defghi_tail",
            "!ab:cd!e:f!g!",
            "abc::def",
            "a:\nword",
            "\u{e9}:\u{4e2d}",
            "\u{1f642}abc:\u{e9}\u{1f642}",
        ],
    );
}

#[test]
fn negated_wide_class_alternatives_preserve_delimiters_and_unicode() {
    assert_small(
        &WideAlternatives,
        &[
            "",
            ";",
            " ",
            "abc ",
            "abc",
            "a=\"value\" ",
            "a=\"unterminated ",
            "a=bare ",
            "a= ",
            "a=\"\"b=c ",
            ";abc ;def ",
            "a=\"x;y\" ",
            "\u{e9}=\"\u{4e2d}\u{1f642}\" ",
            "\u{1f642} \n ",
        ],
    );
}

#[test]
fn captured_alternatives_keep_all_last_participating_groups() {
    assert_small(
        &CapturedAssignments,
        &[
            "",
            "abc",
            "a=b",
            "a=\"\"",
            "a=\"value\"b=c_tail",
            "a=\"first\"b=\"last\"",
            "a=b!c=\"d\"!ef",
            "a=\"unclosed",
            "\u{e9}=\"\u{1f642}\"x=\u{4e2d}!",
        ],
    );
}

#[test]
fn required_tails_never_accept_a_fallback_class_byte_alone() {
    assert_small(
        &RequiredTail,
        &[
            "",
            "word",
            "word=",
            "word=\"unclosed",
            "word=\"closed\"",
            "word=bare",
            "word;",
            "word=\";unclosed",
            "a=\";\"",
            "a=\";\";",
            "a=b;tail",
            "!word!next;",
            "\u{e9}=\"\u{4e2d}\";",
        ],
    );
    assert_small(
        &RequiredColonTail,
        &[
            "",
            "word",
            "word:",
            "word:tail",
            "word!",
            "word:tail!",
            "a:b:c!",
            "abc!def",
            "\u{e9}:\u{4e2d}",
            "\u{e9}:\u{4e2d}!",
        ],
    );
}

#[test]
fn nullable_and_lazy_variants_retain_empty_match_and_priority_rules() {
    let haystacks = ["", "!", "abc", "a:b", "!abc!", "a=\"x\"b", "\u{e9}!"];
    assert_small(&OptionalRun, &haystacks);
    assert_small(&NullableBranch, &haystacks);
    assert_small(&LazyAssignments, &haystacks);
}

#[test]
fn leading_anchors_are_not_bypassed_by_class_candidates() {
    let haystacks = [
        "",
        "!abc",
        "abc",
        "abc\nxyz",
        "!abc\nxyz",
        "\nabc",
        "\u{e9}\n!x",
    ];
    assert_small(&AnchoredAssignments, &haystacks);
    assert_small(&LineAssignments, &haystacks);
}

#[test]
fn branch_order_and_distinct_markers_retain_leftmost_first_priority() {
    assert_small(
        &BareFirst,
        &[
            "",
            "a=b",
            "a=\"value\"tail",
            "a=\"",
            "abc",
            "\u{e9}=\u{4e2d}",
        ],
    );
    assert_small(
        &HexMarker,
        &[
            "",
            "#",
            "a",
            "a#",
            "a#bc",
            "abc#def",
            "!a#b!c#!",
            "a##b",
            "\u{e9}a#f",
        ],
    );
    assert_small(
        &ResidualAnchor,
        &["", "a#", "a#bc", "a#bc!", "abc#def", "!a#b!c#", "a##b"],
    );
    assert_small(
        &WideMarker,
        &[
            "",
            ";=\"",
            "abc",
            "a=\"\"",
            "a=\"x;y\"tail",
            "a=\"unclosed",
            "\u{1f642}=\"\u{e9}\"",
            "a=b;c=d",
        ],
    );
}

#[test]
fn required_quoted_tail_must_close_even_after_a_long_class_run() {
    assert_small(
        &RequiredQuoted,
        &[
            "",
            "abc",
            "abc\"",
            "abc\"closed\"",
            "a=\"value\"",
            "a=\"value\"\"tail\"",
            "a=b\"unclosed",
            "\u{e9}\"\u{1f642}\"",
        ],
    );
    for size in [4095, 4096, 4097, 65_536] {
        let prefix = "a".repeat(size);
        for tail in ["", "\"", "\"\u{e9}", "\"\u{e9}\""] {
            let haystack = format!("{prefix}{tail}");
            assert_operations(
                &RequiredQuoted,
                &haystack,
                &[0, size / 2, size, haystack.len()],
            );
        }
        for tail in ["#", "#bc", "#!"] {
            let haystack = format!("{prefix}{tail}");
            assert_operations(&HexMarker, &haystack, &[0, size / 2, size, haystack.len()]);
            assert_operations(
                &ResidualAnchor,
                &haystack,
                &[0, size / 2, size, haystack.len()],
            );
        }
    }
}

#[test]
fn long_prefixes_and_marker_positions_preserve_all_operations() {
    for size in [1, 4095, 4096, 4097, 65_536] {
        for marker_at in [0, size / 2, size] {
            for tail in [
                "=\"complete\"tail",
                "=\"unclosed",
                "=bare",
                "=",
                "=\"\u{e9}\"",
            ] {
                let haystack = format!(
                    "!{}{}{}!",
                    "a".repeat(marker_at),
                    tail,
                    "b".repeat(size - marker_at)
                );
                let mut offsets = vec![
                    0,
                    1,
                    marker_at + 1,
                    marker_at + 2,
                    haystack.len() - 1,
                    haystack.len(),
                ];
                offsets.retain(|&at| at <= haystack.len() && haystack.is_char_boundary(at));
                assert_operations(&Assignments, &haystack, &offsets);
            }
        }
        let words = "a".repeat(size);
        for suffix in [":tail", ":", ":tail!", "!"] {
            let haystack = format!("!{words}{suffix}");
            let offsets = [0, 1, size, size + 1, haystack.len()];
            assert_operations(&ColonWords, &haystack, &offsets);
            assert_operations(&RequiredColonTail, &haystack, &offsets);
        }
        for suffix in ["=\"unterminated", "=\"closed\"", "=\"closed\";"] {
            let haystack = format!("{words}{suffix}");
            assert_operations(
                &RequiredTail,
                &haystack,
                &[0, size / 2, size, haystack.len()],
            );
        }
    }
}

#[test]
fn invalid_utf8_offsets_panic_instead_of_shortcutting() {
    // Rust regex permits interior-byte starts; Regexity documents a panic instead.
    fn assert_panics<R: Regex>(matcher: &R) {
        let haystack = "\u{e9}a=\"\u{1f642}\"b=c";
        for at in (0..haystack.len()).filter(|&at| !haystack.is_char_boundary(at)) {
            assert!(
                catch_unwind(AssertUnwindSafe(|| matcher.is_match_at(haystack, at))).is_err(),
                "IsMatch at={at}"
            );
            assert!(
                catch_unwind(AssertUnwindSafe(|| matcher.find_at(haystack, at))).is_err(),
                "Find at={at}"
            );
            assert!(
                catch_unwind(AssertUnwindSafe(|| matcher.captures_at(haystack, at))).is_err(),
                "Captures at={at}"
            );
            let mut locations = matcher.capture_locations();
            assert!(
                catch_unwind(AssertUnwindSafe(|| matcher.captures_read_at(
                    &mut locations,
                    haystack,
                    at
                )))
                .is_err(),
                "captures_read at={at}"
            );
        }
    }
    assert_panics(&Assignments);
    assert_panics(&ColonWords);
    assert_panics(&RequiredTail);
}

#[test]
fn offsets_past_end_do_not_report_early_existence() {
    fn assert_missing<R: Regex>(matcher: &R) {
        for haystack in ["", "abc", "\u{e9}a=b"] {
            for at in [haystack.len() + 1, usize::MAX] {
                let exists = catch_unwind(AssertUnwindSafe(|| matcher.is_match_at(haystack, at)));
                assert!(
                    matches!(exists, Ok(false)),
                    "past-end IsMatch must return false: pattern={:?}, len={}, at={at}",
                    matcher.as_str(),
                    haystack.len()
                );
                assert!(matcher.find_at(haystack, at).is_none());
                assert!(matcher.captures_at(haystack, at).is_none());
                let mut locations = matcher.capture_locations();
                assert!(
                    matcher
                        .captures_read_at(&mut locations, haystack, at)
                        .is_none()
                );
            }
        }
    }
    assert_missing(&Assignments);
    assert_missing(&ColonWords);
    assert_missing(&OptionalRun);
    assert_missing(&RequiredTail);
}

#[expect(
    clippy::assertions_on_constants,
    reason = "the assertion verifies the constant selected by generated matcher code"
)]
#[test]
fn reverse_search_keeps_rightmost_selection_and_end_limits() {
    // Ambiguous RTL alternatives are rejected; use disjoint alternatives instead.
    // No Rust regex RTL oracle exists; these spans follow the documented direction.
    let haystack = "!ab:cd!xy!";
    assert!(ReverseColon::RIGHT_TO_LEFT);
    assert_eq!(
        ReverseColon
            .find(haystack)
            .expect("test fixture must compile or produce the expected match")
            .range(),
        7..9
    );
    assert_eq!(
        ReverseColon
            .find_at(haystack, 6)
            .expect("test fixture must compile or produce the expected match")
            .range(),
        1..6
    );
    assert!(ReverseColon.find_at(haystack, 1).is_none());
    assert!(!ReverseColon.is_match_at(haystack, 1));
    assert_eq!(ReverseColon.count(haystack), 2);
    assert_eq!(
        ReverseColon
            .find_iter(haystack)
            .map(|matched| matched.range())
            .collect::<Vec<_>>(),
        vec![1..6, 7..9]
    );
    assert_eq!(
        ReverseColon
            .captures(haystack)
            .expect("test fixture must compile or produce the expected match")
            .get(0)
            .expect("test fixture must compile or produce the expected match")
            .range(),
        7..9
    );
}
