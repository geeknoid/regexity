#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

const ISSUE: &str = r"(?:\s|^|\(|\[)([0-9a-zA-Z-_\.]+/[0-9a-zA-Z-_\.]+[#!][0-9]+)(?:\s|$|\)|\]|[:;,.?!]\s|[:;,.?!]$)";
const RANGE: &str = r"([0-9A-F]+)(?:\.\.([0-9A-F]+))?\s*;\s*(\w+)\s*#.*";
const PATH: &str = r"([a-z0-9]+(?:-[a-z0-9]+)?)::([a-z]+)\(";

regex!(
    Issue,
    r"(?:\s|^|\(|\[)([0-9a-zA-Z-_\.]+/[0-9a-zA-Z-_\.]+[#!][0-9]+)(?:\s|$|\)|\]|[:;,.?!]\s|[:;,.?!]$)",
    dialect = Rust
);
regex!(
    Range,
    r"([0-9A-F]+)(?:\.\.([0-9A-F]+))?\s*;\s*(\w+)\s*#.*",
    dialect = Rust
);
regex!(
    Path,
    r"([a-z0-9]+(?:-[a-z0-9]+)?)::([a-z]+)\(",
    dialect = Rust
);

fn assert_count(matcher: &impl Regex, pattern: &str, haystack: &str) {
    let reference = regex::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        matcher.count(haystack),
        reference.find_iter(haystack).count(),
        "{pattern} on {haystack:?}"
    );
}

/// Haystacks drawn from `alphabet` by a fixed generator, so every run sees
/// the same inputs.
fn haystacks(alphabet: &[&str]) -> impl Iterator<Item = String> {
    let mut seed = 0x9E37_79B9_7F4A_7C15_u64;
    (0..400).map(move |round| {
        let mut haystack = String::new();
        for _ in 0..(round % 97) {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            let index = usize::try_from(seed % alphabet.len() as u64)
                .expect("test fixture must compile or produce the expected match");
            haystack.push_str(alphabet[index]);
        }
        haystack
    })
}

#[test]
fn literal_after_prefix_counts_like_the_reference() {
    for haystack in [
        "",
        "/",
        "a/b#1",
        " a/b#1 ",
        "(a/b!22) [c/d#3]",
        "a/b/c#1 x/y#2,",
        "x a/b#1#2 y/z#3. q/r#",
        " a/ /b#1 a//b#1 .a/b#1? ",
    ] {
        assert_count(&Issue, ISSUE, haystack);
    }
    for haystack in haystacks(&[" ", "a", "Z9", "/", "#", "!", "1", "(", ")", ".", ",", "\n"]) {
        assert_count(&Issue, ISSUE, &haystack);
    }
}

#[test]
fn optional_prefix_parts_and_trailing_runs_count_like_the_reference() {
    for haystack in [
        "0041;Lu#x",
        "0041..005A ; L # Latin\n00C0;Lu #y",
        ";;;# 12;#",
        "AB..;x#",
    ] {
        assert_count(&Range, RANGE, haystack);
    }
    for haystack in haystacks(&["0", "A", "F", "G", ".", "..", ";", " ", "#", "x", "\n"]) {
        assert_count(&Range, RANGE, &haystack);
    }
}

#[test]
fn multibyte_literal_counts_like_the_reference() {
    for haystack in [
        "a::b(",
        "a-b::c( x-::d( ::e( a:::b( a::::b(",
        "std::fmt(core::mem::swap(",
    ] {
        assert_count(&Path, PATH, haystack);
    }
    // Long runs of near misses also drive the count onto its fallback loop.
    for haystack in haystacks(&["a", "9", "-", ":", "::", "(", " ", "b::c("]) {
        assert_count(&Path, PATH, &haystack);
    }
    let near_misses = "a::1".repeat(500) + "a::b(";
    assert_count(&Path, PATH, &near_misses);
}
