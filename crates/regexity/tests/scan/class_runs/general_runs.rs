//! Independent public semantics and bounds for general nonempty class runs.
#![allow(
    clippy::unwrap_used,
    reason = "reference construction and capture access are test assertions"
)]

use std::thread;

use std::ops::Range;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicUsize, Ordering};

use regexity::{Regex, regex};
use std::iter;

regex!(Words, r"\w+", dialect = Rust);
regex!(Spaces, r"\s+", dialect = Rust);
regex!(Digits, r"\d+", dialect = Rust);
regex!(Punctuation, r"[^\w\s]+", dialect = Rust);
regex!(LettersMarks, r"[\p{L}\p{M}]+", dialect = Rust);
regex!(Folded, r"(?i:[ks])+", dialect = Rust);
regex!(Canonical, r"(?:\w){1,}", dialect = Rust);
regex!(AsciiWords, r"(?-u:\w)+", dialect = Rust);
regex!(Captured, r"(?P<word>(\w)+)", dialect = Rust);
regex!(Nullable, r"\w*", dialect = Rust);
regex!(NullableBody, r"(?:\w?)+", dialect = Rust);
regex!(Lazy, r"\w+?", dialect = Rust);
regex!(Minimum, r"\w{2,}", dialect = Rust);
regex!(Line, r"(?m:^\w+)", dialect = Rust);
regex!(Context, r"\b\w+!", dialect = Rust);
regex!(AtomicLetters, r"[\p{L}\p{M}]++", dialect = Pcre);
regex!(ByteWords, r"\w+", bytes);
regex!(ByteHigh, r"[\x00\x7f-\xff]+", bytes);
regex!(ReverseWords, r"\w+", dialect = DotNet, right_to_left);

type Groups = Vec<Option<Range<usize>>>;

fn groups(captures: &regexity::Captures<'_, str>) -> Groups {
    (0..captures.len())
        .map(|index| captures.get(index).map(|matched| matched.range()))
        .collect()
}

fn reference_groups(captures: &regex::Captures<'_>) -> Groups {
    captures
        .iter()
        .map(|matched| matched.map(|m| m.range()))
        .collect()
}

fn parity<R: Regex>(matcher: &R, haystack: &str, offsets: &[usize]) {
    let reference = regex::Regex::new(matcher.as_str())
        .expect("test fixture must compile or produce the expected match");
    let expected: Vec<_> = reference.find_iter(haystack).map(|m| m.range()).collect();
    assert_eq!(
        matcher.is_match(haystack),
        reference.is_match(haystack),
        "{:?}",
        matcher.as_str()
    );
    assert_eq!(
        matcher.find(haystack).map(|m| m.range()),
        expected.first().cloned()
    );
    assert_eq!(
        matcher.count(haystack),
        expected.len(),
        "{:?}",
        matcher.as_str()
    );
    assert_eq!(
        matcher
            .find_iter(haystack)
            .map(|m| m.range())
            .collect::<Vec<_>>(),
        expected
    );
    assert_eq!(
        matcher.count_span_bytes(haystack),
        expected.iter().map(Range::len).sum::<usize>()
    );
    assert_eq!(
        matcher.captures(haystack).as_ref().map(groups),
        reference.captures(haystack).as_ref().map(reference_groups)
    );
    assert_eq!(
        matcher
            .captures_iter(haystack)
            .map(|c| groups(&c))
            .collect::<Vec<_>>(),
        reference
            .captures_iter(haystack)
            .map(|c| reference_groups(&c))
            .collect::<Vec<_>>()
    );
    let mut locations = matcher.capture_locations();
    for &at in offsets {
        let found = reference.find_at(haystack, at).map(|m| m.range());
        assert_eq!(
            matcher.is_match_at(haystack, at),
            reference.is_match_at(haystack, at)
        );
        assert_eq!(matcher.find_at(haystack, at).map(|m| m.range()), found);
        let captures = reference.captures_at(haystack, at);
        assert_eq!(
            matcher.captures_at(haystack, at).as_ref().map(groups),
            captures.as_ref().map(reference_groups)
        );
        assert_eq!(
            matcher
                .captures_read_at(&mut locations, haystack, at)
                .map(|m| m.range()),
            found
        );
        if let Some(captures) = captures {
            assert_eq!(
                (0..locations.len())
                    .map(|index| locations.get(index).map(|(start, end)| start..end))
                    .collect::<Groups>(),
                reference_groups(&captures)
            );
        }
    }
}

fn small<R: Regex>(matcher: &R, haystack: &str) {
    let offsets: Vec<_> = haystack
        .char_indices()
        .map(|(at, _)| at)
        .chain(iter::once(haystack.len()))
        .collect();
    parity(matcher, haystack, &offsets);
}

#[test]
fn unicode_classes_and_canonical_minimum_preserve_all_public_operations() {
    for haystack in [
        "",
        "!",
        "abc_012",
        "\0\x7f",
        "\u{3b1}\u{3b2}!\u{416}\u{44f}",
        "\u{10400}\u{10428}!\u{1d7ce}",
        "a\u{301}!\u{301}b",
        "\u{212a}\u{17f} KksS!",
        " \t\r\n\u{a0}\u{2003}\u{2028}x",
        "0\u{660}\u{967}\u{1d7d9}!",
        "\u{1f642}!?\u{2014}a",
    ] {
        small(&Words, haystack);
        small(&Spaces, haystack);
        small(&Digits, haystack);
        small(&Punctuation, haystack);
        small(&LettersMarks, haystack);
        small(&Folded, haystack);
        small(&Canonical, haystack);
        small(&AsciiWords, haystack);
    }
}

#[test]
fn unicode_first_middle_last_and_dense_long_runs_keep_byte_spans() {
    for size in [1, 31, 32, 63, 64, 4095, 4096, 65_537] {
        for at in [0, size / 2, size] {
            for character in ["\u{3b1}", "\u{416}", "\u{10400}", "\u{301}"] {
                let haystack = format!("!{}{character}{}!", "a".repeat(at), "b".repeat(size - at));
                let offsets = [0, 1, 1 + at, 1 + at + character.len(), haystack.len()];
                parity(&Words, &haystack, &offsets);
                parity(&LettersMarks, &haystack, &offsets);
            }
        }
    }
    let dense = "a!\u{3b1}!\u{10400}!\u{301}!".repeat(8193);
    parity(&Words, &dense, &[0, 1, dense.len()]);
}

#[test]
fn no_match_prefix_suffix_and_early_match_long_tail_are_distinct() {
    for symbol in ["\u{3b1}", "\u{10400}", "\u{212a}", "\u{17f}"] {
        let misses = "!".repeat(65_537);
        for haystack in [
            misses.clone(),
            format!("{symbol}{misses}"),
            format!("{misses}{symbol}"),
            format!("{}{symbol}{}", &misses[..32_768], &misses[32_768..]),
        ] {
            parity(&Words, &haystack, &[0, haystack.len()]);
            parity(&Folded, &haystack, &[0, haystack.len()]);
        }
    }
}

#[test]
fn protected_variants_keep_capture_participation_and_nullable_progress() {
    for haystack in [
        "",
        "!",
        "a",
        "ab!c",
        "\u{3b1}\u{301}!\n\u{416}!",
        "\nabc!\nx!",
    ] {
        small(&Captured, haystack);
        small(&Nullable, haystack);
        small(&NullableBody, haystack);
        small(&Lazy, haystack);
        small(&Minimum, haystack);
        small(&Line, haystack);
        small(&Context, haystack);
    }
}

#[test]
fn atomic_standalone_class_has_the_same_maximal_runs_as_greedy_class() {
    // A standalone nonnullable single-class possessive loop cannot backtrack
    // against a suffix. Its language and selected spans equal the greedy loop.
    for haystack in ["", "!", "abc!\u{3b1}\u{301}!\u{10400}", "\u{301}a!b"] {
        let expected: Vec<_> = LettersMarks
            .find_iter(haystack)
            .map(|m| m.range())
            .collect();
        assert_eq!(
            AtomicLetters
                .find_iter(haystack)
                .map(|m| m.range())
                .collect::<Vec<_>>(),
            expected
        );
        assert_eq!(AtomicLetters.count(haystack), expected.len());
        assert_eq!(AtomicLetters.is_match(haystack), !expected.is_empty());
        assert_eq!(
            AtomicLetters.find(haystack).map(|m| m.range()),
            expected.first().cloned()
        );
        assert_eq!(
            AtomicLetters
                .captures_iter(haystack)
                .map(|c| groups(&c))
                .collect::<Vec<_>>(),
            LettersMarks
                .captures_iter(haystack)
                .map(|c| groups(&c))
                .collect::<Vec<_>>()
        );
    }
}

fn byte_parity<R: Regex<[u8]>>(matcher: &R, pattern: &str) {
    let reference = regex::bytes::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match");
    for haystack in [
        b"".as_slice(),
        b"\0\x7f\x80\xff",
        b"a\x80bc\xff0",
        b"\xc3\xa9_A\xff\0\x7f",
    ] {
        let expected: Vec<_> = reference.find_iter(haystack).map(|m| m.range()).collect();
        assert_eq!(matcher.count(haystack), expected.len());
        assert_eq!(
            matcher
                .find_iter(haystack)
                .map(|m| m.range())
                .collect::<Vec<_>>(),
            expected
        );
        assert_eq!(
            matcher
                .captures_iter(haystack)
                .map(|c| (0..c.len())
                    .map(|i| c.get(i).map(|m| m.range()))
                    .collect::<Groups>())
                .collect::<Vec<_>>(),
            reference
                .captures_iter(haystack)
                .map(|c| c.iter().map(|m| m.map(|m| m.range())).collect::<Groups>())
                .collect::<Vec<_>>()
        );
        for at in 0..=haystack.len() {
            assert_eq!(
                matcher.is_match_at(haystack, at),
                reference.is_match_at(haystack, at)
            );
            assert_eq!(
                matcher.find_at(haystack, at).map(|m| m.range()),
                reference.find_at(haystack, at).map(|m| m.range())
            );
        }
        for at in [haystack.len() + 1, usize::MAX] {
            assert!(!matcher.is_match_at(haystack, at));
            assert!(matcher.find_at(haystack, at).is_none());
        }
    }
}

#[test]
fn bytes_keep_ascii_classes_and_allow_invalid_utf8() {
    byte_parity(&ByteWords, r"(?-u:\w)+");
    byte_parity(&ByteHigh, r"(?-u:[\x00\x7f-\xff])+");
}

#[test]
fn public_offsets_enforce_utf8_and_return_absence_past_end() {
    let haystack = "\u{3b1}\u{10400}a";
    for at in (0..haystack.len()).filter(|&at| !haystack.is_char_boundary(at)) {
        let _is_match_panic = catch_unwind(AssertUnwindSafe(|| Words.is_match_at(haystack, at)))
            .expect_err("IsMatch rejects interior UTF-8 offsets");
        let _find_panic = catch_unwind(AssertUnwindSafe(|| Words.find_at(haystack, at)))
            .expect_err("Find rejects interior UTF-8 offsets");
        let _capture_panic = catch_unwind(AssertUnwindSafe(|| Words.captures_at(haystack, at)))
            .expect_err("Captures rejects interior UTF-8 offsets");
    }
    for haystack in ["", "abc", "\u{3b1}a"] {
        for at in [haystack.len(), haystack.len() + 1, usize::MAX] {
            assert!(!Words.is_match_at(haystack, at));
            assert!(Words.find_at(haystack, at).is_none());
            assert!(Words.captures_at(haystack, at).is_none());
        }
    }
}

#[test]
fn helper_bounds_and_unicode_decode_follow_valid_boundary_contract() {
    fn member(character: char) -> bool {
        character == 'a' || character == '\u{10400}'
    }
    let mask = 1_u128 << b'a';
    for haystack in ["", "!", "a", "\u{3b1}a", "\u{10400}!", "!\u{10400}"] {
        for at in haystack
            .char_indices()
            .map(|(at, _)| at)
            .chain([haystack.len()])
        {
            assert_eq!(
                regexity::_private::contains_class_run(haystack.as_bytes(), at, mask, member),
                haystack[at..].chars().any(member)
            );
        }
        for at in [haystack.len() + 1, usize::MAX] {
            assert!(!regexity::_private::contains_class_run(
                haystack.as_bytes(),
                at,
                mask,
                member
            ));
        }
    }
}

#[test]
fn helper_ascii_mask_includes_zero_and_highest_ascii_bit() {
    fn member(character: char) -> bool {
        matches!(character, '\0' | '\x7f' | '\u{10400}')
    }
    let mask = 1_u128 | (1_u128 << 127);
    for byte in 0_u8..=127 {
        let input = [byte];
        assert_eq!(
            regexity::_private::contains_class_run(&input, 0, mask, member),
            matches!(byte, 0 | 127)
        );
    }
    for haystack in ["\u{3b1}\0", "\u{10400}\x7f", "!\x7f", "!\0", "\u{3b1}!"] {
        for at in haystack
            .char_indices()
            .map(|(at, _)| at)
            .chain([haystack.len()])
        {
            assert_eq!(
                regexity::_private::contains_class_run(haystack.as_bytes(), at, mask, member),
                haystack[at..].chars().any(member)
            );
        }
    }
}

#[test]
fn boolean_helper_uses_ascii_mask_and_stops_before_unicode_tail() {
    static DECODED: AtomicUsize = AtomicUsize::new(0);
    fn member(character: char) -> bool {
        DECODED.fetch_add(1, Ordering::Relaxed);
        character == '\u{10400}'
    }
    let tail = format!("a{}\u{10400}", "!".repeat(65_537));
    DECODED.store(0, Ordering::Relaxed);
    assert!(regexity::_private::contains_class_run(
        tail.as_bytes(),
        0,
        1_u128 << b'a',
        member
    ));
    assert_eq!(DECODED.load(Ordering::Relaxed), 0);
    assert!(regexity::_private::contains_class_run(
        tail.as_bytes(),
        1,
        1_u128 << b'a',
        member
    ));
    assert_eq!(DECODED.load(Ordering::Relaxed), 1);
    let ascii = "!".repeat(65_537);
    DECODED.store(0, Ordering::Relaxed);
    assert!(!regexity::_private::contains_class_run(
        ascii.as_bytes(),
        0,
        1_u128 << b'a',
        member
    ));
    assert_eq!(DECODED.load(Ordering::Relaxed), 0);
}

#[test]
fn reverse_class_search_preserves_rightmost_selection() {
    let haystack = "!ab!\u{3b1}\u{416}!";
    const { assert!(ReverseWords::RIGHT_TO_LEFT) };
    assert_eq!(
        ReverseWords
            .find(haystack)
            .expect("test fixture must compile or produce the expected match")
            .range(),
        4..8
    );
    assert_eq!(
        ReverseWords
            .find_at(haystack, 4)
            .expect("test fixture must compile or produce the expected match")
            .range(),
        1..3
    );
    assert_eq!(ReverseWords.count(haystack), 2);
    assert_eq!(
        ReverseWords
            .captures(haystack)
            .expect("test fixture must compile or produce the expected match")
            .get(0)
            .expect("test fixture must compile or produce the expected match")
            .range(),
        4..8
    );
}

#[test]
fn shared_matchers_have_no_cross_thread_run_state() {
    thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                for _ in 0..16 {
                    small(&Words, "!\u{3b1}\u{301}!\u{10400}!");
                    small(&Captured, "a!\u{416}\u{301}!");
                }
            });
        }
    });
}
