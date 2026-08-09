//! Independent contracts for generated native capture histories.

use std::thread;

use regexity::{Regex, regex};

type Groups = Vec<Option<(usize, usize)>>;

fn inputs() -> Vec<String> {
    let mut texts = vec![String::new()];
    let mut level = texts.clone();
    for _ in 0..5 {
        level = level
            .iter()
            .flat_map(|prefix| ['a', 'b', 'c'].map(|ch| format!("{prefix}{ch}")))
            .collect();
        texts.extend(level.iter().cloned());
    }
    for size in [7, 31, 129] {
        for unit in ["a", "ab", "ac", "abc", "x", "\u{e9}", "\u{1f980}a"] {
            let run = unit.repeat(size);
            texts.extend([run.clone(), format!("{run}c"), format!("x{run}bx{run}c")]);
        }
    }
    texts.extend(["\u{e9}abc", "a\u{1f980}b", "\nabc\n", "ab\u{e9}ac"].map(str::to_owned));
    texts
}

fn reference_groups(caps: &regex::Captures<'_>) -> Groups {
    caps.iter()
        .map(|m| m.map(|m| (m.start(), m.end())))
        .collect()
}

pub(super) fn parity<R: Regex>(matcher: &R, reference: &regex::Regex, text: &str) {
    let context = (matcher.as_str(), text.len());
    let expected: Vec<_> = reference
        .find_iter(text)
        .map(|m| (m.start(), m.end()))
        .collect();
    assert_eq!(
        matcher
            .find_iter(text)
            .map(|m| (m.start(), m.end()))
            .collect::<Vec<_>>(),
        expected,
        "{context:?}"
    );
    assert_eq!(matcher.count(text), expected.len(), "{context:?}");
    assert_eq!(
        matcher
            .captures_iter(text)
            .map(|caps| {
                (0..caps.len())
                    .map(|g| caps.get(g).map(|m| (m.start(), m.end())))
                    .collect::<Groups>()
            })
            .collect::<Vec<_>>(),
        reference
            .captures_iter(text)
            .map(|caps| reference_groups(&caps))
            .collect::<Vec<_>>(),
        "{context:?}"
    );
    let mut locations = matcher.capture_locations();
    let offsets: Vec<_> = text
        .char_indices()
        .map(|(at, _)| at)
        .chain([text.len()])
        .collect();
    for &at in offsets.iter().chain(offsets.iter().rev()) {
        let expected = reference.captures_at(text, at);
        let expected_span = reference.find_at(text, at).map(|m| (m.start(), m.end()));
        assert_eq!(
            matcher.find_at(text, at).map(|m| (m.start(), m.end())),
            expected_span,
            "{context:?} at {at}"
        );
        assert_eq!(
            matcher.captures_at(text, at).map(|caps| {
                (0..caps.len())
                    .map(|g| caps.get(g).map(|m| (m.start(), m.end())))
                    .collect::<Groups>()
            }),
            expected.as_ref().map(reference_groups),
            "{context:?} at {at}"
        );
        let read = matcher.captures_read_at(&mut locations, text, at);
        assert_eq!(
            read.map(|m| (m.start(), m.end())),
            expected_span,
            "{context:?} at {at}"
        );
        if read.is_some() {
            assert_eq!(
                (0..locations.len())
                    .map(|g| locations.get(g))
                    .collect::<Groups>(),
                reference_groups(&expected.expect("successful capture read")),
                "refilled {context:?} at {at}"
            );
        }
    }
}

macro_rules! rust_case {
    ($test:ident, $matcher:ident, $pattern:literal) => {
        regex!($matcher, $pattern, dialect = Rust, force_backend = Nfa);
        #[test]
        fn $test() {
            let reference = regex::Regex::new($pattern).expect("shared Rust syntax");
            for text in inputs() {
                parity(&$matcher, &reference, &text);
            }
        }
    };
}

rust_case!(
    duplicate_byte_history_keeps_first_capture,
    DuplicateHistory,
    r"()a|()a"
);
rust_case!(
    filtered_branches_do_not_leak_captures,
    FilteredHistory,
    r"(a)c|(ab)"
);
rust_case!(
    shared_prefix_loop_preserves_capture_history,
    SharedHistory,
    r"((?:ab|a)+)c"
);
rust_case!(
    all_states_matching_preserves_empty_groups,
    AllHistories,
    r"([a-c])\z|([a-c])()"
);
rust_case!(
    nullable_exit_at_eof_makes_progress,
    NullableHistory,
    r"(a)?"
);

rust_case!(rust_initial_empty_policy, RustInitial, r"((a?)*)");
rust_case!(
    nullable_capture_replay_with_queued_suffix,
    ReplaySuffix,
    r"((a?)*)a(b?)"
);
rust_case!(nested_nullable_greedy, NestedGreedy, r"(((a?)*)*)b");
rust_case!(nested_nullable_lazy, NestedLazy, r"(((a?)*)*?)b");
rust_case!(
    ambiguous_shared_prefix_greedy,
    SharedGreedy,
    r"((ab|a)+)(b?)c"
);
rust_case!(ambiguous_shared_prefix_lazy, SharedLazy, r"((ab|a)+?)(b?)c");
rust_case!(
    many_absent_and_empty_captures,
    Many,
    r"((a)|(b)|())((a)?)(b?)(c?)(a*)(b*)(c*)"
);
rust_case!(
    high_priority_survives_lower_match,
    Priority,
    r"((a+?)b)|(a?)"
);
rust_case!(failed_all_queued_states, NoByte, r"((ab|ac)+)(c)");
rust_case!(
    all_queued_ranges_match,
    AllBytes,
    r"(([a-c]a)|([a-c]b)|([a-c]c))+"
);
rust_case!(unicode_scalar_histories, Scalar, r"((\x{e9}|a|.)+?)(b?)c");
rust_case!(nullable_assertions, Assertions, r"((?:\b|a?)*)b");
rust_case!(
    wide_nullable_replay_uses_runtime_histories,
    WideReplay,
    r"((a?)*)((b?)*)((c?)*)a(b?)"
);
rust_case!(
    nullable_replay_after_queued_shared_prefix,
    WideQueued,
    r"((ab?|a?)*)((b?)*)((c?)*)a"
);
rust_case!(
    wide_rust_replay_with_consuming_suffix,
    RustQueued,
    r"((a?)*)a(b?)(c?)(d?)(e?)"
);
rust_case!(
    wide_static_bounded_histories,
    StaticBounded,
    r"((ab|ac|ba|bc|ca|cb){1,3})(a)(b)(c)"
);

regex!(PcreInitial, r"((a?)*)", dialect = Pcre, force_backend = Nfa);
regex!(
    PcreQueued,
    r"((a?)*)a(b?)(c?)(d?)(e?)",
    dialect = Pcre,
    force_backend = Nfa
);

#[test]
fn pcre_nullable_replay_updates_already_queued_suffix_history() {
    for size in [1, 2, 5, 17, 65, 129] {
        for prefix in ["", "xx", "\u{e9}"] {
            for suffix in ["", "b", "bc", "cde", "bcde"] {
                let text = format!("{prefix}{}{suffix}!", "a".repeat(size));
                let begin = prefix.len();
                let tail = begin + size;
                let mut expected = vec![
                    Some((begin, tail + suffix.len())),
                    Some((begin, tail - 1)),
                    Some((tail - 1, tail - 1)),
                ];
                let mut end = tail;
                for ch in ['b', 'c', 'd', 'e'] {
                    let start = end;
                    if text.as_bytes()[end] == u8::try_from(u32::from(ch)).expect("ASCII suffix") {
                        end += 1;
                    }
                    expected.push(Some((start, end)));
                }
                let captures = PcreQueued.captures(&text).expect("nonempty a run");
                let actual: Groups = (0..captures.len())
                    .map(|g| captures.get(g).map(|m| (m.start(), m.end())))
                    .collect();
                assert_eq!(actual, expected, "{text:?}");
                let iterated: Vec<_> = PcreQueued
                    .captures_iter(&text)
                    .map(|caps| {
                        (0..caps.len())
                            .map(|g| caps.get(g).map(|m| (m.start(), m.end())))
                            .collect::<Groups>()
                    })
                    .collect();
                assert_eq!(iterated, vec![expected]);
                assert_eq!(PcreQueued.count(&text), 1);
            }
        }
    }
}

#[test]
fn pcre_legacy_final_empty_capture_is_not_rust_policy() {
    for text in ["", "a", "aa", "aaa", "baa"] {
        let captures = PcreInitial.captures(text).expect("nullable expression");
        let end = if text.starts_with('a') { text.len() } else { 0 };
        let actual: Groups = (0..captures.len())
            .map(|g| captures.get(g).map(|m| (m.start(), m.end())))
            .collect();
        assert_eq!(
            actual,
            vec![Some((0, end)), Some((0, end)), Some((end, end))]
        );
        assert_eq!(PcreInitial.count(text), PcreInitial.find_iter(text).count());
    }
}

#[test]
fn capture_locations_survive_alternating_success_failure_and_empty_calls() {
    let reference = regex::Regex::new(Many.as_str()).expect("shared syntax");
    let mut locations = Many.capture_locations();
    for _ in 0..4 {
        for text in ["abc", "xxx", "", "b", "aaabcc", "\u{1f980}", "ac", ""] {
            let expected = reference.captures(text);
            let actual = Many.captures_read(&mut locations, text);
            assert_eq!(
                actual.map(|m| (m.start(), m.end())),
                expected
                    .as_ref()
                    .and_then(|caps| caps.get(0))
                    .map(|m| (m.start(), m.end()))
            );
            if actual.is_some() {
                assert_eq!(
                    (0..locations.len())
                        .map(|g| locations.get(g))
                        .collect::<Groups>(),
                    reference_groups(&expected.expect("successful read"))
                );
            }
        }
    }
}

regex!(
    ByteHistories,
    r"(?-u:(([\x80-\xff]|a)+?)(b?)|())",
    bytes,
    dialect = Rust,
    force_backend = Nfa
);

#[test]
fn invalid_utf8_byte_histories_and_zero_length_iteration_match_bytes_oracle() {
    let reference =
        regex::bytes::Regex::new(r"(?-u:(([\x80-\xff]|a)+?)(b?)|())").expect("byte oracle");
    for bytes in [
        &b""[..],
        b"aab",
        b"\xffa\x80b",
        b"\xc3\xa9a",
        b"\xf0\x9f\xa6\x80",
        b"xxx",
        b"a\x00b\xffa",
    ] {
        assert_eq!(
            ByteHistories.count(bytes),
            reference.find_iter(bytes).count()
        );
        let expected: Vec<Groups> = reference
            .captures_iter(bytes)
            .map(|caps| {
                caps.iter()
                    .map(|m| m.map(|m| (m.start(), m.end())))
                    .collect()
            })
            .collect();
        assert_eq!(
            ByteHistories
                .captures_iter(bytes)
                .map(|caps| {
                    (0..caps.len())
                        .map(|g| caps.get(g).map(|m| (m.start(), m.end())))
                        .collect::<Groups>()
                })
                .collect::<Vec<_>>(),
            expected
        );
        let mut locations = ByteHistories.capture_locations();
        for at in (0..=bytes.len()).rev() {
            let expected = reference.captures_at(bytes, at).map(|caps| {
                caps.iter()
                    .map(|m| m.map(|m| (m.start(), m.end())))
                    .collect::<Groups>()
            });
            let read = ByteHistories.captures_read_at(&mut locations, bytes, at);
            assert_eq!(
                read.map(|m| (m.start(), m.end())),
                reference.find_at(bytes, at).map(|m| (m.start(), m.end()))
            );
            if read.is_some() {
                assert_eq!(
                    Some(
                        (0..locations.len())
                            .map(|g| locations.get(g))
                            .collect::<Groups>()
                    ),
                    expected
                );
            }
        }
    }
}

#[test]
fn independent_calls_do_not_alias_histories_across_threads() {
    thread::scope(|scope| {
        for text in ["aabc", "abababc", "xxx", "\u{e9}abc", "", "aaac"] {
            scope.spawn(move || {
                let reference = regex::Regex::new(SharedGreedy.as_str()).expect("shared syntax");
                for _ in 0..16 {
                    parity(&SharedGreedy, &reference, text);
                }
            });
        }
    });
}
