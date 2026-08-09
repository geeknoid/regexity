//! Independent contracts for the frozen literal and checked-load runtime changes.

use std::str;
use std::thread;

use std::panic::{AssertUnwindSafe, catch_unwind};

use regexity::_private::helpers::{
    AhoLiteralSet, CiFoldedLiteralSet, CiLiteralSet, CiSubstring, CiTeddy, LiteralSet,
    RangeScanner, SetPrefilter,
};
use regexity::{Regex, regex};
use std::iter;

const SIZES: &[usize] = &[0, 1, 15, 16, 31, 32, 33, 63, 64, 65, 127, 128, 65_537];

regex!(Prefix, r"(?i:(alpha!|alpha\?|alpha#))", dialect = Rust);
regex!(Punctuation, r"(?i:(a!x|b!y|c!z))", dialect = Rust);
regex!(Overlap, r"(?i:(ab|abc|bc|bcd))", dialect = Rust);
regex!(FoldExceptions, r"(?i:(sk!|sk\?|ss!|k!))", dialect = Rust);
regex!(Few, r"(UVWXYZ|bc|def)", dialect = Rust);
regex!(Runs, r"([qxz]{3,})", dialect = Rust);
regex!(
    UnicodeBytes,
    "(\u{e9}x|\u{e8}|x\u{e9}|\u{1f642}!)",
    bytes,
    dialect = Rust
);
regex!(RawBytes, r"(?-u:(\xE9x|\xFF|\x80z))", bytes, dialect = Rust);
regex!(
    BytePrefix,
    r"(?i:(alpha!|alpha\?|alpha#))",
    bytes,
    dialect = Rust
);

fn text_contract<R: Regex>(matcher: &R, text: &str) {
    let oracle = regex::Regex::new(matcher.as_str()).expect("valid Rust regex");
    let expected: Vec<_> = oracle.find_iter(text).map(|m| m.range()).collect();
    assert_eq!(matcher.is_match(text), !expected.is_empty());
    assert_eq!(
        matcher.find(text).map(|m| m.range()),
        expected.first().cloned()
    );
    assert_eq!(matcher.count(text), expected.len(), "{}", matcher.as_str());
    assert_eq!(
        matcher
            .find_iter(text)
            .map(|m| m.range())
            .collect::<Vec<_>>(),
        expected
    );
    let expected_groups: Vec<Vec<_>> = oracle
        .captures_iter(text)
        .map(|c| c.iter().map(|m| m.map(|m| m.range())).collect())
        .collect();
    assert_eq!(
        matcher
            .captures_iter(text)
            .map(|c| (0..c.len())
                .map(|i| c.get(i).map(|m| m.range()))
                .collect::<Vec<_>>())
            .collect::<Vec<_>>(),
        expected_groups
    );
    let mut offsets = vec![0, text.len(), text.len() + 1, usize::MAX];
    offsets.extend(text.char_indices().take(8).map(|(i, _)| i));
    for start in offsets {
        let expected = if start <= text.len() {
            oracle.find_at(text, start).map(|m| m.range())
        } else {
            None
        };
        assert_eq!(matcher.find_at(text, start).map(|m| m.range()), expected);
        assert_eq!(matcher.is_match_at(text, start), expected.is_some());
        let groups = matcher.captures_at(text, start).map(|c| {
            (0..c.len())
                .map(|i| c.get(i).map(|m| m.range()))
                .collect::<Vec<_>>()
        });
        let reference = if start <= text.len() {
            oracle
                .captures_at(text, start)
                .map(|c| c.iter().map(|m| m.map(|m| m.range())).collect::<Vec<_>>())
        } else {
            None
        };
        assert_eq!(groups, reference);
        let mut locations = matcher.capture_locations();
        assert_eq!(
            matcher
                .captures_read_at(&mut locations, text, start)
                .map(|m| m.range()),
            expected
        );
        if let Some(groups) = reference {
            assert_eq!(
                (0..locations.len())
                    .map(|i| locations.get(i).map(|(a, b)| a..b))
                    .collect::<Vec<_>>(),
                groups
            );
        }
    }
}

fn byte_contract<R: Regex<[u8]>>(matcher: &R, bytes: &[u8]) {
    let oracle = regex::bytes::Regex::new(matcher.as_str()).expect("valid Rust byte regex");
    let expected: Vec<_> = oracle.find_iter(bytes).map(|m| m.range()).collect();
    assert_eq!(matcher.is_match(bytes), !expected.is_empty());
    assert_eq!(
        matcher.find(bytes).map(|m| m.range()),
        expected.first().cloned()
    );
    assert_eq!(matcher.count(bytes), expected.len(), "{}", matcher.as_str());
    assert_eq!(
        matcher
            .find_iter(bytes)
            .map(|m| m.range())
            .collect::<Vec<_>>(),
        expected
    );
    assert_eq!(
        matcher
            .captures_iter(bytes)
            .map(|c| (0..c.len())
                .map(|i| c.get(i).map(|m| m.range()))
                .collect::<Vec<_>>())
            .collect::<Vec<_>>(),
        oracle
            .captures_iter(bytes)
            .map(|c| c.iter().map(|m| m.map(|m| m.range())).collect::<Vec<_>>())
            .collect::<Vec<_>>()
    );
    for start in [0, 1, bytes.len(), bytes.len() + 1, usize::MAX] {
        let reference = if start <= bytes.len() {
            oracle.captures_at(bytes, start)
        } else {
            None
        };
        let expected = reference.as_ref().and_then(|c| c.get(0)).map(|m| m.range());
        assert_eq!(matcher.find_at(bytes, start).map(|m| m.range()), expected);
        assert_eq!(matcher.is_match_at(bytes, start), expected.is_some());
        assert_eq!(
            matcher.captures_at(bytes, start).map(|c| {
                (0..c.len())
                    .map(|i| c.get(i).map(|m| m.range()))
                    .collect::<Vec<_>>()
            }),
            reference
                .as_ref()
                .map(|c| { c.iter().map(|m| m.map(|m| m.range())).collect::<Vec<_>>() })
        );
        let mut locations = matcher.capture_locations();
        assert_eq!(
            matcher
                .captures_read_at(&mut locations, bytes, start)
                .map(|m| m.range()),
            expected
        );
    }
}

#[test]
fn public_equal_prefix_count_and_all_spans_across_sizes_and_densities() {
    for &size in SIZES {
        for text in [
            "q".repeat(size),
            format!("{}ALPHA!", "q".repeat(size)),
            format!("{}alpha?ALPHA#alpha!{}", "q".repeat(size), "q".repeat(size)),
            "alpha!ALPHA?alpha#".repeat(size / 6),
        ] {
            text_contract(&Prefix, &text);
            byte_contract(&BytePrefix, text.as_bytes());
        }
    }
}

#[test]
fn public_punctuation_second_probe_rejects_dense_near_misses() {
    for &size in SIZES {
        text_contract(
            &Punctuation,
            &format!("{}A!XB!YC!Z", "a!yB!zc!x".repeat(size / 3)),
        );
        text_contract(&Punctuation, &format!("{}a!x", "!".repeat(size)));
    }
}

#[test]
fn public_priority_overlap_and_fold_exceptions_remain_semantic() {
    for text in ["", "abcdABCabcBC", "ababc", "SK!sk?ss!k!", "\u{df}!"] {
        text_contract(&Overlap, text);
        text_contract(&FoldExceptions, text);
    }
}

#[test]
fn public_long_s_and_kelvin_capture_spans_match_full_unicode_fold() {
    text_contract(&FoldExceptions, "\u{17f}\u{212a}!");
}

#[test]
fn public_kelvin_capture_spans_match_ascii_prefix_fold() {
    let text = "s\u{212a}?";
    let captures = FoldExceptions.captures(text).map(|c| {
        (0..c.len())
            .map(|i| c.get(i).map(|m| m.range()))
            .collect::<Vec<_>>()
    });
    let captures_at = FoldExceptions.captures_at(text, 0).map(|c| {
        (0..c.len())
            .map(|i| c.get(i).map(|m| m.range()))
            .collect::<Vec<_>>()
    });
    let mut locations = FoldExceptions.capture_locations();
    let read = FoldExceptions
        .captures_read_at(&mut locations, text, 0)
        .map(|m| m.range());
    let iter: Vec<_> = FoldExceptions
        .captures_iter(text)
        .map(|c| {
            (0..c.len())
                .map(|i| c.get(i).map(|m| m.range()))
                .collect::<Vec<_>>()
        })
        .collect();
    let groups = vec![Some(0..5), Some(0..5)];
    assert_eq!(
        (captures, captures_at, read, iter),
        (
            Some(groups.clone()),
            Some(groups.clone()),
            Some(0..5),
            vec![groups]
        )
    );
    text_contract(&FoldExceptions, text);
}

#[test]
fn public_long_s_capture_spans_and_later_kelvin_match_keep_order() {
    text_contract(&FoldExceptions, "\u{17f}s!\u{212a}!");
}

#[test]
fn public_unicode_byte_ast_is_utf8_once_not_latin1_reencoded_twice() {
    for &size in SIZES {
        let mut bytes = vec![0xff; size];
        bytes.extend_from_slice("\u{e9}x\u{e8}x\u{e9}\u{1f642}!".as_bytes());
        bytes.extend_from_slice(b"\xc3\x83\xc2\xa9x\x80");
        byte_contract(&UnicodeBytes, &bytes);
        byte_contract(&UnicodeBytes, &[]);
    }
}

#[test]
fn public_raw_latin1_byte_patterns_accept_invalid_utf8_and_mid_scalar_offsets() {
    for &size in SIZES {
        let mut bytes = vec![b'q'; size];
        bytes.extend_from_slice(b"\xe9x\xff\x80z\xc3\xa9x");
        byte_contract(&RawBytes, &bytes);
        byte_contract(&RawBytes, "\u{e9}x".as_bytes());
    }
}

#[test]
fn public_text_mid_utf8_offsets_panic_in_all_four_search_entries() {
    let text = "\u{1f642}alpha!";
    for start in 1..4 {
        {
            catch_unwind(|| Prefix.find_at(text, start))
                .expect_err("operation must reject the invalid input");
        };
        {
            catch_unwind(|| Prefix.is_match_at(text, start))
                .expect_err("operation must reject the invalid input");
        };
        {
            catch_unwind(|| Prefix.captures_at(text, start))
                .expect_err("operation must reject the invalid input");
        };
        let mut locations = Prefix.capture_locations();
        {
            catch_unwind(AssertUnwindSafe(|| {
                Prefix.captures_read_at(&mut locations, text, start)
            }))
            .expect_err("operation must reject the invalid input");
        };
    }
}

#[test]
fn public_zero_mask_then_class_run_across_vector_and_unicode_boundaries() {
    for &size in SIZES {
        for run in [2, 3, 15, 16, 31, 32, 33, 65] {
            text_contract(
                &Runs,
                &format!("{}{}\u{e9}qqq", "a".repeat(size), "q".repeat(run)),
            );
        }
    }
}

fn naive_literal(
    patterns: &[&[u8]],
    bytes: &[u8],
    from: usize,
    folded: bool,
) -> Option<(usize, usize, usize)> {
    for start in from..bytes.len() {
        for (id, pattern) in patterns.iter().enumerate() {
            if let Some(window) = bytes.get(start..start + pattern.len())
                && if folded {
                    window.eq_ignore_ascii_case(pattern)
                } else {
                    window == *pattern
                }
            {
                return Some((start, start + pattern.len(), id));
            }
        }
    }
    None
}

fn naive_count(patterns: &[&[u8]], bytes: &[u8], folded: bool) -> usize {
    let mut from = 0;
    let mut count = 0;
    while let Some((_, end, _)) = naive_literal(patterns, bytes, from, folded) {
        count += 1;
        from = end;
    }
    count
}

#[test]
fn raw_aho_byte_constructor_preserves_every_high_byte_and_priority() {
    for byte in 128..=255_u8 {
        let long = [byte, b'x'];
        let short = [byte];
        for patterns in [
            [long.as_slice(), short.as_slice()],
            [short.as_slice(), long.as_slice()],
        ] {
            let matcher = AhoLiteralSet::new_bytes(&patterns, false);
            let bytes = [0, byte, b'x', byte, byte, b'x', 0x80];
            assert_eq!(matcher.count(&bytes), naive_count(&patterns, &bytes, false));
            for start in 0..=bytes.len() {
                assert_eq!(
                    matcher.find_pattern(&bytes, start),
                    naive_literal(&patterns, &bytes, start, false)
                );
            }
        }
    }
}

#[test]
fn low_level_ci_prefix_bitmap_reuse_preserves_suffixes_and_priority() {
    for patterns in [
        &["alpha!", "ALPHA?", "Alpha#"][..],
        &["ab", "abc", "AB"][..],
        &["abc", "ab", "bc"][..],
    ] {
        let matcher = CiLiteralSet::new(patterns);
        let raw: Vec<_> = patterns.iter().map(|p| p.as_bytes()).collect();
        for &size in SIZES {
            for bytes in [
                vec![b'a'; size],
                format!("{}alpha!ALPHA?alpha#abABC", "q".repeat(size)).into_bytes(),
                b"alpha\x80alpha!ababc".to_vec(),
            ] {
                assert_eq!(matcher.count(&bytes), naive_count(&raw, &bytes, true));
                for start in [0, size.min(bytes.len()), bytes.len()] {
                    assert_eq!(
                        matcher.find_pattern(&bytes, start),
                        naive_literal(&raw, &bytes, start, true)
                    );
                }
            }
        }
    }
}

#[test]
fn ci_teddy_maximum_offset_and_overfolded_punctuation_never_match() {
    let patterns = ["A@X", "a`y", "AB[", "ab{", "abcde", "abc"];
    let raw: Vec<_> = patterns.iter().map(|p| p.as_bytes()).collect();
    let matcher = CiTeddy::new(&patterns).expect("six eligible fingerprints");
    for &size in SIZES {
        let bytes = format!("{}a`xA@yAB{{AB[abcdeABC", "q".repeat(size)).into_bytes();
        assert_eq!(matcher.count(&bytes), naive_count(&raw, &bytes, true));
        for start in [0, size, bytes.len(), bytes.len() + 1, usize::MAX] {
            assert_eq!(
                matcher.find_pattern(&bytes, start),
                naive_literal(&raw, &bytes, start, true)
            );
        }
    }
}

#[test]
fn punctuation_substring_second_probe_and_complete_window_match_byte_oracle() {
    for needle in ["a!x", "AB[", "A@X", "alpha!", "!a!", "--b--"] {
        let matcher = CiSubstring::new(needle);
        for &size in SIZES {
            for text in [
                "!".repeat(size),
                format!("{}a!yAB{{a`x--a--", "!".repeat(size)),
                format!("{}{}", "!".repeat(size), needle.to_ascii_uppercase()),
                format!("{}{}", "!".repeat(size), &needle[..needle.len() - 1]),
            ] {
                let bytes = text.as_bytes();
                for from in [0, size.min(bytes.len()), bytes.len()] {
                    assert_eq!(
                        matcher.find(bytes, from),
                        naive_literal(&[needle.as_bytes()], bytes, from, true).map(|m| m.0)
                    );
                }
            }
        }
    }
}

#[test]
fn cached_few_literal_streams_reset_after_density_and_input_changes() {
    let patterns = ["UVWXYZ", "bc", "def"];
    let raw: Vec<_> = patterns.iter().map(|p| p.as_bytes()).collect();
    let matcher = LiteralSet::new(&patterns, false);
    for &size in SIZES.iter().rev() {
        for bytes in [
            "bc".repeat(size).into_bytes(),
            vec![b'q'; size],
            format!("{}defbcUVWXYZ", "q".repeat(size)).into_bytes(),
            Vec::new(),
        ] {
            assert_eq!(matcher.count(&bytes), naive_count(&raw, &bytes, false));
            text_contract(&Few, str::from_utf8(&bytes).expect("ASCII case"));
        }
    }
}

#[test]
fn folded_teddy_modes_reset_after_unicode_and_density_changes() {
    let patterns = ["alpha!", "alpha?", "alpha#", "bravo!", "charlie!", "delta!"];
    let oracle = regex::Regex::new(r"(?i:alpha!|alpha\?|alpha#|bravo!|charlie!|delta!)")
        .expect("valid folded alternation");
    for prefer_teddy in [false, true] {
        let matcher = CiFoldedLiteralSet::new(&patterns, prefer_teddy);
        for &size in SIZES {
            for text in [
                "q".repeat(size),
                format!("{}ALPHA!bravo!alpha?DELTA!", "q".repeat(size)),
                "alpha!BRAVO!charlie!".repeat(size / 6),
                "\u{17f}\u{212a}!\u{e9}ALPHA#".to_owned(),
                String::new(),
            ] {
                assert_eq!(
                    matcher.count(text.as_bytes()),
                    oracle.find_iter(&text).count()
                );
                for start in [0, text.len()] {
                    assert_eq!(
                        matcher.find(text.as_bytes(), start),
                        oracle.find_at(&text, start).map(|m| (m.start(), m.end()))
                    );
                }
            }
        }
    }
}

fn member(ranges: &[(u8, u8)], high: bool, byte: u8) -> bool {
    (high && byte >= 128) || ranges.iter().any(|&(lo, hi)| lo <= byte && byte <= hi)
}

#[test]
fn checked_range_loads_and_tail_masks_agree_with_scalar_membership() {
    for (ranges, high) in [
        (&[(b'q', b'q')][..], false),
        (&[(b'q', b'q'), (b'x', b'z')][..], false),
        (&[(0x80, 0x90), (0xf0, 0xff)][..], false),
        (&[][..], true),
        (&[][..], false),
    ] {
        let scanner = RangeScanner::new(ranges, high);
        for &size in SIZES {
            let mut bytes = vec![b'a'; size];
            bytes.extend_from_slice(b"q\xffxyz\x80");
            for start in [0, size.saturating_sub(1), size, bytes.len()] {
                assert_eq!(
                    scanner.find(&bytes, start),
                    (start..bytes.len()).find(|&i| member(ranges, high, bytes[i]))
                );
                assert_eq!(
                    scanner.find_complement(&bytes, start),
                    (start..bytes.len()).find(|&i| !member(ranges, high, bytes[i]))
                );
            }
        }
    }
}

fn run_oracle(bytes: &[u8], from: usize, min: usize) -> Option<usize> {
    if min == 0 {
        return (from <= bytes.len()).then_some(from);
    }
    (from..bytes.len()).find(|&start| {
        bytes
            .get(start..start.saturating_add(min))
            .is_some_and(|run| run.iter().all(|&b| b == b'q'))
    })
}

#[test]
fn zero_vector_resets_run_carry_before_late_match_and_partial_tail() {
    let scanner = RangeScanner::new(&[(b'q', b'q')], false);
    for &size in SIZES {
        for min in [0_usize, 1, 2, 15, 16, 31, 32, 33, 64] {
            let mut bytes = vec![b'q'; min.saturating_sub(1)];
            bytes.extend(iter::repeat_n(b'a', size));
            bytes.extend(iter::repeat_n(b'q', min));
            bytes.push(b'a');
            for start in [0, min.saturating_sub(1), bytes.len()] {
                assert_eq!(
                    scanner.find_run(&bytes, start, min),
                    run_oracle(&bytes, start, min)
                );
            }
        }
    }
}

#[test]
fn shared_presence_seed_marks_overlapping_needles_and_nonidentity_owners() {
    let needles = ["abc", "bc", "abcd", "xy", "abc", "z", "\u{e9}"];
    let owners = [3, 0, 2, 1, 4, 1, 3];
    for folded in [false, true] {
        let matcher = SetPrefilter::new(&needles, &owners, 6, folded);
        for &size in SIZES {
            for bytes in [
                vec![b'q'; size],
                format!("{}abcdxy\u{e9}", "q".repeat(size)).into_bytes(),
                format!("{}ABCDz", "q".repeat(size)).into_bytes(),
                Vec::new(),
            ] {
                let mut expected = [false; 6];
                for (needle, &owner) in needles.iter().zip(&owners) {
                    expected[owner] |= bytes.windows(needle.len()).any(|window| {
                        if folded {
                            window.eq_ignore_ascii_case(needle.as_bytes())
                        } else {
                            window == needle.as_bytes()
                        }
                    });
                }
                let presence = matcher.presence(&bytes);
                assert_eq!(matcher.any_present(&bytes), expected.iter().any(|&b| b));
                for (index, &present) in expected.iter().enumerate() {
                    assert_eq!(presence.get(index), present);
                    assert_eq!(matcher.presence_word(&bytes) & (1 << index) != 0, present);
                }
            }
        }
    }
}

#[test]
fn shared_cached_matchers_are_query_local_under_concurrent_mixed_inputs() {
    let exact = LiteralSet::new(&["UVWXYZ", "bc", "def"], false);
    let folded = CiFoldedLiteralSet::new(&["alpha!", "alpha?", "bravo!"], true);
    thread::scope(|scope| {
        for worker in 0..4 {
            let exact = &exact;
            let folded = &folded;
            scope.spawn(move || {
                for size in [worker, 31, 32, 33, 128, 65_537] {
                    let text = format!("{}bcdefbcALPHA!alpha?BRAVO!", "q".repeat(size));
                    assert_eq!(exact.count(text.as_bytes()), 3);
                    assert_eq!(folded.count(text.as_bytes()), 3);
                    assert_eq!(exact.count(b""), 0);
                    assert_eq!(folded.count(b""), 0);
                }
            });
        }
    });
}
