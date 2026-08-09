#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

regex!(ExactRequired, r"(a+Z|a)");
regex!(ExactOptional, r"(a{2,}Z|a?)");
regex!(AsciiClass, r"([aZ]{2,}Z|a?)");
regex!(AsciiRange, r"([a-z]{3,}Z|é?)");
regex!(AccentClass, r"([aé]{2,}Z|a?)");
regex!(AccentIncluded, r"([aéZ]{2,}Z|é?)");
regex!(MultiExcluded, r"([^éX]{2,}Z|a?)");
regex!(NonRequired, r"(\B[aZ]+Z|a)");
regex!(NonOptional, r"(\B[aZ]{2,}Z|a?)");
regex!(BoundaryAccent, r"(\b[aéZ]{2,}Z|a?)");
regex!(NonAccent, r"(\B[aéZ]{2,}Z|é?)");
regex!(AsciiBoundary, r"((?-u:\b)[aé]{2,}Z|a?)");
regex!(AsciiNonAccent, r"((?-u:\B)[aéZ]{2,}Z|a?)");
regex!(Combining, r"(\B[aZ\u{301}]{2,}Z|[a\u{301}]?)");
regex!(BoundaryMultiExcluded, r"(\b[^éX]{3,}Z|a?)");
regex!(AsciiNonMultiExcluded, r"((?-u:\B)[^éX]{2,}Z|a?)");
regex!(SuffixFallback, r"(\B[aZ]{2,}Z|Z?)");
regex!(NegatedFallback, r"([aéZ]{2,}Z|[^é]?)");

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
    let cases: [Case; 18] = [
        case!(r"(a+Z|a)", ExactRequired),
        case!(r"(a{2,}Z|a?)", ExactOptional),
        case!(r"([aZ]{2,}Z|a?)", AsciiClass),
        case!(r"([a-z]{3,}Z|é?)", AsciiRange),
        case!(r"([aé]{2,}Z|a?)", AccentClass),
        case!(r"([aéZ]{2,}Z|é?)", AccentIncluded),
        case!(r"([^éX]{2,}Z|a?)", MultiExcluded),
        case!(r"(\B[aZ]+Z|a)", NonRequired),
        case!(r"(\B[aZ]{2,}Z|a?)", NonOptional),
        case!(r"(\b[aéZ]{2,}Z|a?)", BoundaryAccent),
        case!(r"(\B[aéZ]{2,}Z|é?)", NonAccent),
        case!(r"((?-u:\b)[aé]{2,}Z|a?)", AsciiBoundary),
        case!(r"((?-u:\B)[aéZ]{2,}Z|a?)", AsciiNonAccent),
        case!(r"(\B[aZ\u{301}]{2,}Z|[a\u{301}]?)", Combining),
        case!(r"(\b[^éX]{3,}Z|a?)", BoundaryMultiExcluded),
        case!(r"((?-u:\B)[^éX]{2,}Z|a?)", AsciiNonMultiExcluded),
        case!(r"(\B[aZ]{2,}Z|Z?)", SuffixFallback),
        case!(r"([aéZ]{2,}Z|[^é]?)", NegatedFallback),
    ];
    let alphabet = [
        "a", " ", "Z", "X", "é", "ê", "😃", "\u{301}", "\u{300}", "\u{200c}", "\n",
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
            "a ".repeat(1024),
            "a".repeat(2048),
            format!("{}Z", "a".repeat(2048)),
            format!("{}XZ", "a".repeat(2048)),
            "aZaZaZ".repeat(512),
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
fn positive_minimum_scalar_count_preserves_greedy_spans_and_empty_suppression() {
    assert_eq!(bounded_oracle_screens(), 290_034);
}
