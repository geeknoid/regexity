//! Independent public-API oracle witnesses for the PR20 search optimizations.

use regexity::{Regex, regex};
use regexity_tests::{BSnap, Opts, Snap, snap};

const REPL: &str = "<${0}|${1}>";

#[path = "../src/harness.rs"]
#[expect(
    dead_code,
    unreachable_pub,
    clippy::unused_peekable,
    reason = "reuse the shared snapshot oracle without exposing new library API"
)]
mod oracle;

regex!(
    OneJoin,
    r"(?:[a-h\x{e9}\x{4e2d}]+~[a-h\x{e9}\x{4e2d}]+|[a-h\x{e9}\x{4e2d}])+",
    dialect = Rust
);
regex!(
    Quoted,
    r"(?:[a-h]#\[[^\[\]]*\]|[a-h]@'[a-h]+'|[a-h])+",
    dialect = Rust
);
regex!(Delimited, r"(?<field>[^,;]+)(?<marker>;;)", dialect = Rust);
regex!(
    AnchorUnion,
    r"(?m)(?:^(?<line>a[bc]*)|$(?<end>d?))",
    dialect = Rust
);
regex!(
    LargeFixed,
    r"(?<body>[a-c]{97})(?<tail>d|e)",
    dialect = Rust
);
regex!(
    LargeFixedDfa,
    r"[a-c]{97}[de]",
    dialect = Rust,
    force_backend = Dfa
);
regex!(
    UnicodeFixedDfa,
    r"(?:\x{e9}[ab]|\x{3bb}[cd])",
    dialect = Rust,
    force_backend = Dfa
);

fn inputs() -> Vec<String> {
    let mut inputs = [
        "",
        "!",
        "a:b:c:d:e",
        "a~b~c~d~e",
        "ab~cd~ef~gh",
        "~a~~b~",
        "a#abc#aba",
        "a#a",
        "a#ab",
        "a#[]b@'cc'd",
        "a#[unterminated",
        "a#[one]b#[two]c",
        "a#[one[b#[two]c",
        "a#[x]b@''c@'de'f",
        "a~{x;y}b~{}c",
        "a~{unclosed",
        "\u{e9}~\u{4e2d}~a~b~c",
        "\u{1f980}a~b\u{1f980}c~d",
        "a\u{301}~b",
        "ab;;cd;;",
        "ab,cd;;ef;gh;;",
        "\u{e9}\u{4e2d};;\u{1f980};;",
        "\n",
        "\r\n",
        "abc\nac\n!\ndee\n",
        "!abc\ndeff\nabc",
        "\u{1f980}\nabc\r\ndee\n",
        "\u{e9}a \u{3bb}c \u{e9}b",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect::<Vec<_>>();
    let mut level = vec![String::new()];
    for _ in 0..3 {
        level = level
            .iter()
            .flat_map(|prefix| {
                ["a", "b", "#", "~", "\n", "\u{e9}"]
                    .iter()
                    .map(move |suffix| format!("{prefix}{suffix}"))
            })
            .collect();
        inputs.extend(level.iter().cloned());
    }
    inputs.sort_unstable();
    inputs.dedup();
    inputs
}

fn compare<R: Regex>(matcher: &R) {
    let reference = regex::Regex::new(matcher.as_str()).expect("shared Rust regex syntax");
    assert_eq!(matcher.captures_len(), reference.captures_len());
    assert_eq!(
        matcher.capture_names().collect::<Vec<_>>(),
        reference.capture_names().collect::<Vec<_>>()
    );
    for input in inputs() {
        assert_eq!(
            snap(matcher, &input),
            oracle::oracle_snap(&reference, &input),
            "pattern {:?}, input {input:?}",
            matcher.as_str()
        );
    }
}

fn groups(captures: &regexity::Captures<'_, str>) -> Vec<Option<(usize, usize)>> {
    (0..captures.len())
        .map(|index| captures.get(index).map(|m| (m.start(), m.end())))
        .collect()
}

fn reference_groups(captures: &regex::Captures<'_>) -> Vec<Option<(usize, usize)>> {
    captures
        .iter()
        .map(|matched| matched.map(|m| (m.start(), m.end())))
        .collect()
}

fn compare_selected_offsets<R: Regex>(matcher: &R, input: &str, offsets: &[usize]) {
    let reference = regex::Regex::new(matcher.as_str()).expect("shared Rust regex syntax");
    let spans = reference
        .find_iter(input)
        .map(|m| (m.start(), m.end()))
        .collect::<Vec<_>>();
    assert_eq!(matcher.is_match(input), !spans.is_empty());
    assert_eq!(
        matcher.find(input).map(|m| (m.start(), m.end())),
        spans.first().copied()
    );
    assert_eq!(
        matcher
            .find_iter(input)
            .map(|m| (m.start(), m.end()))
            .collect::<Vec<_>>(),
        spans,
        "ordered spans for {:?}, length {}",
        matcher.as_str(),
        input.len()
    );
    assert_eq!(matcher.count(input), spans.len());
    assert_eq!(
        matcher.count_span_bytes(input),
        spans.iter().map(|(start, end)| end - start).sum::<usize>()
    );
    assert_eq!(
        matcher.captures(input).as_ref().map(groups),
        reference.captures(input).as_ref().map(reference_groups)
    );
    assert_eq!(
        matcher
            .captures_iter(input)
            .map(|captures| groups(&captures))
            .collect::<Vec<_>>(),
        reference
            .captures_iter(input)
            .map(|captures| reference_groups(&captures))
            .collect::<Vec<_>>()
    );
    let mut locations = matcher.capture_locations();
    for &at in offsets {
        assert!(input.is_char_boundary(at));
        let expected = reference.find_at(input, at).map(|m| (m.start(), m.end()));
        assert_eq!(matcher.is_match_at(input, at), expected.is_some());
        assert_eq!(
            matcher.find_at(input, at).map(|m| (m.start(), m.end())),
            expected,
            "offset {at} for {:?}",
            matcher.as_str()
        );
        let captures = reference.captures_at(input, at);
        assert_eq!(
            matcher.captures_at(input, at).as_ref().map(groups),
            captures.as_ref().map(reference_groups)
        );
        assert_eq!(
            matcher
                .captures_read_at(&mut locations, input, at)
                .map(|m| (m.start(), m.end())),
            expected
        );
        if let Some(captures) = captures {
            assert_eq!(
                (0..locations.len())
                    .map(|index| locations.get(index))
                    .collect::<Vec<_>>(),
                reference_groups(&captures)
            );
        }
    }
    assert_eq!(
        matcher.replace_all(input, REPL),
        reference.replace_all(input, REPL)
    );
    assert_eq!(
        matcher.split(input).collect::<Vec<_>>(),
        reference.split(input).collect::<Vec<_>>()
    );
}

macro_rules! parity {
    ($name:ident, $pattern:literal) => {
        #[test]
        fn $name() {
            regex!(Matcher, $pattern, dialect = Rust);
            compare(&Matcher);
        }
    };
}

#[test]
fn excluded_markers_and_bracketed_zero_or_positive_minimum_tails() {
    compare(&Quoted);
}

parity!(
    wide_unicode_class_and_unseen_marker,
    r"(?:[^\s~;]~\{[^{}]*\}|[^\s~;])+"
);
parity!(long_tail_first, r"(?:[a-h]#ab|[a-h]#a|[a-h])+");
parity!(short_tail_first, r"(?:[a-h]#a|[a-h]#ab|[a-h])+");
parity!(
    bare_first_is_not_a_reordered_alternative,
    r"(?:[a-h]|[a-h]#ab)+"
);
parity!(
    repeated_branch_captures_keep_last_participation,
    r"(?:(?<key>[a-h])#\[(?<value>[^\[\]]*)\]|(?<bare>[a-h]))+"
);
parity!(
    nullable_outer_loop_preserves_empty_match_suppression,
    r"(?:[a-h]#ab|[a-h])*"
);
parity!(
    lazy_outer_loop_preserves_short_matches,
    r"(?:[a-h]#ab|[a-h])+?"
);
parity!(
    nullable_branch_is_not_a_mandatory_class,
    r"(?:[a-h]#ab|[a-h]?)+"
);

#[test]
fn one_join_unicode_class_has_oracle_operation_and_offset_parity() {
    compare(&OneJoin);
}

parity!(
    one_join_capture_histories_are_not_erased,
    r"(?:(?<left>[a-h]+)~(?<right>[a-h]+)|(?<bare>[a-h]))+"
);
parity!(
    one_join_bare_first_changes_partition,
    r"(?:[a-h]|[a-h]+~[a-h]+)+"
);
parity!(
    one_join_lazy_pair_is_not_a_greedy_run,
    r"(?:[a-h]+?~[a-h]+?|[a-h])+"
);
parity!(
    one_join_bounded_outer_preserves_repetition_limit,
    r"(?:[a-h]+~[a-h]+|[a-h]){1,2}"
);
parity!(
    one_join_nullable_outer_preserves_empty_matches,
    r"(?:[a-h]+~[a-h]+|[a-h])*"
);

#[test]
fn one_join_chains_partition_instead_of_accepting_unlimited_joins() {
    regex!(Colon, r"(?:[a-z]+:[a-z]+|[a-z])+", dialect = Rust);
    for (input, expected) in [
        ("a:b:c", vec![(0, 3), (4, 5)]),
        ("a:b:c:d", vec![(0, 3), (4, 7)]),
        ("a:b:c:d:e", vec![(0, 3), (4, 7), (8, 9)]),
    ] {
        assert_eq!(
            Colon
                .find_iter(input)
                .map(|m| (m.start(), m.end()))
                .collect::<Vec<_>>(),
            expected
        );
        assert_eq!(Colon.count(input), expected.len());
        compare_selected_offsets(&Colon, input, &[0, 1, 2, 3, input.len()]);
    }
}

#[test]
fn delimiter_prefilter_preserves_leftmost_start_greediness_and_captures() {
    compare(&Delimited);
}

parity!(
    lazy_delimiter_verifier_stays_lazy,
    r"(?<field>[^,]+?)(?<marker>;;)"
);
parity!(
    overlapping_marker_does_not_justify_disjoint_skip,
    r"(?<field>[a;]+);;"
);

#[test]
fn anchor_frontier_union_preserves_nullable_captures_and_final_newlines() {
    compare(&AnchorUnion);
}

parity!(
    unanchored_branch_prevents_anchor_only_skipping,
    r"(?m)(?:^ab+|cd+)"
);
parity!(
    nullable_branch_prevents_anchor_only_skipping,
    r"(?m)(?:^ab+|)"
);
parity!(
    crlf_anchor_frontier_with_capture_saves,
    r"(?mR)(?:(?<start>^)[ab]+|(?<end>$))"
);
parity!(
    exact_byte_width_unicode_alternatives,
    r"(?<unit>\x{e9}[ab]|\x{3bb}[cd])"
);
parity!(
    exact_width_boundaries_and_anchors,
    r"(?m)(?:\b(?<word>[ab]{3})\b|^(?<line>cde)$)"
);

#[test]
fn long_runs_cross_vector_and_scanner_boundaries_without_losing_offsets() {
    for size in [15, 16, 31, 32, 63, 64, 255, 256, 4095, 4096, 4097, 65_537] {
        for tail in [
            "#[]b",
            "#[unclosed",
            "#[x]b@'cc'",
            "~b~c~d",
            ";;",
            ";\u{e9};;",
        ] {
            let input = format!("\u{1f980}{}{tail}", "a".repeat(size));
            let offsets = [0, 4, size / 2 + 4, size + 4, input.len()];
            compare_selected_offsets(&Quoted, &input, &offsets);
            compare_selected_offsets(&OneJoin, &input, &offsets);
            compare_selected_offsets(&Delimited, &input, &offsets);
        }
    }
}

#[test]
fn large_fixed_state_program_preserves_captures_at_dense_accepts_and_late_misses() {
    compare(&LargeFixed);
    compare(&LargeFixedDfa);
    compare(&UnicodeFixedDfa);
    for size in [96, 97, 98, 193, 194, 195, 4096] {
        for tail in ["", "d", "e", "f"] {
            let input = format!("\u{e9}{}{tail}", "a".repeat(size));
            compare_selected_offsets(
                &LargeFixed,
                &input,
                &[0, 2, size / 2 + 2, size + 2, input.len()],
            );
            compare_selected_offsets(
                &LargeFixedDfa,
                &input,
                &[0, 2, size / 2 + 2, size + 2, input.len()],
            );
        }
    }
    let dense = format!("{}!", format!("{}d", "a".repeat(97)).repeat(64));
    compare_selected_offsets(&LargeFixed, &dense, &[0, 1, 97, 98, dense.len()]);
    compare_selected_offsets(&LargeFixedDfa, &dense, &[0, 1, 97, 98, dense.len()]);
}

#[test]
fn long_anchor_idle_gaps_do_not_skip_live_continuations() {
    for size in [31, 32, 4095, 4096, 4097] {
        for tail in ["\nabc\n", "\r\nabc\r\n", "\n!abc\n", "\nd", "\n"] {
            let input = format!("{}{tail}", "x".repeat(size));
            compare_selected_offsets(&AnchorUnion, &input, &[0, size / 2, size, input.len()]);
        }
    }
}

#[test]
fn shared_matchers_do_not_leak_count_or_capture_state_between_threads() {
    std::thread::scope(|scope| {
        let matcher = &OneJoin;
        let captured = &Delimited;
        for input in ["a~b~c~d~e", "\u{e9}~\u{4e2d}~a", "ab;;cd;;", ""] {
            scope.spawn(move || {
                for _ in 0..4 {
                    compare_selected_offsets(matcher, input, &[0, input.len()]);
                    compare_selected_offsets(captured, input, &[0, input.len()]);
                }
            });
        }
    });
}

#[test]
fn dense_onepass_and_accepting_heavy_dfa_keep_counts_and_capture_histories() {
    regex!(
        OnePass,
        r"a(?<optional>b)?(?<run>c)?z",
        dialect = Rust,
        force_backend = OnePass
    );
    regex!(
        CountDfa,
        r"(?<body>[a-c]{2,5})(?<tail>[de]?)",
        dialect = Rust,
        force_operation = CountDfa
    );
    compare(&OnePass);
    compare(&CountDfa);
    for repetitions in [1, 16, 257, 4096] {
        for unit in ["az", "abcz", "aacaz", "abcde!", "a\u{e9}abcz"] {
            let input = unit.repeat(repetitions);
            compare_selected_offsets(&OnePass, &input, &[0, unit.len(), input.len()]);
            compare_selected_offsets(&CountDfa, &input, &[0, unit.len(), input.len()]);
        }
    }
}

#[test]
fn offset_shortcuts_preserve_documented_errors_and_out_of_bounds_results() {
    fn assert_offsets<R: Regex>(matcher: &R) {
        let input = "\u{e9}a~b\u{1f980}cd;;";
        for at in (0..input.len()).filter(|&at| !input.is_char_boundary(at)) {
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                matcher.is_match_at(input, at)
            }))
            .expect_err("is_match_at rejects an interior UTF-8 byte");
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| matcher.find_at(input, at)))
                .expect_err("find_at rejects an interior UTF-8 byte");
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                matcher.captures_at(input, at)
            }))
            .expect_err("captures_at rejects an interior UTF-8 byte");
            let mut locations = matcher.capture_locations();
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                matcher.captures_read_at(&mut locations, input, at)
            }))
            .expect_err("captures_read_at rejects an interior UTF-8 byte");
        }
        for at in [input.len() + 1, usize::MAX] {
            assert!(!matcher.is_match_at(input, at));
            assert!(matcher.find_at(input, at).is_none());
            assert!(matcher.captures_at(input, at).is_none());
            let mut locations = matcher.capture_locations();
            assert!(
                matcher
                    .captures_read_at(&mut locations, input, at)
                    .is_none()
            );
        }
    }
    assert_offsets(&OneJoin);
    assert_offsets(&Quoted);
    assert_offsets(&Delimited);
    assert_offsets(&AnchorUnion);
}

#[test]
fn bounded_literal_expansion_keeps_depth_first_alternative_priority() {
    regex!(Matcher, r"(?:ab|aba){2,5}", dialect = Rust);
    let input = "\u{3bb}ababaababa~abab";
    let expected = vec![(2, 6), (7, 11), (13, 17)];
    let reference = regex::Regex::new(Matcher.as_str()).expect("shared syntax");
    assert_eq!(
        reference
            .find_iter(input)
            .map(|m| (m.start(), m.end()))
            .collect::<Vec<_>>(),
        expected
    );
    compare_selected_offsets(&Matcher, input, &[0, 2, 4, 6, 7, 11, 13, input.len()]);
    assert_eq!(Matcher.count(input), 3);
}

#[test]
fn bounded_lazy_cps_prefers_earlier_child_before_longer_later_alternative() {
    regex!(
        Matcher,
        r"(a|abc|b){0,2}?c",
        dialect = Rust,
        force_backend = Cps
    );
    let input = "abcc";
    let reference = regex::Regex::new(Matcher.as_str()).expect("shared syntax");
    let captures = reference.captures(input).expect("oracle match");
    assert_eq!(captures.get(0).map(|m| (m.start(), m.end())), Some((0, 3)));
    assert_eq!(captures.get(1).map(|m| m.as_str()), Some("b"));
    compare_selected_offsets(&Matcher, input, &[0, 1, 2, 3, 4]);
}

macro_rules! bounded_cps_parity {
    ($name:ident, $pattern:literal) => {
        #[test]
        fn $name() {
            regex!(Matcher, $pattern, dialect = Rust, force_backend = Cps);
            compare(&Matcher);
            for input in [
                "abc",
                "abcc",
                "ababac",
                "ababaababa~abab",
                "c",
                "ac",
                "bc",
                "\u{3bb}abcc\u{e9}abc",
                "aaaaaaaaac",
                "abababababc",
            ] {
                let offsets = input
                    .char_indices()
                    .map(|(at, _)| at)
                    .chain(core::iter::once(input.len()))
                    .collect::<Vec<_>>();
                compare_selected_offsets(&Matcher, input, &offsets);
            }
        }
    };
}

bounded_cps_parity!(bounded_captured_greedy_priority, r"(?<part>a|ab|b){0,3}c");
bounded_cps_parity!(bounded_captured_lazy_priority, r"(?<part>a|ab|b){0,3}?c");
bounded_cps_parity!(bounded_nullable_greedy_progress, r"(?<part>a?|b){1,3}c");
bounded_cps_parity!(bounded_nullable_lazy_progress, r"(?<part>a?|b){1,3}?c");
bounded_cps_parity!(
    bounded_capture_rollback,
    r"(?:(?<first>ab)|(?<second>a)){1,3}bc"
);
bounded_cps_parity!(
    bounded_unicode_capture_offsets,
    r"(?<part>\x{3bb}|a|\x{e9}){1,3}c"
);

#[test]
fn exact_possessive_repetition_does_not_reconsider_committed_children() {
    regex!(Automatic, r"(?:a|ab){2}+c", dialect = Pcre);
    regex!(Cps, r"(?:a|ab){2}+c", dialect = Pcre, force_backend = Cps);
    for input in ["abac", "\u{3bb}abac", "ababac"] {
        assert!(!Automatic.is_match(input), "{input:?}");
        assert!(!Cps.is_match(input), "{input:?}");
        assert_eq!(Automatic.count(input), 0);
        assert_eq!(Cps.count(input), 0);
        assert!(Automatic.captures(input).is_none());
        assert!(Cps.captures(input).is_none());
    }
    for input in ["aac", "xxaac", "\u{3bb}aac"] {
        assert_eq!(snap(&Automatic, input), snap(&Cps, input));
        assert_eq!(Automatic.count(input), 1);
    }
}

parity!(
    mixed_optional_anchor_must_keep_unanchored_starts,
    r"(?m)(?:^a?|b)"
);
parity!(
    absolute_anchor_union_must_keep_unanchored_starts,
    r"(?:\A|a)"
);
parity!(
    nullable_line_anchor_union_keeps_live_threads,
    r"(?m)(?:^(a?)|$(b?))"
);
parity!(
    folded_dfa_prefix_keeps_nonascii_equivalents,
    r"(?i)(?<word>k[ab]{2})"
);
parity!(
    optional_dfa_prefix_keeps_all_possible_starts,
    r"(?<word>a?[bc]{2})"
);

#[test]
fn unicode_run_minima_count_characters_not_utf8_bytes_across_long_gaps() {
    regex!(Two, r"[^\x00-\x7f]{2,}", dialect = Rust);
    regex!(Three, r"[^\x00-\x7f]{3,}", dialect = Rust);
    regex!(Seventeen, r"[^\x00-\x7f]{17,}", dialect = Rust);
    for gap in [0, 15, 16, 17, 31, 32, 33, 255, 4096, 65_537] {
        for run in [
            "\u{e9}",
            "\u{4e2d}",
            "\u{1f980}",
            "\u{e9}\u{301}",
            "\u{e9}\u{200d}\u{4e2d}",
            "\u{1f980}\u{1f980}\u{1f980}",
        ] {
            let input = format!("{}{run}!{}!{run}", "a".repeat(gap), run.repeat(17));
            let offsets = [0, gap, gap + run.len(), input.len()];
            compare_selected_offsets(&Two, &input, &offsets);
            compare_selected_offsets(&Three, &input, &offsets);
            compare_selected_offsets(&Seventeen, &input, &offsets);
        }
    }
}

#[test]
fn unequal_width_unicode_literals_keep_earliest_start_and_alternative_order() {
    regex!(Matcher, r"\x{e9}x|\x{3bb}ab|\x{4e2d}yzq", dialect = Rust);
    regex!(Overlapping, r"\x{e9}x|\x{e9}xy|\x{3bb}ab", dialect = Rust);
    for gap in [0, 15, 16, 31, 32, 63, 64, 255, 4096] {
        for suffix in [
            "\u{e9}x\u{3bb}ab\u{4e2d}yzq",
            "\u{4e2d}yzq\u{e9}xy\u{3bb}ab",
            "\u{e9}xy\u{e9}x\u{e9}",
            "\u{3bb}a\u{4e2d}yz!",
        ] {
            let input = format!("{}{suffix}", "~".repeat(gap));
            let offsets = input
                .char_indices()
                .map(|(at, _)| at)
                .filter(|&at| at >= gap.saturating_sub(1))
                .chain([0, input.len()])
                .collect::<Vec<_>>();
            compare_selected_offsets(&Matcher, &input, &offsets);
            compare_selected_offsets(&Overlapping, &input, &offsets);
        }
    }
}

#[test]
fn overlapping_bounded_suffixes_preserve_greedy_lazy_and_exact_bounds() {
    regex!(Greedy, r"[ab]{2,5}a", dialect = Rust);
    regex!(Lazy, r"[ab]{2,5}?a", dialect = Rust);
    regex!(Nullable, r"[ab]{0,3}a", dialect = Rust);
    regex!(Exact, r"[ab]{3}a", dialect = Rust);
    regex!(Captured, r"(?<body>[a-z]{3,7})(?<suffix>a)", dialect = Rust);
    for input in [
        "",
        "a",
        "aa",
        "aaa",
        "aaaa",
        "aaaaaaaaaaa~aaa",
        "abbbabaaaa",
        "bbbabb",
        "ababbbb",
        "abbb",
        "\u{e9}aaaa\u{3bb}ababa",
        "ab\u{e9}aaab\u{1f980}aaaaaaa",
        "bbbbbbbbbb",
    ] {
        let offsets = input
            .char_indices()
            .map(|(at, _)| at)
            .chain(core::iter::once(input.len()))
            .collect::<Vec<_>>();
        compare_selected_offsets(&Greedy, input, &offsets);
        compare_selected_offsets(&Lazy, input, &offsets);
        compare_selected_offsets(&Nullable, input, &offsets);
        compare_selected_offsets(&Exact, input, &offsets);
        compare_selected_offsets(&Captured, input, &offsets);
    }
}
