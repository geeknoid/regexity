#![allow(missing_docs, reason = "test code")]

use core::iter;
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
regex!(WhitespaceField, r#"\s+xattr\s*=\s*"[^"]*""#, dialect = Rust);
regex!(
    NullableField,
    r#"(?:\s+xattr\s*=\s*"[^"]*")?"#,
    dialect = Rust
);
regex!(
    FoldedWordFields,
    r#"(?i)\b(am[_-]?ber|an[_-]?chor|ber|ripple|ivory|aurora|silver|parcel|packet|quark|tulip)\b\s*[:=]\s*['"]?[^'"\s,;]+['"]?"#,
    dialect = Rust
);
regex!(
    FoldedSpacedWordFields,
    r#"(?i)\b(am[ _-]?ber|an[_-]?chor|ber|ripple|ivory|aurora|silver|parcel|packet|quark|tulip)\b\s*[:=]\s*['"]?[^'"\s,;]+['"]?"#,
    dialect = Rust
);
regex!(
    FoldedColonRecord,
    r"(?i)regular folded annex[^\r\n:]*:\s*",
    dialect = Rust
);
regex!(
    FoldedEqualsRecord,
    r"(?i)another mixed request[^\r\n=]*=\s*",
    dialect = Rust
);
regex!(FoldedGapWords, r"(?i)velvet\s*orchard", dialect = Rust);
regex!(FoldedLongSTail, r"(?i)\s+vv\s*ss", dialect = Rust);
regex!(FoldedKelvinTail, r"(?i)\s+vv\s*kk", dialect = Rust);
regex!(OptionalFoldedTail, r"(?i)\s+vv(?:\s*zz)?", dialect = Rust);

#[test]
fn captured_medium_literal_sets_preserve_order_and_unicode_folding() {
    regex!(
        Exact,
        r"(orchard/(amber|birch|cedar|dahlia|elm|fir|ginkgo|hazel|iris))|violet/garden",
        dialect = Rust
    );
    regex!(
        Overlap,
        r"(ab|aba|b|bc|cd|de|ef|fg|gh|\x{e9})",
        dialect = Rust
    );
    regex!(
        Folded,
        r"(?i)(sail|soil|snow|sink|sock|silk|sign|salt|soup|kelvin)",
        dialect = Rust
    );
    fn check(matcher: &impl Regex) {
        let reference = regex::Regex::new(matcher.as_str())
            .expect("test fixture must compile or produce the expected match");
        for padding in [0, 1, 15, 16, 63, 64, 65, 255, 256, 257] {
            for sample in [
                "",
                "orchard/amber",
                "orchard/irisviolet/gardenorchard/birch",
                "orchard/orchard/fir\0orchard/cedar",
                "orchard/miss",
                "abababcdefghef",
                "\u{e9}ab\u{1f642}bc\u{e9}",
                "SAIL Soil snowSINKsock",
                "\u{17f}ail\u{17f}oil\u{212a}ELVIN",
            ]
            .into_iter()
            .chain(iter::once(matcher.as_str()))
            {
                let haystack = format!("{}{sample}", "!".repeat(padding));
                let expected = reference.find_iter(&haystack).count();
                assert_eq!(matcher.count(&haystack), expected, "{haystack:?}");
                assert_eq!(
                    matcher.count(&haystack),
                    matcher.find_iter(&haystack).count(),
                    "{haystack:?}"
                );
            }
        }
    }
    check(&Exact);
    check(&Overlap);
    check(&Folded);
}

#[test]
fn exact_end_branch_rejection_preserves_overlaps_and_nullable_alternatives() {
    regex!(EndLiteral, r"(?:b|c)ark|lantern\z", dialect = Rust);
    regex!(EndLiterals, r"left|right|(?:xy|zq)\z", dialect = Rust);
    regex!(OverlappingEnd, r"foo|oobar\z", dialect = Rust);
    regex!(ContainedEnd, r"foobar\z|bar", dialect = Rust);
    regex!(CrossedEnd, r"ab|bc\z", dialect = Rust);
    regex!(WholeEnd, r"\A_\z|lantern\z|bark", dialect = Rust);
    regex!(FoldedEnd, r"left|right|(?i:lantern)\z", dialect = Rust);
    regex!(NullableEnd, r"left|right|(?:ab)?\z", dialect = Rust);
    regex!(LineEnd, r"left|right|lantern(?m:$)", dialect = Rust);
    regex!(UnicodeEnd, r"tulip|snow\u{2603}\z", dialect = Rust);

    fn check(matcher: &impl Regex) {
        let reference = regex::Regex::new(matcher.as_str())
            .expect("test fixture must compile or produce the expected match");
        for padding in [0, 1, 15, 16, 31, 32, 63, 64, 255, 256, 4096] {
            for body in [
                "",
                "barkcark",
                "lantern bark lantern",
                "left right xy zq",
                "foofoo",
                "foobar",
                "barfoobar",
                "abc",
                "_",
                "x_",
                "barklantern",
                "oobar",
                "left LANTERN",
                "leftab",
                "lantern\nrightlantern\n",
                "tulip snow\u{2603}",
                "tulip snow\u{2604}",
            ] {
                let text = format!("{}{body}", ".".repeat(padding));
                let expected = reference
                    .find_iter(&text)
                    .map(|found| (found.start(), found.end()))
                    .collect::<Vec<_>>();
                assert_eq!(matcher.count(&text), expected.len(), "{text:?}");
                assert_eq!(actual_find(matcher, &text), expected, "{text:?}");
            }
        }
    }

    check(&EndLiteral);
    check(&EndLiterals);
    check(&OverlappingEnd);
    check(&ContainedEnd);
    check(&CrossedEnd);
    check(&WholeEnd);
    check(&FoldedEnd);
    check(&NullableEnd);
    check(&LineEnd);
    check(&UnicodeEnd);
}

#[test]
fn surviving_scalar_literals_preserve_optional_pairs_and_utf8_boundaries() {
    regex!(ScalarSurvivors, r"mN?|N|\u{3a9}|\u{1f600}", dialect = Rust);
    regex!(
        RepeatedSurvivor,
        r"pQ?|Q|\u{2603}|\u{2604}|\u{2603}",
        dialect = Rust
    );

    fn check(matcher: &impl Regex) {
        let reference = regex::Regex::new(matcher.as_str())
            .expect("test fixture must compile or produce the expected match");
        for padding in [0, 1, 15, 16, 31, 32, 63, 64, 255, 256, 4096] {
            for body in [
                "",
                "NNNN",
                "N\u{3a9}\u{1f600}N",
                "\u{3a8}\u{1f601}NN",
                "mNmNNmNN\u{3a9}\u{1f600}",
                "Q\u{2603}\u{2604}\u{2603}",
                "pQpQQpQ",
                "mmpNQ\u{2605}\u{1f600}",
            ] {
                let text = format!("{}{body}{body}", ".".repeat(padding));
                let expected = reference
                    .find_iter(&text)
                    .map(|found| (found.start(), found.end()))
                    .collect::<Vec<_>>();
                assert_eq!(matcher.count(&text), expected.len(), "{text:?}");
                assert_eq!(actual_find(matcher, &text), expected, "{text:?}");
            }
        }
    }

    check(&ScalarSurvivors);
    check(&RepeatedSurvivor);
}

#[test]
fn independent_ascii_class_guards_preserve_folded_and_unicode_matches() {
    fn check(matcher: &impl Regex, inputs: &[String]) {
        let reference = regex::Regex::new(matcher.as_str()).expect("held-out folded pattern");
        for text in inputs {
            let expected: Vec<_> = reference
                .find_iter(text)
                .map(|found| (found.start(), found.end()))
                .collect();
            assert_eq!(matcher.count(text), expected.len(), "{text:?}");
            assert_eq!(actual_find(matcher, text), expected, "{text:?}");
        }
    }

    let mut inputs = Vec::new();
    for padding in [0, 1, 15, 31, 63, 255, 256, 4096] {
        for suffix in [
            "",
            "velvet",
            "orchard",
            "VELVETORCHARD",
            "velvet\u{2003}orchard",
            "orchard velvet\tx orchard velvetorchard",
            "velvetorchard velvet orchard VELVETORCHARD",
            " vv",
            " vvss vv\u{17f}\u{17f} vvS\u{17f}",
            " vvkk vv\u{212a}\u{212a} vvK\u{212a}",
            " vvzz vv ZZ vvzz",
        ] {
            inputs.push(format!("{}{suffix}", ".".repeat(padding)));
        }
    }
    inputs.push("orchard".repeat(2048));
    inputs.push("velvet".repeat(2048));
    check(&FoldedGapWords, &inputs);
    check(&FoldedLongSTail, &inputs);
    check(&FoldedKelvinTail, &inputs);
    check(&OptionalFoldedTail, &inputs);
}

#[test]
fn independent_byte_set_guards_preserve_folded_records_and_match_order() {
    let colon = regex::Regex::new(FoldedColonRecord.as_str()).expect("folded colon record");
    let equals = regex::Regex::new(FoldedEqualsRecord.as_str()).expect("folded equals record");
    for padding in [0, 1, 15, 31, 63, 255, 256, 4096] {
        for record in [
            "",
            "regular folded annex",
            "REGULAR FOLDED ANNEX:",
            "regular folded annex:\u{2003}next",
            ": regular folded annex",
            "regular folded annex\n: missing",
            "regular folded annex a:  regular folded annex b:\t",
            "another mixed request",
            "ANOTHER MIXED REQUE\u{17f}T=",
            "= another mixed request",
            "another mixed request\r= missing",
            "another mixed request a= another mixed request b= \u{2003}",
        ] {
            let text = format!("{}x{record}", "x".repeat(padding));
            let colon_spans: Vec<_> = colon
                .find_iter(&text)
                .map(|found| (found.start(), found.end()))
                .collect();
            let equals_spans: Vec<_> = equals
                .find_iter(&text)
                .map(|found| (found.start(), found.end()))
                .collect();
            assert_eq!(
                FoldedColonRecord.count(&text),
                colon_spans.len(),
                "{text:?}"
            );
            assert_eq!(
                FoldedEqualsRecord.count(&text),
                equals_spans.len(),
                "{text:?}"
            );
            assert_eq!(
                actual_find(&FoldedColonRecord, &text),
                colon_spans,
                "{text:?}"
            );
            assert_eq!(
                actual_find(&FoldedEqualsRecord, &text),
                equals_spans,
                "{text:?}"
            );
        }
    }
}

#[test]
fn bounded_separator_windows_preserve_folded_fields_and_match_order() {
    let reference = regex::Regex::new(FoldedWordFields.as_str()).expect("held-out fields compile");
    let assert_matches = |text: &str| {
        let expected: Vec<_> = reference
            .find_iter(text)
            .map(|found| (found.start(), found.end()))
            .collect();
        assert_eq!(FoldedWordFields.count(text), expected.len(), "{text:?}");
        assert_eq!(actual_find(&FoldedWordFields, text), expected, "{text:?}");
        let groups: Vec<_> = reference
            .captures_iter(text)
            .map(|caps| caps.get(1).map(|found| (found.start(), found.end())))
            .collect();
        let actual: Vec<_> = FoldedWordFields
            .captures_iter(text)
            .map(|caps| caps.get(1).map(|found| (found.start(), found.end())))
            .collect();
        assert_eq!(actual, groups, "{text:?}");
    };
    for padding in [0, 1, 15, 16, 31, 32, 63, 64, 127] {
        for word in [
            "AMBER",
            "am-ber",
            "AN_CHOR",
            "\u{17f}ilver",
            "pac\u{212a}et",
            "quar\u{212a}",
            "not-amber",
            "xxamber",
            "missing",
        ] {
            for gap in [
                "",
                " ",
                "\t\r\n",
                "\u{a0}\u{2003}",
                " ".repeat(1025).as_str(),
            ] {
                for tail in [
                    ": value",
                    "= 'value'",
                    ":",
                    "[ := ]",
                    ": ; ripple=next",
                    "=one; tulip=two; packet=three",
                ] {
                    let text = format!("{}[ := ] {word}{gap}{tail}", ".".repeat(padding));
                    assert_matches(&text);
                }
            }
        }
    }
    for text in [
        "\u{e9}AMBER=bad; anchor=good",
        "\u{212a}\u{17f}ilver=bad; quar\u{212a}=good",
        "tul\u{131}p=bad; ripple=good",
    ] {
        assert_matches(text);
    }
    let spaced = regex::Regex::new(FoldedSpacedWordFields.as_str()).expect("spaced fields compile");
    for text in [
        "am ber=value",
        "am ber\u{2003}=value",
        "am ber=one; ripple=two",
        "amber=bad; am ber=good",
        "am ber[ := ]",
    ] {
        let expected: Vec<_> = spaced
            .find_iter(text)
            .map(|found| (found.start(), found.end()))
            .collect();
        assert_eq!(
            FoldedSpacedWordFields.count(text),
            expected.len(),
            "{text:?}"
        );
        assert_eq!(
            actual_find(&FoldedSpacedWordFields, text),
            expected,
            "{text:?}"
        );
    }
}

#[test]
fn dfa_required_bytes_preserve_unicode_fields_and_nullable_counts() {
    let reference = regex::Regex::new(WhitespaceField.as_str())
        .expect("test fixture must compile or produce the expected match");
    let nullable = regex::Regex::new(NullableField.as_str())
        .expect("test fixture must compile or produce the expected match");
    for prefix in [
        String::new(),
        " ".into(),
        "\t".into(),
        "\u{a0}".into(),
        "\u{2003}".into(),
        " ".repeat(257),
        "\u{2003}".repeat(258),
    ] {
        for field in ["xattr", "missing"] {
            for separator in ["=", " = ", " :", ""] {
                for value in [
                    "\"value\"",
                    "\"\"",
                    "\"unterminated",
                    "'other quote'",
                    "\"\u{e9}\nvalue\"",
                ] {
                    for suffix in ["", " xattr=\"next\"", " trailing"] {
                        let text = format!("{prefix}{field}{separator}{value}{suffix}");
                        assert_eq!(
                            WhitespaceField.count(&text),
                            reference.find_iter(&text).count(),
                            "{text:?}"
                        );
                        assert_eq!(
                            NullableField.count(&text),
                            nullable.find_iter(&text).count(),
                            "{text:?}"
                        );
                    }
                }
            }
        }
    }
}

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
    let mut spans = Vec::new();
    let mut search = 0;
    while search <= bytes.len() {
        let Some((start, end)) =
            (search..=bytes.len()).find_map(|start| matcher(bytes, start).map(|end| (start, end)))
        else {
            break;
        };
        spans.push((start, end));
        search = if end > start { end } else { start + 1 };
    }
    spans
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
