//! Public semantics of whole-iterator impossible-alternative elimination.
#![allow(missing_docs, reason = "integration test fixtures")]

use std::sync::Barrier;
use std::thread;

use regexity::{Regex, regex};

regex!(Natural, r"[A-Za-z]+/[A-Za-z]+|all", dialect = Rust);
regex!(
    ShortFirst,
    r"[a-z]+/[a-z]+|a|aa",
    dialect = Rust,
    force_backend = Nfa
);
regex!(
    LongFirst,
    r"[a-z]+/[a-z]+|aa|a",
    dialect = Rust,
    force_backend = Nfa
);
regex!(
    Overlap,
    r"[a-z]+/[a-z]+|ab|aba",
    dialect = Rust,
    force_backend = Nfa
);
regex!(
    EarlierStart,
    r"[a-z]+/[a-z]+|a|baa|b",
    dialect = Rust,
    force_backend = Nfa
);
regex!(
    SharedProof,
    r"[a-z]+/[a-z]+|ab|[0-9]+/[0-9]+|b",
    dialect = Rust,
    force_backend = Nfa
);
regex!(
    DistinctProofs,
    r"[a-z]+/[a-z]+|ab|[0-9]+:[0-9]+|b",
    dialect = Rust,
    force_backend = Nfa
);
regex!(
    OptionalProof,
    r"[a-z]+/?|ab",
    dialect = Rust,
    force_backend = Nfa
);
regex!(
    NegativeClass,
    r"[^/]+|ab",
    dialect = Rust,
    force_backend = Nfa
);
regex!(
    RequiredZero,
    r"[a-z]+/[0-9]+",
    dialect = Rust,
    force_backend = Nfa
);
regex!(
    NulProof,
    r"[a-z]+\x00[0-9]+|ab|b",
    dialect = Rust,
    force_backend = Nfa
);
regex!(
    UnicodeLiteral,
    r"[a-z]+/[a-z]+|\x{e9}|x\x{e9}|x",
    dialect = Rust,
    force_backend = Nfa
);
regex!(
    UnicodeFold,
    r"(?i:k)+|all",
    dialect = Rust,
    force_backend = Nfa
);
regex!(
    ScopedFold,
    r"(?i:all)|[a-z]+/[a-z]+",
    dialect = Rust,
    force_backend = Nfa
);
regex!(
    Nullable,
    r"[a-z]+/[a-z]+|a*|b",
    dialect = Rust,
    force_backend = Nfa
);
regex!(
    EmptyLiteral,
    r"[a-z]+/[a-z]+||ab",
    dialect = Rust,
    force_backend = Nfa
);
regex!(
    NullableAnchoredEmpty,
    r"^$|^module$|\/(?:java|ecma)script",
    dialect = Rust
);
regex!(NullableAnchoredStar, r"^a*|script", dialect = Rust);
regex!(
    Captured,
    r"(?P<path>([a-z]+)/([a-z]+))|(?P<short>a)|(?P<long>aa)|b",
    dialect = Rust,
    force_backend = Nfa
);
regex!(
    ClassRun,
    r"(?:[a-z]=[0-9]|[a-z])+",
    dialect = Rust,
    force_backend = Nfa
);
regex!(
    Context,
    r"(?m:^[a-z]+/[a-z]+$)|\ball\b",
    dialect = Rust,
    force_backend = Nfa
);
regex!(
    Raw,
    r"[a-z]+/[a-z]+|ab|[\x80-\xff]+",
    bytes,
    dialect = Rust,
    force_backend = Nfa
);
regex!(Look, r"(?=a)a|b", dialect = Pcre);
regex!(NegativeLook, r"(?!/)a+|b", dialect = Pcre);
regex!(Atomic, r"(?>a|ab)c|x", dialect = Pcre);
regex!(Reset, r"a\K|b", dialect = Pcre);
regex!(Backref, r"(a)\1|b", dialect = Pcre);
regex!(
    Concurrent,
    r"[a-z]+/[a-z]+|a|baa|b|xy",
    dialect = Rust,
    force_backend = Nfa
);

type Spans = Vec<(usize, usize)>;

#[track_caller]
fn parity<R: Regex>(matcher: &R, text: &str, offsets: bool) {
    let oracle = regex::Regex::new(matcher.as_str()).expect("shared Rust syntax");
    let expected: Spans = oracle
        .find_iter(text)
        .map(|m| (m.start(), m.end()))
        .collect();
    let actual: Spans = matcher
        .find_iter(text)
        .map(|m| (m.start(), m.end()))
        .collect();
    assert_eq!(actual, expected, "find {:?} in {text:?}", matcher.as_str());
    assert_eq!(
        matcher.count(text),
        expected.len(),
        "count {:?} in {text:?}",
        matcher.as_str()
    );
    assert_eq!(
        matcher.count_span_bytes(text),
        expected
            .iter()
            .map(|(start, end)| end - start)
            .sum::<usize>(),
        "span bytes {:?} in {text:?}",
        matcher.as_str()
    );
    let actual_captures: Vec<Vec<_>> = matcher
        .captures_iter(text)
        .map(|caps| {
            (0..matcher.captures_len())
                .map(|i| caps.get(i).map(|m| (m.start(), m.end())))
                .collect()
        })
        .collect();
    let expected_captures: Vec<Vec<_>> = oracle
        .captures_iter(text)
        .map(|caps| {
            (0..oracle.captures_len())
                .map(|i| caps.get(i).map(|m| (m.start(), m.end())))
                .collect()
        })
        .collect();
    assert_eq!(
        actual_captures,
        expected_captures,
        "captures {:?} in {text:?}",
        matcher.as_str()
    );
    if offsets {
        for start in text.char_indices().map(|(i, _)| i).chain([text.len()]) {
            assert_eq!(
                matcher.find_at(text, start).map(|m| (m.start(), m.end())),
                oracle.find_at(text, start).map(|m| (m.start(), m.end())),
                "first start {start}, {:?} in {text:?}",
                matcher.as_str()
            );
            let actual = matcher.captures_at(text, start).map(|caps| {
                (0..matcher.captures_len())
                    .map(|i| caps.get(i).map(|m| (m.start(), m.end())))
                    .collect::<Vec<_>>()
            });
            let expected = oracle.captures_at(text, start).map(|caps| {
                (0..oracle.captures_len())
                    .map(|i| caps.get(i).map(|m| (m.start(), m.end())))
                    .collect::<Vec<_>>()
            });
            assert_eq!(actual, expected, "captures start {start}, {text:?}");
        }
    }
}

#[test]
fn naturally_selected_fixture_covers_absent_and_present_proof() {
    for text in [
        "",
        "all",
        "allall",
        "x/all",
        "all/x",
        "x/y all",
        "a/ all /b",
        "all\0all",
        "\u{e9}all\u{1f642}all",
    ] {
        parity(&Natural, text, true);
    }
}

#[test]
fn survivor_source_priority_is_not_longest_match() {
    for text in [
        "",
        "a",
        "aa",
        "aaa",
        "aaaaa",
        "aa/a",
        "a/aa",
        "aa aa/aa aaa",
    ] {
        parity(&ShortFirst, text, true);
        parity(&LongFirst, text, true);
    }
    assert_eq!(ShortFirst.count("aaaaa"), 5);
    assert_eq!(LongFirst.count("aaaaa"), 3);
}

#[test]
fn survivor_overlap_and_earliest_start_remain_ordered() {
    for text in ["ababa", "baabaa", "babab", "ab/aba ababa", "\u{e9}baa\0aba"] {
        parity(&Overlap, text, true);
        parity(&EarlierStart, text, true);
    }
    assert_eq!(Overlap.count("ababa"), 2);
    assert_eq!(
        EarlierStart.find("baa").expect("earliest survivor").range(),
        0..3
    );
}

#[test]
fn all_nonliteral_branches_must_share_the_absence_proof() {
    for text in [
        "ab 12/34 b",
        "ab 12:34 b",
        "x/y 12:34",
        "12:34",
        "12/34",
        "abab",
    ] {
        parity(&SharedProof, text, true);
        parity(&DistinctProofs, text, true);
    }
}

#[test]
fn optional_and_negated_bytes_are_not_mandatory() {
    for text in ["", "xyz", "ab", "xyz/", "/xyz", "ab/xyz", "\u{e9}\0xyz"] {
        parity(&OptionalProof, text, true);
        parity(&NegativeClass, text, true);
    }
}

#[test]
fn mandatory_ascii_zero_guard_and_embedded_nul_are_sound() {
    for text in [
        "",
        "abc",
        "abc123",
        "abc/123",
        "abc\0",
        "ab\x0012 ab",
        "ab\0x",
        "\u{e9}ab\x0012",
    ] {
        parity(&RequiredZero, text, true);
        parity(&NulProof, text, true);
    }
}

#[test]
fn unicode_literal_survivors_keep_utf8_byte_spans() {
    for text in [
        "",
        "\u{e9}",
        "x\u{e9}",
        "\u{1f642}x\u{e9}\0\u{e9}",
        "a/b x\u{e9}",
        "\u{301}xx\u{e9}",
    ] {
        parity(&UnicodeLiteral, text, true);
    }
}

#[test]
fn casefolds_do_not_prove_a_required_ascii_byte_absent() {
    for text in [
        "",
        "KK",
        "\u{212a}",
        "\u{212a}kK all",
        "ALL All all",
        "\u{e9}ALL/a",
    ] {
        parity(&UnicodeFold, text, true);
        parity(&ScopedFold, text, true);
    }
}

#[test]
fn nullable_and_empty_alternatives_cannot_be_discarded() {
    for text in ["", "b", "aaa", "a/b", "\u{e9}b\0a", "\u{1f642}"] {
        parity(&Nullable, text, true);
        parity(&EmptyLiteral, text, true);
    }
    for text in [
        "",
        "module",
        "module/javascript",
        "text/javascript",
        "text/ecmascript",
        "xyz",
        "aaa",
        "aaascript",
    ] {
        parity(&NullableAnchoredEmpty, text, true);
        parity(&NullableAnchoredStar, text, true);
    }
}

#[test]
fn count_does_not_erase_other_operations_capture_participation() {
    for text in ["", "aaa b", "aa/b aa", "\u{e9}aa\0x/y", "a/b c/d a"] {
        let before: Vec<_> = Captured
            .captures_iter(text)
            .map(|caps| {
                (0..Captured.captures_len())
                    .map(|i| caps.get(i).map(|m| m.range()))
                    .collect::<Vec<_>>()
            })
            .collect();
        parity(&Captured, text, true);
        let after: Vec<_> = Captured
            .captures_iter(text)
            .map(|caps| {
                (0..Captured.captures_len())
                    .map(|i| caps.get(i).map(|m| m.range()))
                    .collect::<Vec<_>>()
            })
            .collect();
        assert_eq!(before, after);
    }
}

#[test]
fn existing_class_run_fallback_remains_semantically_independent() {
    for text in ["", "abc def", "a=1bc", "a=1 b=2", "a=x", "\u{e9}abc\0def"] {
        parity(&ClassRun, text, true);
    }
}

#[test]
fn anchors_and_boundaries_use_full_haystack_at_every_valid_start() {
    for text in [
        "all",
        "small all",
        "x/y\nall\nz/w",
        "\u{e9}all all\0",
        "x/y\nz/w\n",
    ] {
        parity(&Context, text, true);
    }
}

#[test]
fn dense_sparse_miss_and_proof_present_cross_dispatch_boundaries() {
    for len in [
        0, 1, 31, 32, 63, 64, 191, 192, 193, 511, 512, 513, 4095, 4096, 4097, 8190,
    ] {
        for text in [
            "all".repeat(len),
            "x".repeat(len),
            format!("{}all{}all", "x".repeat(len), " ".repeat(len)),
            format!("{} x/y all", "all".repeat(len)),
        ] {
            parity(&Natural, &text, false);
        }
    }
}

#[test]
fn bounded_exhaustive_priority_proof_screens() {
    let mut frontier = vec![String::new()];
    for _ in 0..=4 {
        for text in &frontier {
            parity(&ShortFirst, text, true);
            parity(&Overlap, text, true);
            parity(&DistinctProofs, text, true);
        }
        frontier = frontier
            .into_iter()
            .flat_map(|prefix| {
                ["a", "b", "/", ":"]
                    .into_iter()
                    .map(move |suffix| format!("{prefix}{suffix}"))
            })
            .collect();
    }
}

#[test]
fn raw_bytes_include_invalid_utf8_and_high_byte_runs() {
    let oracle = regex::bytes::RegexBuilder::new(Raw.as_str())
        .unicode(false)
        .build()
        .expect("byte oracle");
    for text in [
        b"".as_slice(),
        b"\xffab\x80\x81",
        b"ab\0\xfeab",
        b"a/b\xffab",
        b"\xc3\xa9ab",
    ] {
        let expected: Spans = oracle
            .find_iter(text)
            .map(|m| (m.start(), m.end()))
            .collect();
        let actual: Spans = Raw.find_iter(text).map(|m| (m.start(), m.end())).collect();
        assert_eq!(actual, expected, "{text:?}");
        assert_eq!(Raw.count(text), expected.len(), "{text:?}");
        for start in 0..=text.len() {
            assert_eq!(
                Raw.find_at(text, start).map(|m| m.range()),
                oracle.find_at(text, start).map(|m| m.range())
            );
        }
    }
}

#[track_caller]
fn pinned<R: Regex>(matcher: &R, text: &str, expected: &[(usize, usize)]) {
    assert_eq!(
        matcher
            .find_iter(text)
            .map(|m| (m.start(), m.end()))
            .collect::<Spans>(),
        expected
    );
    assert_eq!(matcher.count(text), expected.len());
}

#[test]
fn dialect_lookaround_atomic_reset_and_backref_keep_explicit_semantics() {
    pinned(&Look, "ab a", &[(0, 1), (1, 2), (3, 4)]);
    pinned(&NegativeLook, "aa/b", &[(0, 2), (3, 4)]);
    pinned(&Atomic, "abc ac x", &[(4, 6), (7, 8)]);
    pinned(&Reset, "aaa b", &[(1, 1), (2, 2), (3, 3), (4, 5)]);
    pinned(&Backref, "aaa b aa", &[(0, 2), (4, 5), (6, 8)]);
}

#[test]
fn shared_survivor_initialization_is_thread_safe() {
    let barrier = Barrier::new(8);
    thread::scope(|scope| {
        for _ in 0..8 {
            let barrier = &barrier;
            scope.spawn(move || {
                barrier.wait();
                assert_eq!(Concurrent.count("baabaa xy"), 3);
                for _ in 0..16 {
                    parity(&Concurrent, "baabaa aa a/b baa xy", true);
                }
            });
        }
    });
}
