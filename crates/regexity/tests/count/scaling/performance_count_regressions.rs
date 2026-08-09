//! Count regressions for corpus patterns that previously scaled pathologically.

use std::ops::Range;

use regexity::{Regex, regex};

type CountCase<'a> = (fn(&str) -> usize, &'a str);

regex!(UnicodeDigitRuns, r"\d+");
regex!(GreekLetterRuns, r"\p{Greek}+");
regex!(GreekLetterRunsMinTwo, r"\p{Greek}{2,}");
regex!(InexactPrefixClass, r"Q[A-Z]|JK[A-Z]");
regex!(AnchoredAlternation, r"^(foo|bar)+$");
regex!(GreedyAnyLiteral, r".*QZXJKVBP");
regex!(GreedyNegatedRangeAlternation, r".*[^A-Z]|[A-Z]");
regex!(
    BoundedAsciiLetterContext,
    r"[A-Za-z]{10}\s+[\s\S]{0,100}Result[\s\S]{0,100}\s+[A-Za-z]{10}",
    bytes
);
regex!(EndAnchoredClassLiteral, r"[a-z]+_END\z");
regex!(RepeatedAssignmentTokens, r#"(?:\w="[^"]*"|\w=\w|\w)+"#);
regex!(SplitWordRuns, r"[\w+.-]+:?\w+");
regex!(
    UnicodeWordToken,
    r"[^\r\n\p{L}\p{N}]?[\p{Lu}\p{Lt}\p{Lm}\p{Lo}\p{M}]*[\p{Ll}\p{Lm}\p{Lo}\p{M}]+(?i:'s|'t|'re|'ve|'m|'ll|'d)?"
);
regex!(NullableUrlPrefix, r"(?:[a-z][a-z0-9+.-]*://)?(?:[^@/]+@)?");
regex!(CapturedClassGrammar, r"(\w+)(\((\d+)(,(\d+))?\))?( (\w+))?");
regex!(
    UnicodeTokenizer,
    r"<\|startoftext\|>|<\|endoftext\|>|'s|'t|'re|'ve|'m|'ll|'d|[\p{L}]+|[\p{N}]|[^\s\p{L}\p{N}]+"
);
regex!(BoundaryIdentifier, r"\b([A-Za-z_]\w*)\b");
regex!(BoundaryHyphenatedWords, r"\b[\w-]+\b");
regex!(BoundaryDollarIdentifiers, r"\b[a-z][\w$]*\b");
regex!(UnicodeBoundaryWords, r"\b\w+\b");
regex!(UnicodeBoundaryWordsMinTwo, r"\b\w{2,}\b");
regex!(UnicodeBoundaryWordsMinTwelve, r"\b\w{12,}\b");
regex!(AsciiBoundaryWords, r"(?-u:\b[0-9A-Za-z_]+\b)");
regex!(AsciiBoundaryWordsMinTwelve, r"(?-u:\b[0-9A-Za-z_]{12,}\b)");
regex!(AsciiBoundaryWordsBytes, r"\b[0-9A-Za-z_]+\b", bytes);
regex!(
    AsciiBoundaryWordsMinTwelveBytes,
    r"\b[0-9A-Za-z_]{12,}\b",
    bytes
);
regex!(AsciiBoundaryWordsMinTwo, r"\b[a-z]{2,}\b");
regex!(IdentifierRuns, r"[A-Za-z_]\w*");
regex!(DollarIdentifierRuns, r"[$A-Za-z_][\w$]*");
regex!(
    SegmentedLetterNumberRuns,
    r"[\p{L}\p{N}]+(?:['’\-][\p{L}\p{N}]+)*"
);
regex!(AnchoredIdentifier, r"\A[a-zA-Z_]\w*[!?=]?\z");
regex!(
    AnchoredDottedIdentifier,
    r"^[\p{L}\p{Nl}_][\p{L}\p{Nl}\p{Nd}\p{Pc}\p{Mn}\p{Mc}\p{Cf}_]*(?:\.[\p{L}\p{Nl}_][\p{L}\p{Nl}\p{Nd}\p{Pc}\p{Mn}\p{Mc}\p{Cf}_]*)*$"
);
regex!(AnchoredDomain, r"^(?:[-\w]+[.])*[-\w]+$");
regex!(AnchoredWordSegments, r"^\w+(?:[.-]\w+)*$");
regex!(BandedCapturedSuffix, r"apps/([\w-]+)[\\/]?$");
regex!(
    CapturedEndSuffix,
    r"(\d{20})\.(json|checkpoint(\.\d+)?\.parquet)$"
);
regex!(
    AnchoredFunctionDeclaration,
    r"^\s*(?:async\s*)?(?:\([^)]*?\)|[\w$_]+)\s*(?::[^=]+)?=>|^\s*(?:async\s+)?function(?:\s+[\w$]+)?\s*\("
);
regex!(
    AnchoredIdentifierAlternation,
    r"^(?:[@_]?[A-Z]+[a-z][A-Za-z_$@0-9]*|\w+_t\b)"
);
regex!(
    LetterSuffixAlternation,
    r#"(?i)(\b(ERROR|ERR|FATAL|PANIC|EXCEPTION|TRACEBACK|FAIL|FAILED|FAILURE|WARN|WARNING)\b|[A-Za-z]+Error\b|[A-Za-z]+Exception\b|^\s+at\s|^\s+File "|\.go:\d+|:\d+:\d+:|^\s*--->|caused by|\bexit status [1-9])"#
);

#[test]
fn unicode_class_runs_count_maximal_matches() {
    let haystacks = ["", "abc", "12 abc ٣٤", "１２x34", "a1b22c٣٣٣d"];
    let reference = regex::Regex::new(r"\d+").expect("reference pattern compiles");
    for haystack in haystacks {
        assert_eq!(
            UnicodeDigitRuns.count(haystack),
            reference.find_iter(haystack).count(),
            "{haystack:?}"
        );
    }
}

#[test]
fn unicode_only_class_runs_reject_ascii_without_missing_mixed_text() {
    let long_ascii = "a".repeat(65_536);
    let cases: &[CountCase<'_>] = &[
        (
            |haystack: &str| GreekLetterRuns.count(haystack),
            r"\p{Greek}+",
        ),
        (
            |haystack: &str| GreekLetterRunsMinTwo.count(haystack),
            r"\p{Greek}{2,}",
        ),
    ];
    for &(count, pattern) in cases {
        let reference = regex::Regex::new(pattern).expect("reference pattern compiles");
        for haystack in [
            "",
            "hello world",
            "αβγ",
            "ascii αβγ tail Ω",
            "a αβ aβγ Ωω",
            &long_ascii,
        ] {
            assert_eq!(
                count(haystack),
                reference.find_iter(haystack).count(),
                "{pattern:?} on {haystack:?}"
            );
        }
    }
}

#[test]
fn inexact_prefix_class_alternation_preserves_count_priority() {
    let reference = regex::Regex::new(r"Q[A-Z]|JK[A-Z]").expect("reference pattern compiles");
    let repeated = "QZ".repeat(1024);
    for haystack in [
        "",
        "~~~~~",
        "QZ JKQ JQ QA JKA QX",
        "QJKQJKQ",
        "QJKA",
        &repeated,
    ] {
        assert_eq!(
            InexactPrefixClass.count(haystack),
            reference.find_iter(haystack).count(),
            "{haystack:?}"
        );
    }
}

#[test]
fn greedy_any_literal_counts_matching_lines() {
    let reference = regex::Regex::new(r".*QZXJKVBP").expect("reference pattern compiles");
    for haystack in [
        "",
        "QZXJKVBP",
        "xQZXJKVBPxQZXJKVBP",
        "xQZXJKVBP\nmiss\nQZXJKVBP",
        "QZXJKVBP\n",
    ] {
        assert_eq!(
            GreedyAnyLiteral.count(haystack),
            reference.find_iter(haystack).count(),
            "{haystack:?}"
        );
    }
}

#[test]
fn greedy_negated_range_alternation_preserves_leftmost_priority() {
    let pattern = r".*[^A-Z]|[A-Z]";
    let reference = regex::Regex::new(pattern).expect("reference pattern compiles");
    for haystack in [
        "",
        "A",
        "AAAA",
        "AAA!",
        "!AAA",
        "AA!AAA",
        "AAA\n",
        "AAA\nBBB",
        "\n\n",
        "éAAA",
        &"A".repeat(65_536),
    ] {
        assert_eq!(
            GreedyNegatedRangeAlternation.count(haystack),
            reference.find_iter(haystack).count(),
            "{haystack:?}"
        );
    }
}

#[test]
fn bounded_ascii_letter_context_preserves_greedy_windows() {
    let pattern = r"[A-Za-z]{10}\s+[\s\S]{0,100}Result[\s\S]{0,100}\s+[A-Za-z]{10}";
    let reference = regex::bytes::RegexBuilder::new(pattern)
        .unicode(false)
        .build()
        .expect("reference pattern compiles");
    for haystack in [
        &b""[..],
        &b"abcdefghij Result klmnopqrst"[..],
        &b"0123456789 Result klmnopqrst"[..],
        &b"abcdefghij \t before Result after \n klmnopqrst"[..],
        &b"abcdefghij Result xxx Result klmnopqrst"[..],
        &b"abcdefghij Result klmnopqrst abcdefghij Result klmnopqrst"[..],
        &b"abcdefghij                                                           \
            Result                                                           klmnopqrst"[..],
    ] {
        assert_eq!(
            BoundedAsciiLetterContext.count(haystack),
            reference.find_iter(haystack).count(),
            "{haystack:?}"
        );
    }
}

#[test]
fn anchored_alternation_count_is_zero_or_one() {
    let reference = regex::Regex::new(r"^(foo|bar)+$").expect("reference pattern compiles");
    for haystack in ["", "foo", "barfoo", "xfoo", "foo\n", &"a".repeat(65_536)] {
        assert_eq!(
            AnchoredAlternation.count(haystack),
            reference.find_iter(haystack).count(),
            "{haystack:?}"
        );
    }
}

#[test]
fn end_anchored_class_literal_count_checks_the_suffix_boundary() {
    let reference = regex::Regex::new(r"[a-z]+_END\z").expect("reference pattern compiles");
    for haystack in [
        "",
        "_END",
        "a_END",
        "1_END",
        "prefix a_END",
        "a_END\n",
        &format!("{}{}", "a".repeat(65_536), "_END"),
    ] {
        assert_eq!(
            EndAnchoredClassLiteral.count(haystack),
            reference.find_iter(haystack).count(),
            "{haystack:?}"
        );
    }
}

#[test]
fn whole_run_and_nullable_count_fast_paths_preserve_match_counts() {
    let cases: &[CountCase<'_>] = &[
        (
            |haystack| RepeatedAssignmentTokens.count(haystack),
            r#"(?:\w="[^"]*"|\w=\w|\w)+"#,
        ),
        (|haystack| SplitWordRuns.count(haystack), r"[\w+.-]+:?\w+"),
        (
            |haystack| UnicodeWordToken.count(haystack),
            r"[^\r\n\p{L}\p{N}]?[\p{Lu}\p{Lt}\p{Lm}\p{Lo}\p{M}]*[\p{Ll}\p{Lm}\p{Lo}\p{M}]+(?i:'s|'t|'re|'ve|'m|'ll|'d)?",
        ),
        (
            |haystack| NullableUrlPrefix.count(haystack),
            r"(?:[a-z][a-z0-9+.-]*://)?(?:[^@/]+@)?",
        ),
    ];
    let alphabet = ["a", "0", ":", "/", "@", "é"];
    let mut haystacks = vec![String::new()];
    for _ in 0..5 {
        let prior = haystacks.clone();
        haystacks.extend(prior.iter().flat_map(|prefix| {
            alphabet
                .iter()
                .map(move |suffix| format!("{prefix}{suffix}"))
        }));
    }

    for (count, pattern) in cases {
        let reference = regex::Regex::new(pattern).expect("reference pattern compiles");
        for haystack in &haystacks {
            assert_eq!(
                count(haystack),
                reference.find_iter(haystack).count(),
                "{pattern:?} on {haystack:?}"
            );
        }
    }
}

#[test]
fn captured_class_and_tokenizer_counts_scale_without_changing_answers() {
    let cases: &[CountCase<'_>] = &[
        (
            |haystack| CapturedClassGrammar.count(haystack),
            r"(\w+)(\((\d+)(,(\d+))?\))?( (\w+))?",
        ),
        (
            |haystack| UnicodeTokenizer.count(haystack),
            r"<\|startoftext\|>|<\|endoftext\|>|'s|'t|'re|'ve|'m|'ll|'d|[\p{L}]+|[\p{N}]|[^\s\p{L}\p{N}]+",
        ),
    ];
    let haystacks = [
        String::new(),
        "word(12,3) qualifier".to_owned(),
        "hello 123 !!! Мир".to_owned(),
        "a".repeat(65_536),
    ];

    for (count, pattern) in cases {
        let reference = regex::Regex::new(pattern).expect("reference pattern compiles");
        for haystack in &haystacks {
            assert_eq!(
                count(haystack),
                reference.find_iter(haystack).count(),
                "{pattern:?} on {} bytes",
                haystack.len()
            );
        }
    }
}

#[test]
fn boundary_identifier_runs_preserve_unicode_word_semantics() {
    let pattern = r"\b([A-Za-z_]\w*)\b";
    let reference = regex::Regex::new(pattern).expect("reference pattern compiles");
    for haystack in [
        "",
        "alpha beta_2 3gamma",
        "éclair ascii δelta",
        "_leading trailing_",
        &"a".repeat(65_536),
    ] {
        assert_eq!(
            BoundaryIdentifier.count(haystack),
            reference.find_iter(haystack).count(),
            "{haystack:?}"
        );
    }
}

#[test]
fn boundary_class_runs_with_nonword_separators_preserve_counts() {
    let cases: &[CountCase<'_>] = &[
        (
            |haystack| BoundaryHyphenatedWords.count(haystack),
            r"\b[\w-]+\b",
        ),
        (
            |haystack| BoundaryDollarIdentifiers.count(haystack),
            r"\b[a-z][\w$]*\b",
        ),
    ];
    for (count, pattern) in cases {
        let reference = regex::Regex::new(pattern).expect("reference pattern compiles");
        for haystack in [
            "",
            "alpha beta-gamma -- delta",
            "-leading trailing- --",
            "alpha$ beta$$gamma $delta",
            "éclair-δelta ascii",
            &"a".repeat(65_536),
        ] {
            assert_eq!(
                count(haystack),
                reference.find_iter(haystack).count(),
                "{pattern:?} on {haystack:?}"
            );
        }
    }
}

#[expect(
    clippy::type_complexity,
    reason = "the test matrix records optional match spans and their capture or callback data explicitly"
)]
#[test]
fn boundary_single_class_runs_preserve_unicode_and_minimum_width() {
    let cases: &[(fn(&str) -> usize, fn(&str) -> Option<Range<usize>>, &str)] = &[
        (
            |haystack| UnicodeBoundaryWords.count(haystack),
            |haystack| {
                UnicodeBoundaryWords
                    .find(haystack)
                    .map(|matched| matched.range())
            },
            r"\b\w+\b",
        ),
        (
            |haystack| UnicodeBoundaryWordsMinTwo.count(haystack),
            |haystack| {
                UnicodeBoundaryWordsMinTwo
                    .find(haystack)
                    .map(|matched| matched.range())
            },
            r"\b\w{2,}\b",
        ),
        (
            |haystack| UnicodeBoundaryWordsMinTwelve.count(haystack),
            |haystack| {
                UnicodeBoundaryWordsMinTwelve
                    .find(haystack)
                    .map(|matched| matched.range())
            },
            r"\b\w{12,}\b",
        ),
        (
            |haystack| AsciiBoundaryWords.count(haystack),
            |haystack| {
                AsciiBoundaryWords
                    .find(haystack)
                    .map(|matched| matched.range())
            },
            r"(?-u:\b[0-9A-Za-z_]+\b)",
        ),
        (
            |haystack| AsciiBoundaryWordsMinTwelve.count(haystack),
            |haystack| {
                AsciiBoundaryWordsMinTwelve
                    .find(haystack)
                    .map(|matched| matched.range())
            },
            r"(?-u:\b[0-9A-Za-z_]{12,}\b)",
        ),
        (
            |haystack| AsciiBoundaryWordsMinTwo.count(haystack),
            |haystack| {
                AsciiBoundaryWordsMinTwo
                    .find(haystack)
                    .map(|matched| matched.range())
            },
            r"\b[a-z]{2,}\b",
        ),
    ];
    for (count, find, pattern) in cases {
        let reference = regex::Regex::new(pattern).expect("reference pattern compiles");
        for haystack in [
            "",
            "a",
            "русский мир",
            "é x 字-ру",
            "a\u{200d}b",
            "a1",
            "abcdefghijkl",
            "абвгдежзийкл",
        ] {
            assert_eq!(
                count(haystack),
                reference.find_iter(haystack).count(),
                "{pattern:?} on {haystack:?}"
            );
            assert_eq!(
                find(haystack),
                reference.find(haystack).map(|matched| matched.range()),
                "{pattern:?} on {haystack:?}"
            );
        }
    }
}

#[expect(
    clippy::type_complexity,
    reason = "the test matrix records optional match spans and their capture or callback data explicitly"
)]
#[test]
fn byte_boundary_word_runs_preserve_offsets_and_counts() {
    let cases: &[(fn(&[u8]) -> usize, fn(&[u8]) -> Option<Range<usize>>, &str)] = &[
        (
            |bytes| AsciiBoundaryWordsBytes.count(bytes),
            |bytes| {
                AsciiBoundaryWordsBytes
                    .find(bytes)
                    .map(|matched| matched.range())
            },
            r"\b[0-9A-Za-z_]+\b",
        ),
        (
            |bytes| AsciiBoundaryWordsMinTwelveBytes.count(bytes),
            |bytes| {
                AsciiBoundaryWordsMinTwelveBytes
                    .find(bytes)
                    .map(|matched| matched.range())
            },
            r"\b[0-9A-Za-z_]{12,}\b",
        ),
    ];
    for (count, find, pattern) in cases {
        let reference = regex::bytes::RegexBuilder::new(pattern)
            .unicode(false)
            .build()
            .expect("reference pattern compiles");
        for bytes in [
            &b""[..],
            &b"a\xff abc123_xyz"[..],
            &b"abcdefghijkl abc"[..],
            &b"\xffabcdefghijkl\x80abc"[..],
            "é abc字_123".as_bytes(),
        ] {
            assert_eq!(
                count(bytes),
                reference.find_iter(bytes).count(),
                "{pattern:?} on {bytes:?}"
            );
            assert_eq!(
                find(bytes),
                reference.find(bytes).map(|matched| matched.range()),
                "{pattern:?} on {bytes:?}"
            );
        }
    }
}

#[expect(
    clippy::type_complexity,
    reason = "the test matrix records optional match spans and their capture or callback data explicitly"
)]
#[test]
fn distinct_first_class_runs_preserve_counts() {
    let cases: &[(
        fn(&str) -> usize,
        fn(&str) -> Vec<Range<usize>>,
        fn(&str, usize) -> Option<Range<usize>>,
        &str,
    )] = &[
        (
            |haystack| IdentifierRuns.count(haystack),
            |haystack| {
                IdentifierRuns
                    .find_iter(haystack)
                    .map(|matched| matched.range())
                    .collect()
            },
            |haystack, from| {
                IdentifierRuns
                    .find_at(haystack, from)
                    .map(|matched| matched.range())
            },
            r"[A-Za-z_]\w*",
        ),
        (
            |haystack| DollarIdentifierRuns.count(haystack),
            |haystack| {
                DollarIdentifierRuns
                    .find_iter(haystack)
                    .map(|matched| matched.range())
                    .collect()
            },
            |haystack, from| {
                DollarIdentifierRuns
                    .find_at(haystack, from)
                    .map(|matched| matched.range())
            },
            r"[$A-Za-z_][\w$]*",
        ),
    ];
    for (count, find_iter, find_at, pattern) in cases {
        let reference = regex::Regex::new(pattern).expect("reference pattern compiles");
        for haystack in [
            "",
            "alpha beta_2 3gamma",
            "$name $$value 12tail",
            "éclair ascii δelta",
            &"a".repeat(65_536),
        ] {
            assert_eq!(
                count(haystack),
                reference.find_iter(haystack).count(),
                "{pattern:?} on {haystack:?}"
            );
            assert_eq!(
                find_iter(haystack),
                reference
                    .find_iter(haystack)
                    .map(|matched| matched.range())
                    .collect::<Vec<_>>(),
                "{pattern:?} on {haystack:?}"
            );
            let middle = haystack
                .char_indices()
                .map(|(index, _)| index)
                .find(|&index| index >= haystack.len() / 2)
                .unwrap_or(haystack.len());
            for from in [0, middle, haystack.len()] {
                assert_eq!(
                    find_at(haystack, from),
                    reference
                        .find_at(haystack, from)
                        .map(|matched| matched.range()),
                    "{pattern:?} on {haystack:?} from {from}"
                );
            }
        }
    }
}

#[test]
fn class_segments_preserve_counts() {
    let pattern = r"[\p{L}\p{N}]+(?:['’\-][\p{L}\p{N}]+)*";
    let reference = regex::Regex::new(pattern).expect("reference pattern compiles");
    for haystack in [
        "",
        "alpha beta-gamma",
        "don't l’esprit trailing-",
        "123-456 -- 789",
        "éclair-δelta",
        &"a".repeat(65_536),
    ] {
        assert_eq!(
            SegmentedLetterNumberRuns.count(haystack),
            reference.find_iter(haystack).count(),
            "{haystack:?}"
        );
    }
}

#[test]
fn anchored_class_segments_preserve_counts() {
    let cases: &[CountCase<'_>] = &[
        (
            |haystack| AnchoredIdentifier.count(haystack),
            r"\A[a-zA-Z_]\w*[!?=]?\z",
        ),
        (
            |haystack| AnchoredDottedIdentifier.count(haystack),
            r"^[\p{L}\p{Nl}_][\p{L}\p{Nl}\p{Nd}\p{Pc}\p{Mn}\p{Mc}\p{Cf}_]*(?:\.[\p{L}\p{Nl}_][\p{L}\p{Nl}\p{Nd}\p{Pc}\p{Mn}\p{Mc}\p{Cf}_]*)*$",
        ),
        (
            |haystack| AnchoredDomain.count(haystack),
            r"^(?:[-\w]+[.])*[-\w]+$",
        ),
        (
            |haystack| AnchoredWordSegments.count(haystack),
            r"^\w+(?:[.-]\w+)*$",
        ),
    ];
    for (count, pattern) in cases {
        let reference = regex::Regex::new(pattern).expect("reference pattern compiles");
        for haystack in [
            "",
            "identifier",
            "identifier!",
            "one.two_3",
            "one-two.three",
            "éclair.δelta",
            "one..two",
            &"a".repeat(65_536),
        ] {
            assert_eq!(
                count(haystack),
                reference.find_iter(haystack).count(),
                "{pattern:?} on {haystack:?}"
            );
        }
    }
}

#[test]
fn banded_captured_suffix_preserves_counts() {
    let pattern = r"apps/([\w-]+)[\\/]?$";
    let reference = regex::Regex::new(pattern).expect("reference pattern compiles");
    for haystack in [
        "",
        "apps/example",
        "prefix apps/example/",
        "apps/example\\",
        "apps/invalid!",
        &"a".repeat(65_536),
        &" ".repeat(65_536),
    ] {
        assert_eq!(
            BandedCapturedSuffix.count(haystack),
            reference.find_iter(haystack).count(),
            "{haystack:?}"
        );
    }
}

#[test]
fn mandatory_branch_guards_preserve_anchored_and_suffix_counts() {
    let cases: &[CountCase<'_>] = &[
        (
            |haystack| CapturedEndSuffix.count(haystack),
            r"(\d{20})\.(json|checkpoint(\.\d+)?\.parquet)$",
        ),
        (
            |haystack| AnchoredFunctionDeclaration.count(haystack),
            r"^\s*(?:async\s*)?(?:\([^)]*?\)|[\w$_]+)\s*(?::[^=]+)?=>|^\s*(?:async\s+)?function(?:\s+[\w$]+)?\s*\(",
        ),
        (
            |haystack| AnchoredIdentifierAlternation.count(haystack),
            r"^(?:[@_]?[A-Z]+[a-z][A-Za-z_$@0-9]*|\w+_t\b)",
        ),
    ];
    let haystacks = [
        String::new(),
        "a".repeat(65_536),
        "12345678901234567890.json".to_owned(),
        "async (value) =>".to_owned(),
        "Identifier".to_owned(),
        "value_t".to_owned(),
    ];

    for (count, pattern) in cases {
        let reference = regex::Regex::new(pattern).expect("reference pattern compiles");
        for haystack in &haystacks {
            assert_eq!(
                count(haystack),
                reference.find_iter(haystack).count(),
                "{pattern:?} on {haystack:?}"
            );
        }
    }
}

#[test]
fn long_letter_runs_count_from_their_final_window() {
    let reference =
        regex::Regex::new(r#"(?i)(\b(ERROR|ERR|FATAL|PANIC|EXCEPTION|TRACEBACK|FAIL|FAILED|FAILURE|WARN|WARNING)\b|[A-Za-z]+Error\b|[A-Za-z]+Exception\b|^\s+at\s|^\s+File "|\.go:\d+|:\d+:\d+:|^\s*--->|caused by|\bexit status [1-9])"#).expect("reference pattern compiles");
    let mut haystacks = Vec::new();
    for unit in ["Exception", "Error", "xyzError", "Warning", "abc"] {
        for tail in [
            "",
            " ",
            "Error",
            "Exception ",
            "x.go:12",
            " caused by Error\n",
            "ERROR",
        ] {
            for repeats in [20, 57, 300] {
                let run = unit.repeat(repeats);
                haystacks.push(format!("{run}{tail}"));
                haystacks.push(format!("{run}{tail} Fatal {run}Exception"));
            }
        }
    }
    let alphabet = b"ExceptionErrorFATALwarnXYZ  .:1\n";
    let mut seed = 0x9e37_79b9_u32;
    for _ in 0..200 {
        let mut text = String::from("QwertyuiopAsdfgh");
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let len = 64 + (seed >> 16) as usize % 2000;
        // Letters dominate so that runs grow past the synchronizing window.
        let any_share = 1 + (seed >> 8) as usize % 8;
        while text.len() < len {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let pick = (seed >> 16) as usize;
            let byte = if pick % 16 >= any_share {
                alphabet[pick / 16 % 26]
            } else {
                alphabet[pick / 16 % alphabet.len()]
            };
            text.push(char::from(byte));
        }
        haystacks.push(text);
    }
    for haystack in &haystacks {
        assert_eq!(
            LetterSuffixAlternation.count(haystack),
            reference.find_iter(haystack).count(),
            "{haystack:?}"
        );
    }
}
