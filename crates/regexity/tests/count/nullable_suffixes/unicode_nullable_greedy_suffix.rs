#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

regex!(Accent, r"[^\u{e9}]*Z|a*?");
regex!(Tagged, r"([^\u{e9}]*Z|a*?)");
regex!(Emoji, r"[^\u{1f603}]*Z|a*?");
regex!(Combining, r"[^\u{301}]*Z|a*?");
regex!(Empty, r"[^\u{e9}]*Z|");

type Spans = fn(&str) -> Vec<(usize, usize)>;

#[expect(
    clippy::too_many_lines,
    reason = "the test keeps its table fixture and all dependent assertions together"
)]
pub(crate) fn bounded_oracle_screens() -> usize {
    let mut screens = 0usize;
    for (pattern, count, spans) in [
        (
            r"[^\u{e9}]*Z|a*?",
            (|text: &str| Accent.count(text)) as fn(&str) -> usize,
            (|text: &str| {
                Accent
                    .find_iter(text)
                    .map(|m| (m.start(), m.end()))
                    .collect()
            }) as Spans,
        ),
        (
            r"([^\u{e9}]*Z|a*?)",
            |text: &str| Tagged.count(text),
            |text: &str| {
                Tagged
                    .find_iter(text)
                    .map(|m| (m.start(), m.end()))
                    .collect()
            },
        ),
        (
            r"[^\u{1f603}]*Z|a*?",
            |text: &str| Emoji.count(text),
            |text: &str| {
                Emoji
                    .find_iter(text)
                    .map(|m| (m.start(), m.end()))
                    .collect()
            },
        ),
        (
            r"[^\u{301}]*Z|a*?",
            |text: &str| Combining.count(text),
            |text: &str| {
                Combining
                    .find_iter(text)
                    .map(|m| (m.start(), m.end()))
                    .collect()
            },
        ),
        (
            r"[^\u{e9}]*Z|",
            |text: &str| Empty.count(text),
            |text: &str| {
                Empty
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
            "Z",
            "\n",
            "\u{e9}",
            "\u{ea}",
            "\u{1f603}",
            "\u{1f600}",
            "\u{301}",
            "\u{300}",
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
                if pattern == r"([^\u{e9}]*Z|a*?)" {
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
                    let actual: Vec<_> = Tagged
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
                    assert_eq!(actual, expected, "Capture on {text:?}");
                }
                screens += 1;
            }
        }
        for text in [
            "a".repeat(2048),
            format!("{}Z", "a".repeat(2048)),
            "\u{e9}\u{1f603}\u{301}".repeat(512),
            "\u{ea}\u{1f600}\u{300}a".repeat(512),
            "Z\u{e9}aa\u{ea}Z\u{1f603}\nZ\u{301}".repeat(256),
        ] {
            assert_eq!(
                count(&text),
                reference.find_iter(&text).count(),
                "{pattern}"
            );
            screens += 1;
        }
    }
    screens
}

#[test]
fn unicode_suffix_count_preserves_segments_priority_and_empty_suppression() {
    assert_eq!(bounded_oracle_screens(), 36_930);
}
