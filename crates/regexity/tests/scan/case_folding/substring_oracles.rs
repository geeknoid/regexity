//! Independent ASCII-byte search contracts and Unicode generated-matcher parity.

#![allow(
    clippy::unwrap_used,
    reason = "test fixtures must compile and scoped threads must finish"
)]

use std::panic;
use std::panic::RefUnwindSafe;
use std::str;
use std::thread;

use regexity::_private::CiSubstring;
use regexity::{Regex, regex};

fn oracle(needle: &[u8], hay: &[u8], from: usize) -> Option<usize> {
    let suffix = hay.get(from..)?;
    if needle.is_empty() {
        return Some(from);
    }
    suffix
        .windows(needle.len())
        .position(|window| window.eq_ignore_ascii_case(needle))
        .map(|offset| from + offset)
}

fn all_offsets(needle: &str, hay: &[u8]) {
    let finder = CiSubstring::new(needle);
    for from in (0..=hay.len() + 1).chain([usize::MAX - 1, usize::MAX]) {
        assert_eq!(
            finder.find(hay, from),
            oracle(needle.as_bytes(), hay, from),
            "needle={needle:?}, hay={hay:?}, from={from}"
        );
    }
}

fn words(alphabet: &[u8], max_len: usize) -> Vec<Vec<u8>> {
    let mut result = vec![Vec::new()];
    let mut level = vec![Vec::new()];
    for _ in 0..max_len {
        level = level
            .iter()
            .flat_map(|prefix| {
                alphabet.iter().map(move |&byte| {
                    let mut word = prefix.clone();
                    word.push(byte);
                    word
                })
            })
            .collect();
        result.extend(level.iter().cloned());
    }
    result
}

#[test]
fn empty_needle_matches_every_in_bounds_byte_offset() {
    for hay in [b"".as_slice(), b"Ab", b"\xff\x80\0", "\u{1f980}".as_bytes()] {
        all_offsets("", hay);
    }
}

#[test]
fn exhaustive_short_ascii_words_match_independent_window_oracle() {
    let needles = words(b"aA@`[{", 3);
    let haystacks = words(b"aA@`[{", 4);
    for needle in needles {
        let needle = str::from_utf8(&needle)
            .expect("test fixture must compile or produce the expected match");
        for hay in &haystacks {
            all_offsets(needle, hay);
        }
    }
}

#[test]
fn every_single_ascii_byte_obeys_case_folding_not_bit_folding() {
    let hay: Vec<_> = (0..=u8::MAX).collect();
    for byte in 0..=127 {
        let needle = String::from_utf8(vec![byte])
            .expect("test fixture must compile or produce the expected match");
        all_offsets(&needle, &hay);
    }
}

#[test]
fn required_lengths_cover_vector_edges_early_late_dense_and_missing() {
    for length in [1, 2, 3, 32, 33, 65, 68] {
        let needle: String = "aB@cD[eF0_".chars().cycle().take(length).collect();
        let folded = needle.to_ascii_uppercase();
        for size in [0, 1, 2, 3, 15, 16, 17, 31, 32, 33, 63, 64, 65, 127, 257] {
            let miss = vec![b'!'; size];
            all_offsets(&needle, &miss);
            let mut early = folded.as_bytes().to_vec();
            early.extend_from_slice(&miss);
            all_offsets(&needle, &early);
            let mut late = miss;
            late.extend_from_slice(folded.as_bytes());
            all_offsets(&needle, &late);
            let dense = folded.repeat(size / length + 2);
            all_offsets(&needle, dense.as_bytes());
        }
    }
}

#[test]
fn repeated_probes_and_overlapping_matches_keep_the_earliest_start() {
    for needle in ["a", "aa", "aaa", "aAaAa", "-----", "@@@", "a@a@a", "ZZZZz"] {
        for hay in [
            b"aaaaaaaaa".as_slice(),
            b"------------",
            b"````@@@``@@@",
            b"A@A@A@A@A",
            b"zzzzZZZZzz",
        ] {
            all_offsets(needle, hay);
        }
    }
}

#[test]
fn punctuation_collisions_are_candidates_not_matches() {
    for (needle, collision) in [
        ("@@", "``"),
        ("[[", "{{"),
        ("\\\\", "||"),
        ("]]", "}}"),
        ("^^", "~~"),
        ("@A[", "`a{"),
    ] {
        let mut hay = collision.repeat(80).into_bytes();
        all_offsets(needle, &hay);
        hay.extend_from_slice(needle.as_bytes());
        all_offsets(needle, &hay);
    }
}

#[test]
fn utf8_and_invalid_bytes_do_not_gain_unicode_folding() {
    for needle in ["k", "s", "sk", "K@", "sK@"] {
        for hay in [
            "\u{212a}\u{17f}\u{e9}\u{1f980}".as_bytes(),
            "\u{17f}\u{212a}@ sK@ K@".as_bytes(),
            b"\xff\x80SK@\xc0\xafsk\0K@",
        ] {
            all_offsets(needle, hay);
        }
    }
    assert_eq!(CiSubstring::new("k").find("\u{212a}".as_bytes(), 0), None);
    assert_eq!(CiSubstring::new("s").find("\u{17f}".as_bytes(), 0), None);
}

#[test]
fn deterministic_generated_byte_inputs_cover_all_offsets() {
    let mut state = 0x1234_abcd_usize;
    let alphabet = b"aAzZ@`[{\0\x80\xff";
    for case in 0..384 {
        let length: usize = [1, 2, 3, 32, 33, 65, 68][case % 7];
        let needle: String = (0..length)
            .map(|index| char::from(b"aZ@[\0_9"[index.wrapping_mul(5).wrapping_add(case) % 7]))
            .collect();
        let mut hay: Vec<_> = (0..case % 193)
            .map(|_| {
                state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                alphabet[state % alphabet.len()]
            })
            .collect();
        if case % 3 != 0 {
            let at = state % (hay.len() + 1);
            hay.splice(at..at, needle.to_ascii_uppercase().bytes());
        }
        all_offsets(&needle, &hay);
    }
}

#[test]
fn one_searcher_can_be_shared_by_concurrent_readers() {
    let finder = CiSubstring::new("aB@aB");
    thread::scope(|scope| {
        let handles: Vec<_> = (0..8)
            .map(|padding| {
                let finder = &finder;
                scope.spawn(move || {
                    let hay = format!("{}AB@ab{}ab@AB", "!".repeat(padding * 33), "?".repeat(67));
                    for from in 0..=hay.len() + 1 {
                        assert_eq!(
                            finder.find(hay.as_bytes(), from),
                            oracle(b"aB@aB", hay.as_bytes(), from)
                        );
                    }
                })
            })
            .collect();
        for handle in handles {
            handle
                .join()
                .expect("test fixture must compile or produce the expected match");
        }
    });
}

fn generated_parity<R: Regex + RefUnwindSafe>(ours: &R, text: &str) {
    let reference = regex::Regex::new(ours.as_str())
        .expect("test fixture must compile or produce the expected match");
    let expected: Vec<_> = reference.find_iter(text).map(|m| m.range()).collect();
    assert_eq!(
        ours.find_iter(text).map(|m| m.range()).collect::<Vec<_>>(),
        expected,
        "pattern={}, text={text:?}",
        ours.as_str()
    );
    assert_eq!(
        ours.count(text),
        expected.len(),
        "count: pattern={}, text={text:?}",
        ours.as_str()
    );
    for from in 0..=text.len() {
        // Unlike the reference engine, Regex documents a panic for mid-scalar starts.
        if from < text.len() && !text.is_char_boundary(from) {
            {
                panic::catch_unwind(|| ours.find_at(text, from))
                    .expect_err("operation must reject the invalid input");
            };
            {
                panic::catch_unwind(|| ours.captures_at(text, from))
                    .expect_err("operation must reject the invalid input");
            };
            continue;
        }
        assert_eq!(
            ours.find_at(text, from).map(|m| m.range()),
            reference.find_at(text, from).map(|m| m.range()),
            "pattern={}, text={text:?}, from={from}",
            ours.as_str()
        );
        assert_eq!(
            ours.captures_at(text, from).map(|caps| {
                (0..caps.len())
                    .map(|index| caps.get(index).map(|m| m.range()))
                    .collect::<Vec<_>>()
            }),
            reference.captures_at(text, from).map(|caps| {
                caps.iter()
                    .map(|m| m.map(|m| m.range()))
                    .collect::<Vec<_>>()
            }),
            "pattern={}, text={text:?}, from={from}",
            ours.as_str()
        );
    }
}

fn generated_out_of_bounds<R: Regex + RefUnwindSafe>(ours: &R, text: &str) {
    let mut failures = Vec::new();
    for from in [text.len() + 1, usize::MAX - 1, usize::MAX] {
        let find = panic::catch_unwind(|| ours.find_at(text, from));
        if !matches!(find, Ok(None)) {
            failures.push(("find_at", from));
        }
        let captures = panic::catch_unwind(|| ours.captures_at(text, from));
        if !matches!(captures, Ok(None)) {
            failures.push(("captures_at", from));
        }
        let is_match = panic::catch_unwind(|| ours.is_match_at(text, from));
        if !matches!(is_match, Ok(false)) {
            failures.push(("is_match_at", from));
        }
        let read = panic::catch_unwind(|| {
            let mut locations = ours.capture_locations();
            ours.captures_read_at(&mut locations, text, from)
                .map(|m| m.range())
        });
        if !matches!(read, Ok(None)) {
            failures.push(("captures_read_at", from));
        }
    }
    assert!(
        failures.is_empty(),
        "out-of-bounds methods must return no match: pattern={}, len={}, failures={failures:?}",
        ours.as_str(),
        text.len()
    );
}

regex!(Kelvin, r"(?i)(k(a)?)", force_backend = OnePass);
regex!(LongS, r"(?i)(s(a)?)", force_backend = OnePass);
regex!(OrbitPair, r"(?i)(sk(z)?)", force_backend = OnePass);
regex!(AsciiPair, r"(?i-u)(sk(z)?)", force_backend = OnePass);
regex!(AsciiLiteral, r"(?i)(abC(z)?)", force_backend = OnePass);
regex!(
    RustAsciiPair,
    r"(?i-u)(sk(z)?)",
    dialect = Rust,
    force_backend = OnePass
);
regex!(ExactQ, r"(?i)(q)", dialect = Rust, force_backend = OnePass);
regex!(
    ExactQv,
    r"(?i)(qv)",
    dialect = Rust,
    force_backend = OnePass
);
regex!(ExactK, r"(?i)(k)", dialect = Rust, force_backend = OnePass);
regex!(ExactS, r"(?i)(s)", dialect = Rust, force_backend = OnePass);

#[test]
fn admitted_onepass_literals_preserve_ascii_and_unicode_semantics() {
    for prefix in [0, 1, 15, 16, 31, 32, 33, 65, 129] {
        let text = format!(
            "{}q Qv \u{17f} \u{212a} \u{212b} \u{17e} S K \u{1f980}qV",
            "!".repeat(prefix)
        );
        generated_parity(&ExactQ, &text);
        generated_parity(&ExactQv, &text);
        generated_parity(&ExactK, &text);
        generated_parity(&ExactS, &text);
    }
}

#[test]
fn generated_searches_return_none_for_out_of_bounds_offsets() {
    for text in ["", "q Qv \u{17f} \u{212a} \u{1f980}qV"] {
        generated_out_of_bounds(&ExactQ, text);
        generated_out_of_bounds(&ExactK, text);
        generated_out_of_bounds(&ExactS, text);
        generated_out_of_bounds(&Kelvin, text);
        generated_out_of_bounds(&LongS, text);
        generated_out_of_bounds(&OrbitPair, text);
        generated_out_of_bounds(&AsciiPair, text);
        generated_out_of_bounds(&RustAsciiPair, text);
        generated_out_of_bounds(&AsciiLiteral, text);
        generated_out_of_bounds(&ExactQv, text);
    }
}

#[test]
fn generated_single_character_scans_preserve_complete_unicode_orbits() {
    for text in [
        "",
        "\u{212a}a K ka \u{17f}a S sa",
        "\u{e9}\u{1f980}\u{212a}\u{17f}a",
        "\u{212b}\u{17e} x \u{212a}a \u{17f}a",
    ] {
        generated_parity(&Kelvin, text);
        generated_parity(&LongS, text);
    }
}

#[test]
fn generated_multi_character_scans_fallback_for_kelvin_and_long_s() {
    let texts = words(b"sSkKz!", 3);
    for text in texts {
        generated_parity(
            &OrbitPair,
            str::from_utf8(&text).expect("test fixture must compile or produce the expected match"),
        );
    }
    for prefix in [0, 15, 16, 31, 32, 33, 64, 129] {
        let text = format!(
            "{}\u{17f}\u{212a}z SKz s\u{212a} \u{17f}K \u{e9}\u{1f980}sk",
            "!".repeat(prefix)
        );
        generated_parity(&OrbitPair, &text);
    }
}

#[test]
fn unicode_disabled_count_agrees_with_ascii_only_iteration() {
    generated_parity(
        &AsciiPair,
        "\u{17f}\u{212a}z SKz s\u{212a} \u{17f}K \u{e9}\u{1f980}sk",
    );
}

#[test]
fn rust_dialect_unicode_disabled_count_agrees_with_ascii_only_iteration() {
    generated_parity(
        &RustAsciiPair,
        "\u{17f}\u{212a}z SKz s\u{212a} \u{17f}K \u{e9}\u{1f980}sk",
    );
}

#[test]
fn generated_ascii_only_literal_remains_correct_around_utf8() {
    for prefix in [0, 15, 16, 31, 32, 33, 65, 128] {
        let text = format!("{}\u{e9}aBcZ\u{1f980}ABC abcZ", "!".repeat(prefix));
        generated_parity(&AsciiLiteral, &text);
    }
}
