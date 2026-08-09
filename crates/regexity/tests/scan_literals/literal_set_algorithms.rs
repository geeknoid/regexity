//! Independent semantic witnesses for the frozen PR20 literal optimizations.

use std::thread;

use regexity::_private::helpers::{
    CiFoldedLiteralSet, LiteralSet, SetPrefilter, count_folded_bare_suffix_literals,
    count_folded_punctuated_literals,
};
use regexity::{Regex, RegexSet, regex, regex_set};

fn expression(patterns: &[&str]) -> String {
    patterns
        .iter()
        .map(|pattern| regex::escape(pattern))
        .collect::<Vec<_>>()
        .join("|")
}

fn byte_oracle(patterns: &[&str]) -> regex::bytes::Regex {
    regex::bytes::RegexBuilder::new(&expression(patterns))
        .unicode(false)
        .build()
        .expect("escaped byte literals")
}

fn check_literals(set: &LiteralSet, patterns: &[&str], bytes: &[u8], offsets: &[usize]) {
    assert!(patterns.iter().all(|pattern| !pattern.is_empty()));
    let oracle = byte_oracle(patterns);
    let expected = oracle
        .find_iter(bytes)
        .map(|matched| (matched.start(), matched.end()))
        .collect::<Vec<_>>();
    for _ in 0..2 {
        assert_eq!(set.count(bytes), expected.len(), "bytes={bytes:?}");
        let mut actual = Vec::new();
        let mut from = 0;
        while let Some((start, end, id)) = set.find_pattern(bytes, from) {
            assert!(start >= from && end > start);
            assert_eq!(&bytes[start..end], patterns[id].as_bytes());
            actual.push((start, end));
            from = end;
        }
        assert_eq!(actual, expected, "bytes={bytes:?}");
    }
    for &from in offsets {
        let expected = bytes.get(from..).and_then(|_| {
            (from..bytes.len()).find_map(|start| {
                patterns.iter().enumerate().find_map(|(id, pattern)| {
                    bytes[start..].starts_with(pattern.as_bytes()).then_some((
                        start,
                        start + pattern.len(),
                        id,
                    ))
                })
            })
        });
        assert_eq!(
            set.find_pattern(bytes, from),
            expected,
            "from={from}, bytes={bytes:?}"
        );
        assert_eq!(
            set.find(bytes, from),
            expected.map(|(start, end, _)| (start, end))
        );
    }
}

fn encoded(mut value: usize, width: usize) -> String {
    (0..width)
        .map(|_| {
            let letter = b"abcdefghijklmnopqrstuvwxyz"[value % 26];
            value /= 26;
            char::from(letter)
        })
        .collect()
}

#[test]
fn equal_width_three_and_four_use_sparse_find_and_packed_count() {
    for patterns in [
        vec!["abc", "bca", "cab"],
        vec!["abcd", "bcda", "cdab", "dabc"],
    ] {
        let set = LiteralSet::new(&patterns, false);
        let admission = format!("{set:?}");
        assert!(admission.contains("FixedByteSet"));
        assert!(admission.contains("packed: Some"));
        for start in [0, 1, 31, 32, 33, 63, 64, 65] {
            let bytes = format!("{}{}{}", "!".repeat(start), patterns.join(""), patterns[0]);
            let offsets = (0..=bytes.len() + 1)
                .chain([usize::MAX])
                .collect::<Vec<_>>();
            check_literals(&set, &patterns, bytes.as_bytes(), &offsets);
        }
    }
}

#[test]
fn literal_cardinality_and_needle_width_boundaries() {
    for size in [2, 3, 4, 5, 8, 16, 128, 129] {
        for width in [2, 3, 4, 5, 8, 16, 31, 32, 33, 63, 64, 65] {
            let owned = (0..size)
                .map(|id| format!("{}{}", encoded(id, 2), "q".repeat(width - 2)))
                .collect::<Vec<_>>();
            let patterns = owned.iter().map(String::as_str).collect::<Vec<_>>();
            let set = LiteralSet::new(&patterns, false);
            for bytes in [
                Vec::new(),
                vec![b'q'; width - 1],
                patterns[0].as_bytes().to_vec(),
                format!(
                    "!{}{}!{}",
                    patterns[size - 1],
                    patterns[0],
                    patterns[size / 2]
                )
                .into_bytes(),
            ] {
                check_literals(
                    &set,
                    &patterns,
                    &bytes,
                    &[0, 1, bytes.len(), bytes.len() + 1, usize::MAX],
                );
            }
        }
    }
}

#[test]
fn packed_sets_five_through_128_keep_duplicate_ids_and_priority() {
    for size in [5, 8, 16, 128] {
        let mut owned = vec!["abc".to_owned(), "abcd".to_owned(), "abc".to_owned()];
        owned.extend((3..size).map(|id| format!("{}!", encoded(id, 3))));
        let patterns = owned.iter().map(String::as_str).collect::<Vec<_>>();
        let set = LiteralSet::new(&patterns, false);
        let admission = format!("{set:?}");
        if size <= 16 {
            assert!(admission.contains("FewLiterals"), "size={size}");
            assert!(admission.contains("packed: Some"), "size={size}");
        }
        assert_eq!(set.find_pattern(b"abcd", 0), Some((0, 3, 0)));
        let bytes = format!("abcdabc!{}{}", patterns[size - 1], "abc".repeat(65));
        check_literals(
            &set,
            &patterns,
            bytes.as_bytes(),
            &[0, 1, 2, 3, 4, usize::MAX],
        );
        owned.swap(0, 1);
        let patterns = owned.iter().map(String::as_str).collect::<Vec<_>>();
        let set = LiteralSet::new(&patterns, false);
        assert_eq!(set.find_pattern(b"abcd", 0), Some((0, 4, 0)));
        check_literals(&set, &patterns, bytes.as_bytes(), &[0, 1, 2, 3, 4]);
    }
}

#[test]
fn packed_unicode_literals_allow_arbitrary_byte_search_offsets() {
    let patterns = ["\u{e9}x", "x\u{1f980}", "\u{1f980}", "\u{e9}", "xyz"];
    let set = LiteralSet::new(&patterns, false);
    assert!(format!("{set:?}").contains("packed: Some"));
    let bytes = b"\xff\xc3\xa9x\xf0\x9f\xa6\x80\x80xyz\xc3\xa9";
    check_literals(
        &set,
        &patterns,
        bytes,
        &(0..=bytes.len() + 1)
            .chain([usize::MAX])
            .collect::<Vec<_>>(),
    );
}

#[test]
fn one_byte_sets_preserve_priority_across_vector_boundaries() {
    for patterns in [
        &["a", "b"][..],
        &["a", "b", "a"][..],
        &["a", "b", "c", "d", "e", "f", "g", "h"][..],
    ] {
        let set = LiteralSet::new(patterns, false);
        for length in [0, 1, 31, 32, 33, 63, 64, 65] {
            let mut bytes = vec![b'!'; length];
            bytes.extend_from_slice(b"abacdefgh\xff");
            check_literals(
                &set,
                patterns,
                &bytes,
                &(0..=bytes.len() + 1).collect::<Vec<_>>(),
            );
        }
    }
}

#[test]
fn empty_literal_search_preserves_alternative_priority_without_counting() {
    for patterns in [
        &["", "", ""][..],
        &["", "", "", ""][..],
        &["", "abc", "abcd"][..],
        &["abc", "", "abcd"][..],
    ] {
        let set = LiteralSet::new(patterns, false);
        let oracle = byte_oracle(patterns);
        for bytes in [b"".as_slice(), b"abc", b"zabc", "\u{e9}abc".as_bytes()] {
            for from in 0..=bytes.len() {
                assert_eq!(
                    set.find(bytes, from),
                    oracle.find_at(bytes, from).map(|m| (m.start(), m.end()))
                );
            }
        }
    }
}

#[test]
fn empty_literal_count_must_decline_nonprogressing_few_literal_streams() {
    for patterns in [
        &[""][..],
        &["", "", ""][..],
        &["", "", "", ""][..],
        &["", "abc", "abcd"][..],
        &["abc", "", "abcd"][..],
        &["abc", "abcd", "bcde", "cdef", ""][..],
    ] {
        let oracle = byte_oracle(patterns);
        for set in [
            LiteralSet::new(patterns, false),
            LiteralSet::new_nfa(patterns, false),
            LiteralSet::new_dfa(patterns, false),
        ] {
            // Assert admission first, so this regression fails without hanging.
            assert!(!format!("{set:?}").contains("FewLiterals"));
            for bytes in [
                b"".as_slice(),
                b"x",
                b"abcabc",
                b"zabc",
                b"\xffabc\x80",
                "\u{e9}x".as_bytes(),
            ] {
                assert_eq!(
                    set.count(bytes),
                    oracle.find_iter(bytes).count(),
                    "patterns={patterns:?}, bytes={bytes:?}"
                );
            }
        }
    }
}

#[test]
fn zero_literal_set_has_no_matches_even_on_empty_input() {
    let set = LiteralSet::new(&[], false);
    for bytes in [b"".as_slice(), b"x", b"\xff", "\u{e9}".as_bytes()] {
        assert_eq!(set.count(bytes), 0);
        for from in (0..=bytes.len() + 1).chain([usize::MAX]) {
            assert_eq!(set.find_pattern(bytes, from), None);
            assert_eq!(set.find(bytes, from), None);
        }
    }
}

fn vocabulary(prefix_width: usize, suffix: &str) -> Vec<String> {
    let mut words = (0..1_024)
        .map(|id| {
            let prefix = encoded(id, prefix_width).chars().rev().collect::<String>();
            format!("{prefix}{suffix}")
        })
        .collect::<Vec<_>>();
    let (first, rest) = words.split_first_mut().expect("nonempty vocabulary");
    rest[1_022].clone_from(first);
    words
}

fn check_words(owned: &[String], suffix: &str, expect_suffix: bool) {
    let patterns = owned.iter().map(String::as_str).collect::<Vec<_>>();
    let set = LiteralSet::new(&patterns, false);
    let admission = format!("{set:?}");
    assert!(admission.contains("WordSet"), "{admission}");
    assert_eq!(admission.contains("suffix: Some"), expect_suffix);
    let width = patterns[0].len();
    for start in [0, 1, 31, 32, 33, 63, 64, 65] {
        let bytes = format!(
            "{}ZZZ{suffix}!{}{}\u{e9}{}'{}\u{1f980}{}",
            "!".repeat(start),
            patterns[2],
            patterns[0],
            patterns[17],
            patterns[1_022],
            patterns[0].repeat(3),
        );
        check_literals(
            &set,
            &patterns,
            bytes.as_bytes(),
            &[0, start, start + 1, bytes.len(), usize::MAX],
        );
    }
    for bytes in [
        Vec::new(),
        suffix.as_bytes().to_vec(),
        patterns[0].as_bytes()[..width - 1].to_vec(),
        patterns[0].as_bytes().to_vec(),
        format!("{}{}", patterns[0], &patterns[0][..width - 1]).into_bytes(),
        format!("{suffix}{suffix}{suffix}!ZZZ{suffix}").into_bytes(),
    ] {
        check_literals(&set, &patterns, &bytes, &[0, 1, width, usize::MAX]);
    }
    assert_eq!(
        set.find_pattern(patterns[0].as_bytes(), 0),
        Some((0, width, 0))
    );
}

#[test]
fn word_suffix_strict_majority_accepts_only_equal_width_sets() {
    check_words(&vocabulary(3, "aaaaa"), "aaaaa", true);
    check_words(&vocabulary(4, "aaaa"), "aaaa", false);
    check_words(&vocabulary(5, "aaa"), "aaa", false);
    let mut variable = vocabulary(3, "aaaaa");
    variable[7].push('a');
    check_words(&variable, "aaaaa", false);
}

#[test]
fn word_suffix_overlapping_candidates_must_verify_the_entire_prefix() {
    let owned = vocabulary(4, "aaaaaaaaaaa");
    check_words(&owned, "aaaaaaaaaaa", true);
    let patterns = owned.iter().map(String::as_str).collect::<Vec<_>>();
    let set = LiteralSet::new(&patterns, false);
    for corrupt in 0..4 {
        let mut bytes = patterns[713].as_bytes().to_vec();
        bytes[corrupt] = b'Z';
        assert_eq!(set.count(&bytes), 0, "prefix corruption {corrupt}");
        assert_eq!(set.find(&bytes, 0), None);
    }
}

#[test]
fn word_suffix_can_be_the_entire_duplicated_word() {
    let patterns = vec!["can'tcan't"; 1_024];
    let set = LiteralSet::new(&patterns, false);
    let admission = format!("{set:?}");
    assert!(admission.contains("WordSet"));
    assert!(admission.contains("suffix: Some"));
    for bytes in [
        b"".as_slice(),
        b"can'tcan",
        b"can'tcan'tcan'tcan't",
        b"xxcan'tcan'tyy!can'tcan't",
    ] {
        check_literals(&set, &patterns, bytes, &[0, 1, 5, bytes.len(), usize::MAX]);
    }
}

#[test]
fn word_admission_declines_empty_and_non_word_fields() {
    for invalid in ["", "abc!aaaa", "\u{e9}bcaaaaa", "short"] {
        let mut owned = vocabulary(3, "aaaaa");
        owned[7] = invalid.to_owned();
        let patterns = owned.iter().map(String::as_str).collect::<Vec<_>>();
        let set = LiteralSet::new(&patterns, false);
        assert!(!format!("{set:?}").contains("WordSet"));
        if invalid.is_empty() {
            assert_eq!(set.find(b"", 0), Some((0, 0)));
        } else {
            check_literals(&set, &patterns, b"abcaaaaa!short!", &[0, 1, 5, 13]);
        }
    }
}

fn check_presence(needles: &[&str], owners: &[usize], size: usize, insensitive: bool) {
    let filter = SetPrefilter::new(needles, owners, size, insensitive);
    let queries = needles
        .iter()
        .map(|needle| {
            regex::bytes::RegexBuilder::new(&regex::escape(needle))
                .unicode(false)
                .case_insensitive(insensitive)
                .build()
                .expect("ASCII literal presence oracle")
        })
        .collect::<Vec<_>>();
    let joined = needles.join("");
    for bytes in [
        b"".as_slice(),
        b"!",
        b"abcdefabcd",
        b"ABcDEfabCD",
        b"\xffabcdef\x80",
        joined.as_bytes(),
    ] {
        let expected = (0..size)
            .map(|owner| {
                owners
                    .iter()
                    .zip(&queries)
                    .any(|(&id, query)| id == owner && query.is_match(bytes))
            })
            .collect::<Vec<_>>();
        let actual = filter.presence(bytes);
        for (id, &present) in expected.iter().enumerate() {
            assert_eq!(actual.get(id), present, "owner={id}, bytes={bytes:?}");
        }
        assert_eq!(
            filter.any_present(bytes),
            expected.iter().any(|&present| present)
        );
        if size <= 128 {
            let bits = expected
                .iter()
                .enumerate()
                .fold(0, |bits, (id, &present)| bits | (u128::from(present) << id));
            assert_eq!(filter.presence_word(bytes), bits);
        }
    }
}

#[test]
fn small_presence_handles_zero_shared_owners_duplicates_and_straddles() {
    check_presence(&[], &[], 0, false);
    check_presence(&[], &[], 8, false);
    check_presence(&["abc", "bcde", "cdef", "abc"], &[0, 1, 2, 3], 4, false);
    check_presence(&["absent", "abc", "bcde", "cdef"], &[0, 0, 1, 2], 4, false);
    check_presence(
        &["ab", "abc", "bc", "bcde", "cdef", "def", "ef", "abcdef"],
        &[0, 1, 2, 3, 4, 5, 6, 7],
        8,
        false,
    );
}

#[test]
fn small_presence_preserves_top_bit_and_large_or_casefold_fallbacks() {
    check_presence(&["abc", "bcde", "abc"], &[127, 64, 0], 128, false);
    check_presence(&["abc", "bcde", "abc"], &[128, 64, 0], 129, false);
    check_presence(&["abc", "bcde", "cdef", "abc"], &[0, 1, 2, 3], 4, true);
    check_presence(
        &[
            "ab", "abc", "bc", "bcde", "cdef", "def", "ef", "abcdef", "none",
        ],
        &[0, 1, 2, 3, 4, 5, 6, 7, 8],
        9,
        false,
    );
}

fn folded_inputs() -> Vec<String> {
    let mut inputs = [
        "",
        "!",
        "K:S;KS",
        "k:s;ks",
        "X:Y;xy",
        "\u{212a}:\u{17f};\u{212a}\u{17f}",
        "\u{17f}:\u{212a};\u{17f}\u{212a}",
        "\u{e9}k:s;\u{1f980}K:S;",
        "\u{212a}:",
        ":\u{17f};",
        "k:k;s:s;",
        "ksksks",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect::<Vec<_>>();
    for padding in [0, 31, 32, 33, 63, 64, 65] {
        inputs.push(format!(
            "{}{}\u{212a}:\u{17f};{}",
            "!".repeat(padding),
            "x:y;".repeat(17),
            "K:S;".repeat(33)
        ));
    }
    inputs
}

#[test]
fn folded_punctuation_rejects_ascii_misses_but_keeps_kelvin_and_long_s() {
    let patterns = ["k:s;", "s:k;"];
    let oracle =
        regex::Regex::new(&format!("(?i:{})", expression(&patterns))).expect("Unicode fold oracle");
    for input in folded_inputs() {
        assert_eq!(
            count_folded_punctuated_literals(input.as_bytes(), b':', 1, &patterns),
            oracle.find_iter(&input).count(),
            "input={input:?}"
        );
    }
}

#[test]
fn folded_bare_suffix_checks_unicode_prefix_before_punctuation() {
    let patterns = ["ks:;", "sk:;"];
    let oracle =
        regex::Regex::new(&format!("(?i:{})", expression(&patterns))).expect("Unicode fold oracle");
    let mut inputs = folded_inputs();
    inputs
        .extend(["\u{212a}\u{17f}:;", "\u{17f}\u{212a}:;", "KS:;ks:;", "XY:;"].map(str::to_owned));
    for input in inputs {
        assert_eq!(
            count_folded_bare_suffix_literals(input.as_bytes(), b":;", &patterns),
            oracle.find_iter(&input).count(),
            "input={input:?}"
        );
    }
}

#[test]
fn folded_set_find_and_count_agree_at_every_valid_unicode_boundary() {
    let patterns = ["k:s;", "s:k;", "ksx"];
    let oracle =
        regex::Regex::new(&format!("(?i:{})", expression(&patterns))).expect("Unicode fold oracle");
    for prefer_teddy in [false, true] {
        let set = CiFoldedLiteralSet::new(&patterns, prefer_teddy);
        for input in folded_inputs() {
            let expected = oracle.find_iter(&input).count();
            assert_eq!(set.count(input.as_bytes()), expected, "input={input:?}");
            assert_eq!(set.count(input.as_bytes()), expected);
            for from in (0..=input.len()).filter(|&at| input.is_char_boundary(at)) {
                assert_eq!(
                    set.find(input.as_bytes(), from),
                    oracle.find_at(&input, from).map(|m| (m.start(), m.end())),
                    "input={input:?}, from={from}, teddy={prefer_teddy}"
                );
            }
        }
    }
}

#[test]
fn folded_small_ascii_admission_preserves_unicode_orbits_and_declines_other_sets() {
    for (patterns, fast_expected) in [
        (&["k:s;", "s:k;", "ksx"][..], true),
        (&["ks", "sk"][..], false),
        (&["\u{212a}:s;", "s:\u{212a};"][..], false),
        (
            &["k:s;", "s:k;", "ksx", "skx", "akx", "ask", "bks", "csk"][..],
            true,
        ),
        (
            &[
                "k:s;", "s:k;", "ksx", "skx", "akx", "ask", "bks", "csk", "dkx",
            ][..],
            false,
        ),
    ] {
        let set = CiFoldedLiteralSet::new(patterns, false);
        let admission = format!("{set:?}");
        assert_eq!(
            admission.starts_with("CiFoldedLiteralSet { fast: Literals"),
            !fast_expected,
            "patterns={patterns:?}"
        );
        let oracle = regex::Regex::new(&format!("(?i:{})", expression(patterns)))
            .expect("Unicode fold oracle");
        let mut inputs = folded_inputs();
        inputs.push(patterns.join("!").to_uppercase());
        for input in inputs {
            assert_eq!(
                set.count(input.as_bytes()),
                oracle.find_iter(&input).count()
            );
            for from in (0..=input.len()).filter(|&at| input.is_char_boundary(at)) {
                assert_eq!(
                    set.find(input.as_bytes(), from),
                    oracle.find_at(&input, from).map(|m| (m.start(), m.end())),
                    "patterns={patterns:?}, input={input:?}, from={from}"
                );
            }
        }
    }
}

fn check_generated<R: Regex>(matcher: &R, inputs: &[String]) {
    let oracle = regex::Regex::new(matcher.as_str()).expect("shared Rust regex syntax");
    for input in inputs {
        let expected = oracle
            .find_iter(input)
            .map(|matched| matched.range())
            .collect::<Vec<_>>();
        assert_eq!(
            matcher
                .find_iter(input)
                .map(|m| m.range())
                .collect::<Vec<_>>(),
            expected,
            "pattern={}, input={input:?}",
            matcher.as_str()
        );
        assert_eq!(matcher.count(input), expected.len());
        assert_eq!(matcher.count(input), expected.len());
        assert_eq!(matcher.is_match(input), !expected.is_empty());
        assert_eq!(
            matcher
                .captures_iter(input)
                .map(|c| {
                    (0..c.len())
                        .map(|id| c.get(id).map(|m| m.range()))
                        .collect::<Vec<_>>()
                })
                .collect::<Vec<_>>(),
            oracle
                .captures_iter(input)
                .map(|c| { c.iter().map(|m| m.map(|m| m.range())).collect::<Vec<_>>() })
                .collect::<Vec<_>>()
        );
    }
}

#[test]
fn generated_literal_priority_captures_and_empty_alternatives() {
    regex!(
        ShortFirst,
        r"(?<token>abc|abcd|bcd|cde|def)",
        dialect = Rust
    );
    regex!(LongFirst, r"(?<token>abcd|abc|bcd|cde|def)", dialect = Rust);
    regex!(EmptyFirst, r"(?:|abcd|abc|bcde|cdef)", dialect = Rust);
    regex!(EmptyLast, r"(?:abcd|abc|bcde|cdef|)", dialect = Rust);
    let inputs = ["", "abcd", "abcdefabcd", "\u{1f980}abcd\u{e9}bcdef", "zzzz"].map(str::to_owned);
    check_generated(&ShortFirst, &inputs);
    check_generated(&LongFirst, &inputs);
    check_generated(&EmptyFirst, &inputs);
    check_generated(&EmptyLast, &inputs);
}

#[test]
fn generated_single_literal_count_widths_four_through_fifteen() {
    macro_rules! literal {
        ($pattern:literal) => {{
            regex!(Matcher, $pattern, dialect = Rust);
            let mut inputs = vec![String::new(), $pattern[..$pattern.len() - 1].to_owned()];
            for start in [0, 31, 32, 33, 63, 64, 65] {
                inputs.push(format!("{}{}!", "!".repeat(start), $pattern.repeat(65)));
                inputs.push(format!("{}{}", $pattern, &$pattern[1..]));
            }
            check_generated(&Matcher, &inputs);
        }};
    }
    literal!("qzjx");
    literal!("qzjxy");
    literal!("qzjxyv");
    literal!("qzjxyvw");
    literal!("qzjxyvwm");
    literal!("qzjxyvwmp");
    literal!("qzjxyvwmpb");
    literal!("qzjxyvwmpbc");
    literal!("qzjxyvwmpbcd");
    literal!("qzjxyvwmpbcdf");
    literal!("qzjxyvwmpbcdfg");
    literal!("qzjxyvwmpbcdfgh");
}

#[test]
fn generated_folded_literals_keep_whole_match_capture_ranges() {
    regex!(Folded, r"(?i:k:s;|s:k;|ks)", dialect = Rust);
    regex!(Captured, r"(?i:(?<token>k:s;|s:k;|ks))", dialect = Rust);
    check_generated(&Folded, &folded_inputs());
    check_generated(&Captured, &folded_inputs());
}

#[test]
fn generated_unicode_literal_sets_preserve_byte_minimum_and_priority() {
    regex!(
        Matcher,
        r"(?:\x{e9}a|\x{e9}ab|a\x{1f980}|\x{1f980}z|\x{3bb}abc)",
        dialect = Rust
    );
    let mut inputs = [
        "",
        "a",
        "\u{e9}",
        "\u{e9}a",
        "\u{e9}ab",
        "a\u{1f980}",
        "\u{1f980}z",
        "\u{3bb}abc",
        "\u{e9}aba\u{1f980}\u{1f980}z\u{3bb}abc",
    ]
    .map(str::to_owned)
    .to_vec();
    for start in [31, 32, 33, 63, 64, 65] {
        inputs.push(format!("{}{}", "!".repeat(start), "\u{e9}ab".repeat(33)));
    }
    check_generated(&Matcher, &inputs);
}

#[test]
fn generated_find_and_captures_use_byte_offsets_at_valid_unicode_boundaries() {
    regex!(Matcher, r"(?i:(?<token>k:s;|s:k;|ks))", dialect = Rust);
    let oracle = regex::Regex::new(Matcher.as_str()).expect("Unicode literal alternatives");
    for input in folded_inputs() {
        for from in (0..=input.len()).filter(|&from| input.is_char_boundary(from)) {
            assert_eq!(
                Matcher.find_at(&input, from).map(|m| m.range()),
                oracle.find_at(&input, from).map(|m| m.range())
            );
            assert_eq!(
                Matcher.captures_at(&input, from).map(|captures| {
                    (0..captures.len())
                        .map(|id| captures.get(id).map(|m| m.range()))
                        .collect::<Vec<_>>()
                }),
                oracle.captures_at(&input, from).map(|captures| {
                    captures
                        .iter()
                        .map(|m| m.map(|m| m.range()))
                        .collect::<Vec<_>>()
                })
            );
        }
        assert!(Matcher.find_at(&input, usize::MAX).is_none());
    }
}

#[test]
#[should_panic(expected = "boundary")]
fn generated_literal_find_rejects_mid_scalar_offsets() {
    regex!(Matcher, r"(?i:k:s;|s:k;|ks)", dialect = Rust);
    let _ = Matcher.find_at("\u{212a}:s;", 1);
}

#[test]
#[should_panic(expected = "boundary")]
fn generated_literal_captures_reject_mid_scalar_offsets() {
    regex!(Matcher, r"(?i:(?<token>k:s;|s:k;|ks))", dialect = Rust);
    let _ = Matcher.captures_at("\u{212a}:s;", 2);
}

#[test]
fn generated_regex_set_reports_all_duplicate_and_overlapping_ids() {
    regex_set!(
        Set,
        [
            r"abc", r"bcde", r"cdef", r"abc", r"absent", r"def", r"ef", r"abcdef"
        ]
    );
    let oracle = regex::RegexSet::new([
        "abc", "bcde", "cdef", "abc", "absent", "def", "ef", "abcdef",
    ])
    .expect("literal set");
    for input in [
        "",
        "abcdef",
        "abc",
        "absent",
        "abcdefabsent",
        "\u{e9}abcdef",
    ] {
        assert_eq!(
            Set.matches(input).iter().collect::<Vec<_>>(),
            oracle.matches(input).iter().collect::<Vec<_>>()
        );
        assert_eq!(Set.is_match(input), oracle.is_match(input));
    }
}

#[test]
fn literal_and_presence_queries_share_no_mutable_per_search_state() {
    let literals = LiteralSet::new(&["abc", "abcd", "bcd", "cde", "def"], false);
    let words = vocabulary(3, "aaaaa");
    let patterns = words.iter().map(String::as_str).collect::<Vec<_>>();
    let words = LiteralSet::new(&patterns, false);
    let filter = SetPrefilter::new(&["abc", "bcde", "cdef", "abc"], &[0, 1, 2, 3], 4, false);
    thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                for _ in 0..32 {
                    assert_eq!(literals.count(b"abcdefabcdef"), 4);
                    assert_eq!(literals.count(b""), 0);
                    assert_eq!(words.count(b"aaaaaaaaaaaaaaaa"), 2);
                    assert_eq!(words.count(b""), 0);
                    assert_eq!(filter.presence_word(b"abcdef"), 15);
                    assert_eq!(filter.presence_word(b""), 0);
                }
            });
        }
    });
}
