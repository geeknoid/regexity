//! Independent small automata exercise the documented candidate-start contract.

use regexity::_private::{
    DfaOutcome, DfaTables,
    helpers::{DFA_MATCH_FLAG, find_end, find_end_prefiltered},
};

#[derive(Clone, Copy)]
enum Context {
    Any,
    AbsoluteStart,
    WordBoundary,
    LineStart,
}

struct Fixture {
    classes: [u8; 256],
    transitions: Vec<u16>,
    eoi: [bool; 5],
    starts: [u16; 4],
}

impl Fixture {
    // A direct automaton for ab+, optionally with a leading assertion or \z.
    fn new(context: Context, end_anchor: bool) -> Self {
        let mut classes = [0; 256];
        for byte in 0..=u8::MAX {
            classes[usize::from(byte)] = if byte == b'a' {
                1
            } else if byte == b'b' {
                2
            } else if byte == b'\n' {
                3
            } else if byte.is_ascii_alphanumeric() || byte == b'_' {
                4
            } else {
                0
            };
        }
        let starts = match context {
            Context::Any => [1; 4],
            Context::AbsoluteStart => [1, 4, 4, 4],
            Context::WordBoundary => [1, 4, 1, 1],
            Context::LineStart => [1, 4, 1, 4],
        };
        let mut transitions = vec![0; 25];
        for class in 0..5 {
            let idle = match context {
                Context::Any => 1,
                Context::AbsoluteStart => 4,
                Context::WordBoundary => {
                    if matches!(class, 1 | 2 | 4) {
                        4
                    } else {
                        1
                    }
                }
                Context::LineStart => {
                    if class == 3 {
                        1
                    } else {
                        4
                    }
                }
            };
            transitions[5 + class] = if class == 1 { 2 } else { idle };
            transitions[10 + class] = if class == 2 {
                3
            } else if class == 1 && matches!(context, Context::Any) {
                2
            } else {
                idle
            };
            transitions[15 + class] = if class == 2 {
                3
            } else if end_anchor {
                if class == 1 && matches!(context, Context::Any) {
                    2
                } else {
                    idle
                }
            } else {
                DFA_MATCH_FLAG
            };
            transitions[20 + class] = idle;
        }
        Self {
            classes,
            transitions,
            eoi: [false, false, false, true, false],
            starts,
        }
    }

    fn tables(&self, quit_non_ascii: bool) -> DfaTables<'_> {
        DfaTables {
            byte_classes: &self.classes,
            class_count: 5,
            trans: &self.transitions,
            eoi_match: &self.eoi,
            starts: &self.starts,
            quit_non_ascii,
            premultiplied: false,
            row_shift: 0,
            ordinary_limit: 0,
        }
    }
}

fn next_a(bytes: &[u8], from: usize) -> Option<usize> {
    bytes[from..]
        .iter()
        .position(|&byte| byte == b'a')
        .map(|n| from + n)
}

fn compare(pattern: &str, context: Context, end_anchor: bool, inputs: &[&[u8]]) {
    let fixture = Fixture::new(context, end_anchor);
    let tables = fixture.tables(false);
    let reference = regex::bytes::Regex::new(pattern).expect("reference compiles");
    for &bytes in inputs {
        for at in 0..=bytes.len() {
            let expected = reference
                .find_at(bytes, at)
                .map_or(DfaOutcome::NoMatch, |m| DfaOutcome::Found(m.end()));
            assert_eq!(
                find_end(&tables, bytes, at, b'\n'),
                expected,
                "baseline {pattern} {bytes:?} at {at}"
            );
            assert_eq!(
                find_end_prefiltered(&tables, bytes, at, b'\n', next_a),
                expected,
                "prefiltered {pattern} {bytes:?} at {at}"
            );
        }
    }
}

#[test]
fn idle_skips_preserve_original_word_and_line_context() {
    let inputs: &[&[u8]] = &[
        b"",
        b"ab",
        b"xxab",
        b"xx abbb",
        b"_ab ab",
        b"\nabbb",
        b"x\nabbb\nab",
        b"x ab\nabbb",
        b"\0ab",
        b"aaab",
    ];
    compare(r"(?-u:\b)ab+", Context::WordBoundary, false, inputs);
    compare(r"(?m:^ab+)", Context::LineStart, false, inputs);
    compare(r"\Aab+", Context::AbsoluteStart, false, inputs);
}

#[test]
fn active_paths_keep_their_greedy_end_and_eoi_match() {
    compare(
        "ab+",
        Context::Any,
        false,
        &[
            b"abbbbb",
            b"xxabbb!",
            b"abbb ab",
            b"aaaaabbb",
            b"ab\0abbb",
            b"xx",
        ],
    );
    compare(
        r"ab+\z",
        Context::Any,
        true,
        &[b"", b"ab", b"abbb", b"xxabbb", b"abbb!", b"ab abbb"],
    );
}

#[test]
fn scanners_run_only_while_idle_and_may_return_false_positives() {
    let fixture = Fixture::new(Context::Any, false);
    let bytes = b"xxxxabbbbb!";
    let mut requests = Vec::new();
    let outcome = find_end_prefiltered(&fixture.tables(false), bytes, 0, b'\n', |original, at| {
        assert_eq!(original, bytes);
        requests.push(at);
        next_a(original, at)
    });
    assert_eq!(outcome, DfaOutcome::Found(10));
    assert_eq!(requests, [0]);
    for at in 0..=bytes.len() {
        assert_eq!(
            find_end_prefiltered(&fixture.tables(false), bytes, at, b'\n', |hay, from| {
                (from < hay.len()).then_some(from)
            }),
            find_end(&fixture.tables(false), bytes, at, b'\n')
        );
    }
}

#[test]
fn dense_candidates_hand_off_to_the_unanchored_walk() {
    for (pattern, context) in [
        ("ab+", Context::Any),
        (r"(?-u:\b)ab+", Context::WordBoundary),
        (r"(?m:^ab+)", Context::LineStart),
    ] {
        let fixture = Fixture::new(context, false);
        let tables = fixture.tables(false);
        let reference = regex::bytes::Regex::new(pattern).expect("reference compiles");
        let mut bytes = b"a ".repeat(200);
        bytes.extend_from_slice(b"\nabbb a\n");
        for at in [0, 1, 7, 399, 400, 401] {
            let mut calls = 0;
            let outcome = find_end_prefiltered(&tables, &bytes, at, b'\n', |hay, from| {
                calls += 1;
                next_a(hay, from)
            });
            let expected = reference
                .find_at(&bytes, at)
                .map_or(DfaOutcome::NoMatch, |m| DfaOutcome::Found(m.end()));
            assert_eq!(outcome, expected, "{pattern} at {at}");
            assert!(
                calls < 10,
                "{pattern} at {at} called the scanner {calls} times"
            );
        }
    }
}

#[test]
fn quit_is_not_hidden_by_skipped_non_ascii_or_a_missing_candidate() {
    let fixture = Fixture::new(Context::Any, false);
    for bytes in ["\u{e9}ab", "ab\u{e9}", "\u{e9}"].map(str::as_bytes) {
        let mut calls = 0;
        assert_eq!(
            find_end_prefiltered(&fixture.tables(true), bytes, 0, b'\n', |hay, at| {
                calls += 1;
                next_a(hay, at)
            }),
            DfaOutcome::Quit
        );
        assert_eq!(calls, 0);
        assert_eq!(
            find_end(&fixture.tables(true), bytes, 0, b'\n'),
            DfaOutcome::Quit
        );
    }
}

#[test]
fn empty_exhausted_and_past_end_searches_do_not_call_the_scanner() {
    let fixture = Fixture::new(Context::Any, false);
    for (bytes, at) in [
        (b"".as_slice(), 0),
        (b"ab".as_slice(), 2),
        (b"ab".as_slice(), 3),
        (b"ab".as_slice(), usize::MAX),
    ] {
        let mut calls = 0;
        let result = find_end_prefiltered(&fixture.tables(false), bytes, at, b'\n', |_, _| {
            calls += 1;
            None
        });
        assert_eq!(result, DfaOutcome::NoMatch);
        assert_eq!(calls, 0);
    }
}

#[test]
fn repeated_counts_preserve_restart_offsets_and_unicode_quit_fallback() {
    for (pattern, context, quit) in [
        ("ab+", Context::Any, false),
        (r"\bab+", Context::WordBoundary, true),
        (r"(?m:^ab+)", Context::LineStart, false),
    ] {
        let fixture = Fixture::new(context, false);
        let tables = fixture.tables(quit);
        let reference = regex::bytes::Regex::new(pattern).expect("count oracle compiles");
        for bytes in [
            b"".as_slice(),
            b"ab abbb\naab ab",
            b"xxabbb\nab\nabbbbb",
            b"ab\0ab ab",
            "\u{e9}ab ab\u{e9} abbb".as_bytes(),
            b"\xffab ab",
        ] {
            let mut count = 0;
            let mut from = 0;
            while from < bytes.len() {
                let end = match find_end_prefiltered(&tables, bytes, from, b'\n', next_a) {
                    DfaOutcome::Found(end) => end,
                    DfaOutcome::NoMatch => break,
                    DfaOutcome::Quit => {
                        let Some(found) = reference.find_at(bytes, from) else {
                            break;
                        };
                        found.end()
                    }
                };
                assert!(end > from);
                count += 1;
                from = end;
            }
            assert_eq!(
                count,
                reference.find_iter(bytes).count(),
                "{pattern} {bytes:?}"
            );
        }
    }
}

#[test]
fn bounded_mixed_context_inputs_agree_with_the_unmodified_reference() {
    let alphabet = [b'a', b'b', b'_', b' ', b'\n'];
    let mut inputs = vec![Vec::new()];
    for len in 1..=4 {
        for mut index in 0..alphabet.len().pow(len) {
            let mut bytes = Vec::new();
            for _ in 0..len {
                bytes.push(alphabet[index % alphabet.len()]);
                index /= alphabet.len();
            }
            inputs.push(bytes);
        }
    }
    let inputs: Vec<_> = inputs.iter().map(Vec::as_slice).collect();
    for (pattern, context, end_anchor) in [
        ("ab+", Context::Any, false),
        (r"ab+\z", Context::Any, true),
        (r"\Aab+", Context::AbsoluteStart, false),
        (r"(?-u:\b)ab+", Context::WordBoundary, false),
        (r"(?m:^ab+)", Context::LineStart, false),
    ] {
        compare(pattern, context, end_anchor, &inputs);
    }
}
