#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

regex!(Mixed, r"\b[a-]{3,}\b", dialect = Rust);
regex!(Interior, r"\B[a-]{2,}\B", dialect = Rust);
regex!(Subset, r"\b[ab]{3,}\b", dialect = Rust);
regex!(Punctuation, r"\b[-+]{2,}\b", dialect = Rust);
regex!(AsciiBoundary, r"(?-u:\b)[ab-]{3,}(?-u:\b)", dialect = Rust);
regex!(Captured, r"(\b[a-]{3,}\b)", dialect = Rust);
regex!(Long, r"\b[A-Za-z0-9_-]{37,}\b", dialect = Rust);
regex!(Lazy, r"\b[a-]{3,}?\b", dialect = Rust);
regex!(Possessive, r"\b[a-]{3,}+\b", dialect = Pcre);

#[test]
#[expect(
    clippy::type_complexity,
    reason = "the test matrix records optional match spans and their capture or callback data explicitly"
)]
fn mixed_classes_preserve_internal_and_unicode_boundaries() {
    let variants: [(&str, fn(&str) -> usize); 6] = [
        (Mixed.as_str(), |text| Mixed.count(text)),
        (Interior.as_str(), |text| Interior.count(text)),
        (Subset.as_str(), |text| Subset.count(text)),
        (Punctuation.as_str(), |text| Punctuation.count(text)),
        (AsciiBoundary.as_str(), |text| AsciiBoundary.count(text)),
        (Captured.as_str(), |text| Captured.count(text)),
    ];
    let mut inputs = vec![String::new()];
    let mut level = vec![String::new()];
    for _ in 0..5 {
        let mut next = Vec::new();
        for prefix in level {
            for suffix in ['a', 'b', '-', '!', 'é', '\u{301}'] {
                let mut text = prefix.clone();
                text.push(suffix);
                next.push(text);
            }
        }
        inputs.extend(next.iter().cloned());
        level = next;
    }
    inputs.extend(
        [
            "aaa---aaa",
            "aaaa----",
            "é---aaaa---é",
            "éaaaa-aaaaé",
            "中---aaa---中",
            "a--b++a",
            "é--中",
            "!aaa!aaa!",
            "a\u{200d}aaa-aaa\u{301}",
        ]
        .map(str::to_owned),
    );
    for (pattern, count) in variants {
        let reference = regex::Regex::new(pattern)
            .expect("test fixture must compile or produce the expected match");
        for text in &inputs {
            assert_eq!(
                count(text),
                reference.find_iter(text).count(),
                "{pattern}: {text:?}"
            );
        }
    }
}

#[test]
fn long_runs_preserve_minimums_alignment_and_unicode_edges() {
    let reference = regex::Regex::new(Long.as_str())
        .expect("test fixture must compile or produce the expected match");
    for len in [0, 1, 31, 32, 36, 37, 38, 63, 64, 65, 257, 4096, 65_536] {
        for unit in ["a", "-", "ab-", "0"] {
            let run = unit.repeat(len);
            for (before, after) in [("", ""), ("é", "!"), ("!", "é"), ("é", "é"), ("中-", "-中")]
            {
                let text = format!("{before}{run}{after}");
                assert_eq!(
                    Long.count(&text),
                    reference.find_iter(&text).count(),
                    "len={len}, unit={unit:?}, edges={before:?}/{after:?}"
                );
            }
        }
    }
}

#[test]
fn lazy_and_possessive_runs_keep_their_distinct_match_rules() {
    assert_eq!(Mixed.count("aaa---aaa"), 1);
    assert_eq!(Lazy.count("aaa---aaa"), 3);
    assert_eq!(Mixed.count("aaaa----"), 1);
    assert_eq!(Possessive.count("aaaa----"), 0);
    assert_eq!(
        Captured
            .captures("aaa---aaa")
            .expect("test fixture must compile or produce the expected match")
            .get(1)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "aaa---aaa"
    );
}
