//! Independent public-operation contracts for single-result Count recognition.

#![allow(
    missing_docs,
    clippy::too_many_lines,
    reason = "differential regression fixtures"
)]

use std::sync::Barrier;
use std::thread;

use regexity::{Regex, regex};

type Groups = Vec<Option<(usize, usize)>>;

fn parity<R: Regex>(matcher: &R, oracle: &regex::Regex, text: &str) {
    let context = (
        matcher.as_str(),
        text.len(),
        text.chars().take(48).collect::<String>(),
    );
    let expected: Vec<_> = oracle
        .find_iter(text)
        .map(|m| (m.start(), m.end()))
        .collect();
    assert_eq!(matcher.count(text), expected.len(), "Count: {context:?}");
    assert_eq!(
        matcher
            .find_iter(text)
            .map(|m| (m.start(), m.end()))
            .collect::<Vec<_>>(),
        expected,
        "Find iterator: {context:?}"
    );
    assert_eq!(matcher.is_match(text), !expected.is_empty(), "{context:?}");
    assert_eq!(
        matcher.count_span_bytes(text),
        expected
            .iter()
            .map(|(start, end)| end - start)
            .sum::<usize>(),
        "{context:?}"
    );
    let expected_groups: Vec<Groups> = oracle
        .captures_iter(text)
        .map(|caps| {
            caps.iter()
                .map(|m| m.map(|m| (m.start(), m.end())))
                .collect()
        })
        .collect();
    assert_eq!(
        matcher
            .captures_iter(text)
            .map(|caps| {
                (0..caps.len())
                    .map(|i| caps.get(i).map(|m| (m.start(), m.end())))
                    .collect::<Groups>()
            })
            .collect::<Vec<_>>(),
        expected_groups,
        "Captures: {context:?}"
    );
    let mut locations = matcher.capture_locations();
    let offsets = [0, text.len() / 2, text.len().saturating_sub(1), text.len()];
    for at in offsets.into_iter().filter(|&at| text.is_char_boundary(at)) {
        let expected = oracle.find_at(text, at).map(|m| (m.start(), m.end()));
        assert_eq!(
            matcher.find_at(text, at).map(|m| (m.start(), m.end())),
            expected,
            "{context:?}, at={at}"
        );
        assert_eq!(
            matcher.is_match_at(text, at),
            expected.is_some(),
            "{context:?}, at={at}"
        );
        assert_eq!(
            matcher
                .captures_read_at(&mut locations, text, at)
                .map(|m| (m.start(), m.end())),
            expected,
            "{context:?}, at={at}"
        );
        if expected.is_some() {
            let caps = oracle
                .captures_at(text, at)
                .expect("a Find match has captures");
            assert_eq!(
                (0..locations.len())
                    .map(|i| locations.get(i))
                    .collect::<Groups>(),
                caps.iter()
                    .map(|m| m.map(|m| (m.start(), m.end())))
                    .collect::<Groups>(),
                "{context:?}, reused locations at={at}"
            );
        }
    }
    assert_eq!(
        matcher.count(text),
        expected.len(),
        "reused Count: {context:?}"
    );
}

fn cases() -> Vec<String> {
    let mut cases = vec![String::new()];
    let mut level = vec![String::new()];
    for _ in 0..3 {
        level = level
            .iter()
            .flat_map(|prefix| {
                ["a", "b", "!", "\n", "\u{e9}", "\0"].map(|suffix| format!("{prefix}{suffix}"))
            })
            .collect();
        cases.extend(level.iter().cloned());
    }
    cases.extend(
        [
            "ab",
            "abab",
            "ab\n",
            "ab\r\n",
            "aab!bc",
            " aab!bc",
            "aab!bc trailing",
            "word",
            " word",
            "\u{e9}word",
            "\u{e9} word",
            "word\u{e9}",
            "word!",
            "\u{1f980}word",
            "word\u{301}",
            "\u{e9}",
            "\u{1f980}",
            "a\u{e9}b",
            "pkg:a.b@17",
            "x pkg:a.b@17",
            "pkg:a.b@17\n",
            "proto://host/a/item/z",
            "proto://host/a/item/z\n",
            "xproto://host/a/item/z",
            "proto://host/a/iteX/z",
            "proto://host/#/item/z",
            "proto://host/a/item/",
            "KELVIN",
            "kelvin",
            "\u{212a}elvin",
            "SS",
            "\u{17f}S",
            "record:a=12;z",
            "record:a=12;z\n",
            "record:a=12;x",
            " 1.2.3\n",
            " 1.2.3\n\n",
            "x 1.2.3\n",
            " \u{661}.2.3\n",
            " 1:2:3!",
            "x 1:2:3!",
            " \u{661}:\u{662}:\u{663}!",
            " 1:2:3!\n",
            " \u{661}.\u{662}.\u{663}\n",
            " 1.2.3\n\u{e9}",
            " 1:2:3!\u{e9}",
            "email",
            "phone",
            "address",
            "website",
            "inline",
            "attach",
            "notify",
            "report",
            "inspect",
            "xnotify",
            "notified",
        ]
        .into_iter()
        .map(str::to_owned),
    );
    for len in [
        0, 1, 7, 31, 32, 33, 63, 64, 65, 191, 192, 193, 511, 512, 513, 4097, 65_537,
    ] {
        let run = "a".repeat(len);
        for text in [
            format!("{run}ab!bc"),
            format!("{run}ab!bc\n"),
            format!("{run} ab!bc"),
            format!("{run}pkg:a.b@17"),
            format!("proto://host/{run}/item/z"),
            format!("proto://host/{run}/iteX/z"),
            format!("xproto://host/{run}/item/z"),
            format!("proto://host/{run}#/item/z"),
            format!("{run}\u{e9}word"),
            format!("{run}\u{e9} word"),
            format!("{run} 1.2.3\n"),
            format!("{run} 1:2:3!"),
            format!(" {run}.2.3\n"),
            format!("notify{run}"),
            format!("x{run}notify"),
            format!("not{run}ify"),
            format!("email{run}phone"),
        ] {
            cases.push(text);
        }
    }
    cases
}

fn contract<R: Regex>(matcher: &R) {
    let oracle = regex::Regex::new(matcher.as_str()).expect("shared Rust syntax");
    for text in cases() {
        parity(matcher, &oracle, &text);
    }
}

macro_rules! heldout {
    ($test:ident, $name:ident, $pattern:literal) => {
        regex!($name, $pattern, dialect = Rust);
        #[test]
        fn $test() {
            contract(&$name);
        }
    };
}

heldout!(
    strict_end_capture_priority,
    EndPriority,
    r"((?:a|ab)+)!(b|bc)\z"
);
heldout!(
    strict_end_internal_optional,
    EndOptional,
    r"(?P<pkg>pkg):([a-z.]+)@([0-9]{1,4})\z"
);
heldout!(strict_end_lazy_extent, EndLazy, r"(a+?b)!(b.*?)\z");
heldout!(strict_end_dotall, EndDotall, r"(?s:(a.*?))!(bc)\z");
heldout!(strict_end_casefold, EndFold, r"(?i:(kelvin|ss))\z");
heldout!(strict_end_word_boundary, EndBoundary, r"(\b[a-z]+)\z");
heldout!(strict_end_nonboundary, EndNonboundary, r"(\B[a-z]+)\z");
heldout!(strict_end_unicode_final_boundary, EndUnicode, r"(\w+)\b\z");
heldout!(
    strict_end_unicode_earlier_boundary,
    EndEarlier,
    r"(\b\w+)!\w+\z"
);
heldout!(strict_end_ascii_boundary, EndAscii, r"((?-u:\b)[a-z]+)\z");
heldout!(nullable_end_progress, EndNullable, r"((?:ab)*)\z");
heldout!(
    nullable_alternative_end_progress,
    EndNullableAlt,
    r"((?:ab)+|)\z"
);
heldout!(multiline_end_is_not_single_result, LineEnd, r"(?m)(a|ab)+$");
heldout!(crlf_end_is_not_strict_eoi, CrlfEnd, r"(?mR)(a|ab)+$");
heldout!(
    fixed_prefix_required_literal,
    PrefixLiteral,
    r"\Aproto://host/[^#]*/item/[^#]*"
);
heldout!(
    fixed_prefix_capture_preservation,
    PrefixCaptures,
    r"\A(proto)://(host)/([^#]*)/item/([^#]*)"
);
heldout!(
    fixed_prefix_missing_required_class,
    PrefixClass,
    r"\Arecord:[a-z]+=[0-9]{1,4};[xyz]"
);
heldout!(leading_unbounded_guard, LeadingRun, r"\Aa*ab!bc");
heldout!(split_leading_unbounded_guard, SplitRuns, r"\Aa*b*ab!bc");
heldout!(
    nullable_leading_unbounded_guard,
    NullableRun,
    r"\A(?:a?)*ab!bc"
);
heldout!(
    unicode_assertion_prefix_fallback,
    PrefixBoundary,
    r"\A\b\w+![a-z]+\z"
);
heldout!(
    natural_strict_end_version,
    EndVersion,
    r" (?P<version>\d+\.\d+\.\d+)\n\z"
);
heldout!(
    natural_strict_end_units,
    EndUnits,
    r" (?P<value>\d+:\d+:\d+)!\z"
);
heldout!(
    natural_fixed_prefix_alternative,
    PrefixAlternative,
    r"\A(notify|report|inspect)"
);
heldout!(
    natural_fixed_prefix_source_fixture,
    PrefixSource,
    r"^(email|phone|address|website)"
);

regex!(EndRaw, r"(?-u:([a-z]+)!\xFF)\z", bytes, dialect = Rust);
regex!(EndRawDot, r"(?s-u:(.*)!)\z", bytes, dialect = Rust);
regex!(
    RawPrefix,
    r"(?-u:\Aproto:[^#]*![0-9]+)",
    bytes,
    dialect = Rust
);

fn byte_parity<R: Regex<[u8]>>(matcher: &R) {
    let oracle = regex::bytes::Regex::new(matcher.as_str()).expect("shared byte syntax");
    let mut cases = vec![
        vec![],
        b"abc!\xff".to_vec(),
        b"abc!\xff\n".to_vec(),
        b"\xffabc!\xff".to_vec(),
    ];
    for byte in 0..=255 {
        cases.push(vec![byte, b'a', b'!', 0xff]);
        cases.push(vec![b'a', b'!', byte]);
        cases.push(vec![b'p', b'r', b'o', b't', b'o', b':', byte, b'!', b'1']);
    }
    for len in [31, 32, 33, 191, 192, 193, 4097] {
        let mut input = vec![0x80; len];
        input.extend_from_slice(b"abc!\xff");
        cases.push(input);
    }
    for bytes in cases {
        let expected: Vec<_> = oracle
            .find_iter(&bytes)
            .map(|m| (m.start(), m.end()))
            .collect();
        assert_eq!(
            matcher.count(&bytes),
            expected.len(),
            "{}: {bytes:?}",
            matcher.as_str()
        );
        assert_eq!(
            matcher
                .find_iter(&bytes)
                .map(|m| (m.start(), m.end()))
                .collect::<Vec<_>>(),
            expected
        );
        for at in [0, bytes.len() / 2, bytes.len()] {
            assert_eq!(
                matcher.find_at(&bytes, at).map(|m| (m.start(), m.end())),
                oracle.find_at(&bytes, at).map(|m| (m.start(), m.end()))
            );
        }
    }
}

#[test]
fn arbitrary_bytes_invalid_utf8_and_truncated_tail() {
    byte_parity(&EndRaw);
    byte_parity(&EndRawDot);
    byte_parity(&RawPrefix);
}

regex!(PcreEndZ, r"((?:ab)*)\Z", dialect = Pcre);

#[test]
fn pcre_end_z_retains_both_empty_endpoints_before_final_newline() {
    let expected = vec![(0, 0), (1, 1)];
    let found: Vec<_> = PcreEndZ
        .find_iter("\n")
        .map(|m| (m.start(), m.end()))
        .collect();
    let count = PcreEndZ.count("\n");
    let first = PcreEndZ.find_at("\n", 0).map(|m| (m.start(), m.end()));
    assert_eq!(
        (found, count, first),
        (expected, 2, Some((0, 0))),
        "PCRE \\Z is not strict end-of-input"
    );
}

regex!(PcreNonnullable, r"(ab)\Z", dialect = Pcre);
regex!(JavaEndZ, r"(ab)\Z", dialect = Java);

#[test]
fn dialect_end_z_before_final_terminator() {
    for text in ["ab", "ab\n", "ab\r\n", "ab\u{2028}"] {
        let pcre = usize::from(matches!(text, "ab" | "ab\n"));
        let java = 1;
        assert_eq!(PcreNonnullable.count(text), pcre, "{text:?}");
        assert_eq!(JavaEndZ.count(text), java, "{text:?}");
        assert_eq!(
            PcreNonnullable.count(text),
            PcreNonnullable.find_iter(text).count()
        );
        assert_eq!(JavaEndZ.count(text), JavaEndZ.find_iter(text).count());
    }
}

regex!(ConcurrentEnd, r"((?:red|blue)+)![0-9]+\z", dialect = Rust);

#[test]
fn concurrent_first_use_is_deterministic() {
    let barrier = Barrier::new(8);
    thread::scope(|scope| {
        for _ in 0..8 {
            scope.spawn(|| {
                barrier.wait();
                contract(&ConcurrentEnd);
                for text in ["red!7", "xblue!123", "red!7\n", "blue!"] {
                    parity(
                        &ConcurrentEnd,
                        &regex::Regex::new(ConcurrentEnd.as_str()).expect("valid regex"),
                        text,
                    );
                }
            });
        }
    });
}

#[test]
fn out_of_range_start_obeys_documented_none_contract() {
    // The reference engine panics for usize::MAX; regexity documents None.
    for text in ["", "ab!bc", "\u{e9}ab!bc"] {
        for at in [text.len() + 1, usize::MAX] {
            assert_eq!(
                EndPriority.find_at(text, at).map(|m| (m.start(), m.end())),
                None
            );
        }
    }
}
