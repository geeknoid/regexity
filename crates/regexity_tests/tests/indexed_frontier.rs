//! Direct indexed-Pike frontier regressions, independent of compiler routing.

use regexity::helpers::{
    LOOK_END, PIKE_BYTE, PIKE_BYTE_SPLIT, PIKE_LOOK, PIKE_MATCH, PIKE_SPLIT, PikeTables,
    count_spans, pike_count_spans_indexed, pike_find_span, pike_find_span_indexed,
};

#[derive(Clone, Copy)]
enum Op {
    Byte(u8, u8, u32),
    Split(&'static [u32]),
    Look(u8, u32),
    Match,
}

#[derive(Clone)]
struct Program {
    tags: Vec<u8>,
    a: Vec<u32>,
    b: Vec<u32>,
    c: Vec<u32>,
    splits: Vec<u32>,
    utf8: bool,
}

fn id(value: usize) -> u32 {
    u32::try_from(value).expect("small hand-built test program")
}

impl Program {
    fn new(ops: &[Op], utf8: bool) -> Self {
        let mut program = Self {
            tags: Vec::new(),
            a: Vec::new(),
            b: Vec::new(),
            c: Vec::new(),
            splits: Vec::new(),
            utf8,
        };
        for op in ops {
            let (tag, a, b, c) = match *op {
                Op::Byte(lo, hi, next) => (PIKE_BYTE, u32::from(lo), u32::from(hi), next),
                Op::Split(targets) => {
                    let offset = id(program.splits.len());
                    program.splits.extend_from_slice(targets);
                    (PIKE_SPLIT, offset, id(targets.len()), 0)
                }
                Op::Look(look, next) => (PIKE_LOOK, u32::from(look), next, 0),
                Op::Match => (PIKE_MATCH, 0, 0, 0),
            };
            program.tags.push(tag);
            program.a.push(a);
            program.b.push(b);
            program.c.push(c);
        }
        program
    }

    fn indexed(&self) -> Self {
        let mut indexed = self.clone();
        for state in 0..self.tags.len() {
            if self.tags[state] != PIKE_SPLIT {
                continue;
            }
            let begin = self.a[state] as usize;
            let targets = &self.splits[begin..begin + self.b[state] as usize];
            if !targets
                .iter()
                .all(|&target| self.tags[target as usize] == PIKE_BYTE)
            {
                continue;
            }
            let offset = indexed.splits.len();
            indexed.splits.resize(offset + 257, 0);
            for byte in 0..=255u32 {
                indexed.splits[offset + byte as usize] = id(indexed.splits.len());
                for &target in targets {
                    let target_state = target as usize;
                    if self.a[target_state] <= byte && byte <= self.b[target_state] {
                        indexed.splits.push(target);
                    }
                }
            }
            indexed.splits[offset + 256] = id(indexed.splits.len());
            indexed.tags[state] = PIKE_BYTE_SPLIT;
            indexed.a[state] = id(offset);
            indexed.b[state] = 0;
            indexed.c[state] = 0;
        }
        assert!(indexed.tags.contains(&PIKE_BYTE_SPLIT));
        indexed
    }

    fn tables(&self) -> PikeTables<'_> {
        PikeTables {
            tags: &self.tags,
            arg_a: &self.a,
            arg_b: &self.b,
            arg_c: &self.c,
            splits: &self.splits,
            start: 0,
            terminator: b'\n',
            utf8: self.utf8,
        }
    }
}

fn literal(byte: u8, next: u32) -> Op {
    Op::Byte(byte, byte, next)
}

fn cutoff() -> Program {
    // ac|a|b+: the a match must discard the pending fresh-start b+ seed.
    Program::new(
        &[
            Op::Split(&[1, 3, 4]),
            literal(b'a', 2),
            literal(b'c', 6),
            literal(b'a', 6),
            literal(b'b', 5),
            Op::Split(&[4, 6]),
            Op::Match,
        ],
        true,
    )
}

fn retained() -> Program {
    // ab|a+: the lower-priority match must retain the earlier ab continuation.
    Program::new(
        &[
            Op::Split(&[1, 3]),
            literal(b'a', 2),
            literal(b'b', 5),
            literal(b'a', 4),
            Op::Split(&[3, 5]),
            Op::Match,
        ],
        true,
    )
}

fn origins() -> Program {
    // a+b|ac keeps several origins alive while the leading run is consumed.
    Program::new(
        &[
            Op::Split(&[1, 5]),
            literal(b'a', 2),
            Op::Split(&[3, 4]),
            literal(b'a', 2),
            literal(b'b', 7),
            literal(b'a', 6),
            literal(b'c', 7),
            Op::Match,
        ],
        true,
    )
}

fn assert_span(program: &Program, text: &str, at: usize, expected: Option<(usize, usize)>) {
    let indexed = program.indexed();
    assert_eq!(
        pike_find_span(&program.tables(), text.as_bytes(), at),
        expected
    );
    assert_eq!(
        pike_find_span_indexed(&indexed.tables(), text.as_bytes(), at),
        expected,
        "{text:?} at {at}"
    );
}

fn assert_reference(program: &Program, pattern: &str, texts: &[&str]) {
    let indexed = program.indexed();
    let normal = program.tables();
    let tables = indexed.tables();
    let reference = regex::Regex::new(pattern).expect("valid reference pattern");
    let byte_reference = regex::bytes::Regex::new(&format!("(?-u:{pattern})"))
        .expect("valid byte reference pattern");
    for &text in texts {
        let bytes = text.as_bytes();
        for at in 0..=bytes.len() {
            let expected = if program.utf8 {
                reference.find_at(text, at).map(|m| (m.start(), m.end()))
            } else {
                byte_reference
                    .find_at(bytes, at)
                    .map(|m| (m.start(), m.end()))
            };
            assert_eq!(
                pike_find_span(&normal, bytes, at),
                expected,
                "{pattern}: {text:?} at {at}"
            );
            assert_eq!(
                pike_find_span_indexed(&tables, bytes, at),
                expected,
                "indexed {pattern}: {text:?} at {at}"
            );
        }
        let expected_count = if program.utf8 {
            reference.find_iter(text).count()
        } else {
            byte_reference.find_iter(bytes).count()
        };
        assert_eq!(
            count_spans(bytes, program.utf8, 0, |haystack, at| {
                pike_find_span(&normal, haystack, at)
            }),
            expected_count
        );
        // This public helper reuses the private SpanWorkspace across matches.
        for _ in 0..3 {
            assert_eq!(
                pike_count_spans_indexed(&tables, bytes, 0, |_, at| Some(at)),
                expected_count,
                "workspace {pattern}: {text:?}"
            );
        }
    }
}

#[test]
fn epsilon_match_cuts_off_all_later_seeds() {
    let program = cutoff();
    assert_span(&program, "abb", 0, Some((0, 1)));
    assert_span(&program, "xxabbbbb", 0, Some((2, 3)));
    assert_span(&program, "abb", 1, Some((1, 3)));
    assert_span(&program, "acbbb", 0, Some((0, 2)));
    assert_reference(
        &program,
        "ac|a|b+",
        &["", "abb", "acbbb", "xxabbbbb", "bbb!ab!ac"],
    );
}

#[test]
fn epsilon_match_retains_earlier_next_continuations() {
    let program = retained();
    assert_span(&program, "abb", 0, Some((0, 2)));
    assert_span(&program, "xxabb", 1, Some((2, 4)));
    assert_span(&program, "aaab", 0, Some((0, 3)));
    assert_span(&program, "aaab", 2, Some((2, 4)));
    assert_reference(
        &program,
        "ab|a+",
        &["", "abb", "aaab", "aaaa", "xaba!aaab!ab"],
    );
}

#[test]
fn carried_seeds_keep_their_distinct_start_origins() {
    let program = origins();
    for length in [1, 2, 3, 17, 129] {
        let text = format!("!!{}b", "a".repeat(length));
        for at in 0..=length + 1 {
            let start = at.max(2);
            assert_span(&program, &text, at, Some((start, length + 3)));
        }
        assert_reference(&program, "a+b|ac", &[&text]);
    }
    assert_reference(
        &program,
        "a+b|ac",
        &["", "aaaa", "aaac", "xaaab!ac!aab", "aaxab"],
    );
}

#[test]
fn duplicate_and_shared_targets_keep_first_origin_ownership() {
    // The ordinary root and the indexed child share byte state 2; its duplicate
    // indexed target must not replace the first origin's continuation.
    let program = Program::new(
        &[
            Op::Split(&[1, 2]),
            Op::Split(&[2, 2, 3]),
            literal(b'a', 4),
            Op::Byte(b'a', b'b', 4),
            Op::Split(&[5, 6]),
            literal(b'a', 4),
            literal(b'b', 7),
            Op::Match,
        ],
        true,
    );
    assert_span(&program, "aaaab", 0, Some((0, 5)));
    assert_span(&program, "baab", 0, Some((0, 4)));
    assert_span(&program, "xxaaaab", 3, Some((3, 7)));
    assert_reference(
        &program,
        "(?:a|a|[ab]|a)a*b",
        &["", "a", "b", "ab", "bb", "aaaab", "baab", "aaac!aaab!bb"],
    );
}

#[test]
fn visitation_stamps_are_fresh_at_each_input_position() {
    let program = origins();
    let text = format!("{}!ab!{}c!aaab", "a".repeat(513), "a".repeat(257));
    assert_span(&program, &text, 0, Some((514, 516)));
    assert_reference(&program, "a+b|ac", &[&text]);
}

#[test]
fn nullable_indexed_program_handles_eof_and_utf8_starts() {
    let program = Program::new(
        &[
            Op::Split(&[1, 4]),
            Op::Split(&[2, 3]),
            literal(b'a', 0),
            literal(b'b', 0),
            Op::Match,
        ],
        true,
    );
    assert_span(&program, "", 0, Some((0, 0)));
    assert_span(&program, "\u{e9}", 1, Some((2, 2)));
    assert_span(&program, "ab", 2, Some((2, 2)));
    assert_reference(
        &program,
        "[ab]*",
        &["", "ab", "!", "\u{e9}", "ab\u{e9}ba!", "\u{1f980}a"],
    );

    let mut byte_program = program;
    byte_program.utf8 = false;
    assert_span(&byte_program, "\u{e9}", 1, Some((1, 1)));
    assert_reference(&byte_program, "[ab]*", &["", "ab\u{e9}ba!", "\u{1f980}"]);
}

#[test]
fn eof_look_after_indexed_loop_does_not_admit_early_match() {
    let program = Program::new(
        &[
            Op::Split(&[1, 4]),
            Op::Split(&[2, 3]),
            literal(b'a', 0),
            literal(b'b', 0),
            Op::Look(LOOK_END, 5),
            Op::Match,
        ],
        true,
    );
    assert_span(&program, "ab!ab", 0, Some((3, 5)));
    assert_span(&program, "ab!", 0, Some((3, 3)));
    assert_reference(
        &program,
        "[ab]*\\z",
        &["", "ab!", "ab!ab", "\u{e9}", "\u{e9}ab"],
    );
}

#[test]
fn count_workspace_resets_after_cutoff_and_failed_continuations() {
    let cutoff_program = cutoff();
    let retained_program = retained();
    for repetitions in [1, 2, 31, 257] {
        let cutoff_text = "abb!ac!a!bbb!".repeat(repetitions);
        assert_reference(&cutoff_program, "ac|a|b+", &[&cutoff_text]);
        let retained_text = "abb!aaab!aaaa!x!".repeat(repetitions);
        assert_reference(&retained_program, "ab|a+", &[&retained_text]);
    }
}

#[test]
fn nullable_count_makes_progress_and_suppresses_adjacent_empty_match() {
    let program = Program::new(
        &[
            Op::Split(&[1, 4]),
            Op::Split(&[2, 3]),
            literal(b'a', 0),
            literal(b'b', 0),
            Op::Match,
        ],
        true,
    );
    let indexed = program.indexed();
    for (text, expected) in [
        ("", 1),
        ("ab", 1),
        ("!", 2),
        ("ab!", 2),
        ("\u{e9}", 2),
        ("ab\u{e9}ba!", 3),
    ] {
        assert_eq!(
            pike_count_spans_indexed(&indexed.tables(), text.as_bytes(), 0, |_, at| Some(at)),
            expected,
            "{text:?}"
        );
    }
}

#[test]
fn indexed_find_returns_none_for_out_of_bounds_start() {
    let program = cutoff().indexed();
    assert_eq!(pike_find_span_indexed(&program.tables(), b"abb", 4), None);
    assert_eq!(
        pike_find_span_indexed(&program.tables(), b"abb", usize::MAX),
        None
    );
}

#[test]
#[should_panic(expected = "search start past the end of the haystack")]
fn indexed_workspace_rejects_invalid_preparation() {
    let program = cutoff().indexed();
    let _ = pike_count_spans_indexed(&program.tables(), b"abb", 0, |bytes, _| {
        Some(bytes.len() + 1)
    });
}

#[test]
fn prefix_handoffs_at_nonzero_offsets_keep_the_original_count_cursor() {
    use regexity::helpers::{IndexedSpanShortcut, pike_count_spans_indexed_prefix_shortcut};

    let indexed = cutoff().indexed();
    let reference = regex::Regex::new("ac|a|b+").expect("priority reference");
    for repetitions in [1, 2, 31, 4097] {
        let text = format!("\u{e9}{}bbb", "!bbbb!ac!a!b!\u{1f980}".repeat(repetitions));
        let mut handoffs = 0;
        let count = pike_count_spans_indexed_prefix_shortcut(
            &indexed.tables(),
            text.as_bytes(),
            1,
            |bytes, from| {
                bytes[from..]
                    .iter()
                    .position(|byte| matches!(byte, b'a' | b'b'))
                    .map(|relative| from + relative)
            },
            |bytes, at| {
                if bytes[at] != b'b' {
                    return None;
                }
                let end = at + bytes[at..].iter().take_while(|&&byte| byte == b'b').count();
                handoffs += 1;
                Some(IndexedSpanShortcut::Prefix {
                    start: at,
                    at: end - 1,
                })
            },
        );
        assert_eq!(count, reference.find_iter(&text).count());
        assert_eq!(handoffs, repetitions * 2 + 1);
    }
}

#[test]
fn prefix_handoff_look_assertions_observe_original_left_context() {
    use regexity::helpers::{
        IndexedSpanShortcut, LOOK_NOT_WORD_BOUNDARY, pike_count_spans_indexed_prefix_shortcut,
    };

    let program = Program::new(
        &[
            Op::Look(LOOK_NOT_WORD_BOUNDARY, 1),
            Op::Split(&[2, 3]),
            literal(b'a', 4),
            literal(b'a', 4),
            Op::Split(&[1, 5]),
            Op::Match,
        ],
        true,
    )
    .indexed();
    let reference = regex::Regex::new(r"(?-u:\B)a+").expect("original-context assertion");
    for text in ["xaaa!xaaaa", "\u{e9}aaa!xaaa", "!aaa!", "xaaaa", ""] {
        let count = pike_count_spans_indexed_prefix_shortcut(
            &program.tables(),
            text.as_bytes(),
            1,
            |_, from| Some(from),
            |bytes, from| {
                let found = reference.find_at(text, from)?;
                assert_eq!(bytes, text.as_bytes());
                Some(IndexedSpanShortcut::Prefix {
                    start: found.start(),
                    at: found.end() - 1,
                })
            },
        );
        assert_eq!(count, reference.find_iter(text).count(), "{text:?}");
    }
}
