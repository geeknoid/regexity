#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

regex!(Required, r"([^é]*Z|a)");
regex!(Optional, r"([^é]*Z|a?)");
regex!(Emoji, r"([^😃]*Z|😃)");
regex!(Combining, r"([^\u{301}]*Z|[ab]?)");
regex!(Negated, r"([^é]*Z|[^a]?)");
regex!(Folded, r"([^é]*Z|(?i:a))");
regex!(Property, r"([^é]*Z|\w?)");
regex!(Multibyte, r"([^é]*Z|😃?)");

type Spans = fn(&str) -> Vec<(usize, usize)>;
type Case = (&'static str, fn(&str) -> usize, Spans, Spans);

#[expect(
    clippy::too_many_lines,
    reason = "the test keeps its table fixture and all dependent assertions together"
)]
pub(crate) fn bounded_oracle_screens() -> usize {
    let cases: [Case; 8] = [
        (
            r"([^é]*Z|a)",
            |text| Required.count(text),
            |text| {
                Required
                    .find_iter(text)
                    .map(|m| (m.start(), m.end()))
                    .collect()
            },
            |text| {
                Required
                    .captures_iter(text)
                    .map(|c| {
                        (
                            c.get(1)
                                .expect("test fixture must compile or produce the expected match")
                                .start(),
                            c.get(1)
                                .expect("test fixture must compile or produce the expected match")
                                .end(),
                        )
                    })
                    .collect()
            },
        ),
        (
            r"([^é]*Z|a?)",
            |text| Optional.count(text),
            |text| {
                Optional
                    .find_iter(text)
                    .map(|m| (m.start(), m.end()))
                    .collect()
            },
            |text| {
                Optional
                    .captures_iter(text)
                    .map(|c| {
                        (
                            c.get(1)
                                .expect("test fixture must compile or produce the expected match")
                                .start(),
                            c.get(1)
                                .expect("test fixture must compile or produce the expected match")
                                .end(),
                        )
                    })
                    .collect()
            },
        ),
        (
            r"([^😃]*Z|😃)",
            |text| Emoji.count(text),
            |text| {
                Emoji
                    .find_iter(text)
                    .map(|m| (m.start(), m.end()))
                    .collect()
            },
            |text| {
                Emoji
                    .captures_iter(text)
                    .map(|c| {
                        (
                            c.get(1)
                                .expect("test fixture must compile or produce the expected match")
                                .start(),
                            c.get(1)
                                .expect("test fixture must compile or produce the expected match")
                                .end(),
                        )
                    })
                    .collect()
            },
        ),
        (
            r"([^\u{301}]*Z|[ab]?)",
            |text| Combining.count(text),
            |text| {
                Combining
                    .find_iter(text)
                    .map(|m| (m.start(), m.end()))
                    .collect()
            },
            |text| {
                Combining
                    .captures_iter(text)
                    .map(|c| {
                        (
                            c.get(1)
                                .expect("test fixture must compile or produce the expected match")
                                .start(),
                            c.get(1)
                                .expect("test fixture must compile or produce the expected match")
                                .end(),
                        )
                    })
                    .collect()
            },
        ),
        (
            r"([^é]*Z|[^a]?)",
            |text| Negated.count(text),
            |text| {
                Negated
                    .find_iter(text)
                    .map(|m| (m.start(), m.end()))
                    .collect()
            },
            |text| {
                Negated
                    .captures_iter(text)
                    .map(|c| {
                        (
                            c.get(1)
                                .expect("test fixture must compile or produce the expected match")
                                .start(),
                            c.get(1)
                                .expect("test fixture must compile or produce the expected match")
                                .end(),
                        )
                    })
                    .collect()
            },
        ),
        (
            r"([^é]*Z|(?i:a))",
            |text| Folded.count(text),
            |text| {
                Folded
                    .find_iter(text)
                    .map(|m| (m.start(), m.end()))
                    .collect()
            },
            |text| {
                Folded
                    .captures_iter(text)
                    .map(|c| {
                        (
                            c.get(1)
                                .expect("test fixture must compile or produce the expected match")
                                .start(),
                            c.get(1)
                                .expect("test fixture must compile or produce the expected match")
                                .end(),
                        )
                    })
                    .collect()
            },
        ),
        (
            r"([^é]*Z|\w?)",
            |text| Property.count(text),
            |text| {
                Property
                    .find_iter(text)
                    .map(|m| (m.start(), m.end()))
                    .collect()
            },
            |text| {
                Property
                    .captures_iter(text)
                    .map(|c| {
                        (
                            c.get(1)
                                .expect("test fixture must compile or produce the expected match")
                                .start(),
                            c.get(1)
                                .expect("test fixture must compile or produce the expected match")
                                .end(),
                        )
                    })
                    .collect()
            },
        ),
        (
            r"([^é]*Z|😃?)",
            |text| Multibyte.count(text),
            |text| {
                Multibyte
                    .find_iter(text)
                    .map(|m| (m.start(), m.end()))
                    .collect()
            },
            |text| {
                Multibyte
                    .captures_iter(text)
                    .map(|c| {
                        (
                            c.get(1)
                                .expect("test fixture must compile or produce the expected match")
                                .start(),
                            c.get(1)
                                .expect("test fixture must compile or produce the expected match")
                                .end(),
                        )
                    })
                    .collect()
            },
        ),
    ];
    let alphabet = [
        "a", "b", "Z", "é", "ê", "😃", "😀", "\u{301}", "\u{300}", "A", "\n",
    ];
    let mut screens = 0;
    for (pattern, count, spans, captures) in cases {
        let reference = regex::Regex::new(pattern)
            .expect("test fixture must compile or produce the expected match");
        let mut check = |text: &str| {
            let expected: Vec<_> = reference
                .find_iter(text)
                .map(|m| (m.start(), m.end()))
                .collect();
            assert_eq!(count(text), expected.len(), "Count {pattern} on {text:?}");
            assert_eq!(spans(text), expected, "Span {pattern} on {text:?}");
            let expected: Vec<_> = reference
                .captures_iter(text)
                .map(|c| {
                    (
                        c.get(1)
                            .expect("test fixture must compile or produce the expected match")
                            .start(),
                        c.get(1)
                            .expect("test fixture must compile or produce the expected match")
                            .end(),
                    )
                })
                .collect();
            assert_eq!(captures(text), expected, "Capture {pattern} on {text:?}");
            screens += 1;
        };
        for len in 0..=4 {
            for mut index in 0..alphabet.len().pow(len) {
                let mut text = String::new();
                for _ in 0..len {
                    text.push_str(alphabet[index % alphabet.len()]);
                    index /= alphabet.len();
                }
                check(&text);
            }
        }
        for text in [
            "a".repeat(1024),
            format!("{}Z", "a".repeat(1024)),
            "é".repeat(512),
            "😃".repeat(256),
            "aZéêa😃😀Z\u{301}\u{300}b".repeat(128),
            "aéaZéêaZ😃aZ\u{301}a".repeat(128),
        ] {
            check(&text);
        }
    }
    screens
}

#[test]
fn unicode_unit_suffix_count_preserves_priority_and_empty_suppression() {
    assert_eq!(bounded_oracle_screens(), 128_888);
}
