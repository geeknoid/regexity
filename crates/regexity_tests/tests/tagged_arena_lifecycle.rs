//! Independent contracts for tagged histories across closure/continuation swaps.

use regexity::helpers::{
    LOOK_END, PIKE_BYTE, PIKE_LOOK, PIKE_MATCH, PIKE_SAVE, PIKE_SPLIT, PikeTables, count_spans,
    pike_find_span_captures, pike_find_span_captures_static,
};
use regexity::{Regex, regex};

type Groups = Vec<Option<(usize, usize)>>;

#[derive(Clone, Copy)]
enum Op {
    Byte(u8, u8, u32),
    Save(u32, u32),
    Split(&'static [u32]),
    End(u32),
    Match,
}

struct Program {
    tags: Vec<u8>,
    a: Vec<u32>,
    b: Vec<u32>,
    c: Vec<u32>,
    splits: Vec<u32>,
    offsets: Vec<u32>,
    actions: Vec<u32>,
}

fn id(value: usize) -> u32 {
    u32::try_from(value).expect("small independent test program")
}

impl Program {
    fn new(ops: &[Op]) -> Self {
        let mut program = Self {
            tags: Vec::new(),
            a: Vec::new(),
            b: Vec::new(),
            c: Vec::new(),
            splits: Vec::new(),
            offsets: Vec::new(),
            actions: Vec::new(),
        };
        for &op in ops {
            let (tag, a, b, c) = match op {
                Op::Byte(lo, hi, next) => (PIKE_BYTE, u32::from(lo), u32::from(hi), next),
                Op::Save(slot, next) => (PIKE_SAVE, slot, next, 0),
                Op::Split(targets) => {
                    let offset = id(program.splits.len());
                    program.splits.extend_from_slice(targets);
                    (PIKE_SPLIT, offset, id(targets.len()), 0)
                }
                Op::End(next) => (PIKE_LOOK, u32::from(LOOK_END), next, 0),
                Op::Match => (PIKE_MATCH, 0, 0, 0),
            };
            program.tags.push(tag);
            program.a.push(a);
            program.b.push(b);
            program.c.push(c);
        }
        // Static segments expand only splits; saves remain ordered actions.
        for start in 0..ops.len() {
            program.offsets.push(id(program.actions.len()));
            let mut stack = vec![id(start)];
            let mut seen = vec![false; ops.len()];
            while let Some(state) = stack.pop() {
                let index = state as usize;
                if core::mem::replace(&mut seen[index], true) {
                    continue;
                }
                if let Op::Split(targets) = ops[index] {
                    stack.extend(targets.iter().rev().copied());
                } else {
                    program.actions.push(state);
                }
            }
        }
        program.offsets.push(id(program.actions.len()));
        program
    }

    fn tables(&self, utf8: bool) -> PikeTables<'_> {
        PikeTables {
            tags: &self.tags,
            arg_a: &self.a,
            arg_b: &self.b,
            arg_c: &self.c,
            splits: &self.splits,
            start: 0,
            terminator: b'\n',
            utf8,
        }
    }
}

fn byte(value: u8, next: u32) -> Op {
    Op::Byte(value, value, next)
}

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

fn direct_contract(ops: &[Op], pattern: &str) {
    let program = Program::new(ops);
    let reference = regex::Regex::new(pattern).expect("documented Rust subset");
    let byte_reference =
        regex::bytes::Regex::new(&format!("(?-u:{pattern})")).expect("ASCII byte pattern");
    for utf8 in [true, false] {
        let tables = program.tables(utf8);
        for text in inputs() {
            let expected_count = if utf8 {
                reference.find_iter(&text).count()
            } else {
                byte_reference.find_iter(text.as_bytes()).count()
            };
            let mut slots = vec![Some(usize::MAX); 2 * reference.captures_len()];
            for at in (0..=text.len()).chain((0..=text.len()).rev()) {
                let expected = if utf8 {
                    reference.captures_at(&text, at).map(|caps| {
                        caps.iter()
                            .flat_map(|m| [m.map(|m| m.start()), m.map(|m| m.end())])
                            .collect::<Vec<_>>()
                    })
                } else {
                    byte_reference.captures_at(text.as_bytes(), at).map(|caps| {
                        caps.iter()
                            .flat_map(|m| [m.map(|m| m.start()), m.map(|m| m.end())])
                            .collect::<Vec<_>>()
                    })
                };
                let span = expected.as_ref().map(|slots| {
                    (
                        slots[0].expect("whole match start"),
                        slots[1].expect("whole match end"),
                    )
                });
                for static_closure in [false, true] {
                    let actual = if static_closure {
                        pike_find_span_captures_static(
                            &tables,
                            &program.offsets,
                            &program.actions,
                            text.as_bytes(),
                            at,
                            &mut slots,
                        )
                    } else {
                        pike_find_span_captures(&tables, text.as_bytes(), at, &mut slots)
                    };
                    assert_eq!(
                        actual, span,
                        "{pattern} {text:?} at {at}, static={static_closure}"
                    );
                    assert_eq!(
                        slots,
                        expected.clone().unwrap_or_else(|| vec![None; slots.len()]),
                        "history {pattern} {text:?} at {at}, static={static_closure}"
                    );
                }
            }
            for static_closure in [false, true] {
                assert_eq!(
                    count_spans(text.as_bytes(), utf8, 0, |bytes, at| {
                        if static_closure {
                            pike_find_span_captures_static(
                                &tables,
                                &program.offsets,
                                &program.actions,
                                bytes,
                                at,
                                &mut slots,
                            )
                        } else {
                            pike_find_span_captures(&tables, bytes, at, &mut slots)
                        }
                    }),
                    expected_count,
                    "count {pattern} {text:?}, static={static_closure}"
                );
            }
        }
    }
}

#[test]
fn direct_duplicate_byte_state_keeps_first_history() {
    // ()a|()a, with both alternatives converging before the same byte state.
    direct_contract(
        &[
            Op::Split(&[1, 3, 1]),
            Op::Save(2, 2),
            Op::Save(3, 5),
            Op::Save(4, 4),
            Op::Save(5, 5),
            byte(b'a', 6),
            Op::Match,
        ],
        r"()a|()a",
    );
}

#[test]
fn direct_filtered_branches_do_not_leak_saves_to_survivors() {
    direct_contract(
        &[
            Op::Split(&[1, 5]),
            Op::Save(2, 2),
            byte(b'a', 3),
            Op::Save(3, 4),
            byte(b'c', 9),
            Op::Save(4, 6),
            byte(b'a', 7),
            byte(b'b', 8),
            Op::Save(5, 9),
            Op::Match,
        ],
        r"(a)c|(ab)",
    );
}

#[test]
fn direct_shared_prefix_loop_preserves_histories_over_many_swaps() {
    direct_contract(
        &[
            Op::Save(2, 1),
            byte(b'a', 2),
            Op::Split(&[3, 1, 4]),
            byte(b'b', 5),
            Op::Save(3, 6),
            Op::Split(&[1, 4]),
            byte(b'c', 7),
            Op::Match,
        ],
        r"((?:ab|a)+)c",
    );
}

#[test]
fn direct_all_states_matching_retains_priority_and_empty_groups() {
    direct_contract(
        &[
            Op::Split(&[1, 5]),
            Op::Save(2, 2),
            Op::Byte(b'a', b'c', 3),
            Op::Save(3, 4),
            Op::End(9),
            Op::Save(4, 6),
            Op::Byte(b'a', b'c', 7),
            Op::Save(5, 8),
            Op::Save(6, 10),
            Op::Match,
            Op::Save(7, 9),
        ],
        r"([a-c])\z|([a-c])()",
    );
}

#[test]
fn direct_nullable_exit_at_eof_makes_progress_in_both_modes() {
    direct_contract(
        &[
            Op::Split(&[1, 4]),
            Op::Save(2, 2),
            byte(b'a', 3),
            Op::Save(3, 4),
            Op::Match,
        ],
        r"(a)?",
    );
}

#[test]
#[should_panic(expected = "search start past the end")]
fn direct_out_of_bounds_start_is_rejected() {
    let program = Program::new(&[Op::Match]);
    let _ = pike_find_span_captures(&program.tables(false), b"", 1, &mut [None; 2]);
}

#[test]
#[should_panic(expected = "at least the two whole-match slots")]
fn direct_missing_whole_match_slots_are_rejected() {
    let program = Program::new(&[Op::Match]);
    let _ = pike_find_span_captures(&program.tables(false), b"", 0, &mut []);
}

fn parity<R: Regex>(matcher: &R, reference: &regex::Regex, text: &str) {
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
    std::thread::scope(|scope| {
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
