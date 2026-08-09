//! Independent public-operation contracts for ASCII class runs and literal tails.

#![allow(
    missing_docs,
    clippy::unwrap_used,
    reason = "differential test fixtures"
)]

use std::thread;

use regexity::{Regex, regex};
use std::iter;
use std::ops::Range;
use std::panic::{AssertUnwindSafe, catch_unwind};

regex!(Min1, r"[a-f0-3]{1,}!", dialect = Rust);
regex!(Min2, r"[a-f0-3]{2,}!\?", dialect = Rust);
regex!(Min8, r"[a-f0-3]{8,}!abcdefg", dialect = Rust);
regex!(
    Min33,
    r"[a-f0-3]{33,}!01234567890123456789012345678901",
    dialect = Rust
);
regex!(Group1, r"(?:[a-f0-3]+!)+", dialect = Rust);
regex!(Group2, r"(?:[a-f0-3]{2,}!\?)+", dialect = Rust);
regex!(Group8, r"(?:[a-f0-3]{8,}!abcdefg)+", dialect = Rust);
regex!(
    Group33,
    r"(?:[a-f0-3]{33,}!01234567890123456789012345678901)+",
    dialect = Rust
);
regex!(Overlap, r"[a-f0-3]{2,}!a!a", dialect = Rust);
regex!(Suffix5, r"[a-f0-3]{2,}!a!ab", dialect = Rust);
regex!(Holmes, r"[A-Za-z]+ Holmes", dialect = Rust);
regex!(Space, r"[a-z]+ ", dialect = Rust);
regex!(Spaces, r"(?:[a-z]+ )+", dialect = Rust);
regex!(Fixed1, r"[a-f0-3]{1}", dialect = Rust);
regex!(Fixed2, r"[a-f0-3]{2}", dialect = Rust);
regex!(Fixed4, r"[a-f0-3]{4}", dialect = Rust);
regex!(Fixed7, r"[a-f0-3]{7}", dialect = Rust);
regex!(Fixed8, r"[a-f0-3]{8}", dialect = Rust);
regex!(Fixed16, r"[a-f0-3]{16}", dialect = Rust);
regex!(Fixed33, r"[a-f0-3]{33}", dialect = Rust);
regex!(FixedLazy, r"([a-f0-3]{8}?)", dialect = Rust);
regex!(
    Captured,
    r"(?<all>(?<run>[a-f0-3]{2,})(?<tail>!a!a))",
    dialect = Rust
);
regex!(
    CapturedGroup,
    r"(?<all>(?:(?<run>[a-f0-3]{2,})(?<tail>!\?))+)",
    dialect = Rust
);
regex!(Nullable, r"[a-f0-3]*!", dialect = Rust);
regex!(NullableOuter, r"(?:[a-f0-3]+!)*", dialect = Rust);
regex!(Lazy, r"[a-f0-3]+?!", dialect = Rust);
regex!(LazyOuter, r"(?:[a-f0-3]+!)+?", dialect = Rust);
regex!(IncludedTail, r"[a-f0-3]+ab", dialect = Rust);
regex!(UnicodeTail, r"[a-f0-3]+\u{e9}", dialect = Rust);
regex!(UnicodeClass, r"[\p{L}0-3]+!", dialect = Rust);
regex!(Following, r"(?:[a-f0-3]+!)+[a-f0-3]", dialect = Rust);
regex!(
    ForcedNfa,
    r"(?:[a-f0-3]{2,}!\?)+",
    dialect = Rust,
    force_backend = Nfa
);
regex!(AtomicSafe, r"(?>[a-f0-3]+)!", dialect = Pcre);
regex!(AtomicOuter, r"(?>(?:[a-f0-3]+!)+)", dialect = Pcre);
regex!(AtomicBlocked, r"(?>[a-f0-3]+)ab", dialect = Pcre);
regex!(AtomicContinuation, r"(?>[a-f0-3]+!)+!", dialect = Pcre);
regex!(BytesFixed, r"[a-f0-3]{8}", bytes, dialect = Rust);
regex!(BytesSuffix, r"[a-f0-3]{2,}!a!a", bytes, dialect = Rust);

type Groups = Vec<Option<Range<usize>>>;

fn groups(captures: &regexity::Captures<'_, str>) -> Groups {
    (0..captures.len())
        .map(|index| captures.get(index).map(|matched| matched.range()))
        .collect()
}

fn oracle_groups(captures: &regex::Captures<'_>) -> Groups {
    captures
        .iter()
        .map(|matched| matched.map(|matched| matched.range()))
        .collect()
}

#[expect(
    clippy::too_many_lines,
    reason = "one shared assertion exercises the complete public-operation contract"
)]
fn parity<R: Regex>(matcher: &R, oracle: &regex::Regex, text: &str) {
    let context = || format!("pattern={:?}, text={text:?}", matcher.as_str());
    let expected: Vec<_> = oracle.find_iter(text).map(|m| m.range()).collect();
    let actual: Vec<_> = matcher.find_iter(text).map(|m| m.range()).collect();
    assert_eq!(actual, expected, "FindIter {}", context());
    assert_eq!(
        matcher.count(text),
        actual.len(),
        "Count/Find {}",
        context()
    );
    assert_eq!(
        matcher.count(text),
        expected.len(),
        "Count/oracle {}",
        context()
    );
    assert_eq!(
        matcher.count_span_bytes(text),
        expected.iter().map(Range::len).sum::<usize>(),
        "Span {}",
        context()
    );
    assert_eq!(
        matcher.is_match(text),
        oracle.is_match(text),
        "IsMatch {}",
        context()
    );
    assert_eq!(
        matcher.find(text).map(|m| m.range()),
        oracle.find(text).map(|m| m.range()),
        "Find {}",
        context()
    );
    assert_eq!(
        matcher
            .captures_iter(text)
            .map(|c| groups(&c))
            .collect::<Vec<_>>(),
        oracle
            .captures_iter(text)
            .map(|c| oracle_groups(&c))
            .collect::<Vec<_>>(),
        "CapturesIter {}",
        context()
    );
    assert_eq!(
        matcher.captures(text).as_ref().map(groups),
        oracle.captures(text).as_ref().map(oracle_groups),
        "Captures {}",
        context()
    );
    let mut locations = matcher.capture_locations();
    for at in (0..=text.len())
        .filter(|&at| {
            text.is_char_boundary(at)
                && (text.len() <= 96 || at <= 33 || text.len() - at <= 33 || at == text.len() / 2)
        })
        .chain([text.len() + 1, usize::MAX])
    {
        // Regexity documents None past the end; regex's oracle panics there.
        let expected = if at <= text.len() {
            oracle.find_at(text, at).map(|m| m.range())
        } else {
            None
        };
        assert_eq!(
            matcher.find_at(text, at).map(|m| m.range()),
            expected,
            "FindAt {at} {}",
            context()
        );
        assert_eq!(
            matcher.is_match_at(text, at),
            expected.is_some(),
            "IsMatchAt {at} {}",
            context()
        );
        let expected_captures = if at <= text.len() {
            oracle.captures_at(text, at).as_ref().map(oracle_groups)
        } else {
            None
        };
        assert_eq!(
            matcher.captures_at(text, at).as_ref().map(groups),
            expected_captures,
            "CapturesAt {at} {}",
            context()
        );
        assert_eq!(
            matcher
                .captures_read_at(&mut locations, text, at)
                .map(|m| m.range()),
            expected,
            "ReadAt {at} {}",
            context()
        );
        if let Some(expected_captures) = expected_captures {
            assert_eq!(
                (0..locations.len())
                    .map(|i| locations.get(i).map(|(s, e)| s..e))
                    .collect::<Groups>(),
                expected_captures,
                "Read groups {at} {}",
                context()
            );
        }
    }
    let mut locations = matcher.capture_locations();
    assert_eq!(
        matcher
            .captures_read(&mut locations, text)
            .map(|m| m.range()),
        oracle.find(text).map(|m| m.range()),
        "Read {}",
        context()
    );
    assert_eq!(
        matcher.replacen(text, 0, "<${0}:${1}>"),
        text,
        "zero replacement limit {}",
        context()
    );
    assert_eq!(
        matcher.splitn(text, 0).count(),
        0,
        "zero split limit {}",
        context()
    );
    for limit in [1, 2, 5] {
        assert_eq!(
            matcher.replacen(text, limit, "<${0}:${1}>"),
            oracle.replacen(text, limit, "<${0}:${1}>"),
            "Replace {limit} {}",
            context()
        );
        assert_eq!(
            matcher.splitn(text, limit).collect::<Vec<_>>(),
            oracle.splitn(text, limit).collect::<Vec<_>>(),
            "Splitn {limit} {}",
            context()
        );
    }
    assert_eq!(
        matcher.replace(text, "<${0}:${1}>"),
        oracle.replace(text, "<${0}:${1}>"),
        "Replace first {}",
        context()
    );
    assert_eq!(
        matcher.replace_all(text, "<${0}:${1}>"),
        oracle.replace_all(text, "<${0}:${1}>"),
        "Replace all {}",
        context()
    );
    assert_eq!(
        matcher.split(text).collect::<Vec<_>>(),
        oracle.split(text).collect::<Vec<_>>(),
        "Split {}",
        context()
    );
}

fn suffix_cases<R: Regex>(matcher: &R, minimum: usize, suffix: &str) {
    let oracle = regex::Regex::new(matcher.as_str())
        .expect("test fixture must compile or produce the expected match");
    for size in [
        0, 1, 2, 7, 8, 16, 31, 32, 33, 63, 64, 65, 127, 128, 129, 257, 1024,
    ] {
        for gap in ["", "#", "\u{e9}", "\u{1f642}", "\n"] {
            let unit = format!("{}{suffix}", "a".repeat(size));
            for text in [
                String::new(),
                unit.clone(),
                format!("{unit}{unit}"),
                format!("#{unit}{gap}{unit}#"),
                format!("{}{suffix}{unit}", "a".repeat(minimum - 1)),
                format!(
                    "{}#{}{}",
                    "a".repeat(size),
                    &suffix[..suffix.len() - 1],
                    unit
                ),
            ] {
                parity(matcher, &oracle, &text);
            }
        }
    }
}

macro_rules! suffix_test {
    ($name:ident, $matcher:ident, $min:literal, $tail:literal) => {
        #[test]
        fn $name() {
            suffix_cases(&$matcher, $min, $tail);
        }
    };
}

suffix_test!(general_minimum_one_suffix_one, Min1, 1, "!");
suffix_test!(general_minimum_two_suffix_two, Min2, 2, "!?");
suffix_test!(general_minimum_two_suffix_five, Suffix5, 2, "!a!ab");
suffix_test!(general_minimum_eight_suffix_eight, Min8, 8, "!abcdefg");
suffix_test!(
    general_minimum_33_suffix_33,
    Min33,
    33,
    "!01234567890123456789012345678901"
);
suffix_test!(outer_greedy_minimum_one, Group1, 1, "!");
suffix_test!(outer_greedy_minimum_two, Group2, 2, "!?");
suffix_test!(outer_greedy_minimum_eight, Group8, 8, "!abcdefg");
suffix_test!(
    outer_greedy_minimum_33,
    Group33,
    33,
    "!01234567890123456789012345678901"
);
suffix_test!(forced_nfa_suffix_parity, ForcedNfa, 2, "!?");

fn fixed_cases<R: Regex>(matcher: &R, width: usize) {
    let oracle = regex::Regex::new(matcher.as_str())
        .expect("test fixture must compile or produce the expected match");
    for size in [
        0, 1, 2, 4, 7, 8, 16, 31, 32, 33, 63, 64, 65, 127, 128, 129, 1024,
    ] {
        for alignment in 0..=33 {
            let text = format!(
                "{}{}#{}#{}",
                "#".repeat(alignment),
                "a".repeat(size),
                "b".repeat(size + width - 1),
                "3".repeat(width)
            );
            parity(matcher, &oracle, &text);
        }
    }
    for remainder in 0..width {
        let text = format!(
            "{}#{}",
            "a".repeat(3 * width + remainder),
            "c".repeat(2 * width + remainder)
        );
        assert_eq!(
            matcher.count(&text),
            5,
            "width {width} remainder {remainder}"
        );
        parity(matcher, &oracle, &text);
    }
}

macro_rules! fixed_test {
    ($name:ident, $matcher:ident, $width:literal) => {
        #[test]
        fn $name() {
            fixed_cases(&$matcher, $width);
        }
    };
}

fixed_test!(fixed_width_one, Fixed1, 1);
fixed_test!(fixed_width_two, Fixed2, 2);
fixed_test!(fixed_width_four, Fixed4, 4);
fixed_test!(fixed_width_seven, Fixed7, 7);
fixed_test!(fixed_width_eight, Fixed8, 8);
fixed_test!(fixed_width_sixteen, Fixed16, 16);
fixed_test!(fixed_width_33, Fixed33, 33);
fixed_test!(fixed_width_lazy_capture, FixedLazy, 8);

#[test]
fn overlapping_failed_suffixes_and_dense_near_misses() {
    for text in [
        "!a!a",
        "aa!a!a!a",
        "aa!a!aaa!a!a",
        "a!a!aaa!a!a",
        "aa!a!aa!a!a",
        "aa!a!a#aa!a!a",
        "aa!a!a\u{e9}aa!a!a",
    ] {
        parity(
            &Overlap,
            &regex::Regex::new(Overlap.as_str())
                .expect("test fixture must compile or produce the expected match"),
            text,
        );
    }
    let oracle = regex::Regex::new(Min33.as_str())
        .expect("test fixture must compile or produce the expected match");
    for density in [1, 2, 8, 32, 33, 64] {
        let text = format!(
            "{}{}!01234567890123456789012345678901",
            format!("{}!01234567890123456789012345678901", "a".repeat(density)).repeat(128),
            "a".repeat(33)
        );
        parity(&Min33, &oracle, &text);
    }
}

#[test]
fn unicode_and_ascii_nonmembers_break_runs_at_every_position() {
    let fixed_oracle = regex::Regex::new(Fixed8.as_str())
        .expect("test fixture must compile or produce the expected match");
    let suffix_oracle = regex::Regex::new(Min8.as_str())
        .expect("test fixture must compile or produce the expected match");
    let group_oracle = regex::Regex::new(Group8.as_str())
        .expect("test fixture must compile or produce the expected match");
    for size in [8, 31, 32, 33, 63, 64, 65] {
        for position in 0..=size {
            for invalid in ["g", "4", "\0", "\u{e9}", "\u{301}", "\u{20ac}", "\u{1f642}"] {
                let run = format!(
                    "{}{invalid}{}",
                    "a".repeat(position),
                    "a".repeat(size - position)
                );
                parity(&Fixed8, &fixed_oracle, &run);
                let text = format!("{run}!abcdefgaaaaaaaa!abcdefg");
                parity(&Min8, &suffix_oracle, &text);
                parity(&Group8, &group_oracle, &text);
            }
        }
    }
}

#[test]
fn captures_and_guard_declines_preserve_full_public_contract() {
    macro_rules! check {
        ($matcher:ident) => {{
            let oracle = regex::Regex::new($matcher.as_str())
                .expect("test fixture must compile or produce the expected match");
            for text in [
                "",
                "!",
                "aa!",
                "aa!aa!",
                "aa!#bb!",
                "aa!?bb!?",
                "aa!a!abb!a!a",
                "aaab",
                "ababcab",
                "aa\u{e9}bb!",
                "\u{e9}!abc!#aa!",
                "aaaa!aaaa!!",
            ] {
                parity(&$matcher, &oracle, text);
            }
        }};
    }
    check!(Captured);
    check!(CapturedGroup);
    check!(Nullable);
    check!(NullableOuter);
    check!(Lazy);
    check!(LazyOuter);
    check!(IncludedTail);
    check!(UnicodeTail);
    check!(UnicodeClass);
    check!(Following);
}

#[test]
fn original_feature_loss_seeds_are_not_the_only_suffix_shapes() {
    macro_rules! check {
        ($matcher:ident) => {{
            let oracle = regex::Regex::new($matcher.as_str())
                .expect("test fixture must compile or produce the expected match");
            for text in [
                "",
                " Holmes",
                "Sherlock Holmes",
                "x Holmesy Holmes",
                "aa bb cc ",
                "aa bb #cc dd ",
                "aa \u{e9} bb ",
                "aa  bb ",
                "aa bb",
                "a Holmes Holmes",
            ] {
                parity(&$matcher, &oracle, text);
            }
        }};
    }
    check!(Holmes);
    check!(Space);
    check!(Spaces);
}

fn count_progress<R: Regex>(matcher: &R, text: &str) {
    let oracle = regex::Regex::new(matcher.as_str())
        .expect("test fixture must compile or produce the expected match");
    let expected: Vec<_> = oracle.find_iter(text).map(|m| m.range()).collect();
    let actual: Vec<_> = matcher.find_iter(text).map(|m| m.range()).collect();
    assert_eq!(
        actual,
        expected,
        "long Find {:?}, len={}",
        matcher.as_str(),
        text.len()
    );
    assert_eq!(
        matcher.count(text),
        expected.len(),
        "long Count {:?}, len={}",
        matcher.as_str(),
        text.len()
    );
}

#[test]
fn long_runs_and_sparse_dense_suffixes_make_nonoverlapping_progress() {
    for size in [4096, 65_536, 131_073] {
        let run = "a".repeat(size);
        count_progress(&Fixed33, &format!("{run}#{run}"));
        count_progress(&Min33, &format!("{run}!01234567890123456789012345678901"));
        for density in [1, 2, 8, 32, 33, 65] {
            let text = format!("{}!?", "a".repeat(density)).repeat(size / 65);
            count_progress(&Min2, &text);
            count_progress(&Group2, &text);
            let text = format!("{}!?#", "a".repeat(density)).repeat(size / 65);
            count_progress(&Group2, &text);
        }
    }
}

#[test]
fn atomic_contracts_use_explicit_expectations_not_a_rust_oracle() {
    let one = |span| iter::once(span).collect::<Vec<_>>();
    for (text, safe, grouped) in [
        ("", vec![], vec![]),
        ("aa!", one(0..3), one(0..3)),
        ("aa!bb!", vec![0..3, 3..6], one(0..6)),
        ("aa!#bb!", vec![0..3, 4..7], vec![0..3, 4..7]),
        ("\u{e9}aa!", one(2..5), one(2..5)),
    ] {
        assert_eq!(
            AtomicSafe
                .find_iter(text)
                .map(|m| m.range())
                .collect::<Vec<_>>(),
            safe
        );
        assert_eq!(AtomicSafe.count(text), safe.len());
        assert_eq!(
            AtomicOuter
                .find_iter(text)
                .map(|m| m.range())
                .collect::<Vec<_>>(),
            grouped
        );
        assert_eq!(AtomicOuter.count(text), grouped.len());
    }
    for text in ["ab", "aaab", "aaab#aaab", "\u{e9}aaab"] {
        assert_eq!(AtomicBlocked.count(text), 0, "{text:?}");
        assert!(AtomicBlocked.find(text).is_none(), "{text:?}");
    }
    assert_eq!(
        AtomicContinuation
            .find("aa!aa!!")
            .expect("test fixture must compile or produce the expected match")
            .range(),
        0..7
    );
    assert_eq!(AtomicContinuation.count("aa!aa!!"), 1);
    assert_eq!(AtomicContinuation.count("aa!aa!"), 0);
}

fn byte_parity<R: Regex<[u8]>>(matcher: &R, text: &[u8]) {
    let oracle = regex::bytes::RegexBuilder::new(matcher.as_str())
        .unicode(false)
        .build()
        .expect("test fixture must compile or produce the expected match");
    let expected: Vec<_> = oracle.find_iter(text).map(|m| m.range()).collect();
    assert_eq!(
        matcher
            .find_iter(text)
            .map(|m| m.range())
            .collect::<Vec<_>>(),
        expected,
        "byte Find {:?} {text:?}",
        matcher.as_str()
    );
    assert_eq!(
        matcher.count(text),
        expected.len(),
        "byte Count {:?} {text:?}",
        matcher.as_str()
    );
    for at in [0, 1, 7, 8, 31, 32, 33, 63, 64, 65, text.len(), usize::MAX] {
        let expected = if at <= text.len() {
            oracle.find_at(text, at).map(|m| m.range())
        } else {
            None
        };
        assert_eq!(
            matcher.find_at(text, at).map(|m| m.range()),
            expected,
            "byte offset {at} {:?} {text:?}",
            matcher.as_str()
        );
    }
}

#[test]
fn invalid_utf8_bytes_and_every_nonmember_position_remain_byte_safe() {
    for size in [8, 31, 32, 33, 63, 64, 65] {
        for position in 0..size {
            for invalid in [0, b'g', b'4', 0x7f, 0x80, 0xbf, 0xc0, 0xff] {
                let mut text = vec![b'a'; size];
                text[position] = invalid;
                text.extend_from_slice(b"!a!aaaaaaaaa!a!a");
                byte_parity(&BytesFixed, &text);
                byte_parity(&BytesSuffix, &text);
            }
        }
    }
    for byte in 0..=255 {
        let mut text = vec![b'a'; 65];
        text[32] = byte;
        byte_parity(&BytesFixed, &text);
        text.extend_from_slice(b"!a!a");
        byte_parity(&BytesSuffix, &text);
    }
}

fn invalid_offsets<R: Regex>(matcher: &R) {
    for text in [
        "\u{e9}aaaaaaaa!",
        "aa\u{20ac}aaaaaaaa!",
        "\u{1f642}aaaaaaaa!",
    ] {
        for at in (0..text.len()).filter(|&at| !text.is_char_boundary(at)) {
            assert!(
                catch_unwind(AssertUnwindSafe(|| matcher.find_at(text, at))).is_err(),
                "Find must reject offset {at} {:?} {text:?}",
                matcher.as_str()
            );
            assert!(
                catch_unwind(AssertUnwindSafe(|| matcher.is_match_at(text, at))).is_err(),
                "IsMatch must reject offset {at} {:?} {text:?}",
                matcher.as_str()
            );
            assert!(
                catch_unwind(AssertUnwindSafe(|| matcher.captures_at(text, at))).is_err(),
                "Captures must reject offset {at} {:?} {text:?}",
                matcher.as_str()
            );
            let mut locations = matcher.capture_locations();
            assert!(
                catch_unwind(AssertUnwindSafe(|| matcher.captures_read_at(
                    &mut locations,
                    text,
                    at
                )))
                .is_err(),
                "Read must reject offset {at} {:?} {text:?}",
                matcher.as_str()
            );
        }
    }
}

#[test]
fn public_utf8_offset_guard_covers_fixed_suffix_and_capture_fallbacks() {
    invalid_offsets(&Fixed8);
    invalid_offsets(&Min8);
    invalid_offsets(&Group8);
    invalid_offsets(&Captured);
    invalid_offsets(&ForcedNfa);
}

#[test]
fn shared_descriptors_support_concurrent_public_searches() {
    thread::scope(|scope| {
        for _ in 0..8 {
            scope.spawn(|| {
                for _ in 0..32 {
                    assert_eq!(Min8.count("aaaaaaaa!abcdefg#aaaaaaaa!abcdefg"), 2);
                    assert_eq!(Group8.count("aaaaaaaa!abcdefgaaaaaaaa!abcdefg"), 1);
                    assert_eq!(Fixed33.count("a".repeat(1024)), 31);
                    assert_eq!(
                        Min8.find("aaaaaaaa!abcdefg")
                            .expect("test fixture must compile or produce the expected match")
                            .range(),
                        0..16
                    );
                }
            });
        }
    });
}

fn late_ascii_prefix<R: Regex<[u8]>>(matcher: &R, minimum: usize) {
    let oracle = regex::bytes::RegexBuilder::new(matcher.as_str())
        .unicode(false)
        .build()
        .expect("test fixture must compile or produce the expected match");
    for start in [127, 128, 129, 255, 256, 257, 1024] {
        for high in [0x80, 0xc3, 0xff] {
            for extra in [0, 1, 31, 32, 33] {
                let mut text = vec![high; start];
                text.extend((0..minimum + extra).map(|index| if index % 2 == 0 { 0 } else { 127 }));
                text.extend_from_slice(&[high; 33]);
                assert_eq!(matcher.count(&text), 1, "minimum {minimum} start {start}");
                assert_eq!(matcher.count(&text), oracle.find_iter(&text).count());
                assert_eq!(
                    matcher
                        .find_iter(&text)
                        .map(|m| m.range())
                        .collect::<Vec<_>>(),
                    oracle
                        .find_iter(&text)
                        .map(|m| m.range())
                        .collect::<Vec<_>>()
                );
                for from in [0, 1, 3, 31, 33, start - 1, start, start + 1] {
                    assert_eq!(
                        matcher.find_at(&text, from).map(|m| m.range()),
                        oracle.find_at(&text, from).map(|m| m.range()),
                        "minimum {minimum} start {start} from {from}"
                    );
                }
                text.truncate(start + minimum - 1);
                assert_eq!(matcher.count(&text), 0, "short late run, minimum {minimum}");
                assert!(
                    matcher.find(&text).is_none(),
                    "short late run, minimum {minimum}"
                );
            }
        }
    }
}

macro_rules! late_prefix_test {
    ($name:ident, $pattern:literal, $minimum:literal) => {
        #[test]
        fn $name() {
            regex!(Ascii, $pattern, bytes, dialect = Rust);
            late_ascii_prefix(&Ascii, $minimum);
        }
    };
}

late_prefix_test!(late_ascii_min01, r"[\x00-\x7f]{1,}", 1);
late_prefix_test!(late_ascii_min02, r"[\x00-\x7f]{2,}", 2);
late_prefix_test!(late_ascii_min03, r"[\x00-\x7f]{3,}", 3);
late_prefix_test!(late_ascii_min04, r"[\x00-\x7f]{4,}", 4);
late_prefix_test!(late_ascii_min05, r"[\x00-\x7f]{5,}", 5);
late_prefix_test!(late_ascii_min06, r"[\x00-\x7f]{6,}", 6);
late_prefix_test!(late_ascii_min07, r"[\x00-\x7f]{7,}", 7);
late_prefix_test!(late_ascii_min08, r"[\x00-\x7f]{8,}", 8);
late_prefix_test!(late_ascii_min09, r"[\x00-\x7f]{9,}", 9);
late_prefix_test!(late_ascii_min10, r"[\x00-\x7f]{10,}", 10);
late_prefix_test!(late_ascii_min11, r"[\x00-\x7f]{11,}", 11);
late_prefix_test!(late_ascii_min12, r"[\x00-\x7f]{12,}", 12);
late_prefix_test!(late_ascii_min13, r"[\x00-\x7f]{13,}", 13);
late_prefix_test!(late_ascii_min14, r"[\x00-\x7f]{14,}", 14);
late_prefix_test!(late_ascii_min15, r"[\x00-\x7f]{15,}", 15);
late_prefix_test!(late_ascii_min16, r"[\x00-\x7f]{16,}", 16);
late_prefix_test!(late_ascii_min17, r"[\x00-\x7f]{17,}", 17);
late_prefix_test!(late_ascii_min18, r"[\x00-\x7f]{18,}", 18);
late_prefix_test!(late_ascii_min19, r"[\x00-\x7f]{19,}", 19);
late_prefix_test!(late_ascii_min20, r"[\x00-\x7f]{20,}", 20);
late_prefix_test!(late_ascii_min21, r"[\x00-\x7f]{21,}", 21);
late_prefix_test!(late_ascii_min22, r"[\x00-\x7f]{22,}", 22);
late_prefix_test!(late_ascii_min23, r"[\x00-\x7f]{23,}", 23);
late_prefix_test!(late_ascii_min24, r"[\x00-\x7f]{24,}", 24);
late_prefix_test!(late_ascii_min25, r"[\x00-\x7f]{25,}", 25);
late_prefix_test!(late_ascii_min26, r"[\x00-\x7f]{26,}", 26);
late_prefix_test!(late_ascii_min27, r"[\x00-\x7f]{27,}", 27);
late_prefix_test!(late_ascii_min28, r"[\x00-\x7f]{28,}", 28);
late_prefix_test!(late_ascii_min29, r"[\x00-\x7f]{29,}", 29);
late_prefix_test!(late_ascii_min30, r"[\x00-\x7f]{30,}", 30);
late_prefix_test!(late_ascii_min31, r"[\x00-\x7f]{31,}", 31);
late_prefix_test!(late_ascii_min32, r"[\x00-\x7f]{32,}", 32);

#[test]
fn direct_public_scanner_finds_late_hits_after_four_vector_absent_prefixes() {
    let scanner = regexity::_private::RangeScanner::new(&[(0, 127)], false);
    for minimum in 1..=32 {
        for start in [127, 128, 129, 255, 256, 257, 1024] {
            for high in [0x80, 0xc3, 0xff] {
                for length in [minimum - 1, minimum, minimum + 1, 31, 32, 33, 63, 64, 65] {
                    let mut bytes = vec![high; start];
                    bytes.extend((0..length).map(|index| if index % 2 == 0 { 0 } else { 127 }));
                    bytes.extend_from_slice(&[high; 33]);
                    for from in
                        (0..=33).chain([start - 1, start, start + 1, bytes.len(), bytes.len() + 1])
                    {
                        let expected = bytes.get(from..).and_then(|tail| {
                            tail.windows(minimum)
                                .position(|window| window.iter().all(u8::is_ascii))
                                .map(|offset| from + offset)
                        });
                        assert_eq!(
                            scanner.find_run(&bytes, from, minimum),
                            expected,
                            "late scanner: start={start}, length={length}, minimum={minimum}, from={from}, high={high}"
                        );
                    }
                    assert_eq!(
                        scanner.count_runs(&bytes, minimum),
                        usize::from(length >= minimum)
                    );
                }
            }
        }
    }
}
