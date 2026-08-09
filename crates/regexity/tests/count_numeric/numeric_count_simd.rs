//! Independent numeric token grammar and Count/Find/capture parity contracts.

#![allow(missing_docs, reason = "integration test fixtures")]

use std::slice;
use std::thread;

use regexity::{Regex, regex};
use std::iter;

regex!(
    Numbers,
    r"(?:0[xX][0-9A-Za-z_]+|0[bB][0-9A-Za-z_]+|0[oO][0-9A-Za-z_]+|[0-9]+(?:\.[0-9]+)?(?::[0-9]+(?:\.[0-9]+)?)+|[0-9]+(?:\.[0-9]+)?(?:/[0-9]+(?:\.[0-9]+)?)+|(?:[0-9]+(?:\.[0-9]+)?|\.[0-9]+)[eE][+-]?[0-9]+)",
    dialect = Rust
);
regex!(
    Intersecting,
    r"(?:0[12][a-z]+|0[xX][a-z]+|[0-9]+(?:\.[0-9]+)?(?::[0-9]+(?:\.[0-9]+)?)+|[0-9]+(?:\.[0-9]+)?(?:/[0-9]+(?:\.[0-9]+)?)+|(?:[0-9]+(?:\.[0-9]+)?|\.[0-9]+)[eE][+-]?[0-9]+)",
    dialect = Rust
);
regex!(
    Custom,
    r"(?:0[xX][a-z_]+|0[bB][a-z_]+|[02468_]+(?:\.[02468_]+)?(?::[02468_]+(?:\.[02468_]+)?)+|[02468_]+(?:\.[02468_]+)?(?:/[02468_]+(?:\.[02468_]+)?)+|(?:[02468_]+(?:\.[02468_]+)?|\.[02468_]+)[eE][+-]?[02468_]+)",
    dialect = Rust
);
regex!(
    ExponentFirst,
    r"(?:(?:[0-9]+(?:\.[0-9]+)?|\.[0-9]+)[eE][+-]?[0-9]+|[0-9]+(?:\.[0-9]+)?(?:/[0-9]+(?:\.[0-9]+)?)+|[0-9]+(?:\.[0-9]+)?(?::[0-9]+(?:\.[0-9]+)?)+|0[bB][0-9A-Za-z_]+|0[xX][0-9A-Za-z_]+)",
    dialect = Rust
);
regex!(
    UnicodeDigits,
    r"(?:0[xX][a-z]+|0[bB][a-z]+|\d+(?:\.\d+)?(?::\d+(?:\.\d+)?)+|\d+(?:\.\d+)?(?:/\d+(?:\.\d+)?)+|(?:\d+(?:\.\d+)?|\.\d+)[eE][+-]?\d+)",
    dialect = Rust
);
regex!(
    Folded,
    r"(?i)(?:0[xX][a-z]+|0[bB][a-z]+|[0-9]+(?:\.[0-9]+)?(?::[0-9]+(?:\.[0-9]+)?)+|[0-9]+(?:\.[0-9]+)?(?:/[0-9]+(?:\.[0-9]+)?)+|(?:[0-9]+(?:\.[0-9]+)?|\.[0-9]+)[eE][+-]?[0-9]+)",
    dialect = Rust
);
regex!(
    Captured,
    r"(?<token>0[xX](?<body>[a-z]+)|0[bB][a-z]+|[0-9]+(?:\.[0-9]+)?(?::[0-9]+(?:\.[0-9]+)?)+|[0-9]+(?:\.[0-9]+)?(?:/[0-9]+(?:\.[0-9]+)?)+|(?:[0-9]+(?:\.[0-9]+)?|\.[0-9]+)[eE](?<sign>[+-]?)[0-9]+)",
    dialect = Rust
);
regex!(
    Bounded,
    r"(?:0[xX][a-z]{1,3}|0[bB][a-z]{1,3}|[0-9]{1,3}(?:\.[0-9]{1,3})?(?::[0-9]{1,3}(?:\.[0-9]{1,3})?)+|[0-9]{1,3}(?:\.[0-9]{1,3})?(?:/[0-9]{1,3}(?:\.[0-9]{1,3})?)+|(?:[0-9]{1,3}(?:\.[0-9]{1,3})?|\.[0-9]{1,3})[eE][+-]?[0-9]{1,3})",
    dialect = Rust
);
regex!(
    ByteNumbers,
    r"(?-u)(?:0[xX][0-9A-Za-z_]+|0[bB][0-9A-Za-z_]+|[0-9]+(?:\.[0-9]+)?(?::[0-9]+(?:\.[0-9]+)?)+|[0-9]+(?:\.[0-9]+)?(?:/[0-9]+(?:\.[0-9]+)?)+|(?:[0-9]+(?:\.[0-9]+)?|\.[0-9]+)[eE][+-]?[0-9]+)",
    dialect = Rust,
    bytes
);

fn compare<R: Regex>(matcher: &R, texts: &[String]) {
    let oracle = regex::Regex::new(matcher.as_str()).expect("shared Rust grammar");
    assert_eq!(matcher.captures_len(), oracle.captures_len());
    for text in texts {
        let expected: Vec<_> = oracle.find_iter(text).map(|m| m.range()).collect();
        let spans: Vec<_> = matcher.find_iter(text).map(|m| m.range()).collect();
        let context = || {
            format!(
                "pattern={:?}, len={}, input={:?}",
                matcher.as_str(),
                text.len(),
                text.chars().take(100).collect::<String>()
            )
        };
        assert_eq!(matcher.count(text), expected.len(), "Count {}", context());
        assert_eq!(spans, expected, "FindIter {}", context());
        assert_eq!(
            matcher.count(text),
            spans.len(),
            "reused Count {}",
            context()
        );
        assert_eq!(
            matcher.count_span_bytes(text),
            expected.iter().map(std::ops::Range::len).sum::<usize>(),
            "span bytes {}",
            context()
        );
        let actual: Vec<Vec<_>> = matcher
            .captures_iter(text)
            .map(|caps| {
                (0..caps.len())
                    .map(|i| caps.get(i).map(|m| m.range()))
                    .collect()
            })
            .collect();
        let wanted: Vec<Vec<_>> = oracle
            .captures_iter(text)
            .map(|caps| caps.iter().map(|m| m.map(|m| m.range())).collect())
            .collect();
        assert_eq!(actual, wanted, "captures {}", context());
        if text.len() < 150 {
            for at in text
                .char_indices()
                .map(|(at, _)| at)
                .chain(iter::once(text.len()))
            {
                assert_eq!(
                    matcher.find_at(text, at).map(|m| m.range()),
                    oracle.find_at(text, at).map(|m| m.range()),
                    "offset={at} {}",
                    context()
                );
            }
        }
    }
}

fn inputs(texts: &[&str]) -> Vec<String> {
    texts.iter().map(|text| (*text).to_owned()).collect()
}

#[test]
fn empty_and_incomplete_tokens() {
    compare(
        &Numbers,
        &inputs(&[
            "", "0", ".", "123", "0x", "0b", "0o", "1e", "1e+", "1e-", ".e2", "1.", "1:", "1/",
            "--", "1e++2", "1e--2",
        ]),
    );
}

#[test]
fn decimal_fraction_exponent_and_signs() {
    compare(
        &Numbers,
        &inputs(&[
            "1e0 .2e3 1.2e-3 4E+5 -0e-0 +0E+0",
            "1:2 1.5:2.5:3 1/2/3.25",
            "1:2: 1/2/ 1:2. 1:2e3",
            "1e2:3 1:2/3 1/2:3",
            ".0E-000 000.000e+000",
        ]),
    );
}

#[test]
fn all_prefixed_markers_and_leading_zeros() {
    compare(
        &Numbers,
        &inputs(&[
            "0xA 0XB 0b2 0Bz 0o_ 0Oabc",
            "0000xabc 0000Bq 0000o_",
            "0xabc0bdef 0b_0oZ",
            "0x!0b?0o:1e2",
            "000:000 000/000 000e000",
        ]),
    );
}

#[test]
fn vector_width_and_arbitrary_digit_lengths() {
    for length in [
        1, 2, 15, 16, 17, 31, 32, 33, 63, 64, 65, 127, 128, 129, 1023, 4097,
    ] {
        let digits = "7".repeat(length);
        compare(
            &Numbers,
            &[
                format!("{digits}e-{digits}"),
                format!("{digits}.{digits}:{digits}.{digits}"),
                format!("{digits}/{digits}/{digits}"),
                format!("{digits}.e+ 0xabc"),
            ],
        );
    }
}

#[test]
fn failed_long_numbers_recover_final_zero_prefix() {
    for length in [15, 16, 31, 32, 63, 64, 255, 4096] {
        let zeros = "0".repeat(length);
        compare(
            &Numbers,
            &[
                format!("{zeros}xabc"),
                format!("{}0Bz", "9".repeat(length)),
                format!("{zeros}.0xabc"),
                format!("{zeros}e+0xabc"),
                format!("{zeros}:!0xabc"),
                format!("{zeros}x!0bq"),
            ],
        );
    }
}

#[test]
fn intersecting_prefix_markers_preserve_interior_starts() {
    for length in [0, 1, 15, 16, 31, 32, 128, 2048] {
        let digits = "9".repeat(length);
        compare(
            &Intersecting,
            &[
                format!("{digits}001abc"),
                format!("{digits}002xyz 01q"),
                format!("{digits}001!002abc"),
                format!("{digits}001abc01z"),
            ],
        );
    }
    assert_eq!(Intersecting.find("99001abc").map(|m| m.range()), Some(3..8));
}

#[test]
fn custom_digit_classes_are_not_ascii_digit_assumptions() {
    compare(
        &Custom,
        &inputs(&[
            "_:_ 24.68:0 2e+_ 024e-68",
            "1:3 9e7 2e1",
            "0xabc 00bfoo",
            "22_44/66_88 2.4E+6",
            "222200xabc",
            "2e_4 2_4:6_8",
        ]),
    );
    for length in [16, 32, 65, 1024] {
        compare(
            &Custom,
            &[
                format!("{}:24", "_".repeat(length)),
                format!("{}0xabc", "2".repeat(length)),
            ],
        );
    }
}

#[test]
fn branch_priority_remains_leftmost_first() {
    let texts = inputs(&[
        "0x1e2 0b1e2 0x1:2 0b1/2",
        "1e2/3 1/2e3 1:2e3",
        "00x1e2 0X2E3",
    ]);
    compare(&Numbers, &texts);
    compare(&ExponentFirst, &texts);
    assert_eq!(Numbers.find("0x1e2").map(|m| m.range()), Some(0..5));
}

#[test]
fn utf8_neighbors_and_unicode_digits() {
    let texts = inputs(&[
        "\u{1f642}0xabc\u{e9}1e2\u{3b2}",
        "\u{661}:\u{662} \u{ff11}/\u{ff12} \u{1d7d8}e-\u{1d7d9}",
        "1e\u{663} \u{663}e1 \u{663}.5:2",
        "\u{301}0bq\u{200d}0xabc",
        "\u{ff10}xabc \u{660}bfoo",
    ]);
    compare(&Numbers, &texts);
    compare(&UnicodeDigits, &texts);
}

#[test]
fn unicode_casefold_orbits_do_not_become_ascii_classes() {
    compare(
        &Folded,
        &inputs(&[
            "0xK 0x\u{212a} 0xS 0x\u{17f}",
            "0BK 1E-2 .3e+4",
            "\u{212a}0x\u{212a}\u{17f} 0b\u{17f}",
        ]),
    );
}

#[test]
fn captures_and_named_groups_remain_untouched() {
    compare(
        &Captured,
        &inputs(&[
            "0xabc 0bdef 1:2 3/4 5e-6 7E+8 .9e0",
            "0x 0b 1e- 0xfoo",
            "00xabc 000e-000",
        ]),
    );
}

#[test]
fn bounded_digits_keep_minimum_maximum_and_restart_semantics() {
    let mut texts = inputs(&[
        "0x 0xa 0xabc 0xabcd",
        "1:2 123:456 1234:5678",
        "1e0 123e456 1234e5678",
        ".1234e5 1.2345:6",
    ]);
    for length in [0, 1, 2, 3, 4, 15, 32, 64] {
        texts.push(format!("{}:{}", "1".repeat(length), "2".repeat(length)));
        texts.push(format!("{}e+{}", "1".repeat(length), "2".repeat(length)));
    }
    compare(&Bounded, &texts);
}

#[test]
fn late_sparse_and_dense_tokens() {
    for gap in [0, 15, 16, 31, 32, 4095, 4096, 32768] {
        let padding = "!".repeat(gap);
        compare(
            &Numbers,
            &[
                format!("{padding}0xabc"),
                format!("0xabc{padding}1e-2{padding}.3E4"),
                format!("{padding}{}", "1:2 ".repeat(128)),
            ],
        );
    }
}

#[test]
fn zero_minimum_digit_bounds_preserve_optional_fields() {
    regex!(
        ZeroMinimum,
        r"(?:0[xX][a-z]{0,3}|0[bB][a-z]{0,3}|[0-9]{0,3}(?:\.[0-9]{0,3})?(?::[0-9]{0,3}(?:\.[0-9]{0,3})?)+|[0-9]{0,3}(?:\.[0-9]{0,3})?(?:/[0-9]{0,3}(?:\.[0-9]{0,3})?)+|(?:[0-9]{0,3}(?:\.[0-9]{0,3})?|\.[0-9]{0,3})[eE][+-]?[0-9]{0,3})",
        dialect = Rust
    );
    compare(
        &ZeroMinimum,
        &inputs(&[
            "",
            "0x",
            "0b",
            ":",
            "/",
            ".",
            "e",
            "E+",
            ".e-",
            ":1",
            "1:",
            "12.3:45.6",
            "1234:5678",
            "0xabcde 0b e+1234",
            "::: //// e-e+",
        ]),
    );
}

#[test]
fn truncations_and_single_byte_corruptions() {
    for valid in [
        "0xabc",
        "123.45:67.89:0",
        "12.3/45.6/78",
        ".123E-456",
        "123.45e+67",
    ] {
        let mut texts: Vec<_> = (0..=valid.len())
            .map(|end| valid[..end].to_owned())
            .collect();
        for at in 0..valid.len() {
            let mut text = valid.to_owned();
            text.replace_range(at..=at, "!");
            texts.push(format!("{text} 0xabc"));
        }
        compare(&Numbers, &texts);
    }
}

#[test]
fn deterministic_short_alphabet_cross_product() {
    let alphabet = ["0", "1", "x", "e", ":", "/", ".", "+", "!"];
    let mut level = vec![String::new()];
    let mut texts = level.clone();
    for _ in 0..4 {
        level = level
            .iter()
            .flat_map(|prefix| alphabet.iter().map(move |unit| format!("{prefix}{unit}")))
            .collect();
        texts.extend(level.iter().cloned());
    }
    compare(&Numbers, &texts);
    compare(&Intersecting, &texts);
}

#[test]
fn bytes_mode_accepts_arbitrary_non_utf8_neighbors() {
    let oracle = regex::bytes::Regex::new(ByteNumbers.as_str()).expect("byte grammar");
    for length in [0, 1, 15, 16, 31, 32, 65, 2048] {
        let mut bytes = vec![0xff; length];
        bytes.extend_from_slice(b"0000xabc\x801.2E-3\xff1:2\xc0\xaf0bq");
        let expected: Vec<_> = oracle.find_iter(&bytes).map(|m| m.range()).collect();
        assert_eq!(ByteNumbers.count(&bytes), expected.len());
        assert_eq!(
            ByteNumbers
                .find_iter(&bytes)
                .map(|m| m.range())
                .collect::<Vec<_>>(),
            expected
        );
        for at in [0, length, bytes.len()] {
            assert_eq!(
                ByteNumbers.find_at(&bytes, at).map(|m| m.range()),
                oracle.find_at(&bytes, at).map(|m| m.range())
            );
        }
        for at in [bytes.len() + 1, usize::MAX] {
            assert!(ByteNumbers.find_at(&bytes, at).is_none());
        }
    }
}

#[test]
fn shared_scanners_are_safe_under_concurrent_reuse() {
    thread::scope(|scope| {
        for worker in 0..8 {
            scope.spawn(move || {
                let text = format!("{}0xabc 1.2e-3 4:5 6/7", "0".repeat(worker * 32));
                for _ in 0..32 {
                    compare(&Numbers, slice::from_ref(&text));
                }
            });
        }
    });
}
