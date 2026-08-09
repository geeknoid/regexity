#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

regex!(ForwardExact, r"ab");
regex!(ForwardInexact, r"ab[xy]");
regex!(ForwardExactSet, r"ab|ba");
regex!(ForwardFoldedExactSet, r"(?i:ab|ba)", dialect = Rust);
regex!(ForwardFoldedSet, r"(?i:ab|ba)[12]", dialect = Rust);
regex!(ClassRun, r"[ab]{4}z");
regex!(ForwardPair, r"[ab][01]x");
regex!(ReverseInner, r"(a+)zq[!?]");
regex!(ReverseSuffix, r"(a+)zq");
regex!(ReverseSet, r"(a+)(?:zq|xy)");
regex!(ReverseFoldedSet, r"(a+)(?i:zq|xy)", dialect = Rust);
regex!(ReversePair, r"(x+)[AB][01]");
regex!(ReverseEnd, r"(a+)zq\z", dialect = Rust);
regex!(ReverseEndZ, r"(a+)zq$", dialect = Python);
regex!(ReverseEndZUnicode, r"(a+)zq$", dialect = Java);

fn haystacks(alphabet: &[char], max_len: usize) -> Vec<String> {
    fn extend(output: &mut Vec<String>, alphabet: &[char], value: &mut String, max_len: usize) {
        output.push(value.clone());
        if value.chars().count() == max_len {
            return;
        }
        for character in alphabet {
            value.push(*character);
            extend(output, alphabet, value, max_len);
            value.pop();
        }
    }

    let mut output = Vec::new();
    extend(&mut output, alphabet, &mut String::new(), max_len);
    output
}

fn oracle_find(
    haystack: &str,
    matcher: impl Fn(&[u8], usize) -> Option<usize>,
) -> Vec<(usize, usize)> {
    let bytes = haystack.as_bytes();
    let mut matches = Vec::new();
    let mut search = 0;
    while search <= bytes.len() {
        let Some((start, end)) =
            (search..=bytes.len()).find_map(|start| matcher(bytes, start).map(|end| (start, end)))
        else {
            break;
        };
        matches.push((start, end));
        search = if end > start { end } else { start + 1 };
    }
    matches
}

fn actual_find<R: Regex>(regex: &R, haystack: &str) -> Vec<(usize, usize)> {
    regex
        .find_iter(haystack)
        .map(|matched| (matched.start(), matched.end()))
        .collect()
}

fn literal_set(
    bytes: &[u8],
    start: usize,
    literals: &[&[u8]],
    folded: bool,
    tail: impl Fn(u8) -> bool,
) -> Option<usize> {
    literals.iter().find_map(|literal| {
        let literal_end = start.checked_add(literal.len())?;
        let end = literal_end.checked_add(1)?;
        let actual = bytes.get(start..literal_end)?;
        let equal = if folded {
            actual.eq_ignore_ascii_case(literal)
        } else {
            actual == *literal
        };
        (equal && bytes.get(literal_end).copied().is_some_and(&tail)).then_some(end)
    })
}

fn greedy_run_tail(
    bytes: &[u8],
    start: usize,
    run: impl Fn(u8) -> bool,
    tails: &[&[u8]],
    folded: bool,
    end_suffixes: &[&[u8]],
) -> Option<usize> {
    let mut tail_at = start;
    while bytes.get(tail_at).copied().is_some_and(&run) {
        tail_at += 1;
    }
    if tail_at == start {
        return None;
    }
    tails.iter().find_map(|tail| {
        let tail_end = tail_at.checked_add(tail.len())?;
        let actual = bytes.get(tail_at..tail_end)?;
        let equal = if folded {
            actual.eq_ignore_ascii_case(tail)
        } else {
            actual == *tail
        };
        (equal
            && (end_suffixes.is_empty()
                || end_suffixes
                    .iter()
                    .any(|suffix| bytes.get(tail_end..) == Some(*suffix))))
        .then_some(tail_end)
    })
}

#[test]
fn emitted_forward_candidate_streams_match_independent_oracles() {
    for haystack in haystacks(&['a', 'A', 'b', 'B', 'x', 'y', '1', '2', 'z'], 5) {
        assert_eq!(
            actual_find(&ForwardExact, &haystack),
            oracle_find(&haystack, |bytes, at| {
                (bytes.get(at..at + 2) == Some(b"ab")).then_some(at + 2)
            })
        );
        assert_eq!(
            actual_find(&ForwardInexact, &haystack),
            oracle_find(&haystack, |bytes, at| {
                literal_set(bytes, at, &[b"ab"], false, |byte| {
                    matches!(byte, b'x' | b'y')
                })
            })
        );
        assert_eq!(
            actual_find(&ForwardExactSet, &haystack),
            oracle_find(&haystack, |bytes, at| {
                [b"ab".as_slice(), b"ba".as_slice()]
                    .iter()
                    .find_map(|literal| (bytes.get(at..at + 2) == Some(*literal)).then_some(at + 2))
            })
        );
        assert_eq!(
            actual_find(&ForwardFoldedExactSet, &haystack),
            oracle_find(&haystack, |bytes, at| {
                [b"ab".as_slice(), b"ba".as_slice()]
                    .iter()
                    .find_map(|literal| {
                        bytes
                            .get(at..at + 2)
                            .is_some_and(|actual| actual.eq_ignore_ascii_case(literal))
                            .then_some(at + 2)
                    })
            })
        );
        assert_eq!(
            actual_find(&ForwardFoldedSet, &haystack),
            oracle_find(&haystack, |bytes, at| {
                literal_set(bytes, at, &[b"ab", b"ba"], true, |byte| {
                    matches!(byte, b'1' | b'2')
                })
            })
        );
        assert_eq!(
            actual_find(&ClassRun, &haystack),
            oracle_find(&haystack, |bytes, at| {
                let end = at.checked_add(5)?;
                (bytes
                    .get(at..at + 4)
                    .is_some_and(|run| run.iter().all(|byte| matches!(byte, b'a' | b'b')))
                    && bytes.get(at + 4) == Some(&b'z'))
                .then_some(end)
            })
        );
        assert_eq!(
            actual_find(&ForwardPair, &haystack),
            oracle_find(&haystack, |bytes, at| {
                let end = at.checked_add(3)?;
                (bytes
                    .get(at)
                    .is_some_and(|byte| matches!(byte, b'a' | b'b'))
                    && bytes
                        .get(at + 1)
                        .is_some_and(|byte| matches!(byte, b'0' | b'1'))
                    && bytes.get(at + 2) == Some(&b'x'))
                .then_some(end)
            })
        );
    }
}

#[test]
fn emitted_reverse_candidate_streams_preserve_leftmost_nonoverlap() {
    for haystack in haystacks(
        &[
            'a', 'A', 'x', 'X', 'y', 'Y', 'z', 'Z', 'q', 'Q', '!', '?', '0', '1',
        ],
        4,
    ) {
        assert_eq!(
            actual_find(&ReverseInner, &haystack),
            oracle_find(&haystack, |bytes, at| {
                let end = greedy_run_tail(bytes, at, |byte| byte == b'a', &[b"zq"], false, &[])?;
                bytes
                    .get(end)
                    .is_some_and(|byte| matches!(byte, b'!' | b'?'))
                    .then_some(end + 1)
            })
        );
        assert_eq!(
            actual_find(&ReverseSuffix, &haystack),
            oracle_find(&haystack, |bytes, at| {
                greedy_run_tail(bytes, at, |byte| byte == b'a', &[b"zq"], false, &[])
            })
        );
        assert_eq!(
            actual_find(&ReverseSet, &haystack),
            oracle_find(&haystack, |bytes, at| {
                greedy_run_tail(bytes, at, |byte| byte == b'a', &[b"zq", b"xy"], false, &[])
            })
        );
        assert_eq!(
            actual_find(&ReverseFoldedSet, &haystack),
            oracle_find(&haystack, |bytes, at| {
                greedy_run_tail(bytes, at, |byte| byte == b'a', &[b"zq", b"xy"], true, &[])
            })
        );
        assert_eq!(
            actual_find(&ReversePair, &haystack),
            oracle_find(&haystack, |bytes, at| {
                greedy_run_tail(
                    bytes,
                    at,
                    |byte| byte == b'x',
                    &[b"A0", b"A1", b"B0", b"B1"],
                    false,
                    &[],
                )
            })
        );
    }

    assert_eq!(
        actual_find(&ReverseSuffix, "aazq"),
        vec![(0, 4)],
        "interior run starts must not displace the leftmost greedy match"
    );
    assert_eq!(
        actual_find(&ReversePair, "xxA0"),
        vec![(0, 4)],
        "the trailing-pair stream follows the same maximal-run boundary contract"
    );
}

#[test]
fn emitted_reverse_anchored_streams_cover_end_and_end_z() {
    for haystack in ["", "azq", "aazq", "baazq", "aazq\n", "aazq\r\n", "aazq!"] {
        assert_eq!(
            actual_find(&ReverseEnd, haystack),
            oracle_find(haystack, |bytes, at| {
                greedy_run_tail(bytes, at, |byte| byte == b'a', &[b"zq"], false, &[b""])
            })
        );
        assert_eq!(
            actual_find(&ReverseEndZ, haystack),
            oracle_find(haystack, |bytes, at| {
                greedy_run_tail(
                    bytes,
                    at,
                    |byte| byte == b'a',
                    &[b"zq"],
                    false,
                    &[b"", b"\n"],
                )
            })
        );
    }

    for haystack in [
        "azq",
        "aazq\n",
        "aazq\r",
        "aazq\r\n",
        "aazq\u{85}",
        "aazq\u{2028}",
        "aazq\u{2029}",
        "baazq!",
    ] {
        assert_eq!(
            actual_find(&ReverseEndZUnicode, haystack),
            oracle_find(haystack, |bytes, at| {
                greedy_run_tail(
                    bytes,
                    at,
                    |byte| byte == b'a',
                    &[b"zq"],
                    false,
                    &[
                        b"",
                        b"\n",
                        b"\r",
                        b"\r\n",
                        "\u{85}".as_bytes(),
                        "\u{2028}".as_bytes(),
                        "\u{2029}".as_bytes(),
                    ],
                )
            })
        );
    }
}
