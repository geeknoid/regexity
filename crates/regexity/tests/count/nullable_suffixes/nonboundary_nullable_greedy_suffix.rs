#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

regex!(UnicodeDot, r"(\B.*Z|a*?)");
regex!(AsciiDot, r"((?-u:\B).*Z|a*?)");
regex!(UnicodeDotAll, r"((?s:\B.*)Z|a*?)");
regex!(AsciiDotAll, r"((?-u:\B)(?s:.*)Z|a*?)");
regex!(UnicodeExcluded, r"(\B[^X]*Z|a*?)");
regex!(AsciiExcluded, r"((?-u:\B)[^X]*Z|a*?)");
regex!(UnicodeAccent, r"(\B[^é]*Z|a*?)");
regex!(AsciiAccent, r"((?-u:\B)[^é]*Z|a*?)");
regex!(UnicodeEmoji, r"(\B[^😃]*Z|a*?)");
regex!(AsciiEmoji, r"((?-u:\B)[^😃]*Z|a*?)");
regex!(UnicodeCombining, r"(\B[^\u{301}]*Z|a*?)");
regex!(AsciiCombining, r"((?-u:\B)[^\u{301}]*Z|a*?)");
regex!(UnicodeEmpty, r"(\B.*Z|)");
regex!(UnicodeOptional, r"((\B[^é]*Z)?)");
regex!(AsciiEmpty, r"((?-u:\B)[^é]*Z|)");
regex!(AsciiOptional, r"(((?-u:\B)[^😃]*Z)?)");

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
        case!(r"(\B.*Z|a*?)", Some("\n"), UnicodeDot),
        case!(r"((?-u:\B).*Z|a*?)", Some("\n"), AsciiDot),
        case!(r"((?s:\B.*)Z|a*?)", None, UnicodeDotAll),
        case!(r"((?-u:\B)(?s:.*)Z|a*?)", None, AsciiDotAll),
        case!(r"(\B[^X]*Z|a*?)", Some("X"), UnicodeExcluded),
        case!(r"((?-u:\B)[^X]*Z|a*?)", Some("X"), AsciiExcluded),
        case!(r"(\B[^é]*Z|a*?)", Some("é"), UnicodeAccent),
        case!(r"((?-u:\B)[^é]*Z|a*?)", Some("é"), AsciiAccent),
        case!(r"(\B[^😃]*Z|a*?)", Some("😃"), UnicodeEmoji),
        case!(r"((?-u:\B)[^😃]*Z|a*?)", Some("😃"), AsciiEmoji),
        case!(r"(\B[^\u{301}]*Z|a*?)", Some("\u{301}"), UnicodeCombining),
        case!(
            r"((?-u:\B)[^\u{301}]*Z|a*?)",
            Some("\u{301}"),
            AsciiCombining
        ),
        case!(r"(\B.*Z|)", Some("\n"), UnicodeEmpty),
        case!(r"((\B[^é]*Z)?)", Some("é"), UnicodeOptional),
        case!(r"((?-u:\B)[^é]*Z|)", Some("é"), AsciiEmpty),
        case!(r"(((?-u:\B)[^😃]*Z)?)", Some("😃"), AsciiOptional),
    ];
    let alphabet = [
        "a", " ", "Z", "X", "é", "ê", "😃", "\u{301}", "\u{300}", "\u{200c}", "\n",
    ];
    let mut screens = 0usize;
    for (pattern, terminator, count, spans, captures) in cases {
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
            format!("{}{}Z", "a".repeat(2048), terminator.unwrap_or("")),
            terminator.unwrap_or("a").repeat(1024),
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
fn nonboundary_nullable_suffix_count_preserves_scalar_guards_and_empty_suppression() {
    assert_eq!(bounded_oracle_screens(), 257_808);
}
