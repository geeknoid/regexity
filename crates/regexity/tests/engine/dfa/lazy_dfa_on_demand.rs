#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};
use std::fmt::Write as _;

regex!(
    Literal,
    r"(?:needle|marker)[a-z]+",
    dialect = Rust,
    force_backend = LazyDfa
);
regex!(
    Unicode,
    r"(?P<word>[\w.]+)\s*=\s*(?P<value>[\w.]+)",
    dialect = Rust,
    force_backend = LazyDfa
);
regex!(
    Nullable,
    r"(a|aa)*",
    dialect = Rust,
    force_backend = LazyDfa
);
regex!(
    Priority,
    r"(a|ab)+(b?)",
    dialect = Rust,
    force_backend = LazyDfa
);
regex!(
    Lines,
    r"(?m:^(a|b)+$)",
    dialect = Rust,
    force_backend = LazyDfa
);
regex!(
    Boundary,
    r"(?-u:\b)(ab|a)+(?-u:\b)",
    dialect = Rust,
    force_backend = LazyDfa
);
regex!(
    CachePressure,
    r"([01]*1[01]{9})",
    dialect = Rust,
    force_backend = LazyDfa
);
regex!(
    Reverse,
    r"(?:a|aa)*=[a-z]+$",
    dialect = Rust,
    force_backend = Reverse
);
regex!(
    BytePriority,
    r"(?-u:(a|ab)+(b?))",
    dialect = Rust,
    force_backend = LazyDfa,
    bytes
);
regex!(
    ByteAny,
    r"(?-u:(.+?)=([a-z]+))",
    dialect = Rust,
    force_backend = LazyDfa,
    bytes
);
regex!(
    BytePressure,
    r"(?-u:([01]*1[01]{9}))",
    dialect = Rust,
    force_backend = LazyDfa,
    bytes
);

fn samples() -> Vec<String> {
    let alphabet = ["a", "b", "=", " ", "\n", "é", "🦀"];
    let mut samples = Vec::new();
    for length in 0..=3 {
        for mut ordinal in 0..alphabet.len().pow(length) {
            let mut text = String::new();
            for _ in 0..length {
                text.push_str(alphabet[ordinal % alphabet.len()]);
                ordinal /= alphabet.len();
            }
            samples.push(text);
        }
    }
    for length in [0, 7, 112, 257, 1024] {
        for suffix in [
            "needleword",
            "markerword",
            "needleword markerother",
            "café.模块 = value.𝒜",
            "x=y z=w",
            "ababa",
            "abba\n",
            "abba\naba\n",
            "aaaa=word",
            "aaaa=word\n",
            "aa\u{2028}bb",
        ] {
            samples.push(format!("{}{}", "~".repeat(length), suffix));
        }
    }
    let mut binary_windows = String::new();
    for value in 0..1024 {
        write!(binary_windows, "{value:010b}").expect("writing to a String cannot fail");
    }
    for suffix in ["", " ", "\n", "0111111111"] {
        samples.push(format!("{binary_windows}{suffix}"));
    }
    samples
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "the fixture helper accepts owned inputs to keep matcher and builder call sites uniform"
)]
fn string_screens<R: Regex>(matcher: R, samples: &[String]) -> usize {
    let reference = regex::Regex::new(matcher.as_str())
        .expect("test fixture must compile or produce the expected match");
    for text in samples {
        let expected: Vec<_> = reference
            .find_iter(text)
            .map(|m| (m.start(), m.end()))
            .collect();
        assert_eq!(
            matcher.count(text),
            expected.len(),
            "Count {} {text:?}",
            matcher.as_str()
        );
        assert_eq!(
            matcher.is_match(text),
            reference.is_match(text),
            "{} {text:?}",
            matcher.as_str()
        );
        let actual: Vec<_> = matcher
            .find_iter(text)
            .map(|m| (m.start(), m.end()))
            .collect();
        assert_eq!(actual, expected, "Find {} {text:?}", matcher.as_str());
        let expected: Vec<Vec<_>> = reference
            .captures_iter(text)
            .map(|caps| {
                (0..reference.captures_len())
                    .map(|group| caps.get(group).map(|m| (m.start(), m.end())))
                    .collect()
            })
            .collect();
        let actual: Vec<Vec<_>> = matcher
            .captures_iter(text)
            .map(|caps| {
                (0..reference.captures_len())
                    .map(|group| caps.get(group).map(|m| (m.start(), m.end())))
                    .collect()
            })
            .collect();
        assert_eq!(actual, expected, "Captures {} {text:?}", matcher.as_str());
    }
    samples.len()
}

pub(crate) fn bounded_string_screens() -> usize {
    let samples = samples();
    string_screens(Literal, &samples)
        + string_screens(Unicode, &samples)
        + string_screens(Nullable, &samples)
        + string_screens(Priority, &samples)
        + string_screens(Lines, &samples)
        + string_screens(Boundary, &samples)
        + string_screens(CachePressure, &samples)
        + string_screens(Reverse, &samples)
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "the fixture helper accepts owned inputs to keep matcher and builder call sites uniform"
)]
fn byte_screens<R: Regex<[u8]>>(matcher: R, samples: &[Vec<u8>]) -> usize {
    let reference = regex::bytes::Regex::new(matcher.as_str())
        .expect("test fixture must compile or produce the expected match");
    for text in samples {
        let expected: Vec<_> = reference
            .find_iter(text)
            .map(|m| (m.start(), m.end()))
            .collect();
        assert_eq!(
            matcher.count(text),
            expected.len(),
            "Count {} {text:?}",
            matcher.as_str()
        );
        assert_eq!(
            matcher.is_match(text),
            reference.is_match(text),
            "{} {text:?}",
            matcher.as_str()
        );
        let actual: Vec<_> = matcher
            .find_iter(text)
            .map(|m| (m.start(), m.end()))
            .collect();
        assert_eq!(actual, expected, "Find {} {text:?}", matcher.as_str());
        let expected: Vec<Vec<_>> = reference
            .captures_iter(text)
            .map(|caps| {
                (0..reference.captures_len())
                    .map(|group| caps.get(group).map(|m| (m.start(), m.end())))
                    .collect()
            })
            .collect();
        let actual: Vec<Vec<_>> = matcher
            .captures_iter(text)
            .map(|caps| {
                (0..reference.captures_len())
                    .map(|group| caps.get(group).map(|m| (m.start(), m.end())))
                    .collect()
            })
            .collect();
        assert_eq!(actual, expected, "Captures {} {text:?}", matcher.as_str());
    }
    samples.len()
}

pub(crate) fn bounded_byte_screens() -> usize {
    let mut samples: Vec<_> = samples().into_iter().map(String::into_bytes).collect();
    for suffix in [b"abab".as_slice(), b"x=word", b"0111111111"] {
        for prefix in [b"\xff".as_slice(), b"\xc0\xaf", b"\xf0\x9f"] {
            samples.push([prefix, suffix].concat());
            samples.push([suffix, prefix].concat());
        }
    }
    byte_screens(BytePriority, &samples)
        + byte_screens(ByteAny, &samples)
        + byte_screens(BytePressure, &samples)
}

#[test]
fn lazy_dfa_transitions_preserve_public_string_operations() {
    assert_eq!(bounded_string_screens(), 3672);
}

#[test]
fn lazy_dfa_transitions_preserve_public_byte_operations() {
    assert_eq!(bounded_byte_screens(), 1431);
}
