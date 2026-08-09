//! Lightweight independent public oracles for cached Count prefixes and hybrid captures.
#![allow(
    missing_docs,
    clippy::unwrap_used,
    clippy::regex_creation_in_loops,
    reason = "test fixtures use independently compiled reference expressions"
)]

use std::thread;

use regexity::{Regex, regex};

macro_rules! prefix_case {
    ($test:ident, $normal:ident, $forced:ident, $pattern:literal, $sample:literal) => {
        regex!($normal, $pattern, dialect = Rust);
        regex!(
            $forced,
            $pattern,
            dialect = Rust,
            force_backend = CountCommonPrefixClassSuffix
        );
        #[test]
        fn $test() {
            let oracle = regex::Regex::new($pattern)
                .expect("test fixture must compile or produce the expected match");
            for padding in 0..=65 {
                for copies in [0, 1, 2, 17, 257] {
                    let text = format!(
                        "{}{}{}{}",
                        "z".repeat(padding),
                        "\u{e9}".repeat(padding),
                        $sample.repeat(copies),
                        "qr/!xy:!aaab!long-prefix/!uv/!"
                    );
                    for actual in [$normal.count(&text), $forced.count(&text)] {
                        assert_eq!(
                            actual,
                            oracle.find_iter(&text).count(),
                            "{} padding={padding} copies={copies}",
                            $pattern
                        );
                    }
                }
            }
            check_public(&$normal, $pattern, $sample);
            check_public(&$forced, $pattern, $sample);
        }
    };
}

prefix_case!(
    two_byte_prefix,
    TwoByte,
    TwoByteForced,
    r"xy[/:](?:X|YZ)",
    "xy:!xy/Xxy:YZxy/xy:YZ"
);
prefix_case!(
    overlapping_prefix_and_ordered_short_suffix,
    ShortFirst,
    ShortFirstForced,
    r"qr[/:](?:qr|qrqr)",
    "qr/qrqr/qrqr:qrqr:qr"
);
prefix_case!(
    ordered_long_suffix,
    LongFirst,
    LongFirstForced,
    r"qr[/:](?:qrqr|qr)",
    "qr/qrqr/qrqr:qrqr:qr"
);
prefix_case!(
    prefix_inside_separator_and_suffix,
    Overlap,
    OverlapForced,
    r"aa[ab](?:aa|aaaa)",
    "aaaaaaaaaaabaaaaaaabaa"
);
prefix_case!(
    arbitrary_long_prefix,
    LongPrefix,
    LongPrefixForced,
    r"long-prefix[/:](?:tail|tailtail)",
    "long-prefix/!long-prefix:taillong-prefix/tailtail"
);
prefix_case!(
    finite_greedy_minimum_and_maximum,
    Bounded,
    BoundedForced,
    r"uv[/:]a{1,3}",
    "uv/uv/auv:aauv/aaaauv/auv:"
);

regex!(UnicodePrefix, r"\x{e9}q[/:](?:a|bb)", dialect = Rust);
regex!(NullableSuffix, r"uv[/:]a{0,3}", dialect = Rust);
regex!(NullableSeparator, r"uv[/:]{0,1}(?:a|bb)", dialect = Rust);
regex!(EmptyProgress, r"(?:uv[/:](?:a|bb))?", dialect = Rust);
regex!(Hybrid, r"ab[cd]+|ef[gh]+|ij[kl]+", dialect = Rust);
regex!(
    HybridForced,
    r"ab[cd]+|ef[gh]+|ij[kl]+",
    dialect = Rust,
    force_backend = Dfa
);
regex!(HybridLazy, r"ab[cd]+?|ef[gh]+?|ij[kl]+?", dialect = Rust);
regex!(
    BoundaryForced,
    r"\b(?:ab[cd]+|ef[gh]+|ij[kl]+)\b",
    dialect = Rust,
    force_backend = Dfa
);
regex!(
    CapturedForced,
    r"(ab[cd]+)|(ef[gh]+)|(ij[kl]+)",
    dialect = Rust,
    force_backend = Dfa
);
regex!(WordsControl, r"\w+", dialect = Rust);
regex!(Reset, r"ab\Kcd|ef\Kgh", dialect = Pcre);
regex!(Backref, r"(?<x>a|b)\k<x>", dialect = Pcre);
regex!(LookCapture, r"(?=(?<x>ab|ef))\k<x>", dialect = Pcre);

fn check_public<R: Regex<str>>(matcher: &R, pattern: &str, text: &str) {
    let oracle = regex::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match");
    let spans: Vec<_> = oracle.find_iter(text).map(|m| m.range()).collect();
    assert_eq!(
        matcher
            .find_iter(text)
            .map(|m| m.range())
            .collect::<Vec<_>>(),
        spans,
        "{pattern} on {text:?}"
    );
    assert_eq!(matcher.count(text), spans.len(), "{pattern} on {text:?}");
    assert_eq!(matcher.is_match(text), !spans.is_empty());
    assert_eq!(
        matcher
            .captures_iter(text)
            .map(|c| c.iter().map(|m| m.map(|m| m.range())).collect::<Vec<_>>())
            .collect::<Vec<_>>(),
        oracle
            .captures_iter(text)
            .map(|c| c.iter().map(|m| m.map(|m| m.range())).collect::<Vec<_>>())
            .collect::<Vec<_>>(),
        "{pattern} captures on {text:?}"
    );
    let mut locations = matcher.capture_locations();
    for start in
        text.char_indices()
            .map(|(start, _)| start)
            .chain([text.len(), text.len() + 1, usize::MAX])
    {
        // Regexity promises None past the end; the oracle rejects usize::MAX.
        let expected = if start <= text.len() {
            oracle.captures_at(text, start)
        } else {
            None
        };
        let expected_span = expected.as_ref().map(|c| {
            c.get(0)
                .expect("test fixture must compile or produce the expected match")
                .range()
        });
        assert_eq!(
            matcher.find_at(text, start).map(|m| m.range()),
            expected_span
        );
        assert_eq!(
            matcher
                .captures_at(text, start)
                .map(|c| { c.iter().map(|m| m.map(|m| m.range())).collect::<Vec<_>>() }),
            expected
                .as_ref()
                .map(|c| c.iter().map(|m| m.map(|m| m.range())).collect::<Vec<_>>()),
            "{pattern} start={start} on {text:?}"
        );
        assert_eq!(
            matcher
                .captures_read_at(&mut locations, text, start)
                .map(|m| m.range()),
            expected_span
        );
        if let Some(expected) = expected {
            assert_eq!(locations.len(), oracle.captures_len());
            assert_eq!(
                locations.participating_len(),
                expected.iter().flatten().count()
            );
            for group in 0..=oracle.captures_len() {
                assert_eq!(
                    locations.get(group),
                    expected.get(group).map(|m| (m.start(), m.end()))
                );
            }
        }
    }
    assert_eq!(
        matcher.replace_all(text, "<$0>"),
        oracle.replace_all(text, "<$0>")
    );
}

#[test]
fn failed_suffix_does_not_skip_later_overlapping_prefixes() {
    for size in [0, 1, 2, 31, 32, 33, 255, 4096] {
        let text = format!("{}aaabaaaaaabaa", "aa".repeat(size));
        check_public(&OverlapForced, r"aa[ab](?:aa|aaaa)", &text);
        let late = format!("{}xy/YZ", "xy/!".repeat(size));
        assert_eq!(TwoByteForced.count(&late), 1, "size={size}");
    }
}

#[test]
fn overlapping_prefix_counts_exhaust_short_adversarial_inputs() {
    let oracle = regex::Regex::new(r"aa[ab](?:aa|aaaa)")
        .expect("test fixture must compile or produce the expected match");
    for length in 0..=9 {
        for mut encoded in 0..3usize.pow(length) {
            let mut text = String::new();
            for _ in 0..length {
                text.push(['a', 'b', '!'][encoded % 3]);
                encoded /= 3;
            }
            let expected = oracle.find_iter(&text).count();
            assert_eq!(Overlap.count(&text), expected, "{text:?}");
            assert_eq!(OverlapForced.count(&text), expected, "{text:?}");
        }
    }
}

#[test]
fn unicode_prefix_and_nullable_fallbacks_match_independent_oracle() {
    for text in [
        "",
        "\u{e9}q/a\u{e9}q:bb",
        "uv/uv:aaaauv/bb",
        "\u{1f980}uv/a!uv/bb",
    ] {
        check_public(&UnicodePrefix, r"\x{e9}q[/:](?:a|bb)", text);
        check_public(&NullableSuffix, r"uv[/:]a{0,3}", text);
        check_public(&NullableSeparator, r"uv[/:]{0,1}(?:a|bb)", text);
        check_public(&EmptyProgress, r"(?:uv[/:](?:a|bb))?", text);
    }
}

#[test]
fn hybrid_group_zero_preserves_order_offsets_and_reused_locations() {
    for text in [
        "",
        "ab",
        "abddddabccc",
        "\u{1f980}efghg!abccd!ijkll",
        "abx abcd ef ijk",
        "ijlll abcd efgg",
    ] {
        check_public(&Hybrid, r"ab[cd]+|ef[gh]+|ij[kl]+", text);
        check_public(&HybridForced, r"ab[cd]+|ef[gh]+|ij[kl]+", text);
        assert_eq!(Hybrid.captures_len(), 1);
        if let Some(captures) = Hybrid.captures(text) {
            assert_eq!(captures.len(), 1);
            assert_eq!(captures.get(1), None);
            assert_eq!(
                captures.overall().range(),
                Hybrid
                    .find(text)
                    .expect("test fixture must compile or produce the expected match")
                    .range()
            );
        }
    }
}

#[test]
fn lazy_extent_and_unicode_boundary_fallback_keep_capture_semantics() {
    for text in [
        "abcc efgh ijkk",
        "\u{3b1}abcc abdd",
        "\u{e9} abcd \u{1f980}efgh",
        "abcc\u{3b1}",
        "",
    ] {
        check_public(&HybridLazy, r"ab[cd]+?|ef[gh]+?|ij[kl]+?", text);
        check_public(&BoundaryForced, r"\b(?:ab[cd]+|ef[gh]+|ij[kl]+)\b", text);
    }
}

#[test]
fn nonzero_capture_slots_are_repopulated_not_replaced_by_group_zero_only() {
    for text in ["abcc efgh ijkk", "efgg abdd", "\u{e9}ijll", "miss", ""] {
        check_public(&CapturedForced, r"(ab[cd]+)|(ef[gh]+)|(ij[kl]+)", text);
    }
    let mut locations = CapturedForced.capture_locations();
    CapturedForced
        .captures_read(&mut locations, "abcc")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(locations.get(1), Some((0, 4)));
    CapturedForced
        .captures_read(&mut locations, "efgh")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(locations.len(), 4);
    assert_eq!(locations.get(1), None);
    assert_eq!(locations.get(2), Some((0, 4)));
    assert_eq!(locations.get(3), None);
    Hybrid
        .captures_read(&mut locations, "ijkk")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(locations.len(), 1);
    assert_eq!(locations.get(1), None);
    CapturedForced
        .captures_read(&mut locations, "abdd")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(locations.len(), 4);
    assert_eq!(locations.get(1), Some((0, 4)));
}

#[test]
fn erased_count_outputs_preserve_backreference_and_lookaround_dependencies() {
    // PCRE-only constructs have explicit expected spans, not a Rust-regex oracle.
    assert_eq!(Backref.count("aa ab bb ba aa"), 3);
    assert_eq!(
        Backref
            .find_iter("aa ab bb ba aa")
            .map(|m| m.range())
            .collect::<Vec<_>>(),
        [0..2, 6..8, 12..14]
    );
    assert_eq!(
        Backref
            .captures("bb")
            .expect("test fixture must compile or produce the expected match")
            .name_text("x"),
        Some("b")
    );
    assert_eq!(LookCapture.count("ab xx ef ab"), 3);
    assert_eq!(
        LookCapture
            .captures("!ef")
            .expect("test fixture must compile or produce the expected match")
            .name_text("x"),
        Some("ef")
    );
    assert_eq!(Reset.count("abcd efgh abcd"), 3);
    assert_eq!(
        Reset
            .captures_iter("abcd efgh abcd")
            .map(|c| c.overall().range())
            .collect::<Vec<_>>(),
        [2..4, 7..9, 12..14]
    );
}

#[test]
fn ordinary_words_are_a_semantic_control_not_a_hybrid_admission_claim() {
    check_public(&WordsControl, r"\w+", "\u{e9}lan alpha \u{3b2}eta");
}

#[test]
#[should_panic(expected = "character boundary")]
fn hybrid_capture_search_rejects_a_mid_scalar_start() {
    let _ = Hybrid.captures_at("\u{1f980}abcd", 1);
}

#[test]
#[should_panic(expected = "character boundary")]
fn hybrid_location_search_rejects_a_mid_scalar_start() {
    let mut locations = Hybrid.capture_locations();
    let _ = Hybrid.captures_read_at(&mut locations, "\u{1f980}abcd", 1);
}

#[test]
fn cached_prefix_and_hybrid_matchers_are_reentrant_across_threads() {
    thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                for _ in 0..32 {
                    assert_eq!(TwoByteForced.count("xy/Xxy:YZxy/!xy/X"), 3);
                    assert_eq!(
                        Hybrid
                            .captures("!efgh")
                            .expect("test fixture must compile or produce the expected match")
                            .overall()
                            .range(),
                        1..5
                    );
                }
            });
        }
    });
}
