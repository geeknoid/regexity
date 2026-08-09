#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

regex!(Newlines, "\n|(\r\n)|\r", dialect = Rust);
regex!(
    NewlinesCps,
    "\n|(\r\n)|\r",
    dialect = Rust,
    force_backend = Cps
);
regex!(
    NewlinesCountCps,
    "\n|(\r\n)|\r",
    dialect = Rust,
    force_operation = CountCps
);
regex!(CapturedAscii, r"a|(baa)|b|c", dialect = Rust);
regex!(PlainAscii, r"a|baa|b|c", dialect = Rust);

type Spans = Vec<(usize, usize)>;
type Captures = Vec<Vec<Option<(usize, usize)>>>;
type Case = (
    &'static str,
    fn(&str) -> usize,
    fn(&str) -> Spans,
    fn(&str) -> Captures,
);

pub(crate) fn bounded_oracle_screens() -> usize {
    macro_rules! case {
        ($name:ident, $pattern:literal, $groups:literal) => {
            (
                $pattern,
                |text| $name.count(text),
                |text| {
                    $name
                        .find_iter(text)
                        .map(|m| (m.start(), m.end()))
                        .collect()
                },
                |text| {
                    $name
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
    let cases: [Case; 5] = [
        case!(Newlines, "\n|(\r\n)|\r", 2),
        case!(NewlinesCps, "\n|(\r\n)|\r", 2),
        case!(NewlinesCountCps, "\n|(\r\n)|\r", 2),
        case!(CapturedAscii, r"a|(baa)|b|c", 2),
        case!(PlainAscii, r"a|baa|b|c", 1),
    ];
    let mut samples = vec![String::new()];
    let mut frontier = vec![String::new()];
    for _ in 0..5 {
        let mut next = Vec::new();
        for prefix in frontier {
            for suffix in ["a", "b", "c", "\r", "\n"] {
                next.push(format!("{prefix}{suffix}"));
            }
        }
        samples.extend(next.iter().cloned());
        frontier = next;
    }
    samples.extend([
        "\n|(\r\n)|\r".to_owned(),
        "baa".to_owned(),
        "é\r\n🙂baa\u{301}a".to_owned(),
        format!("{}\r\nbaa", "x".repeat(512)),
        format!("{}\r\nbaa", "x".repeat(4097)),
        "\r\nbaa".repeat(1024),
    ]);
    let mut screens = 0;
    for (pattern, count, spans, captures) in cases {
        let reference = regex::Regex::new(pattern)
            .expect("test fixture must compile or produce the expected match");
        for text in &samples {
            let expected_spans: Spans = reference
                .find_iter(text)
                .map(|m| (m.start(), m.end()))
                .collect();
            assert_eq!(count(text), expected_spans.len(), "{pattern:?}: {text:?}");
            assert_eq!(spans(text), expected_spans, "{pattern:?}: {text:?}");
            let expected_captures: Captures = reference
                .captures_iter(text)
                .map(|caps| {
                    (0..reference.captures_len())
                        .map(|group| caps.get(group).map(|m| (m.start(), m.end())))
                        .collect()
                })
                .collect();
            assert_eq!(captures(text), expected_captures, "{pattern:?}: {text:?}");
            screens += 1;
        }
    }
    screens
}

fn ordered_find(patterns: &[&str], bytes: &[u8], from: usize) -> Option<(usize, usize, usize)> {
    for start in from..bytes.len() {
        for (id, pattern) in patterns.iter().enumerate() {
            if bytes[start..].starts_with(pattern.as_bytes()) {
                return Some((start, start + pattern.len(), id));
            }
        }
    }
    None
}

pub(crate) fn bounded_helper_screens() -> usize {
    let cases: [&[&str]; 8] = [
        &["\n", "\r\n", "\r"],
        &["a", "baa", "b"],
        &["a", "baa", "b", "c"],
        &["b", "abab", "ab"],
        &["é", "xé", "x"],
        &["a", "xa", "x", "a"],
        &["aaa", "aa", "b", "ab"],
        &["abcdef", "xabcdef", "x"],
    ];
    let mut samples = vec![String::new()];
    let mut frontier = vec![String::new()];
    for _ in 0..4 {
        let mut next = Vec::new();
        for prefix in frontier {
            for suffix in ["a", "b", "\r", "\n", "é"] {
                next.push(format!("{prefix}{suffix}"));
            }
        }
        samples.extend(next.iter().cloned());
        frontier = next;
    }
    samples.extend([
        "\n|(\r\n)|\r".to_owned(),
        "baa".to_owned(),
        "ba".to_owned(),
        "xé".to_owned(),
        "xabcdef".to_owned(),
        "xabcde".to_owned(),
        format!("{}\r\nbaa", "x".repeat(4097)),
        "\r\nbaa".repeat(1024),
    ]);
    let mut screens = 0;
    for patterns in cases {
        let set = regexity::_private::helpers::LiteralSet::new(patterns, false);
        for text in &samples {
            let bytes = text.as_bytes();
            let mut from = 0;
            let mut expected_count = 0;
            while let Some((_, end, _)) = ordered_find(patterns, bytes, from) {
                expected_count += 1;
                from = end;
            }
            assert_eq!(set.count(bytes), expected_count, "{patterns:?}: {text:?}");
            screens += 1;
            let offsets: Vec<usize> = if bytes.len() <= 256 {
                (0..=bytes.len() + 1).collect()
            } else {
                vec![0, 1, bytes.len() - 1, bytes.len(), bytes.len() + 1]
            };
            for from in offsets {
                let expected = ordered_find(patterns, bytes, from);
                assert_eq!(
                    set.find_pattern(bytes, from),
                    expected,
                    "{patterns:?}: {text:?} from={from}"
                );
                assert_eq!(
                    set.find(bytes, from),
                    expected.map(|(start, end, _)| (start, end)),
                    "{patterns:?}: {text:?} from={from}"
                );
                screens += 1;
            }
        }
    }
    screens
}

#[test]
fn literal_priority_overlap_matches_reference() {
    assert_eq!(bounded_oracle_screens(), 19_560);
}

#[test]
fn literal_helper_priority_matches_independent_ordered_byte_oracle() {
    assert_eq!(bounded_helper_screens(), 47_344);
}
