//! Independent public Count contracts for deterministic and record matchers.

use std::thread;

use regexity::{Regex, regex};
use std::panic;

regex!(Greedy, r"(?<whole>.*a.*b)", dialect = Rust);
regex!(
    GreedyForced,
    r"(?<whole>.*a.*b)",
    dialect = Rust,
    force_operation = CountDeterministic
);
regex!(Lazy, r"(.*?a.*?b)", dialect = Rust);
regex!(
    GreedyCompiled,
    r"(?<whole>.*a.*b)",
    dialect = Rust,
    force_backend = Dfa,
    force_operation = CountDeterministic
);
regex!(
    LazyCompiled,
    r"(.*?a.*?b)",
    dialect = Rust,
    force_backend = Dfa,
    force_operation = CountDeterministic
);
regex!(
    LazyForced,
    r"(.*?a.*?b)",
    dialect = Rust,
    force_operation = CountDeterministic
);
regex!(Ambiguous, r"((?:a|ab).*b)", dialect = Rust);
regex!(AmbiguousReversed, r"((?:ab|a).*?b)", dialect = Rust);
regex!(Unicode, r"(?<whole>.*\u{03bb}.*\u{754c})", dialect = Rust);
regex!(WordContext, r"(\b.*a.*b)", dialect = Rust);
regex!(
    WordContextForced,
    r"(\b.*a.*b)",
    dialect = Rust,
    force_operation = CountDeterministic
);
regex!(LineContext, r"(?m:^)(.*a.*b)$", dialect = Rust);
regex!(
    WordCompiled,
    r"(\b.*a.*b)",
    dialect = Rust,
    force_backend = Dfa,
    force_operation = CountDeterministic
);
regex!(Width, r"(.{2,4}a.{1,3}b)", dialect = Rust);
regex!(Nullable, r"(.*a.*b)?", dialect = Rust);
regex!(NullablePrefix, r"(https?://)?", dialect = Rust);
regex!(BoundedGreedy, r"(ab|aba){2,5}", dialect = Rust);
regex!(BoundedLazy, r"(a|abc|b){0,2}?c", dialect = Rust);
regex!(
    Record,
    r"\\ExecuteMetaData\[([^\]]+)\]\{([^}]+)\}",
    dialect = Rust
);
regex!(
    RecordWords,
    r"#define\s+(Q6_\w+)\s+__builtin_HEXAGON_(\w+)",
    dialect = Rust
);
regex!(Backreference, r"(a+)\1", dialect = Pcre);
regex!(AtomicExact, r"(?>a|ab){2}c", dialect = Pcre);
regex!(AtomicRun, r"(?>a*){2}a", dialect = Pcre);
regex!(Bytes, r"(?-u:(.*a.*b))", bytes, dialect = Rust);
regex!(
    BytesForced,
    r"(?-u:(.*a.*b))",
    bytes,
    dialect = Rust,
    force_operation = CountDeterministic
);
regex!(
    BytesCompiled,
    r"(?-u:(.*a.*b))",
    bytes,
    dialect = Rust,
    force_backend = Dfa,
    force_operation = CountDeterministic
);

fn check(matcher: &impl Regex, text: &str) {
    let reference = regex::Regex::new(matcher.as_str()).expect("explicit Rust oracle compiles");
    let expected: Vec<_> = reference.find_iter(text).map(|m| m.range()).collect();
    assert_eq!(
        matcher.count(text),
        expected.len(),
        "Count pattern {:?}, text {text:?}",
        matcher.as_str()
    );
    let found: Vec<_> = matcher.find_iter(text).map(|m| m.range()).collect();
    assert_eq!(
        found,
        expected,
        "Find pattern {:?}, text {text:?}",
        matcher.as_str()
    );
    assert_eq!(
        matcher.count(text),
        found.len(),
        "Count versus Find on {text:?}"
    );
}

fn samples() -> Vec<String> {
    let alphabet = ["a", "b", "c", " ", "\n", "\u{03bb}"];
    let mut texts = Vec::new();
    for width in 0..=4 {
        for mut ordinal in 0..alphabet.len().pow(width) {
            let mut text = String::new();
            for _ in 0..width {
                text.push_str(alphabet[ordinal % alphabet.len()]);
                ordinal /= alphabet.len();
            }
            texts.push(text);
        }
    }
    texts.extend([
        "ababaabb\nab\nabaabb".to_owned(),
        "\u{03bb}ab\u{754c}ab \u{03bb}ab\u{754c}".to_owned(),
        "x\u{0301}ab \u{1f642}ab\r\nab".to_owned(),
        "ababacabcabbcabc".to_owned(),
    ]);
    texts
}

#[test]
fn greedy_selected_and_forced_count_agree_with_leftmost_first_oracle() {
    for text in samples() {
        check(&Greedy, &text);
        check(&GreedyForced, &text);
        check(&GreedyCompiled, &text);
    }
}

#[test]
fn lazy_selected_and_forced_count_resume_at_each_match_end() {
    for text in samples() {
        check(&Lazy, &text);
        check(&LazyForced, &text);
        check(&LazyCompiled, &text);
    }
    assert_eq!(Lazy.count("ababab"), 3);
    assert_eq!(Greedy.count("ababab"), 1);
}

#[test]
fn ambiguous_alternation_order_preserves_nonoverlapping_match_ends() {
    for text in samples() {
        check(&Ambiguous, &text);
        check(&AmbiguousReversed, &text);
    }
}

#[test]
fn unicode_widths_and_multibyte_prefixes_preserve_count() {
    for text in [
        "",
        "\u{03bb}",
        "\u{03bb}\u{754c}",
        "\u{1f642}\u{03bb}x\u{754c}",
        "\u{03bb}\u{754c}\n\u{03bb}\u{754c}",
        "\u{754c}\u{03bb}",
        "\u{03bb}\u{754c}\u{03bb}\u{754c}",
        "\u{03bb}\n\u{754c}",
    ] {
        check(&Unicode, text);
    }
}

#[test]
fn unicode_word_context_quit_fallback_keeps_original_haystack() {
    for text in [
        "\u{00e9}ab",
        "\u{00e9} ab",
        "\u{1f642}ab",
        "xab",
        "ab \u{00e9}ab\nab",
        "\u{0301}ab",
        "\u{754c}\n ab",
        "\u{00e9}x\n\u{03bb}ab",
        "ab\n\u{03bb}ab\nab",
    ] {
        check(&WordContext, text);
        check(&WordContextForced, text);
    }
}

#[test]
fn line_and_start_context_are_not_rebased_after_a_match() {
    for text in [
        "",
        "ab",
        "ab\nab",
        "xab\nab",
        "\r\nab\r\nab",
        "\u{03bb}ab\nab\n",
    ] {
        check(&LineContext, text);
    }
    let text = "xab\nab";
    let reference = regex::Regex::new(LineContext.as_str()).expect("Rust oracle");
    for start in 0..=text.len() {
        assert_eq!(
            LineContext.find_at(text, start).map(|m| m.range()),
            reference.find_at(text, start).map(|m| m.range()),
            "start {start}"
        );
    }
}

#[test]
fn minimum_and_bounded_width_use_characters_not_byte_counts() {
    for text in [
        "",
        "ab",
        "xxaxb",
        "xxaxxb",
        "xxxxaxxxb",
        "xaxb",
        "\u{03bb}\u{754c}a\u{1f642}b",
        "\u{03bb}a\u{754c}b",
        "xxaxbxxaxb",
        "xxxxa\nb",
        "xxxxaxxxxb",
    ] {
        check(&Width, text);
    }
}

#[test]
fn nullable_matches_keep_empty_match_suppression_and_utf8_progress() {
    for text in [
        "",
        "x",
        "ab",
        "abab",
        "\u{00e9}",
        "\u{00e9}ab\u{1f642}",
        "ab\nab",
    ] {
        check(&Nullable, text);
        check(&NullablePrefix, text);
    }
    for text in ["http://https://", "xhttps://y", "\u{03bb}http://\u{754c}"] {
        check(&NullablePrefix, text);
    }
}

#[test]
fn bounded_greedy_priority_contract_is_preserved() {
    for text in samples() {
        check(&BoundedGreedy, &text);
    }
    for text in ["abab", "abaabab", "abababababab", "abaabaabababa"] {
        check(&BoundedGreedy, text);
    }
}

#[test]
fn bounded_lazy_alternation_priority_contract_is_preserved() {
    for text in samples() {
        check(&BoundedLazy, &text);
    }
    for text in ["abc", "abcabc", "abcc", "aabcc", "bcabc", "ababccabc"] {
        check(&BoundedLazy, text);
    }
}

#[test]
fn record_fields_require_delimiters_and_nonempty_contents() {
    for text in [
        "",
        r"\ExecuteMetaData[a]{b}",
        r"\ExecuteMetaData[]{b}",
        r"\ExecuteMetaData[a]{}",
        r"\ExecuteMetaData[a]{b",
        r"\ExecuteMetaData[a]x{b}",
        r"\ExecuteMetaData[a]junk]{b}",
        "\\ExecuteMetaData[\u{03bb}]{\u{754c}}",
        r"\ExecuteMetaData[a]{b}\ExecuteMetaData[c]{d}",
    ] {
        check(&Record, text);
    }
}

#[test]
fn record_unicode_words_and_whitespace_keep_complete_match_boundaries() {
    for text in [
        "",
        "#define Q6_a __builtin_HEXAGON_b",
        "#defineQ6_a __builtin_HEXAGON_b",
        "#define Q6_ __builtin_HEXAGON_b",
        "#define Q6_a __builtin_HEXAGON_",
        "#define\u{2003}Q6_\u{03bb}\u{2003}__builtin_HEXAGON_\u{754c}",
        "#define Q6_a __builtin_HEXAGON_b #define Q6_c __builtin_HEXAGON_d",
    ] {
        check(&RecordWords, text);
    }
}

#[test]
fn captures_are_unchanged_before_and_after_count_calls() {
    check_captures(&GreedyForced);
    check_captures(&GreedyCompiled);
}

fn check_captures(matcher: &impl Regex) {
    let text = "\u{1f642}ababb\nxab";
    let reference = regex::Regex::new(matcher.as_str()).expect("Rust oracle");
    for _ in 0..3 {
        check(matcher, text);
        let actual: Vec<Vec<_>> = matcher
            .captures_iter(text)
            .map(|caps| {
                (0..matcher.captures_len())
                    .map(|index| caps.get(index).map(|m| m.range()))
                    .collect()
            })
            .collect();
        let expected: Vec<Vec<_>> = reference
            .captures_iter(text)
            .map(|caps| caps.iter().map(|m| m.map(|m| m.range())).collect())
            .collect();
        assert_eq!(actual, expected);
        assert_eq!(
            matcher
                .captures(text)
                .expect("capture")
                .name("whole")
                .map(|m| m.range()),
            reference
                .captures(text)
                .expect("oracle capture")
                .name("whole")
                .map(|m| m.range())
        );
    }
}

#[test]
fn compiled_count_preserves_reusable_capture_locations_and_start_offsets() {
    let text = "\u{03bb}ababb\nab";
    let reference = regex::Regex::new(GreedyCompiled.as_str()).expect("Rust oracle");
    let mut actual = GreedyCompiled.capture_locations();
    let mut expected = reference.capture_locations();
    let starts: Vec<_> = text
        .char_indices()
        .map(|(index, _)| index)
        .chain([text.len()])
        .collect();
    for &start in starts.iter().chain(starts.iter().rev()) {
        check(&GreedyCompiled, text);
        let found = GreedyCompiled
            .captures_read_at(&mut actual, text, start)
            .map(|m| m.range());
        assert_eq!(
            found,
            reference
                .captures_read_at(&mut expected, text, start)
                .map(|m| m.range()),
            "start {start}"
        );
        // Capture buffers have no published contents when no match is returned.
        if found.is_some() {
            for group in 0..GreedyCompiled.captures_len() {
                assert_eq!(
                    actual.get(group),
                    expected.get(group),
                    "start {start}, group {group}"
                );
            }
        }
    }
}

#[expect(
    clippy::single_range_in_vec_init,
    reason = "the expected value contains one match range rather than the range's individual indices"
)]
#[test]
fn non_dfa_backreference_fallback_counts_without_changing_captures() {
    for (text, expected) in [
        ("", vec![]),
        ("a", vec![]),
        ("aaaaa", vec![0..4]),
        ("aabaa", vec![0..2, 3..5]),
    ] {
        let actual: Vec<_> = Backreference.find_iter(text).map(|m| m.range()).collect();
        assert_eq!(actual, expected, "{text:?}");
        assert_eq!(Backreference.count(text), expected.len(), "{text:?}");
    }
    assert_eq!(
        Backreference
            .captures("aaaaa")
            .expect("capture")
            .get(1)
            .map(|m| m.as_str()),
        Some("aa")
    );
}

#[expect(
    clippy::single_range_in_vec_init,
    reason = "the expected value contains one match range rather than the range's individual indices"
)]
#[test]
fn pcre_exact_atomic_repetition_uses_explicit_commitment_expectations() {
    for (text, expected) in [
        ("", vec![]),
        ("aac", vec![0..3]),
        ("abac", vec![]),
        ("aacaac", vec![0..3, 3..6]),
    ] {
        assert_eq!(
            AtomicExact
                .find_iter(text)
                .map(|m| m.range())
                .collect::<Vec<_>>(),
            expected,
            "{text:?}"
        );
        assert_eq!(AtomicExact.count(text), expected.len(), "{text:?}");
    }
    for text in ["", "a", "aa", "aaaa", "baaa"] {
        assert_eq!(AtomicRun.count(text), 0, "{text:?}");
        assert!(AtomicRun.find(text).is_none(), "{text:?}");
    }
}

#[test]
fn byte_count_preserves_invalid_utf8_and_nul_positions() {
    let reference = regex::bytes::Regex::new(Bytes.as_str()).expect("byte Rust oracle");
    for text in [
        &b""[..],
        b"\xffab",
        b"a\x80b\nab",
        b"\x00ab\x00ab",
        b"a\xff",
        b"\xc3ab\n\x80ab",
        b"abab",
        b"\xff\n",
    ] {
        let expected: Vec<_> = reference.find_iter(text).map(|m| m.range()).collect();
        assert_eq!(Bytes.count(text), expected.len(), "{text:?}");
        assert_eq!(BytesForced.count(text), expected.len(), "{text:?}");
        assert_eq!(BytesCompiled.count(text), expected.len(), "{text:?}");
        assert_eq!(
            BytesForced
                .find_iter(text)
                .map(|m| m.range())
                .collect::<Vec<_>>(),
            expected,
            "{text:?}"
        );
    }
}

#[test]
fn native_seed_dense_and_sparse_4097_byte_inputs_are_regressions_not_the_oracle() {
    let mut dense = "ab".repeat(2048);
    dense.push('a');
    let sparse = format!("{}ab", "x".repeat(4095));
    let miss = "a".repeat(4097);
    for text in [dense, sparse, miss] {
        assert_eq!(text.len(), 4097);
        check(&Greedy, &text);
        check(&GreedyForced, &text);
        check(&LazyForced, &text);
        check(&GreedyCompiled, &text);
        check(&LazyCompiled, &text);
    }
}

#[test]
fn compiled_dfa_unicode_quit_fallback_preserves_boundary_semantics() {
    for text in [
        "\u{00e9}ab",
        "\u{00e9} ab",
        "\u{1f642}ab",
        "ab\n\u{03bb}ab\nab",
        "\u{0301}ab",
        "\u{754c}\n ab",
    ] {
        check(&WordCompiled, text);
    }
}

#[test]
fn valid_start_offsets_preserve_absolute_utf8_and_word_context() {
    let text = "\u{00e9}ab \u{1f642}ab\nab";
    let reference = regex::Regex::new(WordContextForced.as_str()).expect("Rust oracle");
    for start in text
        .char_indices()
        .map(|(index, _)| index)
        .chain([text.len()])
    {
        assert_eq!(
            WordContextForced.find_at(text, start).map(|m| m.range()),
            reference.find_at(text, start).map(|m| m.range()),
            "start {start}"
        );
    }
}

#[test]
fn invalid_utf8_start_panics_as_documented() {
    {
        panic::catch_unwind(|| GreedyForced.find_at("\u{00e9}ab", 1))
            .expect_err("operation must reject the invalid input");
    };
}

#[test]
fn past_end_start_returns_no_match_as_documented() {
    for start in [5, usize::MAX] {
        assert!(GreedyForced.find_at("ab", start).is_none(), "start {start}");
        assert!(
            GreedyForced.captures_at("ab", start).is_none(),
            "start {start}"
        );
    }
}

#[test]
fn concurrent_count_calls_have_no_shared_search_state() {
    thread::scope(|scope| {
        let mut workers = Vec::new();
        for _ in 0..4 {
            workers.push(scope.spawn(|| {
                for text in ["ab\nab", "\u{00e9}ab\nab", "ababab", ""] {
                    check(&GreedyForced, text);
                    check(&LazyForced, text);
                    check(&WordContextForced, text);
                }
            }));
        }
        for worker in workers {
            worker.join().expect("independent Count thread");
        }
    });
}
