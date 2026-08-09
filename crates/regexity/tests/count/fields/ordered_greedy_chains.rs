//! Independent semantic coverage for greedy, ordered exact-slice chains.

#![allow(missing_docs, reason = "integration test fixtures")]

use std::thread;

use core::iter;
use regexity::{Regex, regex};

regex!(Unequal, r".*ax.*long_marker", dialect = Rust);
regex!(
    FourSlices,
    r"(?s).*q.*seventeen_letters.*uv.*terminal_marker.*",
    dialect = Rust
);
regex!(Overlap, r".*aba.*bab.*ababa", dialect = Rust);
regex!(Line, r".*aba.*bab", dialect = Rust);
regex!(PipeLine, r"\|(?P<var>.*)\|", dialect = Rust);
regex!(BracketLine, r"\[(.*)\]", dialect = Rust);
regex!(Global, r"(?s).*aba.*bab", dialect = Rust);
regex!(ClassLine, r"[^\n]*aba[^\n]*bab[^\n]*", dialect = Rust);
regex!(ClassGlobal, r"[\s\S]*aba[\s\S]*bab[\s\S]*", dialect = Rust);
regex!(ScopedGlobal, r"(?s:.*)aba(?s:.*)bab(?s:.*)", dialect = Rust);
regex!(MixedScopes, r"(?s:.*)aba(?-s:.*)bab", dialect = Rust);
regex!(
    UnicodeSlices,
    ".*\u{03bb}\u{732b}.*\u{00e9}.*\u{1f4a1}.*",
    dialect = Rust
);
regex!(
    Captured,
    r"(?P<head>.*)(?P<first>aba)(?P<middle>.*)(?P<last>bab)(?P<tail>.*)",
    dialect = Rust
);
regex!(Guarded, r"\b.*aba.*bab\b", dialect = Rust);
regex!(InnerGuard, r".*\baba.*bab\b", dialect = Rust);
regex!(Lazy, r".*?aba.*?bab", dialect = Rust);
regex!(Bounded, r".*aba.{0,2}bab", dialect = Rust);
regex!(Nullable, r"(?:.*aba.*bab)?", dialect = Rust);
regex!(LiteralNewline, ".*aba\n.*bab", dialect = Rust);
regex!(AtomicLeading, r"(?>.*)aba.*bab", dialect = Pcre);
regex!(AtomicFirst, r"(?>.*aba).*bab", dialect = Pcre);
regex!(TerminalPossessive, r".*aba.*bab.*+", dialect = Pcre);
regex!(
    ForcedLine,
    r".*aba.*bab",
    dialect = Rust,
    force_operation = CountDfa
);
regex!(
    ForcedClassGlobal,
    r"[\s\S]*aba[\s\S]*bab[\s\S]*",
    dialect = Rust,
    force_operation = CountDfa
);
regex!(
    ForcedCaptured,
    r"(?P<head>.*)(?P<first>aba)(?P<middle>.*)(?P<last>bab)(?P<tail>.*)",
    dialect = Rust,
    force_operation = CountDfa
);
regex!(
    ForcedDeterministic,
    r".*aba.*bab",
    dialect = Rust,
    force_backend = CountDeterministic
);
regex!(
    DirectUnequal,
    r".*ax.*long_marker",
    dialect = Rust,
    force_backend = Dfa
);
regex!(
    DirectOverlap,
    r".*aba.*bab.*ababa",
    dialect = Rust,
    force_backend = Dfa
);
regex!(
    DirectGlobal,
    r"[\s\S]*aba[\s\S]*bab",
    dialect = Rust,
    force_backend = Dfa
);
regex!(
    DirectUnicode,
    ".*\u{03bb}\u{732b}.*\u{00e9}.*\u{1f4a1}",
    dialect = Rust,
    force_backend = Dfa
);
regex!(
    ConcurrentDirect,
    r"[^\n]*xy[^\n]*long_closure",
    dialect = Rust,
    force_backend = Dfa
);

#[test]
fn greedy_line_pairs_preserve_greediness_empty_fields_and_unicode() {
    let pipe = regex::Regex::new(r"\|(?P<var>.*)\|")
        .expect("test fixture must compile or produce the expected match");
    let bracket = regex::Regex::new(r"\[(.*)\]")
        .expect("test fixture must compile or produce the expected match");
    for text in [
        "",
        "|",
        "||",
        "||||",
        "|one||two|",
        "|one\n|two|",
        "|one|\n|two|",
        "|\n|",
        "|\r|",
        "|界🙂\u{2028}|",
        "[]",
        "[[]]",
        "[one][two]",
        "[one\n[two]",
        "|one| [界] |\n|two| [🙂]",
    ] {
        for padding in [0, 31, 32, 63, 64, 256, 4096] {
            let padded = format!("{}{text}", "!".repeat(padding));
            check(&PipeLine, &pipe, &padded);
            check(&BracketLine, &bracket, &padded);
        }
    }
}

fn check<R: Regex<str>>(ours: &R, reference: &regex::Regex, haystack: &str) {
    let context = || format!("pattern={:?} haystack={haystack:?}", ours.as_str());
    let expected: Vec<_> = reference.find_iter(haystack).map(|m| m.range()).collect();
    let actual: Vec<_> = ours.find_iter(haystack).map(|m| m.range()).collect();
    assert_eq!(actual, expected, "find_iter {}", context());
    assert_eq!(ours.count(haystack), expected.len(), "count {}", context());
    assert_eq!(
        ours.count(haystack),
        actual.len(),
        "count/iter {}",
        context()
    );
    assert_eq!(
        ours.count_span_bytes(haystack),
        expected.iter().map(core::ops::Range::len).sum::<usize>(),
        "span bytes {}",
        context()
    );
    assert_eq!(
        ours.find(haystack).map(|m| m.range()),
        expected.first().cloned(),
        "find {}",
        context()
    );
    assert_eq!(
        ours.is_match(haystack),
        !expected.is_empty(),
        "{}",
        context()
    );
    let expected_captures: Vec<Vec<_>> = reference
        .captures_iter(haystack)
        .map(|caps| caps.iter().map(|m| m.map(|m| m.range())).collect())
        .collect();
    let actual_captures: Vec<Vec<_>> = ours
        .captures_iter(haystack)
        .map(|caps| {
            (0..caps.len())
                .map(|i| caps.get(i).map(|m| m.range()))
                .collect()
        })
        .collect();
    assert_eq!(
        actual_captures,
        expected_captures,
        "captures_iter {}",
        context()
    );
    assert_eq!(
        ours.captures(haystack).map(|caps| caps.overall().range()),
        expected.first().cloned(),
        "captures {}",
        context()
    );

    let mut locations = ours.capture_locations();
    for from in haystack
        .char_indices()
        .map(|(i, _)| i)
        .chain(iter::once(haystack.len()))
    {
        let expected = reference.find_at(haystack, from).map(|m| m.range());
        assert_eq!(
            ours.find_at(haystack, from).map(|m| m.range()),
            expected,
            "find_at from={from} {}",
            context()
        );
        assert_eq!(
            ours.is_match_at(haystack, from),
            expected.is_some(),
            "is_match_at from={from} {}",
            context()
        );
        let expected = reference.captures_at(haystack, from).map(|caps| {
            caps.iter()
                .map(|m| m.map(|m| m.range()))
                .collect::<Vec<_>>()
        });
        let actual = ours.captures_at(haystack, from).map(|caps| {
            (0..caps.len())
                .map(|i| caps.get(i).map(|m| m.range()))
                .collect::<Vec<_>>()
        });
        assert_eq!(actual, expected, "captures_at from={from} {}", context());
        let overall = ours
            .captures_read_at(&mut locations, haystack, from)
            .map(|m| m.range());
        assert_eq!(
            overall,
            expected.as_ref().and_then(|caps| caps[0].clone()),
            "captures_read_at from={from} {}",
            context()
        );
        if let Some(expected) = expected {
            let actual: Vec<_> = (0..ours.captures_len())
                .map(|i| locations.get(i).map(|(start, end)| start..end))
                .collect();
            assert_eq!(actual, expected, "capture locations {}", context());
        }
    }
    assert!(ours.find_at(haystack, haystack.len() + 1).is_none());
}

fn check_inputs<R: Regex<str>>(ours: &R, inputs: &[&str]) {
    let reference = regex::Regex::new(ours.as_str()).expect("Rust oracle pattern");
    for haystack in inputs {
        check(ours, &reference, haystack);
    }
}

#[test]
fn arbitrary_unequal_slices_and_four_slice_order() {
    check_inputs(
        &Unequal,
        &[
            "",
            "ax",
            "long_marker",
            "long_markerax",
            "axlong_marker",
            "axaxlong_markerlong_marker",
            "ax\nlong_marker",
            "xax---long_marker!",
        ],
    );
    check_inputs(
        &FourSlices,
        &[
            "",
            "qseventeen_lettersuvterminal_marker",
            "qseventeen_lettersuv",
            "uvterminal_markerqseventeen_letters",
            "q\nseventeen_letters\r\nuvterminal_marker!",
            "qseventeen_lettersquvterminal_markeruvterminal_marker",
        ],
    );
}

#[test]
fn overlapping_keywords_must_consume_distinct_ordered_occurrences() {
    check_inputs(
        &Overlap,
        &[
            "",
            "ababababa",
            "abababababa",
            "ababababababa",
            "aba bab ababa",
            "ababa",
            "bababa",
            "ababa bab ababa",
            "aba bab ababa bab ababa",
            "aba\nbab ababa\naba bab ababa",
            "ababa\naba bab\nababa",
        ],
    );
}

#[test]
fn exhaustive_small_alphabet_checks_restart_and_last_greedy_endpoint() {
    let line_oracle = regex::Regex::new(Line.as_str()).expect("line oracle");
    let overlap_oracle = regex::Regex::new(Overlap.as_str()).expect("overlap oracle");
    // Enumerate all short words, not a sampled list of successful chains.
    for len in 0..=8 {
        for bits in 0..(1usize << len) {
            let word: String = (0..len)
                .map(|shift| if bits & (1 << shift) == 0 { 'a' } else { 'b' })
                .collect();
            check(&Line, &line_oracle, &word);
            check(&Overlap, &overlap_oracle, &word);
        }
    }
}

#[test]
fn line_global_and_class_derived_gaps_respect_mixed_newlines() {
    for separator in ["", "\n", "\r", "\r\n", "\n\r", "\u{0085}", "\u{2028}"] {
        let input = format!("aba{separator}bab{separator}aba---bab{separator}");
        check_inputs(&Line, &[&input]);
        check_inputs(&Global, &[&input]);
        check_inputs(&ClassLine, &[&input]);
        check_inputs(&ClassGlobal, &[&input]);
    }
    assert_eq!(Line.count("ababab\nababab\r\nababab"), 3);
    assert_eq!(Global.count("ababab\nababab\r\nababab"), 1);
}

#[test]
fn scoped_flags_apply_to_each_gap_not_to_the_outer_pattern() {
    let inputs = [
        "",
        "ababab",
        "aba\nbab",
        "aba\nbab\naba bab",
        "aba\naba bab\nbab",
        "aba\r\nbab",
        "aba bab\naba",
    ];
    check_inputs(&ScopedGlobal, &inputs);
    check_inputs(&MixedScopes, &inputs);
    assert_eq!(ScopedGlobal.count("aba\nbab"), 1);
    assert_eq!(MixedScopes.count("aba\nbab"), 0);
}

#[test]
fn multibyte_slices_and_non_ascii_gap_text_preserve_byte_spans() {
    let first = "\u{03bb}\u{732b}";
    let middle = "\u{00e9}";
    let last = "\u{1f4a1}";
    for separator in ["", "!", "\u{4e2d}", "\r", "\n", "\r\n", "\u{2028}"] {
        let input =
            format!("{last}{first}{separator}{middle}{separator}{last} {first}{middle}{last}");
        check_inputs(&UnicodeSlices, &[&input]);
        check_inputs(&DirectUnicode, &[&input]);
    }
    check_inputs(&UnicodeSlices, &["", "\u{03bb}", "\u{00e9}\u{1f4a1}"]);
}

#[test]
fn captures_keep_last_feasible_greedy_groups_not_existence_witnesses() {
    check_inputs(
        &Captured,
        &[
            "",
            "ababab",
            "aba bab aba bab trailing",
            "aba\nbab",
            "aba bab\naba bab tail",
            "\u{732b}aba---bab---aba---bab\u{00e9}",
        ],
    );
    let caps = Captured.captures("aba bab aba bab tail").expect("chain");
    assert_eq!(caps.name_text("head"), Some("aba bab "));
    assert_eq!(caps.name_text("first"), Some("aba"));
    assert_eq!(caps.name_text("middle"), Some(" "));
    assert_eq!(caps.name_text("last"), Some("bab"));
    assert_eq!(caps.name_text("tail"), Some(" tail"));
}

#[test]
fn unicode_word_guards_remain_semantically_active() {
    let mut inputs = Vec::new();
    for prefix in ["", "!", "_", "\u{00e9}", "\u{732b}", "\u{0301}"] {
        for suffix in ["", "!", "_", "\u{00e9}", "\u{732b}", "\u{0301}"] {
            inputs.push(format!("{prefix}aba bab{suffix}"));
        }
    }
    for input in inputs {
        check_inputs(&Guarded, &[&input]);
        check_inputs(&InnerGuard, &[&input]);
    }
}

#[test]
fn lazy_bounded_nullable_and_literal_newline_fallbacks_keep_progress() {
    let inputs = [
        "",
        "a",
        "aba",
        "bab",
        "ababab",
        "aba bab aba bab",
        "aba---bab",
        "aba\nbab",
        "\n",
        "\r\n",
        "\u{732b}aba bab\u{00e9}",
    ];
    check_inputs(&Lazy, &inputs);
    check_inputs(&Bounded, &inputs);
    check_inputs(&Nullable, &inputs);
    check_inputs(&LiteralNewline, &inputs);
}

#[test]
fn atomic_gaps_cannot_be_treated_as_backtrackable_existence_checks() {
    for input in ["", "ababab", "aba bab", "aba bab\naba bab", "aba\nbab"] {
        assert_eq!(AtomicLeading.count(input), 0, "{input:?}");
        assert!(AtomicLeading.find(input).is_none(), "{input:?}");
        assert!(AtomicLeading.captures(input).is_none(), "{input:?}");
    }
    for (input, expected) in [
        ("", None),
        ("aba bab", Some(0..7)),
        ("aba bab aba", None),
        ("aba bab aba bab", Some(0..15)),
    ] {
        assert_eq!(
            AtomicFirst.find(input).map(|m| m.range()),
            expected,
            "{input:?}"
        );
        assert_eq!(
            AtomicFirst.count(input),
            usize::from(expected.is_some()),
            "{input:?}"
        );
        assert_eq!(
            AtomicFirst
                .captures(input)
                .map(|caps| caps.overall().range()),
            expected,
            "{input:?}"
        );
    }
}

#[test]
fn absolute_terminal_possessive_gap_has_the_same_spans_as_a_greedy_tail() {
    // With no following assertion, capture, or literal, committing the last
    // wildcard cannot discard a continuation. Earlier gaps still backtrack.
    let reference = regex::Regex::new(r".*aba.*bab.*").expect("equivalent greedy oracle");
    for input in [
        "",
        "aba",
        "ababab",
        "aba bab trailing",
        "aba bab aba",
        "aba bab\naba bab",
        "aba\nbab",
        "aba\r\nbab",
        "\u{732b}aba---bab\u{00e9}",
    ] {
        check(&TerminalPossessive, &reference, input);
    }
}

#[test]
fn long_gap_and_absent_suffix_boundaries() {
    let reference = regex::Regex::new(Unequal.as_str()).expect("oracle");
    for len in [0, 1, 7, 31, 32, 63, 64, 127, 128, 511, 512] {
        let gap = "x".repeat(len);
        for input in [
            format!("{gap}ax{gap}long_marker{gap}"),
            format!("{gap}long_marker{gap}ax{gap}"),
            format!("ax{gap}\nlong_marker\nax{gap}long_marker"),
        ] {
            check(&Unequal, &reference, &input);
        }
    }
}

#[test]
fn shared_count_finders_are_safe_under_concurrent_public_operations() {
    thread::scope(|scope| {
        for worker in 0..8 {
            scope.spawn(move || {
                let reference = regex::Regex::new(ConcurrentDirect.as_str()).expect("oracle");
                for len in 0..16 {
                    let input = format!(
                        "{}xy\nlong_closure{}xy long_closure",
                        "x".repeat(worker),
                        "!".repeat(len)
                    );
                    check(&ConcurrentDirect, &reference, &input);
                }
            });
        }
    });
}

#[test]
fn forced_count_families_preserve_all_find_and_capture_operations() {
    let inputs = [
        "",
        "ababa",
        "ababab",
        "aba bab aba bab",
        "aba\nbab",
        "aba bab\naba bab",
        "\u{732b}aba---bab---aba---bab\u{00e9}",
    ];
    check_inputs(&ForcedLine, &inputs);
    check_inputs(&ForcedClassGlobal, &inputs);
    check_inputs(&ForcedCaptured, &inputs);
    check_inputs(&ForcedDeterministic, &inputs);
}

#[test]
fn admitted_dfa_chain_counters_match_oracle_spans_and_greedy_endpoints() {
    check_inputs(
        &DirectUnequal,
        &[
            "",
            "ax",
            "axlong_marker",
            "ax ax long_marker long_marker",
            "ax\nlong_marker\naxlong_marker",
            "\u{732b}ax---long_marker\u{00e9}",
        ],
    );
    check_inputs(
        &DirectGlobal,
        &["", "ababa", "ababab", "aba\nbab", "aba bab\naba bab"],
    );
    let reference = regex::Regex::new(DirectOverlap.as_str()).expect("oracle");
    for len in 0..=8 {
        for bits in 0..(1usize << len) {
            let word: String = (0..len)
                .map(|shift| if bits & (1 << shift) == 0 { 'a' } else { 'b' })
                .collect();
            let input = format!("{word}aba bab ababa{word}\n{word}");
            check(&DirectOverlap, &reference, &input);
        }
    }
}
