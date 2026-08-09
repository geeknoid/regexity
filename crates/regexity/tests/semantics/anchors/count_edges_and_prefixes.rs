#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

type PatternCounter<'a> = (&'a str, fn(&str) -> usize);

regex!(WhitespaceEdges, r"(^\s)|(\s$)", dialect = Rust);
regex!(NativeWhitespaceEdges, r"(^\s)|(\s$)", dialect = JavaScript);
regex!(DifferentEdges, r"^[abé界😀]|[βγé界😀]$", dialect = Rust);
regex!(OverlappingEdges, r"^é|é$", dialect = Rust);
regex!(MultilineEdges, r"(?m)^\s|\s$", dialect = Rust);
regex!(OptionalHead, r"^\s*(go|wait)\s.+(:\d+)", dialect = Rust);
regex!(
    NativeOptionalHead,
    r"^\s*(go|wait)\s.+(:\d+)",
    dialect = JavaScript
);
regex!(LazyHead, r"^\s*?(go|wait)\s.+(:\d+)", dialect = Rust);
regex!(OverlappingHead, r"^[ab]*(ab|bc)\s.+(:\d+)", dialect = Rust);
regex!(FoldedHead, r"(?i)^\s*(go|wait)\s.+(:\d+)", dialect = Rust);
regex!(
    Comments,
    r"//[!@]\s*map=([^\s' ]+)\s*$|/\*[!@]\s*map=[^\s*' ]+\s*\*/\s*$",
    dialect = Rust
);
regex!(
    NativeComments,
    r"//[!@]\s*map=([^\s' ]+)\s*$|/\*[!@]\s*map=[^\s*' ]+\s*\*/\s*$",
    dialect = JavaScript
);

#[test]
fn endpoint_counts_preserve_scalar_width_overlap_and_multiline_fallback() {
    let matchers: [PatternCounter<'_>; 4] = [
        (WhitespaceEdges.as_str(), |text| WhitespaceEdges.count(text)),
        (DifferentEdges.as_str(), |text| DifferentEdges.count(text)),
        (OverlappingEdges.as_str(), |text| {
            OverlappingEdges.count(text)
        }),
        (MultilineEdges.as_str(), |text| MultilineEdges.count(text)),
    ];
    let mut inputs = vec![String::new()];
    let mut level = vec![String::new()];
    for _ in 0..4 {
        let mut next = Vec::new();
        for prefix in level {
            for character in ['a', 'é', '界', '😀', ' ', '\n', 'β'] {
                let mut text = prefix.clone();
                text.push(character);
                next.push(text);
            }
        }
        inputs.extend(next.iter().cloned());
        level = next;
    }
    inputs.extend(
        [
            "\r\n", " \r\n", "a\r\n", " \n", "\u{85}", "\u{a0}", "\u{2003}", "\u{feff}",
            "\u{2028}", "\u{2029}", "éxé",
        ]
        .map(str::to_owned),
    );
    for (pattern, count) in matchers {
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
    for text in &inputs {
        assert_eq!(
            NativeWhitespaceEdges.count(text),
            NativeWhitespaceEdges.find_iter(text).count(),
            "JavaScript: {text:?}"
        );
    }
}

#[test]
fn optional_prefix_rejection_keeps_greedy_lazy_and_overlapping_splits() {
    let matchers: [PatternCounter<'_>; 4] = [
        (OptionalHead.as_str(), |text| OptionalHead.count(text)),
        (LazyHead.as_str(), |text| LazyHead.count(text)),
        (OverlappingHead.as_str(), |text| OverlappingHead.count(text)),
        (FoldedHead.as_str(), |text| FoldedHead.count(text)),
    ];
    for (pattern, count) in matchers {
        let reference = regex::Regex::new(pattern)
            .expect("test fixture must compile or produce the expected match");
        for prefix in ["", " ", "\t", "\u{2003}", "a", "aa", "ab", "aab"] {
            for word in ["go", "wait", "GO", "ab", "bc", "gogo", "wrong"] {
                for tail in [" x:2", "\u{2003}界:٢", "x:2", " x:", " :2"] {
                    let text = format!("{prefix}{word}{tail}");
                    assert_eq!(
                        count(&text),
                        reference.find_iter(&text).count(),
                        "{pattern}: {text:?}"
                    );
                }
            }
        }
        for length in [0, 1, 255, 256, 257, 1024, 4096] {
            for unit in ["a", " ", "\u{2003}"] {
                let text = unit.repeat(length);
                assert_eq!(
                    count(&text),
                    reference.find_iter(&text).count(),
                    "{pattern}: {unit:?} repeated {length}"
                );
            }
        }
    }
    let text = "\u{2003}go body:٢";
    let reference = regex::Regex::new(OptionalHead.as_str())
        .expect("test fixture must compile or produce the expected match");
    let actual = OptionalHead
        .captures(text)
        .expect("test fixture must compile or produce the expected match");
    let expected = reference
        .captures(text)
        .expect("test fixture must compile or produce the expected match");
    for group in 0..expected.len() {
        assert_eq!(
            actual.get(group).map(|m| (m.start(), m.end())),
            expected.get(group).map(|m| (m.start(), m.end()))
        );
    }
    for prefix in ["", " ", "\t", "\u{feff}", "\u{85}", "\u{2003}", "a"] {
        for suffix in [
            "go body:2",
            "wait body:٢",
            "go\u{feff}body:2",
            "wrong body:2",
        ] {
            let text = format!("{prefix}{suffix}");
            assert_eq!(
                NativeOptionalHead.count(&text),
                NativeOptionalHead.find_iter(&text).count(),
                "JavaScript: {text:?}"
            );
        }
    }
}

#[test]
fn end_suffix_probes_keep_late_unicode_and_native_newline_matches() {
    let reference = regex::Regex::new(Comments.as_str())
        .expect("test fixture must compile or produce the expected match");
    for padding in [
        0, 1, 255, 256, 257, 511, 512, 513, 879, 880, 881, 939, 940, 941, 1023, 1024, 1025, 4096,
        8192,
    ] {
        let prefix = "a".repeat(padding);
        for suffix in [
            "",
            "//! map=value",
            "//@map=é😀\n",
            "/*! map=value */\n",
            "//? map=value",
            "//! nope=value",
            "//! map=",
            "//!\u{feff}map=value\n",
            "//! map=first\n//! map=second",
        ] {
            let text = format!("{prefix}{suffix}");
            assert_eq!(
                Comments.count(&text),
                reference.find_iter(&text).count(),
                "Rust: {text:?}"
            );
            assert_eq!(
                NativeComments.count(&text),
                NativeComments.find_iter(&text).count(),
                "JavaScript: {text:?}"
            );
        }
    }
    for repetitions in [15, 16, 17, 255, 256, 257, 1024] {
        for unit in ["a", "é界"] {
            for trailing in ["", "\n", " \r\n"] {
                let text = format!(
                    "{}//! map={}{}",
                    "x".repeat(2048),
                    unit.repeat(repetitions),
                    trailing
                );
                assert_eq!(
                    Comments.count(&text),
                    reference.find_iter(&text).count(),
                    "Rust long field: {repetitions} {unit:?} {trailing:?}"
                );
                assert_eq!(
                    NativeComments.count(&text),
                    NativeComments.find_iter(&text).count(),
                    "JavaScript long field: {repetitions} {unit:?} {trailing:?}"
                );
            }
        }
    }
}
