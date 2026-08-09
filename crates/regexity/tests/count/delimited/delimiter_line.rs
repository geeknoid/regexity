#![allow(missing_docs, reason = "test code")]

use std::sync::OnceLock;

use regexity::{Regex, regex};

const PATTERN: &str = "([^:]+):(.*)\\n";

regex!(DelimiterLine, "([^:]+):(.*)\\n", dialect = Go);

fn assert_parity(haystack: &str) {
    static REFERENCE: OnceLock<regex::Regex> = OnceLock::new();
    let reference = REFERENCE.get_or_init(|| {
        regex::Regex::new(PATTERN).expect("test fixture must compile or produce the expected match")
    });
    assert_eq!(
        DelimiterLine.count(haystack),
        reference.find_iter(haystack).count(),
        "{haystack:?}"
    );
    assert_eq!(
        DelimiterLine
            .find_iter(haystack)
            .map(|matched| matched.as_str())
            .collect::<Vec<_>>(),
        reference
            .find_iter(haystack)
            .map(|matched| matched.as_str())
            .collect::<Vec<_>>(),
        "{haystack:?}"
    );
}

#[test]
fn delimiter_and_newline_combinations_match_reference() {
    for haystack in [
        "",
        ":",
        ":\n",
        "a:",
        "a:\n",
        "a:value\n",
        "a:value:more\n",
        "::a:b\n",
        "a::b\n",
        "a\nb:value\n",
        "\n:value\n",
        "\n\nname:value\n",
        "first:one\nsecond:two\n",
        "first:one\n:ignored\nthird:three\n",
        "name:value\r\n",
        "名:値\n",
        "😀:κόσμος\n",
        "left:\rbody\n",
        "left:body\ntrailing",
    ] {
        assert_parity(haystack);
    }
}

#[test]
fn short_alphabet_is_exhaustive() {
    const ALPHABET: [char; 5] = ['a', ':', '\n', '\r', 'é'];
    for len in 0..=7 {
        let cases = ALPHABET.len().pow(len);
        for mut bits in 0..cases {
            let mut haystack = String::new();
            for _ in 0..len {
                haystack.push(ALPHABET[bits % ALPHABET.len()]);
                bits /= ALPHABET.len();
            }
            assert_parity(&haystack);
        }
    }
}

#[test]
fn dense_prose_and_delimiters_match_reference() {
    assert_parity(&"ordinary prose without separators or line endings ".repeat(16 * 1024));
    assert_parity(&format!("{}name:value\n", ":".repeat(128 * 1024)));
    assert_parity(&format!("{}:value\n", "unicode世界".repeat(16 * 1024)));
    assert_parity(&format!("name:{}\n", "value:with:colons".repeat(16 * 1024)));
    assert_parity(&format!("{}name:value\n", "\n".repeat(128 * 1024)));
}

#[test]
fn randomized_records_match_reference() {
    let pieces = ["", "a", ":", "\n", "\r", "世界", "::", "x:y\n"];
    let mut state = 0x6a09_e667u32;
    for _ in 0..1024 {
        let mut haystack = String::new();
        for shift in [0, 4, 8, 12, 16, 20] {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            haystack.push_str(pieces[((state >> shift) as usize) % pieces.len()]);
        }
        assert_parity(&haystack);
    }
}

#[test]
fn captures_remain_on_generic_matcher() {
    let haystack = "first:one:two\r\nsecond:three\n";
    let reference = regex::Regex::new(PATTERN)
        .expect("test fixture must compile or produce the expected match");
    let ours = DelimiterLine
        .captures(haystack)
        .expect("test fixture must compile or produce the expected match");
    let theirs = reference
        .captures(haystack)
        .expect("test fixture must compile or produce the expected match");
    for group in 0..DelimiterLine.captures_len() {
        assert_eq!(
            ours.get(group).map(|matched| matched.as_str()),
            theirs.get(group).map(|matched| matched.as_str()),
            "group {group}"
        );
    }
}
