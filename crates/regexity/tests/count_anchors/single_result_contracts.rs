//! Independent public contracts for single-result Count and its exclusions.

use std::thread;

use regexity::{Regex, regex};

fn samples() -> Vec<String> {
    let alphabet = ["a", "b", "!", "\n", "\r", "\u{e9}", "\u{1f980}"];
    let mut texts = vec![String::new()];
    for length in 1..=3 {
        for mut ordinal in 0..alphabet.len().pow(length) {
            let mut text = String::new();
            for _ in 0..length {
                text.push_str(alphabet[ordinal % alphabet.len()]);
                ordinal /= alphabet.len();
            }
            texts.push(text);
        }
    }
    texts.extend(
        [
            "ivyelm!",
            "elmivy",
            "abab",
            "baba",
            "ababc",
            "byby",
            "axby",
            "ab\nba\r\nab\n",
            "ab\r\n",
            "\u{e9}ab",
            "\u{1f980}ab",
            "word-\u{e9}",
            "aa",
            "aaaa",
            "abb",
            "ab\n\n",
            " 73.205.9\n",
            " 8.0.314\n",
            " 73.205.9\n 8.0.314\n",
            " 73.205.9",
            " 73.205.9\r\n",
            " \u{661}.\u{662}.\u{663}\n",
            "\u{428}\u{435}\u{440} e123 x",
            "\u{428}\u{435}\u{440} \u{4e16}\u{754c} \u{3b1}\u{3b2} caf\u{e9} 12345 \u{2014} text.\n",
            "ab\u{2003}e\u{661}\u{662}\u{663} y",
            "[\u{413}\u{440}] \u{422}\u{438}\u{442}_e1234.5 x (\u{4e16}bcdefgh)",
            "[Grp] Title.ep123 [AbCdEf12]",
            "word \u{e9}1",
            "\u{3b1}\u{3b2}\u{3b3}",
            "x\u{3b1}",
            "\u{416}\u{3b1} ",
        ]
        .map(str::to_owned),
    );
    for length in [255, 256, 257, 4095, 4096, 4097, 65_536] {
        texts.extend([
            "~".repeat(length),
            format!("{}ab", "~".repeat(length)),
            "ab".repeat(length / 2),
            format!("{}\n", "ab".repeat(length / 2)),
            format!("{}\u{e9}", "ab".repeat(length / 2)),
            "ivy".repeat(length / 3),
            format!("{} 902.76.1301\n", "~".repeat(length)),
            format!("{} 902.76.1301\n", " 73.205.9\n".repeat(length / 10)),
        ]);
    }
    texts
}

fn parity<R: Regex>(matcher: &R, pattern: &str) {
    let reference = regex::Regex::new(pattern).expect("valid Rust reference pattern");
    let mut locations = matcher.capture_locations();
    for text in samples() {
        let expected = reference.find_iter(&text).count();
        assert_eq!(matcher.count(&text), expected, "{pattern:?}, {text:?}");
        assert_eq!(matcher.find_iter(&text).count(), expected, "{pattern:?}");
        assert_eq!(matcher.count(&text), expected, "reused Count: {pattern:?}");
        assert_eq!(matcher.is_match(&text), expected != 0, "{pattern:?}");
        let actual: Vec<_> = matcher
            .find_iter(&text)
            .map(|m| (m.start(), m.end()))
            .collect();
        let expected: Vec<_> = reference
            .find_iter(&text)
            .map(|m| (m.start(), m.end()))
            .collect();
        assert_eq!(actual, expected, "{pattern:?}, {text:?}");
        let actual: Vec<Vec<_>> = matcher
            .captures_iter(&text)
            .map(|caps| {
                (0..reference.captures_len())
                    .map(|index| caps.get(index).map(|m| (m.start(), m.end())))
                    .collect()
            })
            .collect();
        let expected: Vec<Vec<_>> = reference
            .captures_iter(&text)
            .map(|caps| {
                (0..reference.captures_len())
                    .map(|index| caps.get(index).map(|m| (m.start(), m.end())))
                    .collect()
            })
            .collect();
        assert_eq!(actual, expected, "capture preservation: {pattern:?}");
        let found = matcher
            .captures_read_at(&mut locations, &text, 0)
            .map(|m| (m.start(), m.end()));
        let expected = reference.find(&text).map(|m| (m.start(), m.end()));
        assert_eq!(found, expected, "reused locations: {pattern:?}");
        if let Some(caps) = reference.captures(&text) {
            for index in 0..reference.captures_len() {
                assert_eq!(
                    locations.get(index),
                    caps.get(index).map(|m| (m.start(), m.end())),
                    "{pattern:?}, group {index}"
                );
            }
        }
    }
}

macro_rules! rust_case {
    ($test:ident, $matcher:ident, $pattern:literal) => {
        regex!($matcher, $pattern, dialect = Rust);
        #[test]
        fn $test() {
            parity(&$matcher, $pattern);
        }
    };
}

rust_case!(
    captured_absolute_alternation,
    Trees,
    r"\A(?P<whole>(?:ivy|elm)+)(?P<tail>[!?]?)\z"
);
rust_case!(
    anchored_prefix_need_not_consume_input,
    Prefix,
    r"\A((?:ab|ba)+)(c?)"
);
rust_case!(
    nullable_start_has_one_result,
    NullableStart,
    r"\A((?:ab|ba)*)"
);
rust_case!(strict_end_with_captures, StrictEnd, r"((?:ab|ba)+)(c?)\z");
rust_case!(
    nullable_strict_end_suppresses_adjacent_empty,
    NullableEnd,
    r"((?:ab|ba)*)\z"
);
rust_case!(
    unicode_scalar_anchored_capture,
    Unicode,
    r"\A((?:\x{e9}|[a-z])+)\z"
);
rust_case!(
    unicode_word_quitting_fallback,
    Word,
    r"\A(\w+)(?:-(\w+))?\z"
);
rust_case!(multiline_is_not_single_result, Lines, r"(?m)^((?:ab|ba)+)$");
rust_case!(crlf_nullable_lines, Crlf, r"(?mR)^((?:ab|ba)*)$");
rust_case!(
    one_anchored_branch_does_not_bound_count,
    Branch,
    r"(ax\z)|(by)"
);
rust_case!(zero_width_start, EmptyStart, r"\A()");
rust_case!(zero_width_end, EmptyEnd, r"()\z");
rust_case!(zero_width_both_anchors, EmptyBoth, r"\A()\z");
rust_case!(
    projected_unicode_lazy_title,
    Episode,
    r"^(?:\[(.+?)\][-_. ]?)?(.+?)(?:(?:_|-|\s|\.)+(?:e|ep)((\d{3}|\d{4})(\.\d{1,2})?))+[-_. ].*?([(\[]\w{8}[)\]])?$"
);
rust_case!(
    projected_unicode_word_and_digit_boundaries,
    WordDigits,
    r"\A(\w+)\b\s+(\d+)\b"
);
rust_case!(
    projected_unicode_scan_to_boundary,
    LazyTitle,
    r"\A(.+?)[\s_.-]+e(\d{3,4})\b.*\z"
);
rust_case!(
    unrepresentable_scalar_literal_falls_back,
    Acute,
    r"\A(\b\w+)\s+\x{e9}(\d)"
);
rust_case!(
    unrepresentable_scalar_class_falls_back,
    Greek,
    r"\A\b(\w+)[\x{3b1}-\x{3c9}]\b"
);

regex!(
    ForcedStart,
    r"\A((?:ab|ba)+)(c?)",
    dialect = Rust,
    force_operation = CountAnchored
);
regex!(
    ForcedEnd,
    r" (?P<version>\d+\.\d+\.\d+)\n$",
    dialect = Rust,
    force_operation = CountEndAnchored
);
regex!(
    QuittingBoundary,
    r"\A(\b\w+\b)\z",
    dialect = Rust,
    force_operation = CountAnchored
);

#[test]
fn forced_generic_start_has_public_parity() {
    parity(&ForcedStart, r"\A((?:ab|ba)+)(c?)");
}

#[test]
fn forced_generic_end_has_public_parity() {
    parity(&ForcedEnd, r" (?P<version>\d+\.\d+\.\d+)\n$");
}

#[test]
fn quitting_unicode_boundary_keeps_full_fallback_semantics() {
    parity(&QuittingBoundary, r"\A(\b\w+\b)\z");
}

#[test]
fn offsets_remain_relative_to_the_complete_haystack() {
    let prefix = regex::Regex::new(r"\A((?:ab|ba)+)(c?)").expect("valid pattern");
    let strict_end = regex::Regex::new(r"((?:ab|ba)+)(c?)\z").expect("valid pattern");
    let empty_end = regex::Regex::new(r"()\z").expect("valid pattern");
    for text in ["", "ab", "~ab", "\u{e9}ab", "ab\n", "\u{1f980}abab"] {
        for start in text
            .char_indices()
            .map(|(index, _)| index)
            .chain([text.len()])
        {
            macro_rules! compare {
                ($matcher:ident, $reference:ident) => {{
                    let reference = &$reference;
                    assert_eq!(
                        $matcher.find_at(text, start).map(|m| (m.start(), m.end())),
                        reference.find_at(text, start).map(|m| (m.start(), m.end())),
                        "{text:?}, offset {start}, {}",
                        reference.as_str()
                    );
                }};
            }
            compare!(Prefix, prefix);
            compare!(StrictEnd, strict_end);
            compare!(EmptyEnd, empty_end);
        }
    }
}

#[test]
fn documented_past_end_start_returns_none() {
    for start in [3, 4, usize::MAX] {
        assert!(EmptyEnd.find_at("ab", start).is_none());
        assert!(EmptyEnd.captures_at("ab", start).is_none());
        assert!(Prefix.find_at("ab", start).is_none());
        assert!(StrictEnd.find_at("ab", start).is_none());
    }
}

#[test]
#[should_panic(expected = "boundary")]
fn documented_mid_scalar_start_panics() {
    let _ = EmptyEnd.find_at("\u{e9}", 1);
}

regex!(Utf8Bytes, r"((?:ab|\x{e9})*)\z", bytes, dialect = Rust);
regex!(RawBytes, r"(?-u:((?:ab|\xFF)*))\z", bytes, dialect = Rust);

#[test]
fn byte_haystacks_preserve_utf8_and_raw_byte_contracts() {
    let utf8 = regex::bytes::Regex::new(r"((?:ab|\x{e9})*)\z").expect("byte reference");
    let raw = regex::bytes::Regex::new(r"(?-u:((?:ab|\xFF)*))\z").expect("byte reference");
    for text in [
        &b""[..],
        &b"ab"[..],
        &b"\xFFab"[..],
        &b"\xC3\xA9ab"[..],
        &b"ab\x80"[..],
        &b"\xFF\xFF"[..],
        &b"ab\n"[..],
    ] {
        macro_rules! compare {
            ($matcher:ident, $reference:ident) => {{
                let reference = &$reference;
                assert_eq!($matcher.count(text), reference.find_iter(text).count());
                assert_eq!($matcher.count(text), $matcher.find_iter(text).count());
                let actual: Vec<_> = $matcher
                    .find_iter(text)
                    .map(|m| (m.start(), m.end()))
                    .collect();
                let expected: Vec<_> = reference
                    .find_iter(text)
                    .map(|m| (m.start(), m.end()))
                    .collect();
                assert_eq!(actual, expected, "{text:?}");
            }};
        }
        compare!(Utf8Bytes, utf8);
        compare!(RawBytes, raw);
    }
}

regex!(PcreEnd, r"((?:ab)+)\Z", dialect = Pcre);
regex!(PcreNullableEnd, r"((?:ab)*)\Z", dialect = Pcre);
regex!(JavaEnd, r"((?:ab)+)\Z", dialect = Java);
regex!(Backref, r"\A(a+)\1\z", dialect = Pcre);
regex!(Lookahead, r"\A(?=ab)(a.)\z", dialect = Pcre);
regex!(Atomic, r"\A(?>a|ab)b\z", dialect = Pcre);

#[test]
fn profile_specific_final_terminators_are_explicit() {
    for (text, pcre, java) in [
        ("", 0, 0),
        ("ab", 1, 1),
        ("ab\n", 1, 1),
        ("ab\r\n", 0, 1),
        ("ab\r", 0, 1),
        ("ab\u{2028}", 0, 1),
        ("ab\n\n", 0, 0),
    ] {
        assert_eq!(PcreEnd.count(text), pcre, "PCRE: {text:?}");
        assert_eq!(PcreEnd.find_iter(text).count(), pcre);
        assert_eq!(JavaEnd.count(text), java, "Java: {text:?}");
        assert_eq!(JavaEnd.find_iter(text).count(), java);
    }
}

#[test]
fn nullable_pcre_end_z_can_match_on_both_sides_of_final_newline() {
    for (text, expected) in [
        ("", vec![(0, 0)]),
        ("ab", vec![(0, 2)]),
        ("\n", vec![(0, 0), (1, 1)]),
        ("ab\n", vec![(0, 2), (3, 3)]),
    ] {
        let actual: Vec<_> = PcreNullableEnd
            .find_iter(text)
            .map(|matched| (matched.start(), matched.end()))
            .collect();
        let expected_count = expected.len();
        assert_eq!(
            (actual, PcreNullableEnd.count(text)),
            (expected, expected_count),
            "{text:?}"
        );
    }
}

#[test]
fn unsupported_dfa_constructs_keep_semantic_fallbacks() {
    for (text, backref, lookahead, atomic) in [
        ("", 0, 0, 0),
        ("aa", 1, 0, 0),
        ("aaaa", 1, 0, 0),
        ("aaa", 0, 0, 0),
        ("ab", 0, 1, 1),
        ("abb", 0, 0, 0),
        ("~ab", 0, 0, 0),
        ("ab\n", 0, 0, 0),
    ] {
        assert_eq!(Backref.count(text), backref, "{text:?}");
        assert_eq!(Backref.find_iter(text).count(), backref);
        assert_eq!(Lookahead.count(text), lookahead, "{text:?}");
        assert_eq!(Lookahead.find_iter(text).count(), lookahead);
        assert_eq!(Atomic.count(text), atomic, "{text:?}");
        assert_eq!(Atomic.find_iter(text).count(), atomic);
    }
    assert_eq!(
        Backref
            .captures("aaaa")
            .expect("backreference match")
            .get(1)
            .expect("capture")
            .as_str(),
        "aa"
    );
    assert_eq!(
        Lookahead
            .captures("ab")
            .expect("lookahead match")
            .get(1)
            .expect("capture")
            .as_str(),
        "ab"
    );
}

#[test]
fn stateless_counts_are_safe_to_share_between_threads() {
    thread::scope(|scope| {
        for worker in 0..8 {
            scope.spawn(move || {
                for length in 0..64 {
                    let text = "ab".repeat(length + worker);
                    let expected = usize::from(!text.is_empty());
                    assert_eq!(StrictEnd.count(&text), expected);
                    assert_eq!(StrictEnd.find_iter(&text).count(), expected);
                    assert_eq!(StrictEnd.count("~"), 0);
                }
            });
        }
    });
}
