#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

regex!(WordDot, r"(\b.*Z|a*?)");
regex!(WordExcluded, r"(\b[^X]*Z|b*?)");
regex!(AsciiWordDot, r"((?-u:\b).*Z|a*?)");
regex!(AsciiWordExcluded, r"((?-u:\b)[^X]*Z|a*?)");
regex!(WordEmpty, r"(\b.*Z|)");
regex!(WordDotAll, r"((?s:\b.*)Z|a*?)");
regex!(WordPunctuation, r"(\b.*!|a*?)");
regex!(AsciiWordPunctuation, r"((?-u:\b).*!|a*?)");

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
        case!(r"(\b.*Z|a*?)", WordDot),
        case!(r"(\b[^X]*Z|b*?)", WordExcluded),
        case!(r"((?-u:\b).*Z|a*?)", AsciiWordDot),
        case!(r"((?-u:\b)[^X]*Z|a*?)", AsciiWordExcluded),
        case!(r"(\b.*Z|)", WordEmpty),
        case!(r"((?s:\b.*)Z|a*?)", WordDotAll),
        case!(r"(\b.*!|a*?)", WordPunctuation),
        case!(r"((?-u:\b).*!|a*?)", AsciiWordPunctuation),
    ];
    let alphabet = [
        "a",
        " ",
        "Z",
        "!",
        "X",
        "\n",
        "\r",
        "\u{e9}",
        "\u{1f603}",
        "\u{301}",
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
            format!("{}\nZ", "a ".repeat(1024)),
            format!("{}XZ", "a ".repeat(1024)),
            "aZ\n!Z\n\u{e9}Z\n\u{301}Z\n\u{200c}Z\n".repeat(128),
            "a!\n!!\n\u{e9}!\n\u{301}!\n\u{200c}!\n".repeat(128),
            "aZX!ZX\u{e9}ZX\u{301}ZX\u{200c}ZX".repeat(128),
            "a!X!!X\u{e9}!X\u{301}!X\u{200c}!X".repeat(128),
        ] {
            check(&text);
        }
    }
    screens
}

#[test]
fn word_nullable_suffix_count_preserves_guards_and_empty_suppression() {
    assert_eq!(bounded_oracle_screens(), 128_904);
}
