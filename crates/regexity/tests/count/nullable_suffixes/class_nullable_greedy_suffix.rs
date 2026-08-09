#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

regex!(ExactEmpty, r"(a*Z|)");
regex!(ExactLazy, r"(a*Z|a*?)");
regex!(AsciiClass, r"([aZ]*Z|a*?)");
regex!(AsciiRange, r"([a-z]*Z)?");
regex!(AccentClass, r"([aé]*Z|a*?)");
regex!(AccentIncluded, r"([aéZ]*Z)?");
regex!(MultiExcluded, r"([^éX]*Z|)");
regex!(NonEmpty, r"(\B[aZ]*Z|)");
regex!(NonLazy, r"(\B[aZ]*Z|a*?)");
regex!(BoundaryAccent, r"(\b[aéZ]*Z)?");
regex!(NonAccent, r"(\B[aéZ]*Z|a*?)");
regex!(AsciiBoundary, r"((?-u:\b)[aé]*Z|)");
regex!(AsciiNonAccent, r"((?-u:\B)[aéZ]*Z|a*?)");
regex!(Combining, r"(\B[aZ\u{301}]*Z|a*?)");
regex!(BoundaryMultiExcluded, r"(\b[^éX]*Z|)");
regex!(AsciiNonMultiExcluded, r"((?-u:\B)[^éX]*Z)?");
regex!(LazyOptional, r"([aZ]*Z|a??)");
regex!(LazyBounded, r"(\B[aéZ]*Z|a{0,2}?)");
regex!(MultiUnicodeExcluded, r"(\B[^é😃]*Z|a*?)");

type Spans = fn(&str) -> Vec<(usize, usize)>;
type Captures = fn(&str) -> Vec<Option<(usize, usize)>>;
type Case = (&'static str, fn(&str) -> usize, Spans, Captures);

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
                        .map(|c| c.get(1).map(|m| (m.start(), m.end())))
                        .collect()
                },
            )
        };
    }
    let cases: [Case; 19] = [
        case!(r"(a*Z|)", ExactEmpty),
        case!(r"(a*Z|a*?)", ExactLazy),
        case!(r"([aZ]*Z|a*?)", AsciiClass),
        case!(r"([a-z]*Z)?", AsciiRange),
        case!(r"([aé]*Z|a*?)", AccentClass),
        case!(r"([aéZ]*Z)?", AccentIncluded),
        case!(r"([^éX]*Z|)", MultiExcluded),
        case!(r"(\B[aZ]*Z|)", NonEmpty),
        case!(r"(\B[aZ]*Z|a*?)", NonLazy),
        case!(r"(\b[aéZ]*Z)?", BoundaryAccent),
        case!(r"(\B[aéZ]*Z|a*?)", NonAccent),
        case!(r"((?-u:\b)[aé]*Z|)", AsciiBoundary),
        case!(r"((?-u:\B)[aéZ]*Z|a*?)", AsciiNonAccent),
        case!(r"(\B[aZ\u{301}]*Z|a*?)", Combining),
        case!(r"(\b[^éX]*Z|)", BoundaryMultiExcluded),
        case!(r"((?-u:\B)[^éX]*Z)?", AsciiNonMultiExcluded),
        case!(r"([aZ]*Z|a??)", LazyOptional),
        case!(r"(\B[aéZ]*Z|a{0,2}?)", LazyBounded),
        case!(r"(\B[^é😃]*Z|a*?)", MultiUnicodeExcluded),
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
                .map(|c| c.get(1).map(|m| (m.start(), m.end())))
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
fn class_nullable_suffix_count_preserves_greedy_spans_and_empty_suppression() {
    assert_eq!(bounded_oracle_screens(), 306_147);
}
