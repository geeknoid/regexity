#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

regex!(ExactRequired, r"(a*Z|a)");
regex!(ExactOptional, r"(a*Z|a?)");
regex!(AsciiClass, r"([aZ]*Z|a?)");
regex!(AsciiRange, r"([a-z]*Z|é?)");
regex!(AccentClass, r"([aé]*Z|a?)");
regex!(AccentIncluded, r"([aéZ]*Z|é?)");
regex!(MultiExcluded, r"([^éX]*Z|a?)");
regex!(NonRequired, r"(\B[aZ]*Z|a)");
regex!(NonOptional, r"(\B[aZ]*Z|a?)");
regex!(BoundaryAccent, r"(\b[aéZ]*Z|a?)");
regex!(NonAccent, r"(\B[aéZ]*Z|é?)");
regex!(AsciiBoundary, r"((?-u:\b)[aé]*Z|a?)");
regex!(AsciiNonAccent, r"((?-u:\B)[aéZ]*Z|a?)");
regex!(Combining, r"(\B[aZ\u{301}]*Z|[a\u{301}]?)");
regex!(BoundaryMultiExcluded, r"(\b[^éX]*Z|a?)");
regex!(AsciiNonMultiExcluded, r"((?-u:\B)[^éX]*Z|a?)");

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
    let cases: [Case; 16] = [
        case!(r"(a*Z|a)", ExactRequired),
        case!(r"(a*Z|a?)", ExactOptional),
        case!(r"([aZ]*Z|a?)", AsciiClass),
        case!(r"([a-z]*Z|é?)", AsciiRange),
        case!(r"([aé]*Z|a?)", AccentClass),
        case!(r"([aéZ]*Z|é?)", AccentIncluded),
        case!(r"([^éX]*Z|a?)", MultiExcluded),
        case!(r"(\B[aZ]*Z|a)", NonRequired),
        case!(r"(\B[aZ]*Z|a?)", NonOptional),
        case!(r"(\b[aéZ]*Z|a?)", BoundaryAccent),
        case!(r"(\B[aéZ]*Z|é?)", NonAccent),
        case!(r"((?-u:\b)[aé]*Z|a?)", AsciiBoundary),
        case!(r"((?-u:\B)[aéZ]*Z|a?)", AsciiNonAccent),
        case!(r"(\B[aZ\u{301}]*Z|[a\u{301}]?)", Combining),
        case!(r"(\b[^éX]*Z|a?)", BoundaryMultiExcluded),
        case!(r"((?-u:\B)[^éX]*Z|a?)", AsciiNonMultiExcluded),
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
fn class_unit_suffix_count_preserves_greedy_spans_and_empty_suppression() {
    assert_eq!(bounded_oracle_screens(), 257_808);
}
