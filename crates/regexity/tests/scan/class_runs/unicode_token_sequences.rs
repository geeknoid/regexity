//! Independent Rust-dialect contracts for bounded class-token sequences.

#![allow(
    missing_docs,
    clippy::unwrap_used,
    reason = "differential integration tests"
)]

use std::thread;

use regexity::{Regex, regex};

regex!(Native, r"(?:[A-Z][a-z]+\s*){10,100}", dialect = Rust);
regex!(One, r"(?:[A-Z][a-z]+\s*){1}", dialect = Rust);
regex!(Two, r"(?:[A-Z][a-z]+\s*){2}", dialect = Rust);
regex!(Zero, r"(?:[A-Z][a-z]+\s*){0,2}", dialect = Rust);
regex!(Hundred, r"(?:[A-Z][a-z]+\s*){100}", dialect = Rust);
regex!(Subsets, r"(?:[B-DX][m-pz]+\s*){2,10}", dialect = Rust);
regex!(CustomSpace, r"(?:[B-D][m-p]+[ \t]*){2,10}", dialect = Rust);
regex!(
    CustomUnicodeSpace,
    r"(?:[B-D][m-p]+[\u{85}\u{a0}]*){2,10}",
    dialect = Rust
);
regex!(
    GreekFirst,
    r"(?:[\u{391}-\u{393}][a-z]+\s*){2,10}",
    dialect = Rust
);
regex!(
    GreekRest,
    r"(?:[A-Z][\u{3b1}-\u{3b3}]+\s*){2,10}",
    dialect = Rust
);
regex!(
    MixedClasses,
    r"(?:[A-C\u{391}][m-p\u{3b1}]+\s*){2,10}",
    dialect = Rust
);
regex!(
    AsciiSpace,
    r"(?-u:(?:[A-Z][a-z]+\s*){2,10})",
    dialect = Rust
);
regex!(Captured, r"((([A-Z])([a-z]+)(\s*)){2,10})", dialect = Rust);
regex!(Padded, r"\s*((?:[A-Z][a-z]+\s*){0,2})\s*", dialect = Rust);
regex!(Lazy, r"(?:[A-Z][a-z]+\s*){2,10}?", dialect = Rust);
regex!(RequiredSpace, r"(?:[A-Z][a-z]+\s+){2,10}", dialect = Rust);
regex!(
    NbspOnlyHigh,
    r"(?:[A-Z][a-z]+[\t-\r \u{a0}]*){2,10}",
    dialect = Rust
);

fn parity(matcher: &impl Regex, pattern: &str, input: &str) {
    let reference = regex::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        matcher.count(input),
        reference.find_iter(input).count(),
        "Count: {pattern} on {input:?}"
    );
    assert_eq!(
        matcher.is_match(input),
        reference.is_match(input),
        "IsMatch: {pattern} on {input:?}"
    );
    let ours: Vec<_> = matcher.find_iter(input).map(|m| m.range()).collect();
    let theirs: Vec<_> = reference.find_iter(input).map(|m| m.range()).collect();
    assert_eq!(ours, theirs, "Find iteration: {pattern} on {input:?}");
    assert_eq!(
        matcher.find(input).map(|m| m.range()),
        reference.find(input).map(|m| m.range()),
        "Find: {pattern} on {input:?}"
    );
    let ours: Vec<Vec<_>> = matcher
        .captures_iter(input)
        .map(|caps| {
            (0..matcher.captures_len())
                .map(|i| caps.get(i).map(|m| m.range()))
                .collect()
        })
        .collect();
    let theirs: Vec<Vec<_>> = reference
        .captures_iter(input)
        .map(|caps| {
            (0..reference.captures_len())
                .map(|i| caps.get(i).map(|m| m.range()))
                .collect()
        })
        .collect();
    assert_eq!(ours, theirs, "Captures: {pattern} on {input:?}");
}

macro_rules! boundary_test {
    ($name:ident, $matcher:ident, $pattern:literal) => {
        #[test]
        fn $name() {
            for count in [0, 1, 2, 9, 10, 11, 99, 100, 101, 109, 110, 199, 200, 201] {
                for separator in ["", " ", "\r\n", "\u{85}", "\u{a0}", "\u{2028}"] {
                    let input = format!("!{}?", format!("Aa{separator}").repeat(count));
                    parity(&$matcher, $pattern, &input);
                }
            }
        }
    };
}

boundary_test!(
    native_repeat_boundaries,
    Native,
    r"(?:[A-Z][a-z]+\s*){10,100}"
);
boundary_test!(one_repeat_boundaries, One, r"(?:[A-Z][a-z]+\s*){1}");
boundary_test!(two_repeat_boundaries, Two, r"(?:[A-Z][a-z]+\s*){2}");
boundary_test!(zero_repeat_boundaries, Zero, r"(?:[A-Z][a-z]+\s*){0,2}");
boundary_test!(
    hundred_repeat_boundaries,
    Hundred,
    r"(?:[A-Z][a-z]+\s*){100}"
);

#[test]
fn every_unicode_white_space_member_and_nonmembers() {
    let members = [
        '\t', '\n', '\u{b}', '\u{c}', '\r', ' ', '\u{85}', '\u{a0}', '\u{1680}', '\u{2000}',
        '\u{2001}', '\u{2002}', '\u{2003}', '\u{2004}', '\u{2005}', '\u{2006}', '\u{2007}',
        '\u{2008}', '\u{2009}', '\u{200a}', '\u{2028}', '\u{2029}', '\u{202f}', '\u{205f}',
        '\u{3000}',
    ];
    for separator in members
        .into_iter()
        .chain(['\u{200b}', '\u{feff}', '\u{180e}', '\0', '!'])
    {
        let input = format!("Aa{separator}").repeat(20);
        parity(&Native, r"(?:[A-Z][a-z]+\s*){10,100}", &input);
    }
}

#[test]
fn actual_first_and_lower_classes_are_not_replaced_by_ascii_case() {
    for input in [
        "BmCn",
        "AmBn",
        "BmCa",
        "XzDp",
        "_mBn",
        "Bm\u{a0}Cn",
        "Bm\nCn",
        "BmCnXz",
        "ZzBmCn",
    ] {
        parity(&Subsets, r"(?:[B-DX][m-pz]+\s*){2,10}", input);
    }
}

#[test]
fn literal_ascii_space_class_is_not_unicode_whitespace() {
    for separator in [
        "", " ", "\t", "\n", "\r\n", "\u{85}", "\u{a0}", "\u{2028}", "\u{200b}",
    ] {
        parity(
            &CustomSpace,
            r"(?:[B-D][m-p]+[ \t]*){2,10}",
            &format!("Bm{separator}Cn"),
        );
    }
}

#[test]
fn literal_unicode_space_class_is_not_full_whitespace() {
    for separator in [
        "", " ", "\t", "\n", "\u{85}", "\u{a0}", "\u{2028}", "\u{feff}",
    ] {
        parity(
            &CustomUnicodeSpace,
            r"(?:[B-D][m-p]+[\u{85}\u{a0}]*){2,10}",
            &format!("Bm{separator}Cn"),
        );
    }
}

#[test]
fn non_latin_first_class() {
    for input in [
        "",
        "\u{391}a\u{392}bc",
        "AaBb",
        "\u{391}a\u{a0}\u{393}z",
        "!\u{391}aAab\u{392}b\u{393}c",
    ] {
        parity(&GreekFirst, r"(?:[\u{391}-\u{393}][a-z]+\s*){2,10}", input);
    }
}

#[test]
fn non_latin_lower_class() {
    for input in [
        "",
        "A\u{3b1}B\u{3b2}",
        "AaBb",
        "A\u{3b1}\u{a0}B\u{3b3}",
        "A\u{3b1}aB\u{3b2}C\u{3b3}",
    ] {
        parity(&GreekRest, r"(?:[A-Z][\u{3b1}-\u{3b3}]+\s*){2,10}", input);
    }
}

#[test]
fn mixed_ascii_unicode_first_and_lower_classes() {
    for input in [
        "AmBn",
        "\u{391}\u{3b1}Am",
        "A\u{3b1}\u{391}m",
        "DmAn",
        "AaBm",
        "\u{391}m\u{2028}B\u{3b1}",
    ] {
        parity(
            &MixedClasses,
            r"(?:[A-C\u{391}][m-p\u{3b1}]+\s*){2,10}",
            input,
        );
    }
}

#[test]
fn disabled_unicode_space_retains_ascii_semantics() {
    for separator in ["", " ", "\t", "\r\n", "\u{85}", "\u{a0}", "\u{2028}"] {
        parity(
            &AsciiSpace,
            r"(?-u:(?:[A-Z][a-z]+\s*){2,10})",
            &format!("Aa{separator}Bb"),
        );
    }
}

#[test]
fn greedy_whitespace_and_partial_token_restarts() {
    for input in [
        "AaBbCc",
        "Aa \r\n\u{a0}Bb\tCc  ",
        "AAaBb",
        "AaB!CcDd",
        "Aa\u{200b}BbCc",
        "Aa\u{feff}BbCc",
        "AaB\u{a0}CcDd",
        "Aa\u{3b1}BbCc",
        "A\u{3b1}AaBb",
        "Aa\t\tBbCcDdEeFfGgHhIiJjKk",
    ] {
        parity(&Two, r"(?:[A-Z][a-z]+\s*){2}", input);
    }
}

#[test]
fn captures_preserve_last_repeated_group_and_greedy_span() {
    for input in [
        "",
        "Aa",
        "AaBb",
        "!Aa \u{a0}Bb\tCc  ?DdEe",
        "AAaBbCc",
        "Aa\u{200b}BbCc",
    ] {
        parity(&Captured, r"((([A-Z])([a-z]+)(\s*)){2,10})", input);
    }
}

#[test]
fn nullable_outer_padding_and_empty_iteration() {
    for input in [
        "",
        " ",
        "\u{a0}",
        "AaBbCc",
        "\u{2028}Aa\tBb  !Cc",
        "\u{200b}",
    ] {
        parity(&Padded, r"\s*((?:[A-Z][a-z]+\s*){0,2})\s*", input);
    }
}

#[test]
fn unsupported_lazy_and_required_space_shapes_keep_public_semantics() {
    for input in [
        "",
        "AaBbCc",
        "Aa Bb Cc ",
        "Aa\u{a0}Bb\u{2028}Cc",
        "AaB!Cc Dd ",
    ] {
        parity(&Lazy, r"(?:[A-Z][a-z]+\s*){2,10}?", input);
        parity(&RequiredSpace, r"(?:[A-Z][a-z]+\s+){2,10}", input);
    }
}

#[test]
fn resource_safe_long_bad_prefixes_and_suffixes() {
    for length in [31, 32, 63, 64, 65, 255, 4096, 16384] {
        let input = format!(
            "{}{}{}",
            "A!".repeat(length),
            "Aa\u{a0}".repeat(110),
            "\u{200b}a".repeat(length)
        );
        parity(&Native, r"(?:[A-Z][a-z]+\s*){10,100}", &input);
    }
}

#[test]
fn shared_matcher_is_thread_safe_and_deterministic() {
    thread::scope(|scope| {
        for separator in ["", " ", "\u{85}", "\u{a0}", "\u{2028}", "\u{200b}"] {
            scope.spawn(move || {
                parity(
                    &Native,
                    r"(?:[A-Z][a-z]+\s*){10,100}",
                    &format!("Aa{separator}").repeat(201),
                );
            });
        }
    });
}

#[test]
fn derived_whitespace_class_keeps_only_its_high_members() {
    for separator in [
        "", " ", "\r\n", "\u{a0}", "\u{85}", "\u{2028}", "\u{3000}", "\u{200b}",
    ] {
        parity(
            &NbspOnlyHigh,
            r"(?:[A-Z][a-z]+[\t-\r \u{a0}]*){2,10}",
            &format!("Aa{separator}Bb"),
        );
    }
}

#[test]
fn direct_unicode_helper_valid_utf8_and_custom_predicate() {
    let upper = regexity::_private::RangeScanner::new(&[(b'A', b'Z')], false);
    let lower = regexity::_private::RangeScanner::new(&[(b'a', b'z')], false);
    for (min, max) in [(1, 1), (1, 2), (2, 10), (10, 100), (100, 100)] {
        let pattern = format!(r"(?:[A-Z][a-z]+\s*){{{min},{max}}}");
        let reference = regex::Regex::new(&pattern)
            .expect("test fixture must compile or produce the expected match");
        for separator in [
            "", " ", "\r\n", "\u{85}", "\u{a0}", "\u{2028}", "\u{200b}", "\u{feff}",
        ] {
            for count in [0, 1, 2, 9, 10, 99, 100, 101, 200, 201] {
                let input = format!(
                    "!\u{1f642}{}A?Aa\u{3b1}",
                    format!("Aa{separator}").repeat(count)
                );
                assert_eq!(
                    regexity::_private::count_capitalized_token_sequences_with_whitespace(
                        input.as_bytes(),
                        min,
                        max,
                        &upper,
                        &lower,
                        char::is_whitespace,
                    ),
                    reference.find_iter(&input).count(),
                    "{pattern} on {input:?}"
                );
            }
        }
    }
    let reference = regex::Regex::new(r"(?:[A-Z][a-z]+[\t-\r \u{a0}]*){2,10}")
        .expect("test fixture must compile or produce the expected match");
    for separator in [" ", "\u{a0}", "\u{85}", "\u{2028}", "\u{200b}"] {
        let input = format!("Aa{separator}Bb");
        assert_eq!(
            regexity::_private::count_capitalized_token_sequences_with_whitespace(
                input.as_bytes(),
                2,
                10,
                &upper,
                &lower,
                |c| c == '\u{a0}',
            ),
            reference.find_iter(&input).count(),
            "{input:?}"
        );
    }
}

#[test]
fn preserved_ascii_helper_accepts_arbitrary_bytes_without_unicode_decoding() {
    let upper = regexity::_private::RangeScanner::new(&[(b'A', b'Z')], false);
    let lower = regexity::_private::RangeScanner::new(&[(b'a', b'z')], false);
    let reference = regex::bytes::Regex::new(r"(?-u:(?:[A-Z][a-z]+\s*){2,10})")
        .expect("test fixture must compile or produce the expected match");
    for input in [
        b"".as_slice(),
        b"AaBb",
        b"\xffAaBb\x80CcDd",
        b"Aa\xc2Bb",
        b"Aa\xffBbCc",
        b"\xf0\x80AaBb\xc2",
        b"Aa\r\nBb\xed\xa0\x80CcDd",
    ] {
        assert_eq!(
            regexity::_private::count_capitalized_token_sequences(input, 2, 10, &upper, &lower),
            reference.find_iter(input).count(),
            "{input:?}"
        );
    }
}
