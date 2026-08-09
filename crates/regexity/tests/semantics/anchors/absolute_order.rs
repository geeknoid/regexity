//! Absolute-anchor contradictions must preserve all public search observations.
#![allow(missing_docs, clippy::unwrap_used, reason = "test code")]

use regexity::{Regex, regex};

fn check_rust<R: Regex>(matcher: &R, pattern: &str, haystacks: &[&str]) {
    let reference = regex::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        matcher.captures_len(),
        reference.captures_len(),
        "{pattern}"
    );
    assert_eq!(
        matcher.capture_names().collect::<Vec<_>>(),
        reference.capture_names().collect::<Vec<_>>(),
        "{pattern}"
    );
    assert_eq!(
        matcher.static_captures_len(),
        reference.static_captures_len(),
        "{pattern}"
    );
    for &haystack in haystacks {
        let expected: Vec<_> = reference
            .find_iter(haystack)
            .map(|m| (m.start(), m.end()))
            .collect();
        let actual: Vec<_> = matcher
            .find_iter(haystack)
            .map(|m| (m.start(), m.end()))
            .collect();
        assert_eq!(actual, expected, "{pattern}, {haystack:?}");
        assert_eq!(matcher.count(haystack), expected.len(), "{pattern}");
        assert_eq!(
            matcher.count_span_bytes(haystack),
            expected
                .iter()
                .map(|&(start, end)| end - start)
                .sum::<usize>(),
            "{pattern}"
        );
        let expected_groups: Vec<_> = reference
            .captures_iter(haystack)
            .map(|c| {
                (0..c.len())
                    .map(|i| c.get(i).map(|m| (m.start(), m.end())))
                    .collect::<Vec<_>>()
            })
            .collect();
        let actual_groups: Vec<_> = matcher
            .captures_iter(haystack)
            .map(|c| {
                (0..c.len())
                    .map(|i| c.get(i).map(|m| (m.start(), m.end())))
                    .collect::<Vec<_>>()
            })
            .collect();
        assert_eq!(actual_groups, expected_groups, "{pattern}, {haystack:?}");
        for start in 0..=haystack.len() {
            if !haystack.is_char_boundary(start) {
                continue;
            }
            assert_eq!(
                matcher.is_match_at(haystack, start),
                reference.is_match_at(haystack, start),
                "{pattern}, {haystack:?}, start={start}"
            );
            assert_eq!(
                matcher
                    .find_at(haystack, start)
                    .map(|m| (m.start(), m.end())),
                reference
                    .find_at(haystack, start)
                    .map(|m| (m.start(), m.end())),
                "{pattern}, {haystack:?}, start={start}"
            );
            let mut actual_locs = matcher.capture_locations();
            let mut expected_locs = reference.capture_locations();
            assert_eq!(
                matcher
                    .captures_read_at(&mut actual_locs, haystack, start)
                    .map(|m| (m.start(), m.end())),
                reference
                    .captures_read_at(&mut expected_locs, haystack, start)
                    .map(|m| (m.start(), m.end())),
                "{pattern}, {haystack:?}, start={start}"
            );
            for i in 0..matcher.captures_len() {
                assert_eq!(actual_locs.get(i), expected_locs.get(i), "{pattern}");
            }
        }
    }
}

macro_rules! rust_case {
    ($name:ident, $pattern:literal) => {
        regex!($name, $pattern, dialect = Rust);
        check_rust(&$name, $pattern, HAYSTACKS);
    };
}

const HAYSTACKS: &[&str] = &[
    "",
    "a",
    "b",
    "aa",
    "ab",
    "ba",
    "\0",
    "\n",
    "\r\n",
    "\r\na",
    "\na",
    "a\nb",
    "\u{3bb}",
    "a\u{3bb}\n",
    "\n\t\t\twarning",
    "warning warning",
    "error",
];

#[test]
fn consuming_atoms_on_impossible_sides_match_the_rust_oracle() {
    rust_case!(LiteralBefore, r"a\A");
    rust_case!(LiteralAfter, r"\zb");
    rust_case!(ClassBefore, r"[ab]\A");
    rust_case!(RepeatAfter, r"\z(?:ab){1,3}");
    rust_case!(UnicodeBefore, r"\x{3bb}\A");
    rust_case!(UnicodeAfter, r"\z[\x{3bb}]");
    rust_case!(CapturedBefore, r"(?P<dead>a)\A");
    rust_case!(CapturedAfter, r"\z(?P<dead>b)");
    rust_case!(WhitespaceBefore, "\n\t\t\t^error");
    rust_case!(NulBefore, r"\x00\A");
}

#[test]
fn impossible_capture_roots_preserve_named_groups_and_search_metadata() {
    rust_case!(WrappedBeginning, r"((q\A))");
    rust_case!(NamedEnding, r"(?P<unused>\z[uv])");
    rust_case!(NestedBeginning, r"(?P<outer>(?P<inner>[xy]+\A))");
}

#[test]
fn nullable_neighbors_preserve_empty_matches_and_count() {
    rust_case!(StarBefore, r"a*\A");
    rust_case!(StarAfter, r"\za*");
    rust_case!(OptionalBefore, r"(?P<maybe>a)?\A");
    rust_case!(OptionalAfter, r"\z(?P<maybe>b)?");
    rust_case!(EmptyAlternativeBefore, r"(?:a|)\A");
    rust_case!(EmptyAlternativeAfter, r"\z(?:b|)");
    rust_case!(EmptyCapture, r"(?P<empty>)\A");
}

#[test]
fn start_anchored_alternatives_still_match_at_the_input_start() {
    const PATHS: &[&str] = &[
        "",
        "other",
        "other/",
        "/other/",
        "xother/",
        "other/scenes/",
        "\\shorts\\x",
        "a/other/",
        "&a&&b",
        "a&b",
        "<x> [y]",
        " [y] <z>",
        "- [x] a\n- [X] b",
        "  * [x] c",
        "12 kg",
        "(a [b",
        "\n",
    ];
    macro_rules! path_case {
        ($name:ident, $pattern:literal) => {
            regex!($name, $pattern, dialect = Rust);
            check_rust(&$name, $pattern, PATHS);
        };
    }
    path_case!(
        SeparatorOrStart,
        r"(?:\\|/|^)(?:extras|other|scenes|shorts)(?:\\|/)"
    );
    path_case!(NullableStart, r"(\s|^|\(|\[)");
    path_case!(StartOrAmpersand, r"(^|&)([^&]+)");
    path_case!(StartOrSpace, r"(?:^|\s)(<[^>]+>|\[[^\]]+\])");
    path_case!(
        EmptyInputBranch,
        r"^(?P<value>-?[0-9.]+)\s(?P<unit>.*)|(?P<status>.+)|^$"
    );
    path_case!(
        StartOrNewline,
        r"(^\s*[-*]\s\[[xX]\]\s.)|(\n\s*[-*]\s\[[xX]\]\s.)"
    );
}

#[test]
fn multiline_and_ordinary_anchor_order_remain_live() {
    rust_case!(LineBeginning, r"(?m)\n^a");
    rust_case!(LineEnd, r"(?m)a$\n");
    rust_case!(CrlfBeginning, r"(?mR)\r\n^a");
    rust_case!(OrdinaryBeginning, r"\Aa");
    rust_case!(OrdinaryEnd, r"a\z");
}

#[test]
fn dead_alternatives_preserve_live_captures_and_metadata() {
    rust_case!(DeadBeforeLive, r"(?P<dead>a)\A|(?P<live>b)");
    rust_case!(DeadAfterLive, r"\z(?P<dead>a)|(?P<live>b)");
    rust_case!(UnevenGroups, r"(a)(b)\A|(?P<live>b)");
    rust_case!(
        LiteralWhitespaceAlternative,
        "\n\t\t\t^(?P<dead>error)|(?P<live>warning)"
    );
    regex!(
        WarningAlternative,
        "\n\t\t\t^(?P<dead>error)|(?P<live>warning)",
        dialect = Rust
    );
    let caps = WarningAlternative
        .captures("warning warning")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(caps.name("dead"), None);
    assert_eq!(
        caps.name("live")
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "warning"
    );
    assert_eq!(WarningAlternative.count("warning warning"), 2);
}

fn check_known<R: Regex>(matcher: &R, haystack: &str, expected: &[(usize, usize)]) {
    let actual: Vec<_> = matcher
        .find_iter(haystack)
        .map(|m| (m.start(), m.end()))
        .collect();
    assert_eq!(actual, expected, "{haystack:?}");
    assert_eq!(matcher.count(haystack), expected.len());
    assert_eq!(
        matcher.count_span_bytes(haystack),
        expected
            .iter()
            .map(|&(start, end)| end - start)
            .sum::<usize>()
    );
    assert_eq!(matcher.is_match(haystack), !expected.is_empty());
    assert_eq!(
        matcher.find(haystack).map(|m| (m.start(), m.end())),
        if R::RIGHT_TO_LEFT {
            expected.last().copied()
        } else {
            expected.first().copied()
        }
    );
}

#[test]
fn zero_width_lookarounds_are_not_consuming_neighbors() {
    // Rust's regex crate does not support lookarounds; spans follow directly
    // from the assertions, without treating an unsupported oracle as a pass.
    regex!(AheadBeginning, r"(?=a)\Aa", dialect = Pcre);
    regex!(NegativeBehindBeginning, r"(?<!a)\Aa", dialect = Pcre);
    regex!(EndBehind, r"a\z(?<=a)", dialect = Pcre);
    regex!(EndNegativeAhead, r"a\z(?!b)", dialect = Pcre);
    regex!(BehindDead, r"(?<=a\A)b", dialect = Pcre);
    regex!(BehindLive, r"(?<=\Aa)b", dialect = Pcre);
    check_known(&AheadBeginning, "a", &[(0, 1)]);
    check_known(&NegativeBehindBeginning, "a", &[(0, 1)]);
    check_known(&EndBehind, "a", &[(0, 1)]);
    check_known(&EndNegativeAhead, "a", &[(0, 1)]);
    check_known(&BehindDead, "ab", &[]);
    check_known(&BehindLive, "ab", &[(1, 2)]);
}

#[test]
fn right_to_left_preserves_absolute_positions_not_execution_order() {
    // No in-process RTL oracle exists: these are explicit .NET span contracts.
    regex!(RtlDeadBefore, r"a\A", dialect = DotNet, right_to_left);
    regex!(RtlDeadAfter, r"\zb", dialect = DotNet, right_to_left);
    regex!(RtlLiveBefore, r"\Aa", dialect = DotNet, right_to_left);
    regex!(RtlLiveAfter, r"b\z", dialect = DotNet, right_to_left);
    regex!(RtlNullable, r"a*\A", dialect = DotNet, right_to_left);
    regex!(
        RtlLiveAlternative,
        r"a\A|(?<live>b)",
        dialect = DotNet,
        right_to_left
    );
    check_known(&RtlDeadBefore, "a", &[]);
    check_known(&RtlDeadAfter, "b", &[]);
    check_known(&RtlLiveBefore, "ab", &[(0, 1)]);
    check_known(&RtlLiveAfter, "ab", &[(1, 2)]);
    check_known(&RtlNullable, "aa", &[(0, 0)]);
    // Iterators use text order; find() still selects the rightmost match.
    check_known(&RtlLiveAlternative, "bb", &[(0, 1), (1, 2)]);
    let caps = RtlLiveAlternative
        .captures("ab")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        caps.name("live")
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "b"
    );
}

#[test]
fn final_newline_and_invocation_anchors_are_not_absolute_end() {
    regex!(FinalNewline, r"\Z\n", dialect = Pcre);
    regex!(Invocation, r"\Ga", dialect = Pcre);
    check_known(&FinalNewline, "a\n", &[(1, 2)]);
    check_known(&FinalNewline, "a", &[]);
    check_known(&Invocation, "aa", &[(0, 1), (1, 2)]);
}

#[test]
fn callable_capture_definitions_survive_an_impossible_branch() {
    // PCRE calls the group's body, not its containing impossible alternative.
    regex!(CallEarlierGroup, r"(a)^|(?1)", dialect = Pcre);
    regex!(CallLaterGroup, r"a^(b)|(?1)", dialect = Pcre);
    regex!(CallNamedGroup, r"(?<body>a)\A|\g<body>", dialect = Pcre);
    check_known(&CallEarlierGroup, "aa", &[(0, 1), (1, 2)]);
    check_known(&CallLaterGroup, "bb", &[(0, 1), (1, 2)]);
    check_known(&CallNamedGroup, "aa", &[(0, 1), (1, 2)]);
    assert_eq!(CallEarlierGroup.captures_len(), 2);
    assert_eq!(
        CallNamedGroup.capture_names().collect::<Vec<_>>(),
        vec![None, Some("body")]
    );
    let caps = CallEarlierGroup
        .captures("a")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        caps.get(0)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "a"
    );
    assert_eq!(caps.get(1), None);
}
