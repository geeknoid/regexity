//! Public literal helpers must count the same leftmost-first matches they find.

use std::thread;

use regex::bytes::{Regex, RegexBuilder};
use regexity::_private::helpers::LiteralSet;

fn reference(patterns: &[&str]) -> Regex {
    assert!(patterns.iter().all(|pattern| !pattern.is_empty()));
    let expression = patterns
        .iter()
        .map(|pattern| regex::escape(pattern))
        .collect::<Vec<_>>()
        .join("|");
    RegexBuilder::new(&expression)
        .unicode(false)
        .build()
        .expect("escaped nonempty literals form a valid byte regex")
}

fn naive_find(patterns: &[&str], bytes: &[u8], from: usize) -> Option<(usize, usize, usize)> {
    for start in from..bytes.len() {
        for (id, pattern) in patterns.iter().enumerate() {
            if bytes[start..].starts_with(pattern.as_bytes()) {
                return Some((start, start + pattern.len(), id));
            }
        }
    }
    None
}

fn assert_counts(set: &LiteralSet, oracle: &Regex, bytes: &[u8]) {
    let expected = oracle.find_iter(bytes).count();
    let mut from = 0;
    let mut found = 0;
    while let Some((start, end, _)) = set.find_pattern(bytes, from) {
        assert!(start >= from && end > start && end <= bytes.len());
        assert_eq!(set.find(bytes, from), Some((start, end)));
        found += 1;
        from = end;
    }
    assert_eq!(found, expected, "repeated Find on {bytes:?}");
    assert_eq!(set.count(bytes), expected, "Count on {bytes:?}");
    assert_eq!(set.count(bytes), expected, "reused Count on {bytes:?}");
}

fn assert_offsets(set: &LiteralSet, patterns: &[&str], bytes: &[u8]) {
    for from in 0..=bytes.len() + 1 {
        assert_eq!(
            set.find_pattern(bytes, from),
            naive_find(patterns, bytes, from),
            "patterns={patterns:?}, bytes={bytes:?}, from={from}"
        );
    }
    assert_eq!(set.find_pattern(bytes, usize::MAX), None);
}

fn assert_small_cases(patterns: &[&str], inputs: &[&[u8]]) {
    let set = LiteralSet::new(patterns, false);
    let oracle = reference(patterns);
    for bytes in inputs {
        assert_counts(&set, &oracle, bytes);
        assert_offsets(&set, patterns, bytes);
    }
}

#[test]
fn few_literals_missing_first_stream_and_distant_future_match() {
    let patterns = ["UVWXYZ", "bc", "def"];
    let set = LiteralSet::new(&patterns, false);
    let oracle = reference(&patterns);
    for repetitions in [0, 1, 2, 31, 1_024, 4_096] {
        let dense = "bc ".repeat(repetitions);
        assert_eq!(set.count(dense.as_bytes()), repetitions);
        assert_counts(&set, &oracle, dense.as_bytes());
        let late = format!("{dense}def");
        assert_eq!(set.count(late.as_bytes()), repetitions + 1);
        assert_counts(&set, &oracle, late.as_bytes());
    }
    assert_counts(&set, &oracle, b"def bc UVWXYZ bc def");
    assert_counts(&set, &oracle, b"no matches remain");
}

#[test]
fn few_literals_refresh_overlaps_but_retain_matches_at_previous_end() {
    assert_small_cases(
        &["abc", "bc", "de"],
        &[b"", b"abcde", b"abcdebcde", b"bcabcde", b"abcabcde"],
    );
    assert_small_cases(
        &["abcd", "bc", "de", "efg"],
        &[b"abcdefg", b"bcdefg", b"abcddeefg", b"efgabcd"],
    );
}

#[test]
fn few_literals_ties_use_original_priority_not_longest_match() {
    let short_first = ["ab", "abc", "cd"];
    let long_first = ["abc", "ab", "cd"];
    let bytes = b"abcdabcd";
    assert_small_cases(&short_first, &[bytes]);
    assert_small_cases(&long_first, &[bytes]);
    assert_eq!(LiteralSet::new(&short_first, false).count(bytes), 4);
    assert_eq!(LiteralSet::new(&long_first, false).count(bytes), 2);
}

#[test]
fn few_literals_duplicate_patterns_keep_first_id_and_do_not_double_count() {
    let patterns = ["ab", "abc", "ab", "cd"];
    assert_small_cases(&patterns, &[b"", b"abcdab", b"abcabcd", b"cdab"]);
    let set = LiteralSet::new(&patterns, false);
    assert_eq!(set.find_pattern(b"abcd", 0), Some((0, 2, 0)));
    assert_eq!(set.count(b"abcd"), 2);
}

#[test]
fn few_literals_earliest_start_precedes_pattern_priority() {
    assert_small_cases(
        &["cdef", "ab", "bcdef"],
        &[b"abcdef", b"zabcdefabcdef", b"bcdefab", b"cdefab"],
    );
}

#[test]
fn few_literals_empty_haystacks_unicode_and_arbitrary_byte_boundaries() {
    assert_small_cases(
        &["\u{e9}", "\u{1f642}x", "bc"],
        &[
            b"",
            b"x",
            "\u{e9}\u{1f642}xbc\u{e9}".as_bytes(),
            "\u{1f642}\u{e9}\u{1f642}xbc".as_bytes(),
            b"\xff\xc3\xa9\x80bc\xf0\x9f\x99\x82x",
        ],
    );
}

#[test]
fn few_literals_exhaustive_small_haystacks_match_independent_oracles() {
    for patterns in [
        &["ab", "abc", "bc"][..],
        &["abc", "ab", "bc"][..],
        &["abc", "bc", "ca"][..],
        &["ab", "abc", "ab", "ca"][..],
        &["a", "aba", "bc", "ca"][..],
    ] {
        let set = LiteralSet::new(patterns, false);
        let oracle = reference(patterns);
        for length in 0..=7 {
            for mut value in 0..3_usize.pow(length) {
                let mut bytes = Vec::new();
                for _ in 0..length {
                    bytes.push(b"abc"[value % 3]);
                    value /= 3;
                }
                assert_counts(&set, &oracle, &bytes);
                assert_offsets(&set, patterns, &bytes);
            }
        }
    }
}

fn word_patterns(size: usize) -> Vec<String> {
    let mut patterns: Vec<String> = [
        "abcdefgh",
        "abcdefghijklmnop",
        "abcdefgh",
        "ijklmnop",
        "mnopqrstu",
        "don'tstop",
        "'quoted'",
        "UpperCase",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    for index in patterns.len()..size {
        let mut word = String::from("filler");
        let mut value = index;
        for _ in 0..4 {
            word.push(char::from(b"abcdefghijklmnopqrstuvwxyz"[value % 26]));
            value /= 26;
        }
        if index % 2 == 0 {
            word.push_str("tail");
        }
        patterns.push(word);
    }
    patterns
}

#[test]
fn word_set_long_unterminated_run_contains_many_nonoverlapping_matches() {
    let owned = word_patterns(1_024);
    let patterns: Vec<&str> = owned.iter().map(String::as_str).collect();
    let set = LiteralSet::new(&patterns, false);
    let oracle = reference(&patterns);
    for repetitions in [1, 2, 127, 4_096] {
        let bytes = format!("zz{}qq", "abcdefgh".repeat(repetitions));
        assert_eq!(set.count(bytes.as_bytes()), repetitions);
        assert_counts(&set, &oracle, bytes.as_bytes());
    }
}

#[test]
fn word_set_short_runs_separators_apostrophes_and_unicode_boundaries() {
    let owned = word_patterns(1_024);
    let patterns: Vec<&str> = owned.iter().map(String::as_str).collect();
    assert_small_cases(
        &patterns,
        &[
            b"",
            b"abcdefg abcdefg",
            b"'''''''",
            b"abcdefgh",
            b"abcdefgh!ijklmnop",
            b"don'tstop'quoted'UpperCase",
            b"abcdefg\0hijklmnop\xffabcdefgh",
            "\u{e9}abcdefgh\u{1f642}don'tstop\u{4e2d}ijklmnop".as_bytes(),
            b"abcdefg!h",
        ],
    );
}

#[test]
fn word_set_variable_width_ties_and_duplicates_preserve_priority() {
    let mut owned = word_patterns(1_025);
    for expected in [2, 1] {
        let patterns: Vec<&str> = owned.iter().map(String::as_str).collect();
        assert_small_cases(
            &patterns,
            &[b"abcdefghijklmnop", b"abcdefghijklmnop!abcdefghijklmnop"],
        );
        let set = LiteralSet::new(&patterns, false);
        assert_eq!(set.count(b"abcdefghijklmnop"), expected);
        assert_eq!(
            set.find_pattern(b"abcdefghijklmnop", 0),
            Some((0, if expected == 2 { 8 } else { 16 }, 0))
        );
        owned.swap(0, 1);
    }
}

#[test]
fn word_set_generated_vocabulary_and_exhausted_runs_are_reusable() {
    let owned = word_patterns(1_024);
    let patterns: Vec<&str> = owned.iter().map(String::as_str).collect();
    let set = LiteralSet::new(&patterns, false);
    let oracle = reference(&patterns);
    let vocabulary = patterns.join("\0");
    let near_misses = format!("{}!abcdefg!{}", "q".repeat(4_096), "z".repeat(4_096));
    let mixed = format!("{near_misses}!{vocabulary}!abcdefgh{}", "q".repeat(4_096));
    for bytes in [
        near_misses.as_bytes(),
        vocabulary.as_bytes(),
        mixed.as_bytes(),
        b"",
        vocabulary.as_bytes(),
    ] {
        assert_counts(&set, &oracle, bytes);
    }
}

#[test]
fn shared_literal_matchers_keep_count_state_local_to_each_call() {
    let few = LiteralSet::new(&["UVWXYZ", "bc", "def"], false);
    let owned = word_patterns(1_024);
    let patterns: Vec<&str> = owned.iter().map(String::as_str).collect();
    let words = LiteralSet::new(&patterns, false);
    let few_bytes = "bc ".repeat(128);
    let word_bytes = "abcdefgh".repeat(128);
    thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                for _ in 0..8 {
                    assert_eq!(few.count(few_bytes.as_bytes()), 128);
                    assert_eq!(words.count(word_bytes.as_bytes()), 128);
                    assert_eq!(few.count(b""), 0);
                    assert_eq!(words.count(b""), 0);
                }
            });
        }
    });
}
