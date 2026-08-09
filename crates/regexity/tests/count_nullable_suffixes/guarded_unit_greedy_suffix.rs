#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

regex!(NonDotRequired, r"(\B.*Z|a)");
regex!(NonDotOptional, r"(\B.*Z|a?)");
regex!(AsciiNonDotRequired, r"((?-u:\B).*Z|a)");
regex!(AsciiNonDotOptional, r"((?-u:\B).*Z|a?)");
regex!(NonDotAll, r"((?s:\B.*)Z|a?)");
regex!(AsciiNonDotAll, r"((?-u:\B)(?s:.*)Z|a?)");
regex!(NonExcluded, r"(\B[^X]*Z|a?)");
regex!(AsciiNonExcluded, r"((?-u:\B)[^X]*Z|a?)");
regex!(AccentRequired, r"(\b[^é]*Z|a)");
regex!(AccentOptional, r"(\b[^é]*Z|a?)");
regex!(AsciiAccent, r"((?-u:\b)[^é]*Z|a?)");
regex!(NonAccent, r"(\B[^é]*Z|a?)");
regex!(AsciiNonAccent, r"((?-u:\B)[^é]*Z|a?)");
regex!(EmojiRequired, r"(\b[^😃]*Z|é)");
regex!(NonEmojiOptional, r"(\B[^😃]*Z|é?)");
regex!(AsciiNonCombining, r"((?-u:\B)[^\u{301}]*Z|[a\u{301}]?)");

type Spans = fn(&str) -> Vec<(usize, usize)>;
type Case = (
    &'static str,
    Option<&'static str>,
    fn(&str) -> usize,
    Spans,
    Spans,
);

#[expect(
    clippy::too_many_lines,
    reason = "the test keeps its table fixture and all dependent assertions together"
)]
pub(crate) fn bounded_oracle_screens() -> usize {
    macro_rules! case {
        ($pattern:literal, $separator:expr, $regex:ident) => {
            (
                $pattern,
                $separator,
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
    let cases: [Case; 16] = [
        case!(r"(\B.*Z|a)", Some("\n"), NonDotRequired),
        case!(r"(\B.*Z|a?)", Some("\n"), NonDotOptional),
        case!(r"((?-u:\B).*Z|a)", Some("\n"), AsciiNonDotRequired),
        case!(r"((?-u:\B).*Z|a?)", Some("\n"), AsciiNonDotOptional),
        case!(r"((?s:\B.*)Z|a?)", None, NonDotAll),
        case!(r"((?-u:\B)(?s:.*)Z|a?)", None, AsciiNonDotAll),
        case!(r"(\B[^X]*Z|a?)", Some("X"), NonExcluded),
        case!(r"((?-u:\B)[^X]*Z|a?)", Some("X"), AsciiNonExcluded),
        case!(r"(\b[^é]*Z|a)", Some("é"), AccentRequired),
        case!(r"(\b[^é]*Z|a?)", Some("é"), AccentOptional),
        case!(r"((?-u:\b)[^é]*Z|a?)", Some("é"), AsciiAccent),
        case!(r"(\B[^é]*Z|a?)", Some("é"), NonAccent),
        case!(r"((?-u:\B)[^é]*Z|a?)", Some("é"), AsciiNonAccent),
        case!(r"(\b[^😃]*Z|é)", Some("😃"), EmojiRequired),
        case!(r"(\B[^😃]*Z|é?)", Some("😃"), NonEmojiOptional),
        case!(
            r"((?-u:\B)[^\u{301}]*Z|[a\u{301}]?)",
            Some("\u{301}"),
            AsciiNonCombining
        ),
    ];
    let alphabet = [
        "a", " ", "Z", "X", "é", "ê", "😃", "\u{301}", "\u{300}", "\u{200c}", "\n",
    ];
    let mut screens = 0usize;
    for (pattern, separator, count, spans, captures) in cases {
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
            "a".repeat(2048),
            format!("{}Z", "a".repeat(2048)),
            format!("{}{}Z", "a".repeat(2048), separator.unwrap_or("")),
            separator.unwrap_or("a").repeat(1024),
            "aZéêaZ😃aZ\u{301}\u{300}Z\u{200c}".repeat(128),
            "éZ éaZ😃Z😃aZ\u{301}Z\u{301}aZ".repeat(128),
            "XXZééZ😃😃Z\u{301}\u{301}Z\u{200c}Z\n\nZ".repeat(128),
        ] {
            check(&text);
        }
    }
    screens
}

#[test]
fn guarded_unit_suffix_count_preserves_scalar_fallbacks_and_empty_suppression() {
    assert_eq!(bounded_oracle_screens(), 257_808);
}
