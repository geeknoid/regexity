#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

regex!(UnicodeAccent, r"(\b[^\u{e9}]*Z|a*?)");
regex!(AsciiAccent, r"((?-u:\b)[^\u{e9}]*Z|a*?)");
regex!(UnicodeEmoji, r"(\b[^\u{1f603}]*Z|a*?)");
regex!(AsciiEmoji, r"((?-u:\b)[^\u{1f603}]*Z|a*?)");
regex!(UnicodeCombining, r"(\b[^\u{301}]*Z|a*?)");
regex!(AsciiCombining, r"((?-u:\b)[^\u{301}]*Z|a*?)");
regex!(UnicodeEmpty, r"(\b[^\u{e9}]*Z|)");
regex!(AsciiPunctuation, r"((?-u:\b)[^\u{e9}]*!|a*?)");

type Spans = fn(&str) -> Vec<(usize, usize)>;
type Case = (&'static str, fn(&str) -> usize, Spans, Spans);

#[expect(
    clippy::too_many_lines,
    reason = "the test keeps its table fixture and all dependent assertions together"
)]
pub(crate) fn bounded_oracle_screens() -> usize {
    macro_rules! case {
        ($pattern:literal, $regex:ident) => {
            (
                $pattern,
                |text| $regex.count(text),
                |text| {
                    $regex
                        .find_iter(text)
                        .map(|m| (m.start(), m.end()))
                        .collect()
                },
                |text| {
                    $regex
                        .captures_iter(text)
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
                        .collect()
                },
            )
        };
    }
    let cases: [Case; 8] = [
        case!(r"(\b[^\u{e9}]*Z|a*?)", UnicodeAccent),
        case!(r"((?-u:\b)[^\u{e9}]*Z|a*?)", AsciiAccent),
        case!(r"(\b[^\u{1f603}]*Z|a*?)", UnicodeEmoji),
        case!(r"((?-u:\b)[^\u{1f603}]*Z|a*?)", AsciiEmoji),
        case!(r"(\b[^\u{301}]*Z|a*?)", UnicodeCombining),
        case!(r"((?-u:\b)[^\u{301}]*Z|a*?)", AsciiCombining),
        case!(r"(\b[^\u{e9}]*Z|)", UnicodeEmpty),
        case!(r"((?-u:\b)[^\u{e9}]*!|a*?)", AsciiPunctuation),
    ];
    let alphabet = [
        "a",
        " ",
        "Z",
        "!",
        "\u{e9}",
        "\u{ea}",
        "\u{1f603}",
        "\u{1f600}",
        "\u{301}",
        "\u{300}",
        "\u{200c}",
    ];
    let mut screens = 0usize;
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
            "a ".repeat(1024),
            format!("{}Z", "a ".repeat(1024)),
            format!("{}éZ", "a ".repeat(1024)),
            format!("{}😃Z", "a ".repeat(1024)),
            "é".repeat(1024),
            "😃".repeat(512),
            "aZéêaZ😃😀aZ\u{301}\u{300}Z\u{200c}".repeat(128),
            "éZ éaZ😃Z😃aZ\u{301}Z\u{301}aZ !é!".repeat(128),
        ] {
            check(&text);
        }
    }
    screens
}

#[test]
fn unicode_word_nullable_suffix_count_preserves_scalar_guards_and_empty_suppression() {
    assert_eq!(bounded_oracle_screens(), 128_904);
}
