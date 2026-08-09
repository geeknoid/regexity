#![allow(missing_docs, reason = "test code")]

use std::thread;

use regexity::{Regex, regex};

include!("../../support/nullable_expression8.rs");

macro_rules! corpus_matchers {
    ($pattern:literal) => {
        regex!(Corpus, $pattern, dialect = Rust);
        regex!(ByteCorpus, $pattern, bytes, dialect = Rust);
    };
}

nullable_expression8!(corpus_matchers);

regex!(
    Priority,
    r"(?P<first>ab[0-9]+)|(?P<second>ac[a-z]+)|(?P<empty>)|(?P<late>z+)",
    dialect = Rust
);
regex!(
    SharedPrefix,
    r"(?P<digits>ab[0-9]+)|(?P<letters>ab[a-z]+)|(?P<empty>)|(?P<late>z+)",
    dialect = Rust
);
regex!(Adjacent, r"(ab|())", dialect = Rust);
regex!(Anchored, r"(^ab\pL+|())", dialect = Rust);
regex!(
    Context,
    r"(?P<word>\bab\pL+)|(?P<line>(?m:^ac[a-z]+))|()|(?P<late>zz)",
    dialect = Rust
);
regex!(FoldLeading, r"((?i:s)\w+|(?i:k)[0-9]+|())", dialect = Rust);
regex!(PartialPrefix, r"(a(?i:s)\w+|b\pL+|())", dialect = Rust);
regex!(NullableLoop, r"(a*|ab[0-9]+|())", dialect = Rust);
regex!(EmptyFirst, r"()|ab[0-9]+|cd[a-z]+", dialect = Rust);
regex!(
    IndexedContext,
    r"(^ab\w+|\bac[0-9]+|())",
    dialect = Rust,
    force_backend = Nfa
);
regex!(
    IndexedPartial,
    r"(a(?i:s)\w+|bb[0-9]+|())",
    dialect = Rust,
    force_backend = Nfa
);
regex!(
    IndexedAfterEmpty,
    r"(ab\w+|cd[0-9]+|(?P<empty>)|(?i:s)\w+)",
    dialect = Rust,
    force_backend = Nfa
);
regex!(
    IndexedFold,
    r"((?i:s)\w+|ab[0-9]+|())",
    dialect = Rust,
    force_backend = Nfa
);
regex!(
    IndexedLoop,
    r"(a*|ab\w+|())",
    dialect = Rust,
    force_backend = Nfa
);

macro_rules! oracle {
    ($name:ident, $haystack:ty, $reference:ty) => {
        fn $name(
            compiled: &impl Regex<$haystack>,
            reference: &$reference,
            text: &$haystack,
            offsets: &[usize],
        ) {
            let spans: Vec<_> = reference.find_iter(text).map(|m| m.range()).collect();
            assert_eq!(compiled.count(text), spans.len(), "{text:?}");
            assert_eq!(
                compiled.count_span_bytes(text),
                spans.iter().map(|range| range.len()).sum::<usize>(),
                "{text:?}"
            );
            assert_eq!(
                compiled
                    .find_iter(text)
                    .map(|m| m.range())
                    .collect::<Vec<_>>(),
                spans,
                "{text:?}"
            );
            assert_eq!(
                compiled
                    .captures_iter(text)
                    .map(|caps| (0..caps.len())
                        .map(|id| caps.get(id).map(|m| m.range()))
                        .collect::<Vec<_>>())
                    .collect::<Vec<_>>(),
                reference
                    .captures_iter(text)
                    .map(|caps| caps
                        .iter()
                        .map(|m| m.map(|m| m.range()))
                        .collect::<Vec<_>>())
                    .collect::<Vec<_>>(),
                "{text:?}"
            );
            let mut storage = compiled.capture_locations();
            for &from in offsets.iter().chain(offsets.iter().rev()) {
                let expected = reference.find_at(text, from).map(|m| m.range());
                assert_eq!(compiled.find_at(text, from).map(|m| m.range()), expected);
                assert_eq!(compiled.is_match_at(text, from), expected.is_some());
                assert_eq!(
                    compiled
                        .captures_read_at(&mut storage, text, from)
                        .map(|m| m.range()),
                    expected
                );
                let expected_captures = reference.captures_at(text, from).map(|caps| {
                    caps.iter()
                        .map(|m| m.map(|m| m.range()))
                        .collect::<Vec<_>>()
                });
                assert_eq!(
                    compiled.captures_at(text, from).map(|caps| (0..caps.len())
                        .map(|id| caps.get(id).map(|m| m.range()))
                        .collect::<Vec<_>>()),
                    expected_captures
                );
                if let Some(captures) = expected_captures {
                    assert_eq!(
                        (0..storage.len())
                            .map(|id| storage.get(id).map(|(start, end)| start..end))
                            .collect::<Vec<_>>(),
                        captures
                    );
                }
            }
        }
    };
}

oracle!(text_parity, str, regex::Regex);
oracle!(byte_parity, [u8], regex::bytes::Regex);

fn cases(compiled: &impl Regex<str>, texts: &[&str]) {
    let reference = regex::Regex::new(compiled.as_str())
        .expect("test fixture must compile or produce the expected match");
    for text in texts {
        let offsets: Vec<_> = text
            .char_indices()
            .map(|(at, _)| at)
            .chain([text.len()])
            .collect();
        text_parity(compiled, &reference, text, &offsets);
    }
}

#[test]
fn natural_corpus_prefix_hits_and_misses_preserve_all_public_operations() {
    assert_eq!(Corpus.as_str().len(), 802);
    assert!(!Corpus.as_str().contains("(?x"));
    cases(
        &Corpus,
        &[
            "",
            "a",
            "\n",
            "\n ",
            "\n                ",
            " #",
            " # only n is allowed",
            "\n                abc",
            "\n                n                              ",
            "\u{e9}\n \u{4e2d} #\u{1f980}",
            Corpus.as_str(),
        ],
    );
}

#[test]
fn natural_corpus_prefix_hit_retains_a_real_higher_priority_consuming_branch() {
    let hit = format!("\n{}\t{}", " ".repeat(16), " ".repeat(20));
    let doubled = format!("{hit}{hit}");
    let surrounded = format!("x{hit}!");
    cases(&Corpus, &[&hit, &doubled, &surrounded]);
    assert_eq!(
        Corpus
            .find(&hit)
            .expect("test fixture must compile or produce the expected match")
            .range(),
        0..hit.len()
    );
    assert_eq!(Corpus.count(&hit), 1);
    assert_eq!(Corpus.count_span_bytes(&hit), hit.len());
    assert_eq!(
        Corpus
            .captures(&hit)
            .expect("test fixture must compile or produce the expected match")
            .name("WHITESPACES")
            .expect("test fixture must compile or produce the expected match")
            .range(),
        17..18
    );
    assert_eq!(Corpus.count(&doubled), 2);
    assert_eq!(Corpus.count_span_bytes(&doubled), 2 * hit.len());
}

#[test]
fn exact_indexed_route_controls_preserve_original_context_and_partial_validation() {
    cases(
        &IndexedContext,
        &[
            "",
            "xab\u{e9}",
            "ab\u{e9}",
            "xac7",
            " ac7",
            "x\nac7",
            "\u{e9}abx",
        ],
    );
    cases(
        &IndexedPartial,
        &[
            "",
            "a",
            "a!",
            "a\u{17f}word",
            "aS\u{212a}",
            "bb7",
            "bb!",
            "\u{e9}asx",
        ],
    );
    cases(
        &IndexedAfterEmpty,
        &[
            "",
            "ab\u{e9}",
            "cd7",
            "sword",
            "\u{17f}word",
            "ab!cd7",
            "xxabz",
        ],
    );
    assert_eq!(IndexedContext.count("xab\u{e9}"), 5);
    assert_eq!(IndexedContext.count_span_bytes("xab\u{e9}"), 0);
    assert_eq!(IndexedAfterEmpty.count_span_bytes("\u{17f}word"), 0);
}

#[test]
fn exact_indexed_decline_controls_keep_fold_and_nullable_loop_priority() {
    cases(
        &IndexedFold,
        &["", "\u{17f}word", "S\u{212a}", "ab7", "ab!", "x\u{17f}word"],
    );
    cases(&IndexedLoop, &["", "aaa", "abword", "xabword", "\u{e9}aaa"]);
    assert_eq!(IndexedFold.count_span_bytes("\u{17f}word"), 6);
    assert_eq!(IndexedLoop.count_span_bytes("aaa"), 3);
}

#[test]
fn missing_or_incomplete_prefix_uses_empty_only_after_earlier_alternatives_fail() {
    cases(
        &Priority,
        &[
            "",
            "a",
            "ab",
            "ab!",
            "ab7",
            "ac",
            "acword",
            "z",
            "ab7acwordz",
        ],
    );
    cases(
        &SharedPrefix,
        &["", "ab", "ab!", "ab7", "abc", "ab7abc", "zz"],
    );
    let captures = Priority
        .captures("ab7")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        captures
            .name("first")
            .expect("test fixture must compile or produce the expected match")
            .range(),
        0..3
    );
    assert!(captures.name("empty").is_none());
    assert_eq!(
        Priority
            .find("z")
            .expect("test fixture must compile or produce the expected match")
            .range(),
        0..0
    );
    assert_eq!(
        SharedPrefix
            .captures("abc")
            .expect("test fixture must compile or produce the expected match")
            .name("letters")
            .expect("test fixture must compile or produce the expected match")
            .range(),
        0..3
    );
}

#[test]
fn adjacent_empty_after_a_consuming_match_is_suppressed() {
    cases(
        &Adjacent,
        &["", "ab", "abab", "ab\u{e9}", "xab\u{e9}", "aba"],
    );
    assert_eq!(Adjacent.count("ab\u{e9}"), 2);
    assert_eq!(Adjacent.count_span_bytes("ab\u{e9}"), 2);
    assert_eq!(
        Adjacent
            .find_iter("ab\u{e9}")
            .map(|m| m.range())
            .collect::<Vec<_>>(),
        vec![0..2, 4..4]
    );
}

#[test]
fn necessary_prefix_does_not_reslice_away_anchors_or_word_boundaries() {
    cases(
        &Anchored,
        &["ab\u{e9}", "xab\u{e9}", "\nab\u{e9}", "ab", ""],
    );
    cases(
        &Context,
        &[
            "xab\u{e9}",
            " ab\u{e9}",
            "xacword",
            "\nacword",
            "x\nacword",
            "",
        ],
    );
    assert_eq!(Anchored.count("xab\u{e9}"), 5);
    assert_eq!(Anchored.count_span_bytes("xab\u{e9}"), 0);
    assert_eq!(
        Context
            .find_at("xab\u{e9}", 1)
            .expect("test fixture must compile or produce the expected match")
            .range(),
        1..1
    );
    assert_eq!(
        Context
            .find_at(" ab\u{e9}", 1)
            .expect("test fixture must compile or produce the expected match")
            .range(),
        1..5
    );
}

#[test]
fn leading_fold_sets_cannot_exclude_long_s_or_kelvin_sign() {
    cases(
        &FoldLeading,
        &[
            "",
            "sabc",
            "Sabc",
            "\u{17f}abc",
            "k7",
            "K7",
            "\u{212a}7",
            "\u{17f}",
            "\u{212a}!",
        ],
    );
    assert_eq!(
        FoldLeading
            .find("\u{17f}abc")
            .expect("test fixture must compile or produce the expected match")
            .range(),
        0..5
    );
    assert_eq!(
        FoldLeading
            .find("\u{212a}7")
            .expect("test fixture must compile or produce the expected match")
            .range(),
        0..4
    );
}

#[test]
fn partial_literal_prefix_does_not_replace_validation_of_the_remaining_branch() {
    cases(
        &PartialPrefix,
        &[
            "",
            "a",
            "a!",
            "asword",
            "a\u{17f}word",
            "aS\u{212a}",
            "b\u{e9}",
            "b7",
            "xa\u{17f}abc",
        ],
    );
}

#[test]
fn nullable_loop_is_not_a_pure_empty_fallback_and_first_empty_keeps_priority() {
    cases(&NullableLoop, &["", "aaa", "ab7", "baaa", "\u{e9}aaa"]);
    cases(&EmptyFirst, &["", "ab7", "cdword", "\u{e9}", "ab7cdword"]);
    assert_eq!(NullableLoop.count_span_bytes("aaa"), 3);
    assert_eq!(EmptyFirst.count_span_bytes("ab7"), 0);
    assert_eq!(EmptyFirst.count("ab7"), 4);
}

#[test]
fn scalar_and_raw_byte_empty_advancement_have_distinct_contracts() {
    let reference = regex::bytes::RegexBuilder::new(ByteCorpus.as_str())
        .unicode(false)
        .build()
        .expect("test fixture must compile or produce the expected match");
    for bytes in [
        b"".as_slice(),
        b"\xc3\xa9",
        b"\xff",
        b"\xff\n \x80 #",
        b"\xf0\x9f\x80",
        b"\n\n",
    ] {
        byte_parity(
            &ByteCorpus,
            &reference,
            bytes,
            &(0..=bytes.len()).collect::<Vec<_>>(),
        );
    }
    assert_eq!(Corpus.count("\u{e9}"), 2);
    assert_eq!(ByteCorpus.count(b"\xc3\xa9"), 3);
    assert_eq!(ByteCorpus.count_span_bytes(b"\xc3\xa9"), 0);
}

#[test]
fn long_empty_runs_keep_state_across_prefix_hits_and_length_boundaries() {
    let reference = regex::Regex::new(Corpus.as_str())
        .expect("test fixture must compile or produce the expected match");
    for length in [0, 1, 31, 32, 33, 4095, 4096, 4097, 65_535, 65_536, 65_537] {
        for suffix in ["", "\n ", " #", "\u{e9}\n \u{4e2d} #"] {
            let text = format!("{}{suffix}", "x".repeat(length));
            text_parity(
                &Corpus,
                &reference,
                &text,
                &[0, length / 2, length, text.len()],
            );
        }
    }
}

#[test]
fn exhaustive_short_inputs_preserve_order_priority_and_captures() {
    let reference = regex::Regex::new(Priority.as_str())
        .expect("test fixture must compile or produce the expected match");
    let alphabet = ["a", "b", "7", "\n", "\u{e9}"];
    for length in 0..=6 {
        for mut index in 0..alphabet.len().pow(length) {
            let mut text = String::new();
            for _ in 0..length {
                text.push_str(alphabet[index % alphabet.len()]);
                index /= alphabet.len();
            }
            text_parity(&Priority, &reference, &text, &[]);
        }
    }
}

#[test]
fn repeated_and_concurrent_calls_do_not_share_mutable_count_frontiers() {
    thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                for _ in 0..4 {
                    cases(&Corpus, &["", "\n ", " #", "\u{e9}\n \u{1f980}", "no lf"]);
                    cases(&Priority, &["ab7", "", "acword", "z", "a", "ab!"]);
                }
            });
        }
    });
}
