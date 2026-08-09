//! Independent observable contracts for reverse candidate-end and frontier proofs.

use regexity::{Regex, regex};

fn parity<R: Regex>(matcher: &R, pattern: &str, texts: &[String]) {
    let reference = regex::Regex::new(pattern).expect("shared Rust syntax");
    for text in texts {
        let expected: Vec<_> = reference
            .find_iter(text)
            .map(|m| (m.start(), m.end()))
            .collect();
        assert_eq!(matcher.count(text), expected.len(), "{pattern}: {text:?}");
        let actual: Vec<_> = matcher
            .find_iter(text)
            .map(|m| (m.start(), m.end()))
            .collect();
        assert_eq!(actual, expected, "{pattern}: {text:?}");
        assert_eq!(
            matcher.is_match(text),
            !expected.is_empty(),
            "{pattern}: {text:?}"
        );
        let actual: Vec<Vec<_>> = matcher
            .captures_iter(text)
            .map(|caps| {
                (0..reference.captures_len())
                    .map(|i| caps.get(i).map(|m| (m.start(), m.end())))
                    .collect()
            })
            .collect();
        let expected: Vec<Vec<_>> = reference
            .captures_iter(text)
            .map(|caps| {
                (0..reference.captures_len())
                    .map(|i| caps.get(i).map(|m| (m.start(), m.end())))
                    .collect()
            })
            .collect();
        assert_eq!(actual, expected, "captures {pattern}: {text:?}");
        for from in text.char_indices().map(|(i, _)| i).chain([text.len()]) {
            assert_eq!(
                matcher.find_at(text, from).map(|m| (m.start(), m.end())),
                reference.find_at(text, from).map(|m| (m.start(), m.end())),
                "{pattern}: {text:?}, from={from}"
            );
            let actual = matcher.captures_at(text, from).map(|caps| {
                (0..reference.captures_len())
                    .map(|i| caps.get(i).map(|m| (m.start(), m.end())))
                    .collect::<Vec<_>>()
            });
            let expected = reference.captures_at(text, from).map(|caps| {
                (0..reference.captures_len())
                    .map(|i| caps.get(i).map(|m| (m.start(), m.end())))
                    .collect::<Vec<_>>()
            });
            assert_eq!(
                actual, expected,
                "captures {pattern}: {text:?}, from={from}"
            );
        }
    }
}

fn short_texts() -> Vec<String> {
    let alphabet = ["a", "b", "\r", "\n", "\u{e9}", "\u{1f980}"];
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
    texts
}

macro_rules! rust_case {
    ($test:ident, $matcher:ident, $pattern:literal) => {
        regex!($matcher, $pattern, dialect = Rust, force_backend = Reverse);
        #[test]
        fn $test() {
            parity(&$matcher, $pattern, &short_texts());
        }
    };
}

rust_case!(strict_terminal, Strict, r"([ab]+)(b?)\z");
rust_case!(greedy_nullable, Greedy, r"((ab)*)\z");
rust_case!(lazy_nullable, Lazy, r"((ab)*?)\z");
rust_case!(nested_nullable, Nested, r"((a?b?)*)\z");
rust_case!(nullable_alternation, NullableAlt, r"((?:ab|a?)*)\z");
rust_case!(cyclic_required_suffix, Cyclic, r"((?:a|ba)*)b\z");
rust_case!(ordered_captures, Ordered, r"((ab)|(a))([ab]*?)\z");
rust_case!(unicode_frontier, Unicode, r"((?:\x{e9}|a)+)(b?)\z");

regex!(
    Soft,
    r"([ab]+)(b?)\Z",
    dialect = Pcre,
    force_backend = Reverse
);
regex!(
    AnySoft,
    r"([ab]+)(b?)$",
    dialect = Java,
    force_backend = Reverse
);

fn soft_case<R: Regex>(matcher: &R, terminators: &[&str]) {
    let reference = regex::Regex::new(r"([ab]+)(b?)\z").expect("strict body oracle");
    for prefix in ["", "~", "\u{e9}", "abab~", "\u{1f980}"] {
        for body in ["", "a", "ab", "b", "baba", "aaab"] {
            for suffix in [
                "", "\n", "\r", "\r\n", "\n\n", "\u{85}", "\u{2028}", "\u{2029}", "x",
            ] {
                let text = format!("{prefix}{body}{suffix}");
                let view = if terminators.contains(&suffix) {
                    &text[..text.len() - suffix.len()]
                } else {
                    &text
                };
                let expected = reference.find(view).map(|m| (m.start(), m.end()));
                assert_eq!(
                    matcher.count(&text),
                    usize::from(expected.is_some()),
                    "{text:?}"
                );
                assert_eq!(
                    matcher.find(&text).map(|m| (m.start(), m.end())),
                    expected,
                    "{text:?}"
                );
                assert_eq!(
                    matcher
                        .find_iter(&text)
                        .map(|m| (m.start(), m.end()))
                        .collect::<Vec<_>>(),
                    expected.into_iter().collect::<Vec<_>>(),
                    "{text:?}"
                );
                let actual: Vec<Vec<_>> = matcher
                    .captures_iter(&text)
                    .map(|caps| {
                        (0..3)
                            .map(|i| caps.get(i).map(|m| (m.start(), m.end())))
                            .collect()
                    })
                    .collect();
                let expected: Vec<Vec<_>> = reference
                    .captures_iter(view)
                    .map(|caps| {
                        (0..3)
                            .map(|i| caps.get(i).map(|m| (m.start(), m.end())))
                            .collect()
                    })
                    .collect();
                assert_eq!(actual, expected, "{text:?}");
                for from in text.char_indices().map(|(i, _)| i).chain([text.len()]) {
                    let expected = (from <= view.len())
                        .then(|| reference.find_at(view, from))
                        .flatten()
                        .map(|m| (m.start(), m.end()));
                    assert_eq!(
                        matcher.find_at(&text, from).map(|m| (m.start(), m.end())),
                        expected,
                        "{text:?}, from={from}"
                    );
                }
            }
        }
    }
}

#[test]
fn pcre_soft_end_checks_only_the_current_candidate() {
    soft_case(&Soft, &["\n"]);
}

#[test]
fn java_soft_end_handles_multibyte_and_paired_terminators() {
    soft_case(
        &AnySoft,
        &["\n", "\r", "\r\n", "\u{85}", "\u{2028}", "\u{2029}"],
    );
}

macro_rules! byte_frontier {
    ($test:ident, $matcher:ident, $pattern:literal, $width:literal) => {
        regex!(
            $matcher,
            $pattern,
            bytes,
            dialect = Rust,
            force_backend = Reverse
        );
        #[test]
        fn $test() {
            let reference = regex::bytes::Regex::new($pattern).expect("byte reference");
            for prefix in [b"".as_slice(), b"~", b"QQQQ", b"\xff\x80Q"] {
                for width in [0, 1, $width - 1, $width, $width + 1] {
                    for marker in [b'Q', b'R', b'\xff'] {
                        let mut text = prefix.to_vec();
                        text.push(marker);
                        text.extend(vec![b'x'; width]);
                        for tail in [b"".as_slice(), b"\n", b"\r\n"] {
                            let mut text = text.clone();
                            text.extend_from_slice(tail);
                            let expected: Vec<_> = reference
                                .find_iter(&text)
                                .map(|m| (m.start(), m.end()))
                                .collect();
                            assert_eq!($matcher.count(&text), expected.len(), "{text:?}");
                            assert_eq!(
                                $matcher
                                    .find_iter(&text)
                                    .map(|m| (m.start(), m.end()))
                                    .collect::<Vec<_>>(),
                                expected
                            );
                            for from in 0..=text.len() {
                                assert_eq!(
                                    $matcher.find_at(&text, from).map(|m| (m.start(), m.end())),
                                    reference.find_at(&text, from).map(|m| (m.start(), m.end())),
                                    "from={from}, len={}",
                                    text.len()
                                );
                            }
                        }
                    }
                }
            }
        }
    };
}

byte_frontier!(frontier_offset_64, Offset64, r"(?s-u:Q.{63})\z", 63);
byte_frontier!(frontier_offset_255, Offset255, r"(?s-u:Q.{254})\z", 254);
byte_frontier!(frontier_offset_256, Offset256, r"(?s-u:Q.{255})\z", 255);
byte_frontier!(
    frontier_offset_257_declines_distant_proof,
    Offset257,
    r"(?s-u:Q.{256})\z",
    256
);

regex!(
    LongUnicode,
    r"(Q)(.{64})(b?)\z",
    dialect = Rust,
    force_backend = Reverse
);
regex!(
    LongFields,
    r"(PREFIX)(.{24})(TAIL)(.{125})\z",
    dialect = Rust,
    force_backend = Reverse
);
regex!(
    AutomaticFields,
    r"PREFIX.{24}TAIL.{125}\z",
    bytes,
    dialect = Rust
);
regex!(
    ContentFields,
    r"\s*(?P<key>.+?)\s*:\s*(?P<value>[\w.]+)\s*(/\s*(?P<attr>[\w.]+))?\s*(?P<extras>\[.*\])?\s*\z",
    dialect = Rust
);

#[test]
fn long_unicode_fields_do_not_assume_scalar_offsets_are_byte_offsets() {
    let texts: Vec<_> = ["x", "\u{e9}", "\u{1f980}"]
        .into_iter()
        .flat_map(|unit| {
            [63, 64, 65, 255, 256, 257]
                .into_iter()
                .flat_map(move |width| {
                    ["", "~", "QQ~"]
                        .into_iter()
                        .map(move |prefix| format!("{prefix}Q{}", unit.repeat(width)))
                })
        })
        .collect();
    parity(&LongUnicode, r"(Q)(.{64})(b?)\z", &texts);
}

#[test]
fn distant_alternating_fields_preserve_captures_and_missing_marker_rejection() {
    let mut texts = vec![String::new(), "PREFIXTAIL".to_owned()];
    for (left, right) in [(23, 125), (24, 124), (24, 125), (24, 126), (25, 125)] {
        for unit in ["x", "\u{e9}", "\u{1f980}"] {
            for marker in ["PREFIX", "PREFIx", "TAIL", ""] {
                texts.push(format!(
                    "~~{marker}{}TAIL{}",
                    unit.repeat(left),
                    unit.repeat(right)
                ));
            }
        }
    }
    parity(&LongFields, r"(PREFIX)(.{24})(TAIL)(.{125})\z", &texts);
}

#[test]
fn automatic_long_field_count_and_find_use_the_same_public_contract() {
    let reference = regex::bytes::Regex::new(r"PREFIX.{24}TAIL.{125}\z").expect("byte reference");
    for prefix in ["", "~", "PREFIXTAIL".repeat(64).as_str()] {
        for (marker, width) in [
            ("PREFIX", 125),
            ("PREFIx", 125),
            ("PREFIX", 124),
            ("PREFIX", 126),
        ] {
            let text = format!(
                "{prefix}{marker}{}TAIL{}",
                "x".repeat(24),
                "y".repeat(width)
            );
            let text = text.as_bytes();
            let expected: Vec<_> = reference
                .find_iter(text)
                .map(|m| (m.start(), m.end()))
                .collect();
            assert_eq!(AutomaticFields.count(text), expected.len());
            assert_eq!(
                AutomaticFields
                    .find_iter(text)
                    .map(|m| (m.start(), m.end()))
                    .collect::<Vec<_>>(),
                expected
            );
        }
    }
}

#[test]
fn selected_presence_scan_accepts_dense_and_unicode_fields_and_rejects_missing_content() {
    let mut texts = vec![
        String::new(),
        ":".to_owned(),
        "key:".to_owned(),
        "key value".to_owned(),
    ];
    for size in [0, 1, 64, 255, 256, 257, 1024] {
        for prefix in ["", "\u{e9}", "\u{1f980}", ":/"] {
            for tail in [
                "module.name",
                "module / attr [extra]",
                "\u{e9}.\u{3bb}",
                " ",
                "?",
                "module\n",
            ] {
                texts.push(format!("{prefix}{} : {tail}", "k".repeat(size)));
            }
        }
    }
    parity(
        &ContentFields,
        r"\s*(?P<key>.+?)\s*:\s*(?P<value>[\w.]+)\s*(/\s*(?P<attr>[\w.]+))?\s*(?P<extras>\[.*\])?\s*\z",
        &texts,
    );
}
regex!(NullableSoft, r"((ab)*)\Z", dialect = Pcre);
regex!(OptionalSoft, r"((ab)?)\Z", dialect = Pcre);
regex!(NewlineSoft, r"\n\Z", dialect = Pcre);
regex!(PrioritySoft, r"(a|a\n)\Z", dialect = Pcre);

#[test]
fn nullable_soft_end_keeps_both_empty_positions() {
    assert_eq!(NullableSoft.count("\n"), 2);
    assert_eq!(
        NullableSoft
            .find_iter("\n")
            .map(|m| (m.start(), m.end()))
            .collect::<Vec<_>>(),
        [(0, 0), (1, 1)]
    );
    let captures: Vec<_> = NullableSoft
        .captures_iter("\n")
        .map(|caps| {
            (0..3)
                .map(|i| caps.get(i).map(|m| (m.start(), m.end())))
                .collect::<Vec<_>>()
        })
        .collect();
    assert_eq!(
        captures,
        [
            vec![Some((0, 0)), Some((0, 0)), None],
            vec![Some((1, 1)), Some((1, 1)), None]
        ]
    );
}

#[test]
fn inherited_optional_soft_end_witness_remains_active() {
    assert_eq!(OptionalSoft.count("\n"), 2);
    assert_eq!(
        OptionalSoft
            .find_iter("\n")
            .map(|m| (m.start(), m.end()))
            .collect::<Vec<_>>(),
        [(0, 0), (1, 1)]
    );
}

#[test]
fn inherited_newline_soft_end_witness_keeps_earliest_start() {
    assert_eq!(
        NewlineSoft
            .find_iter("\n\n")
            .map(|m| (m.start(), m.end()))
            .collect::<Vec<_>>(),
        [(0, 1), (1, 2)]
    );
    assert_eq!(NewlineSoft.count("\n\n"), 2);
}

#[test]
fn inherited_soft_end_witness_keeps_alternative_priority() {
    assert_eq!(
        PrioritySoft.find("a\n").map(|m| (m.start(), m.end())),
        Some((0, 1))
    );
    let caps = PrioritySoft.captures("a\n").expect("priority match");
    assert_eq!(caps.get(1).map(|m| (m.start(), m.end())), Some((0, 1)));
}

#[test]
fn inherited_invalid_offset_witness_remains_active() {
    for from in [3, 4, usize::MAX] {
        assert!(Greedy.find_at("ab", from).is_none(), "from={from}");
        assert!(Greedy.captures_at("ab", from).is_none(), "from={from}");
    }
}
