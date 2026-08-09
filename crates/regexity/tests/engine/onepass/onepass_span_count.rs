//! Independent public-operation contracts for capture-free `OnePass` counting.

#![allow(
    clippy::unwrap_used,
    reason = "test fixtures and independent regex oracle"
)]

use std::sync::Barrier;
use std::thread;

use regexity::{Regex, regex};
use std::panic;

#[expect(
    clippy::too_many_lines,
    reason = "the test keeps its table fixture and all dependent assertions together"
)]
fn parity<R: Regex>(matcher: &R, text: &str) {
    let oracle = regex::Regex::new(matcher.as_str())
        .expect("test fixture must compile or produce the expected match");
    let expected: Vec<_> = oracle.find_iter(text).map(|m| m.range()).collect();
    let context = (matcher.as_str(), text);
    let mut locations = matcher.capture_locations();
    for at in text
        .char_indices()
        .map(|(at, _)| at)
        .chain([text.len(), text.len() + 1])
    {
        let captures = oracle.captures_at(text, at);
        let before = matcher
            .captures_read_at(&mut locations, text, at)
            .map(|m| m.range());
        assert_eq!(
            before,
            oracle.find_at(text, at).map(|m| m.range()),
            "{context:?}, {at}"
        );
        let saved: Vec<_> = (0..locations.len()).map(|i| locations.get(i)).collect();
        assert_eq!(matcher.count(text), expected.len(), "{context:?}");
        assert_eq!(
            (0..locations.len())
                .map(|i| locations.get(i))
                .collect::<Vec<_>>(),
            saved,
            "Count must not mutate an existing capture buffer: {context:?}"
        );
        let after = matcher
            .captures_read_at(&mut locations, text, at)
            .map(|m| m.range());
        assert_eq!(after, before, "{context:?}, {at}");
        if let Some(captures) = captures {
            for i in 0..locations.len() {
                assert_eq!(
                    locations.get(i),
                    captures.get(i).map(|m| (m.start(), m.end())),
                    "{context:?}, {at}, group {i}"
                );
            }
        }
        assert_eq!(matcher.find_at(text, at).map(|m| m.range()), before);
        assert_eq!(matcher.is_match_at(text, at), before.is_some());
        assert_eq!(
            matcher.captures_at(text, at).map(|caps| {
                (0..caps.len())
                    .map(|i| caps.get(i).map(|m| (m.start(), m.end())))
                    .collect::<Vec<_>>()
            }),
            oracle.captures_at(text, at).map(|caps| {
                caps.iter()
                    .map(|m| m.map(|m| (m.start(), m.end())))
                    .collect::<Vec<_>>()
            }),
            "{context:?}, {at}"
        );
    }
    assert_eq!(matcher.is_match(text), !expected.is_empty());
    assert_eq!(
        matcher.find(text).map(|m| m.range()),
        expected.first().cloned()
    );
    assert_eq!(
        matcher.captures(text).map(|caps| {
            (0..caps.len())
                .map(|i| caps.get(i).map(|m| (m.start(), m.end())))
                .collect::<Vec<_>>()
        }),
        oracle.captures(text).map(|caps| {
            caps.iter()
                .map(|m| m.map(|m| (m.start(), m.end())))
                .collect::<Vec<_>>()
        }),
        "{context:?}"
    );
    assert_eq!(
        matcher
            .captures_read(&mut locations, text)
            .map(|m| m.range()),
        expected.first().cloned()
    );
    assert_eq!(
        matcher
            .find_iter(text)
            .map(|m| m.range())
            .collect::<Vec<_>>(),
        expected
    );
    assert_eq!(
        matcher.count_span_bytes(text),
        expected
            .iter()
            .map(std::iter::ExactSizeIterator::len)
            .sum::<usize>()
    );
    assert_eq!(
        matcher.capture_names().collect::<Vec<_>>(),
        oracle.capture_names().collect::<Vec<_>>()
    );
    assert_eq!(
        matcher
            .captures_iter(text)
            .map(|caps| {
                (0..caps.len())
                    .map(|i| caps.get(i).map(|m| (m.start(), m.end())))
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>(),
        oracle
            .captures_iter(text)
            .map(|caps| {
                caps.iter()
                    .map(|m| m.map(|m| (m.start(), m.end())))
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>(),
        "{context:?}"
    );
}

fn corpus<R: Regex>(matcher: &R) {
    for len in 0..=5 {
        for mut value in 0..4_usize.pow(len) {
            let mut text = String::new();
            for _ in 0..len {
                text.push(['a', 'b', 'z', '\n'][value % 4]);
                value /= 4;
            }
            parity(matcher, &text);
        }
    }
    for text in [
        "abcz az abz acz aaz",
        "abcdefghijklmnz abcdefghijklmz az",
        "\u{e9}\u{1f980}a\u{e9}z &\"\u{4e2d}",
        "\n\naz\nabcz\nz\n",
        "0abc, a, z, , &\"",
        "ababababab!abcabcabcabcabc!",
        "\u{3b1}\u{3b2}\u{3b1}\u{3b3}\u{3b1}\u{3b2}\u{3b1}\u{3b3}!",
    ] {
        parity(matcher, text);
    }
}

macro_rules! heldout {
    ($test:ident, $name:ident, $pattern:literal) => {
        regex!($name, $pattern, dialect = Rust, force_backend = OnePass);
        #[test]
        fn $test() {
            corpus(&$name);
        }
    };
}

heldout!(nullable_line_starts, LineStarts, r"(?m)^");
heldout!(
    unicode_or_punctuation,
    UnicodeOrPunctuation,
    r#"[^ -~]|[&"]"#
);
heldout!(
    context_sensitive_alternation,
    ContextAlternative,
    r"^[0-9]|[^a-zA-Z0-9$_]"
);
heldout!(nullable_separator_priority, Separator, r"(?:^|, )");
heldout!(
    direct_optional_groups,
    DirectGroups,
    r"(?P<whole>a(?P<b>b)?c?z)"
);
heldout!(
    compact_optional_groups,
    CompactGroups,
    r"(a(b)?(c)?(d)?(e)?(f)?(g)?(h)?(i)?(j)?(k)?(l)?(m)?z)"
);
heldout!(greedy_repetition, Greedy, r"(a(b)*c?z)");
heldout!(lazy_repetition, Lazy, r"(a(b)*?c?z)");
heldout!(bounded_repetition, Bounded, r"(a(b){1,3}?c?z)");
heldout!(unicode_captures, UnicodeGroups, r"(\x{e9}(b)?z)");
heldout!(word_boundary_context, Boundary, r"\b(a(b)?z)\b");
heldout!(short_first_priority, ShortFirst, r"(a|ab)");
heldout!(long_first_priority, LongFirst, r"(ab|a)");
heldout!(nullable_greedy_captures, NullableGreedy, r"(a*)");
heldout!(nullable_lazy_captures, NullableLazy, r"(a*?)");

regex!(AutomaticLines, r"(?m)^", dialect = Rust);
regex!(AsciiSet, r"((abc|ab[cd]){5})!", dialect = Rust);
regex!(
    UnicodeSet,
    r"((\x{3b1}\x{3b2}|\x{3b1}[\x{3b2}\x{3b3}]){4})!",
    dialect = Rust
);
regex!(Specialized, r" (NAME|ID)=", dialect = Rust);
regex!(PcreEnd, r"((?:ab)*)\Z", dialect = Pcre);
regex!(PcreDollar, r"(a(b)?z)$", dialect = Pcre);
regex!(RustDollar, r"(a(b)?z)$", dialect = Rust);
regex!(
    ByteNullable,
    r"(?m)^",
    bytes,
    dialect = Rust,
    force_backend = OnePass
);
regex!(
    ByteCaptures,
    r"(a(b)?z)",
    bytes,
    dialect = Rust,
    force_backend = OnePass
);

#[test]
fn automatic_selected_nullable_count_uses_full_scan_and_utf8_progress() {
    for text in ["", "\n", "\n\n", "\u{e9}\n\u{1f980}\n", "az\naz\n"] {
        parity(&AutomaticLines, text);
        parity(&LineStarts, text);
    }
    assert_eq!(LineStarts.count("\u{e9}\n\u{1f980}\n"), 3);
    assert!(LineStarts.is_match("\u{e9}\n\u{1f980}\n"));
}

#[test]
fn exact_set_wrapper_rejects_proof_present_near_misses() {
    for text in [
        "",
        "!",
        "abc!",
        "ababababab!",
        "abcdabcdabcdabcdabcd!",
        "abdabdabdabdabd!",
        "abcabcabcabcabc!",
    ] {
        parity(&AsciiSet, text);
    }
    for text in [
        "",
        "!",
        "\u{3b1}\u{3b2}!",
        "\u{3b1}\u{3b2}\u{3b1}\u{3b2}\u{3b1}\u{3b2}!",
        "\u{3b1}\u{3b2}\u{3b1}\u{3b3}\u{3b1}\u{3b2}\u{3b1}\u{3b3}!",
    ] {
        parity(&UnicodeSet, text);
    }
}

#[test]
fn dense_late_and_absent_matches_keep_count_and_capture_state_independent() {
    for repetitions in [0, 1, 15, 16, 127, 1024] {
        let dense = "abcabcabcabcabc!".repeat(repetitions);
        let late = format!("{}abcabcabcabcabc!", "x".repeat(repetitions));
        let miss = format!("{}!", "ab".repeat(repetitions));
        for text in [&dense, &late, &miss] {
            let oracle = regex::Regex::new(AsciiSet.as_str())
                .expect("test fixture must compile or produce the expected match");
            assert_eq!(AsciiSet.count(text), oracle.find_iter(text).count());
            assert_eq!(AsciiSet.count(text), AsciiSet.find_iter(text).count());
        }
        let unicode =
            "\u{3b1}\u{3b2}\u{3b1}\u{3b3}\u{3b1}\u{3b2}\u{3b1}\u{3b3}!".repeat(repetitions);
        assert_eq!(UnicodeSet.count(&unicode), repetitions);
        assert_eq!(
            UnicodeSet.count(format!("{}{}", "x".repeat(repetitions), unicode)),
            repetitions
        );
        let compact = "abcz az abcdefghijklmz ".repeat(repetitions);
        assert_eq!(CompactGroups.count(&compact), 3 * repetitions);
        assert_eq!(CompactGroups.count("x".repeat(repetitions)), 0);
    }
}

#[test]
fn nonempty_specialized_count_is_unchanged() {
    for text in ["", " NAME= ID= NAME=", "NAME=", " ID= NAME= ID="] {
        parity(&Specialized, text);
    }
}

#[test]
fn invalid_offsets_are_guarded_before_entering_a_generated_walk() {
    let text = "\u{e9}\u{1f980}az";
    for at in [1, 3, 4, 5] {
        {
            panic::catch_unwind(|| CompactGroups.find_at(text, at))
                .expect_err("operation must reject the invalid input");
        };
        {
            panic::catch_unwind(|| CompactGroups.is_match_at(text, at))
                .expect_err("operation must reject the invalid input");
        };
        {
            panic::catch_unwind(|| CompactGroups.captures_at(text, at))
                .expect_err("operation must reject the invalid input");
        };
        {
            panic::catch_unwind(|| {
                let mut locations = CompactGroups.capture_locations();
                CompactGroups.captures_read_at(&mut locations, text, at)
            })
            .expect_err("operation must reject the invalid input");
        };
    }
    for at in [text.len() + 1, usize::MAX] {
        assert!(CompactGroups.find_at(text, at).is_none());
        assert!(!CompactGroups.is_match_at(text, at));
        assert!(CompactGroups.captures_at(text, at).is_none());
    }
}

#[test]
fn pcre_end_z_nullable_initial_capture_regression_remains_visible() {
    // PCRE \Z accepts before the final newline; Rust \z is strictly end-only.
    assert_eq!(PcreEnd.count("\n"), 2);
    assert_eq!(
        PcreEnd
            .find_iter("\n")
            .map(|m| m.range())
            .collect::<Vec<_>>(),
        vec![0..0, 1..1]
    );
    assert_eq!(
        PcreEnd
            .captures("\n")
            .expect("test fixture must compile or produce the expected match")
            .get(1)
            .expect("test fixture must compile or produce the expected match")
            .range(),
        0..0
    );
    assert_eq!(
        regex::Regex::new(r"((?:ab)*)\z")
            .expect("test fixture must compile or produce the expected match")
            .find_iter("\n")
            .count(),
        1
    );
}

#[test]
fn synchronized_shared_matchers_have_no_count_or_capture_cross_talk() {
    let barrier = Barrier::new(4);
    thread::scope(|scope| {
        for _ in 0..4 {
            let barrier = &barrier;
            scope.spawn(move || {
                barrier.wait();
                for _ in 0..16 {
                    parity(&DirectGroups, "abcz az acz");
                    parity(&CompactGroups, "abcdefghijklmz az abcz");
                    parity(&LineStarts, "\u{e9}\n\u{1f980}\n");
                    parity(&AsciiSet, "abcabcabcabcabc!");
                }
            });
        }
    });
}

#[test]
fn explicit_pcre_and_rust_final_newline_semantics_are_not_conflated() {
    assert_eq!(PcreDollar.count("az\n"), 1);
    assert_eq!(
        PcreDollar
            .find("az\n")
            .expect("test fixture must compile or produce the expected match")
            .range(),
        0..2
    );
    assert_eq!(
        PcreDollar
            .captures("az\n")
            .expect("test fixture must compile or produce the expected match")
            .get(1)
            .expect("test fixture must compile or produce the expected match")
            .range(),
        0..2
    );
    assert_eq!(RustDollar.count("az\n"), 0);
    assert!(RustDollar.find("az\n").is_none());
}

#[expect(
    clippy::trivial_regex,
    reason = "the reference regex engine is deliberately compared on this literal fixture"
)]
#[test]
fn raw_byte_nullable_progress_and_capture_reuse_match_byte_oracle() {
    use regexity::bytes::Regex as _;
    let oracle = regex::bytes::Regex::new(r"(?-u:(a(b)?z))")
        .expect("test fixture must compile or produce the expected match");
    let nullable = regex::bytes::Regex::new(r"(?m-u:^)")
        .expect("test fixture must compile or produce the expected match");
    for bytes in [
        &b""[..],
        b"\xff\n\x80\n",
        b"\xc3\xa9az\x80abz\xff",
        b"\0az\nabz\n",
        b"ababz",
    ] {
        let spans: Vec<_> = oracle.find_iter(bytes).map(|m| m.range()).collect();
        let mut locations = ByteCaptures.capture_locations();
        for at in 0..=bytes.len() + 1 {
            let before = ByteCaptures
                .captures_read_at(&mut locations, bytes, at)
                .map(|m| m.range());
            assert_eq!(ByteCaptures.count(bytes), spans.len());
            assert_eq!(
                ByteCaptures
                    .captures_read_at(&mut locations, bytes, at)
                    .map(|m| m.range()),
                before
            );
            assert_eq!(before, oracle.find_at(bytes, at).map(|m| m.range()));
            if let Some(expected) = oracle.captures_at(bytes, at) {
                for i in 0..locations.len() {
                    assert_eq!(
                        locations.get(i),
                        expected.get(i).map(|m| (m.start(), m.end()))
                    );
                }
            }
        }
        assert_eq!(ByteNullable.count(bytes), nullable.find_iter(bytes).count());
        assert_eq!(
            ByteNullable
                .find_iter(bytes)
                .map(|m| m.range())
                .collect::<Vec<_>>(),
            nullable
                .find_iter(bytes)
                .map(|m| m.range())
                .collect::<Vec<_>>()
        );
    }
}

#[test]
fn empty_and_single_literal_sets_remain_exact_count_authorities() {
    use regexity::_private::helpers::LiteralSet;
    for set in [
        LiteralSet::new(&[], false),
        LiteralSet::new_nfa(&[], false),
        LiteralSet::new_dfa(&[], false),
    ] {
        for bytes in [&b""[..], b"!", b"abcabcabcabcabc!", b"\xff\0"] {
            assert_eq!(set.count(bytes), 0);
            assert_eq!(set.find(bytes, 0), None);
        }
    }
    for literal in ["ababa", "\u{e9}", "\0"] {
        let oracle = regex::bytes::RegexBuilder::new(&regex::escape(literal))
            .unicode(false)
            .build()
            .expect("test fixture must compile or produce the expected match");
        for set in [
            LiteralSet::new(&[literal], false),
            LiteralSet::new_nfa(&[literal], false),
            LiteralSet::new_dfa(&[literal], false),
        ] {
            for bytes in [
                &b""[..],
                b"ababababa",
                "\u{e9}\u{e9}".as_bytes(),
                b"\0\0\xff",
            ] {
                assert_eq!(set.count(bytes), oracle.find_iter(bytes).count());
            }
        }
    }
}

#[test]
fn aho_literal_sets_preserve_ordered_priority_without_a_required_guard() {
    use regexity::_private::helpers::LiteralSet;
    for patterns in [
        &["abc", "ab", "bc", "z!"][..],
        &["ab", "abc", "bc", "z!"][..],
        &["\u{e9}", "\u{e9}x", "!", "abc"][..],
    ] {
        let expression = patterns
            .iter()
            .map(|p| regex::escape(p))
            .collect::<Vec<_>>()
            .join("|");
        let oracle = regex::bytes::RegexBuilder::new(&expression)
            .unicode(false)
            .build()
            .expect("test fixture must compile or produce the expected match");
        for set in [
            LiteralSet::new_nfa(patterns, false),
            LiteralSet::new_dfa(patterns, false),
        ] {
            for repetitions in [0, 1, 31, 1024] {
                for text in [
                    "abcabcz!".repeat(repetitions),
                    format!("{}abc", "x".repeat(repetitions)),
                    "!".repeat(repetitions),
                    "\u{e9}x\u{e9}!".repeat(repetitions),
                ] {
                    assert_eq!(
                        set.count(text.as_bytes()),
                        oracle.find_iter(text.as_bytes()).count()
                    );
                    assert_eq!(
                        set.count(text.as_bytes()),
                        oracle.find_iter(text.as_bytes()).count()
                    );
                }
            }
        }
    }
}
