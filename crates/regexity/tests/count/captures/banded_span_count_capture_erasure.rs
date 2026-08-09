#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

regex!(
    Assignment,
    r#"(\w+)=(?:"([^"]+)"|(\S+))END"#,
    dialect = Rust
);
regex!(Separator, r"(?:(\w+)[:=](\w+))END", dialect = Rust);
regex!(
    AssignmentNfa,
    r#"(\w+)=(?:"([^"]+)"|(\S+))END"#,
    dialect = Rust,
    force_backend = Nfa
);
regex!(
    SeparatorNfa,
    r"(?:(\w+)[:=](\w+))END",
    dialect = Rust,
    force_backend = Nfa
);
regex!(
    AssignmentCps,
    r#"(\w+)=(?:"([^"]+)"|(\S+))END"#,
    dialect = Rust,
    force_backend = Cps
);
regex!(
    SeparatorCps,
    r"(?:(\w+)[:=](\w+))END",
    dialect = Rust,
    force_backend = Cps
);
regex!(
    AssignmentCountCps,
    r#"(\w+)=(?:"([^"]+)"|(\S+))END"#,
    dialect = Rust,
    force_operation = CountCps
);
regex!(
    SeparatorCountCps,
    r"(?:(\w+)[:=](\w+))END",
    dialect = Rust,
    force_operation = CountCps
);

type Spans = fn(&str) -> Vec<(usize, usize)>;
type CaptureSpans = Vec<Vec<Option<(usize, usize)>>>;
type Case = (
    &'static str,
    fn(&str) -> usize,
    Spans,
    fn(&str) -> CaptureSpans,
);

#[expect(
    clippy::too_many_lines,
    reason = "the test keeps its table fixture and all dependent assertions together"
)]
pub(crate) fn bounded_oracle_screens() -> usize {
    macro_rules! case {
        ($regex:ident, $pattern:literal, $groups:literal) => {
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
                        .map(|caps| {
                            (0..$groups)
                                .map(|group| caps.get(group).map(|m| (m.start(), m.end())))
                                .collect()
                        })
                        .collect()
                },
            )
        };
    }
    let cases: [Case; 8] = [
        case!(Assignment, r#"(\w+)=(?:"([^"]+)"|(\S+))END"#, 4),
        case!(Separator, r"(?:(\w+)[:=](\w+))END", 3),
        case!(AssignmentNfa, r#"(\w+)=(?:"([^"]+)"|(\S+))END"#, 4),
        case!(SeparatorNfa, r"(?:(\w+)[:=](\w+))END", 3),
        case!(AssignmentCps, r#"(\w+)=(?:"([^"]+)"|(\S+))END"#, 4),
        case!(SeparatorCps, r"(?:(\w+)[:=](\w+))END", 3),
        case!(AssignmentCountCps, r#"(\w+)=(?:"([^"]+)"|(\S+))END"#, 4),
        case!(SeparatorCountCps, r"(?:(\w+)[:=](\w+))END", 3),
    ];
    let alphabet = ["a", "=", ":", "\"", " ", "é", "\u{301}", "😃"];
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
            let expected: CaptureSpans = reference
                .captures_iter(text)
                .map(|caps| {
                    (0..reference.captures_len())
                        .map(|group| caps.get(group).map(|m| (m.start(), m.end())))
                        .collect()
                })
                .collect();
            assert_eq!(captures(text), expected, "Captures {pattern} on {text:?}");
            screens += 1;
        };
        for len in 0..=3 {
            for mut index in 0..alphabet.len().pow(len) {
                let mut text = String::new();
                for _ in 0..len {
                    text.push_str(alphabet[index % alphabet.len()]);
                    index /= alphabet.len();
                }
                check(&text);
                check(&format!("{text}END"));
                check(&format!("{text}=aEND"));
                check(&format!("{text}=\"é\"END"));
                check(&format!("{text}:éEND"));
            }
        }
        for text in [
            "name=valueEND",
            "name=\"value\"END",
            "name:valueEND",
            "é\u{301}=êEND",
            "é\u{301}:êEND",
            "a=\"é😃\"END b=êEND",
            "a=xEND b:yEND",
            "a==END",
            "a=:END",
            "a=\"\"END",
            "a=\"xEND",
            "a=xENDEND",
            "a=xEND\nb=\"y\"END",
            "😃=xEND",
            "END",
            "a=x",
        ] {
            check(text);
        }
        for bytes in [256, 257, 4095, 4096, 4097, 8192] {
            for suffix in ["=xEND", "=\"é\"END", ":xEND", "END"] {
                let text = format!("{}{suffix}", "a".repeat(bytes - suffix.len()));
                assert_eq!(text.len(), bytes);
                check(&text);
            }
            check(&format!("{}a=xEND b:yEND", "😃 ".repeat(bytes / 5)));
            check(&"a=xEND b:yEND ".repeat(bytes / 13));
        }
    }
    screens
}

#[test]
fn banded_count_preserves_primary_spans_and_all_capture_groups() {
    assert_eq!(bounded_oracle_screens(), 23_816);
}
