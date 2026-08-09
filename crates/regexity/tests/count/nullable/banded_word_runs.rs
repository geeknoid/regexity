//! A nullable word-run count across the short and long arms of a banded matcher.

use regexity::{Regex, regex};

regex!(WordRuns, r"\b[\w']*\b");

fn cycled(seed: &str, min_len: usize) -> String {
    let mut text = String::new();
    for ch in seed.chars().cycle() {
        if text.len() >= min_len {
            break;
        }
        text.push(ch);
    }
    text
}

#[test]
fn banded_nullable_count_matches_find_iter_at_every_band_edge() {
    let reference = regex::Regex::new(WordRuns.as_str())
        .expect("test fixture must compile or produce the expected match");
    let seeds = [
        "the cat's hat, isn't it? ",
        "a",
        " ",
        "a b",
        "''x'' ",
        "word\n42 '' --",
        "café naïve ß ",
        "日本 x",
    ];
    for seed in seeds {
        for len in [0, 1, 15, 16, 17, 255, 256, 257, 4_095, 4_096, 4_097, 20_000] {
            let text = cycled(seed, len);
            let expected = reference.find_iter(&text).count();
            assert_eq!(
                WordRuns.count(&text),
                expected,
                "{seed:?} at {}",
                text.len()
            );
            assert_eq!(WordRuns.find_iter(&text).count(), expected, "{seed:?}");
        }
    }
}
