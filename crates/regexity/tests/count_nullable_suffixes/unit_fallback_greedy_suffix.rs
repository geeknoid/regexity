#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

regex!(Required, r".*Z|a");
regex!(TaggedOptional, r"(.*Z|a?)");
regex!(Class, r".*Z|[ab]");
regex!(DotAll, r"(?s:.*)Z|é?");
regex!(Excluded, r"[^X]*Z|X?");
regex!(Unicode, r".*Z|[é😃]");
regex!(Folded, r".*Z|(?i:a)");
regex!(OptionalClass, r".*Z|[ab]?");
regex!(Negated, r".*Z|[^a]?");
regex!(Property, r".*Z|\w?");
regex!(BoundaryTagged, r"(\b.*Z|a?)");
regex!(AsciiBoundary, r"((?-u:\b).*Z|a?)");
regex!(BoundaryDotAll, r"(\b(?s:.*)Z|é?)");
regex!(BoundaryExcluded, r"(\b[^X]*Z|X?)");
regex!(BoundaryRequired, r"(\b.*Z|a)");
regex!(BoundaryClass, r"(\b.*Z|[ab])");
regex!(BytesControl, r".*Z|a?", bytes);

type Spans = fn(&str) -> Vec<(usize, usize)>;

#[expect(
    clippy::too_many_lines,
    reason = "the test keeps its table fixture and all dependent assertions together"
)]
pub(crate) fn bounded_oracle_screens() -> usize {
    let mut screens = 0usize;
    for (pattern, count, spans) in [
        (
            r".*Z|a",
            (|text: &str| Required.count(text)) as fn(&str) -> usize,
            (|text: &str| {
                Required
                    .find_iter(text)
                    .map(|m| (m.start(), m.end()))
                    .collect()
            }) as Spans,
        ),
        (
            r"(.*Z|a?)",
            |text: &str| TaggedOptional.count(text),
            |text: &str| {
                TaggedOptional
                    .find_iter(text)
                    .map(|m| (m.start(), m.end()))
                    .collect()
            },
        ),
        (
            r".*Z|[ab]",
            |text: &str| Class.count(text),
            |text: &str| {
                Class
                    .find_iter(text)
                    .map(|m| (m.start(), m.end()))
                    .collect()
            },
        ),
        (
            r"(?s:.*)Z|é?",
            |text: &str| DotAll.count(text),
            |text: &str| {
                DotAll
                    .find_iter(text)
                    .map(|m| (m.start(), m.end()))
                    .collect()
            },
        ),
        (
            r"[^X]*Z|X?",
            |text: &str| Excluded.count(text),
            |text: &str| {
                Excluded
                    .find_iter(text)
                    .map(|m| (m.start(), m.end()))
                    .collect()
            },
        ),
        (
            r".*Z|[é😃]",
            |text: &str| Unicode.count(text),
            |text: &str| {
                Unicode
                    .find_iter(text)
                    .map(|m| (m.start(), m.end()))
                    .collect()
            },
        ),
        (
            r".*Z|(?i:a)",
            |text: &str| Folded.count(text),
            |text: &str| {
                Folded
                    .find_iter(text)
                    .map(|m| (m.start(), m.end()))
                    .collect()
            },
        ),
        (
            r".*Z|[ab]?",
            |text: &str| OptionalClass.count(text),
            |text: &str| {
                OptionalClass
                    .find_iter(text)
                    .map(|m| (m.start(), m.end()))
                    .collect()
            },
        ),
        (
            r".*Z|[^a]?",
            |text: &str| Negated.count(text),
            |text: &str| {
                Negated
                    .find_iter(text)
                    .map(|m| (m.start(), m.end()))
                    .collect()
            },
        ),
        (
            r".*Z|\w?",
            |text: &str| Property.count(text),
            |text: &str| {
                Property
                    .find_iter(text)
                    .map(|m| (m.start(), m.end()))
                    .collect()
            },
        ),
        (
            r"(\b.*Z|a?)",
            |text: &str| BoundaryTagged.count(text),
            |text: &str| {
                BoundaryTagged
                    .find_iter(text)
                    .map(|m| (m.start(), m.end()))
                    .collect()
            },
        ),
        (
            r"((?-u:\b).*Z|a?)",
            |text: &str| AsciiBoundary.count(text),
            |text: &str| {
                AsciiBoundary
                    .find_iter(text)
                    .map(|m| (m.start(), m.end()))
                    .collect()
            },
        ),
        (
            r"(\b(?s:.*)Z|é?)",
            |text: &str| BoundaryDotAll.count(text),
            |text: &str| {
                BoundaryDotAll
                    .find_iter(text)
                    .map(|m| (m.start(), m.end()))
                    .collect()
            },
        ),
        (
            r"(\b[^X]*Z|X?)",
            |text: &str| BoundaryExcluded.count(text),
            |text: &str| {
                BoundaryExcluded
                    .find_iter(text)
                    .map(|m| (m.start(), m.end()))
                    .collect()
            },
        ),
        (
            r"(\b.*Z|a)",
            |text: &str| BoundaryRequired.count(text),
            |text: &str| {
                BoundaryRequired
                    .find_iter(text)
                    .map(|m| (m.start(), m.end()))
                    .collect()
            },
        ),
        (
            r"(\b.*Z|[ab])",
            |text: &str| BoundaryClass.count(text),
            |text: &str| {
                BoundaryClass
                    .find_iter(text)
                    .map(|m| (m.start(), m.end()))
                    .collect()
            },
        ),
    ] {
        let reference = regex::Regex::new(pattern)
            .expect("test fixture must compile or produce the expected match");
        let alphabet = [
            "a",
            "b",
            "Z",
            "\n",
            "X",
            "\u{e9}",
            "\u{1f603}",
            "\r",
            "A",
            " ",
        ];
        for len in 0..=4 {
            for mut index in 0..alphabet.len().pow(len) {
                let mut text = String::new();
                for _ in 0..len {
                    text.push_str(alphabet[index % alphabet.len()]);
                    index /= alphabet.len();
                }
                let expected: Vec<_> = reference
                    .find_iter(&text)
                    .map(|m| (m.start(), m.end()))
                    .collect();
                assert_eq!(count(&text), expected.len(), "Count {pattern} on {text:?}");
                assert_eq!(spans(&text), expected, "Span {pattern} on {text:?}");
                if matches!(pattern, r"(.*Z|a?)" | r"(\b.*Z|a?)") {
                    let expected: Vec<_> = reference
                        .captures_iter(&text)
                        .map(|c| {
                            (
                                c.get(1)
                                    .expect(
                                        "test fixture must compile or produce the expected match",
                                    )
                                    .start(),
                                c.get(1)
                                    .expect(
                                        "test fixture must compile or produce the expected match",
                                    )
                                    .end(),
                            )
                        })
                        .collect();
                    let actual: Vec<_> = if pattern == r"(.*Z|a?)" {
                        TaggedOptional
                            .captures_iter(&text)
                            .map(|c| (c.get(1).expect("test fixture must compile or produce the expected match").start(), c.get(1).expect("test fixture must compile or produce the expected match").end()))
                            .collect()
                    } else {
                        BoundaryTagged
                            .captures_iter(&text)
                            .map(|c| (c.get(1).expect("test fixture must compile or produce the expected match").start(), c.get(1).expect("test fixture must compile or produce the expected match").end()))
                            .collect()
                    };
                    assert_eq!(actual, expected, "Capture on {text:?}");
                }
                screens += 1;
            }
        }
        for text in [
            "a".repeat(1024),
            format!("{}Z", "a".repeat(1024)),
            "Zaa\nXaé😃\r\nbaZX".repeat(128),
            "é😃aX\n".repeat(128),
            "a ".repeat(1024),
        ] {
            assert_eq!(
                count(&text),
                reference.find_iter(&text).count(),
                "{pattern}"
            );
            screens += 1;
        }
    }
    let reference = regex::bytes::RegexBuilder::new(r".*Z|a?")
        .unicode(false)
        .build()
        .expect("test fixture must compile or produce the expected match");
    for bytes in [b"".as_slice(), b"aaa", b"aZ\nbZ", b"\xffZ\x80", b"Z\n\xff"] {
        assert_eq!(
            BytesControl.count(bytes),
            reference.find_iter(bytes).count()
        );
        screens += 1;
    }
    screens
}

#[test]
fn unit_suffix_count_preserves_priority_unicode_and_empty_suppression() {
    assert_eq!(bounded_oracle_screens(), 177_861);
}
