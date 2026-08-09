//! Public semantic oracles for frozen bounded ordinary-DFA code generation.

use std::thread;

use regexity::{Regex, regex};

type Groups = Vec<Option<(usize, usize)>>;

fn parity<R: Regex>(ours: &R, oracle: &regex::Regex, text: &str) {
    let expected: Vec<_> = oracle.find_iter(text).map(|m| m.range()).collect();
    assert_eq!(
        ours.find_iter(text).map(|m| m.range()).collect::<Vec<_>>(),
        expected,
        "find {:?}, {text:?}",
        ours.as_str()
    );
    assert_eq!(
        ours.count(text),
        expected.len(),
        "count {:?}, {text:?}",
        ours.as_str()
    );
    let expected: Vec<Groups> = oracle
        .captures_iter(text)
        .map(|caps| {
            caps.iter()
                .map(|m| m.map(|m| (m.start(), m.end())))
                .collect()
        })
        .collect();
    let actual: Vec<Groups> = ours
        .captures_iter(text)
        .map(|caps| {
            (0..caps.len())
                .map(|index| caps.get(index).map(|m| (m.start(), m.end())))
                .collect()
        })
        .collect();
    assert_eq!(actual, expected, "captures {:?}, {text:?}", ours.as_str());
    for at in text.char_indices().map(|(at, _)| at).chain([text.len()]) {
        assert_eq!(
            ours.find_at(text, at).map(|m| m.range()),
            oracle.find_at(text, at).map(|m| m.range()),
            "restart {:?}, at={at}, {text:?}",
            ours.as_str()
        );
    }
}

fn cases<R: Regex>(ours: &R) {
    let oracle = regex::Regex::new(ours.as_str()).expect("shared Rust syntax");
    for text in [
        "",
        "a",
        "ab",
        "aba",
        "aa0",
        "a0b1",
        "a\nb\n",
        "\0a\0",
        "\u{e9}a\u{1f980}b",
        "\"a\"\"bb\" \"\" \"unterminated",
        "#a0b1 #ff#00 #gg #0",
        "%00%FF%a0%7F%G0%",
        "-a_b-z_0--a",
    ] {
        parity(ours, &oracle, text);
    }
    let alphabet = ["a", "b", "0", "\n", "\0", "\u{e9}"];
    for a in alphabet {
        for b in alphabet {
            for c in alphabet {
                parity(ours, &oracle, &format!("{a}{b}{c}"));
            }
        }
    }
    for length in [0, 1, 15, 16, 17, 63, 64, 65, 255, 256, 1025] {
        for unit in ["a0", "ab", "\"x\"", "%FF", "#a0", "-x", "\n", "\u{e9}"] {
            let text = format!("\u{1f980}{}!\n{}", unit.repeat(length), unit.repeat(length));
            parity(ours, &oracle, &text);
        }
    }
}

macro_rules! fixture {
    ($default_test:ident, $forced_test:ident, $default:ident, $forced:ident, $pattern:literal) => {
        regex!($default, $pattern, dialect = Rust);
        regex!($forced, $pattern, dialect = Rust, force_backend = Dfa);
        #[test]
        fn $default_test() {
            cases(&$default);
        }
        #[test]
        fn $forced_test() {
            cases(&$forced);
        }
    };
}

fixture!(
    anchored_default,
    anchored_dfa,
    Anchored,
    AnchoredDfa,
    r"\A[a-z]{2,3}[0-9]"
);
fixture!(
    overlap_default,
    overlap_dfa,
    Overlap,
    OverlapDfa,
    r"(?:[a-f][0-9]|[d-z][0-7])"
);
fixture!(lazy_default, lazy_dfa, Lazy, LazyDfa, r"[a-z]+?");
fixture!(
    nullable_default,
    nullable_dfa,
    Nullable,
    NullableDfa,
    r"[a-z]*"
);
fixture!(
    greedy_default,
    greedy_dfa,
    Greedy,
    GreedyDfa,
    r"([a-z]+)([0-9]?)"
);
fixture!(
    priority_default,
    priority_dfa,
    Priority,
    PriorityDfa,
    r"(ab|a|[a-z]{2})"
);
fixture!(line_default, line_dfa, Line, LineDfa, r"(?m:^[a-z]{1,2}$)");
fixture!(
    word_default,
    word_dfa,
    Word,
    WordDfa,
    r"(?-u:\b)[a-z]{1,2}(?-u:\b)"
);
fixture!(eoi_default, eoi_dfa, Eoi, EoiDfa, r"(?s:.){1,2}\z");
fixture!(
    complement_default,
    complement_dfa,
    Complement,
    ComplementDfa,
    r"[^a-z]{1,2}[a-z]"
);
fixture!(
    native263_default,
    native263_dfa,
    Native263,
    Native263Dfa,
    r#""(.*?)""#
);
fixture!(
    native317_default,
    native317_dfa,
    Native317,
    Native317Dfa,
    r"#([\da-zA-Z]{2})+"
);
fixture!(
    native357_default,
    native357_dfa,
    Native357,
    Native357Dfa,
    r"%([0-9A-F]{2})"
);
fixture!(
    native5445_default,
    native5445_dfa,
    Native5445,
    Native5445Dfa,
    r"[-_]([a-z])"
);

regex!(UnicodeBoundary, r"\b[a-z]{1,2}\b", dialect = Rust);

#[test]
fn unicode_word_context_fallback() {
    cases(&UnicodeBoundary);
    let oracle = regex::Regex::new(UnicodeBoundary.as_str()).expect("oracle");
    for text in ["\u{e9}a", "a\u{e9}", "\u{301}a", "a\u{301}", "\u{1f980}ab"] {
        parity(&UnicodeBoundary, &oracle, text);
    }
}

regex!(
    RawBytes,
    r"[\x00-\x7f]{1,2}|[\x80-\xff]",
    bytes,
    dialect = Rust,
    force_backend = Dfa
);
regex!(
    ByteWord,
    r"\b[a-z]{1,2}\b",
    bytes,
    dialect = Rust,
    force_backend = Dfa
);

fn byte_cases<R: Regex<[u8]>>(ours: &R) {
    let oracle = regex::bytes::RegexBuilder::new(ours.as_str())
        .unicode(false)
        .build()
        .expect("byte oracle");
    for byte in u8::MIN..=u8::MAX {
        for text in [
            vec![byte],
            vec![0, byte, 255],
            vec![b'a', byte, b'b'],
            vec![255, byte, b'\n'],
        ] {
            let expected: Vec<_> = oracle.find_iter(&text).map(|m| m.range()).collect();
            assert_eq!(
                ours.find_iter(&text).map(|m| m.range()).collect::<Vec<_>>(),
                expected,
                "{:?}, {text:?}",
                ours.as_str()
            );
            assert_eq!(
                ours.count(&text),
                expected.len(),
                "{:?}, {text:?}",
                ours.as_str()
            );
            let expected_groups: Vec<Groups> = oracle
                .captures_iter(&text)
                .map(|caps| {
                    caps.iter()
                        .map(|m| m.map(|m| (m.start(), m.end())))
                        .collect()
                })
                .collect();
            let actual_groups: Vec<Groups> = ours
                .captures_iter(&text)
                .map(|caps| {
                    (0..caps.len())
                        .map(|index| caps.get(index).map(|m| (m.start(), m.end())))
                        .collect()
                })
                .collect();
            assert_eq!(
                actual_groups,
                expected_groups,
                "{:?}, {text:?}",
                ours.as_str()
            );
            for at in 0..=text.len() {
                assert_eq!(
                    ours.find_at(&text, at).map(|m| m.range()),
                    oracle.find_at(&text, at).map(|m| m.range()),
                    "byte={byte}, at={at}"
                );
            }
        }
    }
    assert_eq!(ours.count(b""), oracle.find_iter(b"").count());
}

#[test]
fn all_bytes_including_nul_and_255() {
    byte_cases(&RawBytes);
}

#[test]
fn malformed_utf8_obeys_byte_word_context() {
    byte_cases(&ByteWord);
}

#[test]
fn generated_matcher_is_reentrant_across_threads() {
    thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                let oracle = regex::Regex::new(GreedyDfa.as_str()).expect("oracle");
                for length in [0, 1, 16, 65, 257] {
                    parity(&GreedyDfa, &oracle, &"ab0!".repeat(length));
                }
            });
        }
    });
}
