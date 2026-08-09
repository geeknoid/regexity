//! Independent public-API contracts for class / literal marker / class searches.

use std::sync::Barrier;
use std::thread;

use regexity::{Regex, regex};
use std::iter;

regex!(Colon, r"[a-z]+:[0-9]+", dialect = Rust);
regex!(Arrow, r"[A-F]{2,}->[02468]{3,}", dialect = Rust);
regex!(
    Nested,
    r"(?P<record>(?P<left>([a-f]{2,}))(?P<marker>=>)(?P<right>([0-9]{2,})))",
    dialect = Rust
);
regex!(
    UnicodePrefix,
    r"(?P<left>[\p{L}]{2,})@(?P<right>[0-9]+)",
    dialect = Rust
);
regex!(
    ComplementPrefix,
    r"(?P<left>[^,;]+);(?P<right>[0-9]+)",
    dialect = Rust
);
regex!(OverlappingMarkers, r"[a-z]+::[a-z:0-9]+", dialect = Rust);
regex!(LargeMinimum, r"a+:[a:0-9]{100000,}", dialect = Rust);
regex!(Lazy, r"[a-z]+?:[0-9]+", dialect = Rust);
regex!(BoundedTail, r"[a-z]+:[0-9]{1,3}", dialect = Rust);
regex!(NullablePrefix, r"[a-z]*:[0-9]+", dialect = Rust);
regex!(NullableTail, r"[a-z]+:[0-9]*", dialect = Rust);
regex!(OverlappingPrefix, r"[a-z:]+:[0-9]+", dialect = Rust);
regex!(UnicodeTail, r"[a-z]+:\p{N}+", dialect = Rust);
regex!(
    Atomic,
    r"(?P<left>(?>[A-F]{2,}))=>(?P<right>[0-9]{2,}+)",
    dialect = Pcre
);
regex!(AtomicOverlap, r"(?>[a:]+):[0-9]+", dialect = Pcre);
regex!(Concurrent, r"([G-P]{2,})%([13579]+)", dialect = Rust);

fn parity<R: Regex>(matcher: &R, haystack: &str, exhaustive_offsets: bool) {
    let oracle = regex::Regex::new(matcher.as_str()).expect("shared Rust syntax");
    assert_eq!(
        matcher.is_match(haystack),
        oracle.is_match(haystack),
        "{:?}",
        matcher.as_str()
    );
    assert_eq!(
        matcher.count(haystack),
        oracle.find_iter(haystack).count(),
        "{:?}",
        matcher.as_str()
    );
    assert_eq!(
        matcher
            .find_iter(haystack)
            .map(|m| m.range())
            .collect::<Vec<_>>(),
        oracle
            .find_iter(haystack)
            .map(|m| m.range())
            .collect::<Vec<_>>(),
        "{:?}",
        matcher.as_str()
    );
    assert_eq!(matcher.captures_len(), oracle.captures_len());
    assert_eq!(
        matcher.capture_names().collect::<Vec<_>>(),
        oracle.capture_names().collect::<Vec<_>>()
    );
    let mut offsets = vec![0, haystack.len()];
    if exhaustive_offsets {
        offsets.extend(haystack.char_indices().map(|(at, _)| at));
    } else {
        offsets.extend(haystack.char_indices().map(|(at, _)| at).take(4));
        offsets.extend(haystack.char_indices().rev().map(|(at, _)| at).take(4));
    }
    offsets.sort_unstable();
    offsets.dedup();
    for at in offsets {
        assert_eq!(
            matcher.is_match_at(haystack, at),
            oracle.is_match_at(haystack, at),
            "{} at {at}",
            matcher.as_str()
        );
        assert_eq!(
            matcher.find_at(haystack, at).map(|m| m.range()),
            oracle.find_at(haystack, at).map(|m| m.range()),
            "{} at {at}",
            matcher.as_str()
        );
        let expected = oracle.captures_at(haystack, at).map(|caps| {
            (0..oracle.captures_len())
                .map(|i| caps.get(i).map(|m| m.range()))
                .collect::<Vec<_>>()
        });
        let actual = matcher.captures_at(haystack, at).map(|caps| {
            (0..matcher.captures_len())
                .map(|i| caps.get(i).map(|m| m.range()))
                .collect::<Vec<_>>()
        });
        assert_eq!(actual, expected, "{} at {at}", matcher.as_str());
        let mut locations = matcher.capture_locations();
        let found = matcher.captures_read_at(&mut locations, haystack, at);
        assert_eq!(
            found.map(|m| m.range()),
            expected.as_ref().and_then(|caps| caps[0].clone())
        );
        if let Some(expected) = expected {
            for (i, span) in expected.into_iter().enumerate() {
                assert_eq!(locations.get(i), span.map(|span| (span.start, span.end)));
            }
        }
    }
}

#[test]
fn greedy_markers_reject_malformed_candidates_and_preserve_priority() {
    for text in [
        "",
        ":",
        "a:",
        ":1",
        "a:x b:22 c:333",
        "abc:0012def:34",
        "aaa::1 b:2",
        "a:1:a:222",
        "\u{1f600}abc:123\u{e9}def:4",
    ] {
        parity(&Colon, text, true);
    }
    for text in [
        "",
        "A->024",
        "AB->02",
        "AB->024",
        "ABC->02468 AB->246",
        "AB-->024 AC->888",
        "AB->0246C->024",
        "ZZAB->024!CD->888",
    ] {
        parity(&Arrow, text, true);
    }
}

#[test]
fn nested_capture_wrappers_reconstruct_every_group_and_name() {
    for text in [
        "",
        "a=>12",
        "ab=>1",
        "abcd=>00123 ef=>99",
        "ab=>x cd=>23",
        "\u{e9}abcdef=>0123!ab=>45",
        "ab=>123cd=>456",
    ] {
        parity(&Nested, text, true);
    }
    let caps = Nested.captures("!abcd=>0123").expect("record");
    assert_eq!(caps.name("record").map(|m| m.range()), Some(1..11));
    assert_eq!(caps.name("left").map(|m| m.range()), Some(1..5));
    assert_eq!(caps.name("marker").map(|m| m.range()), Some(5..7));
    assert_eq!(caps.name("right").map(|m| m.range()), Some(7..11));
}

#[test]
fn unicode_prefix_counts_scalars_and_never_crosses_separator() {
    for text in [
        "",
        "\u{e9}@1",
        "\u{e9}\u{3b2}@123",
        "!\u{e9}word@123 \u{e9}word@456",
        "\u{1f600}\u{e9}\u{3b2}@12,\u{10400}a@3",
        "a\u{301}@1 ab@2",
        "\u{212a}\u{17f}@01!ab@2",
    ] {
        parity(&UnicodePrefix, text, true);
    }
    parity(&UnicodePrefix, &"\u{e9}word@123 ".repeat(97), false);
}

#[test]
fn complement_prefix_checks_unicode_membership_not_high_byte_guess() {
    for text in [
        "",
        ";1",
        ",;1",
        "\u{e9};123",
        "\u{1f600}\u{10400};1",
        "ab;1cd;22",
        "a;bad,b;12",
        "\u{e9},\u{3b2};12;\u{1f600};3",
    ] {
        parity(&ComplementPrefix, text, true);
    }
    for size in [31, 32, 33, 255, 256, 257, 65_537] {
        parity(
            &ComplementPrefix,
            &format!("{};123", "\u{e9}".repeat(size)),
            false,
        );
        parity(&ComplementPrefix, &"x".repeat(size), false);
    }
}

#[test]
fn overlapping_marker_occurrences_and_suffix_runs_keep_leftmost_greedy_match() {
    for text in [
        "",
        "a::b",
        "a:::b",
        "a::::",
        "abc::def::123!x::y",
        "a::?b::12",
        "::a::b",
        "a::1b::2c::3",
    ] {
        parity(&OverlappingMarkers, text, true);
    }
    for repeats in [1, 2, 17, 257] {
        parity(
            &OverlappingMarkers,
            &format!("{}!", "a::b::".repeat(repeats)),
            false,
        );
    }
}

#[test]
fn minimum_lengths_size_bands_and_candidate_density() {
    for size in [
        0, 1, 2, 3, 15, 16, 17, 31, 32, 33, 63, 64, 65, 255, 256, 257, 4095, 4096, 4097, 65_537,
    ] {
        for text in [
            "x".repeat(size),
            format!("{}:123", "a".repeat(size)),
            format!("{}ab:12!", "!".repeat(size)),
            format!("{}AF->024!", "A->x!".repeat(size / 5)),
        ] {
            parity(&Colon, &text, false);
            parity(&Arrow, &text, false);
        }
    }
    parity(&Colon, &"a:1!".repeat(1024), false);
}

#[test]
fn failed_large_tail_minimum_and_later_candidate_recovery() {
    for text in [
        "a:0".repeat(8192),
        format!("a:{}", "0".repeat(99_999)),
        format!("a:{}!", "0".repeat(100_000)),
        format!("a:0!aa:{}!", "0".repeat(100_001)),
    ] {
        parity(&LargeMinimum, &text, false);
    }
}

#[test]
fn structurally_declined_shapes_still_obey_rust_contracts() {
    for text in [
        "",
        ":1",
        "a:",
        "aaa:12345 b:2",
        "a::12",
        "a:\u{661}\u{662}!",
        "\u{e9}abc:12",
        "aaa:xyz b:1234",
    ] {
        parity(&Lazy, text, true);
        parity(&BoundedTail, text, true);
        parity(&NullablePrefix, text, true);
        parity(&NullableTail, text, true);
        parity(&OverlappingPrefix, text, true);
        parity(&UnicodeTail, text, true);
    }
}

#[test]
fn generated_prefix_marker_tail_cross_product_matches_reference() {
    for prefix in ["", "a", "abc", "\u{e9}ab", "\u{3b2}\u{10400}", "!,ab"] {
        for marker in ["", ":", "::", ";", "@", ":bad!b:"] {
            for tail in ["", "0", "123", "12a:3", "\u{661}2", "99;7"] {
                let text = format!("{prefix}{marker}{tail}!cd:45");
                parity(&Colon, &text, true);
                parity(&UnicodePrefix, &text, true);
                parity(&ComplementPrefix, &text, true);
            }
        }
    }
}

#[test]
fn concurrent_first_use_of_shared_scanners_keeps_capture_results_isolated() {
    let barrier = Barrier::new(8);
    thread::scope(|scope| {
        for worker in 0..8 {
            let barrier = &barrier;
            scope.spawn(move || {
                barrier.wait();
                for round in 0..16 {
                    let text = format!("{}\u{e9}GHI%135!JK%9!", "!".repeat(worker * 17 + round));
                    parity(&Concurrent, &text, false);
                }
            });
        }
    });
}

#[test]
fn atomic_and_possessive_contracts_use_explicit_expected_spans() {
    for (text, expected, last_starts) in [
        ("", vec![], vec![]),
        ("A=>12", vec![], vec![]),
        ("AB=>1 CD=>22", iter::once(6..12).collect(), vec![6]),
        ("!ABCD=>0012 EF=>34", vec![1..11, 12..18], vec![3, 12]),
        ("\u{e9}AB=>12", iter::once(2..8).collect(), vec![2]),
    ] {
        assert_eq!(Atomic.is_match(text), !expected.is_empty());
        assert_eq!(Atomic.count(text), expected.len());
        assert_eq!(
            Atomic
                .find_iter(text)
                .map(|m| m.range())
                .collect::<Vec<_>>(),
            expected
        );
        for at in text
            .char_indices()
            .map(|(at, _)| at)
            .chain(iter::once(text.len()))
        {
            let expected_at = expected
                .iter()
                .zip(&last_starts)
                .find(|(_, last_start)| at <= **last_start)
                .map(|(span, _)| span.start.max(at)..span.end);
            assert_eq!(Atomic.find_at(text, at).map(|m| m.range()), expected_at);
            assert_eq!(Atomic.is_match_at(text, at), expected_at.is_some());
            assert_eq!(
                Atomic.captures_at(text, at).map(|c| c.overall().range()),
                expected_at
            );
        }
    }
    let caps = Atomic.captures("ABCD=>0012").expect("atomic record");
    assert_eq!(caps.name("left").map(|m| m.range()), Some(0..4));
    assert_eq!(caps.name("right").map(|m| m.range()), Some(6..10));
    // The atomic prefix consumes the colon; backtracking it is forbidden.
    assert!(!AtomicOverlap.is_match("aa:123 a:4"));
    assert_eq!(AtomicOverlap.count("aa:123 a:4"), 0);
    assert!(AtomicOverlap.find("aa:123 a:4").is_none());
    assert!(AtomicOverlap.captures("aa:123 a:4").is_none());
}
