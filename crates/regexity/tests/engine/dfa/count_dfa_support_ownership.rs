#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex, regexes};

regex!(Equal, r"=([0-9A-F]{2})", dialect = Rust);
regex!(
    EqualCountDfa,
    r"=([0-9A-F]{2})",
    dialect = Rust,
    force_operation = CountDfa
);
regex!(
    EqualCountCps,
    r"=([0-9A-F]{2})",
    dialect = Rust,
    force_operation = CountCps
);
regex!(
    EqualOnePass,
    r"=([0-9A-F]{2})",
    dialect = Rust,
    force_backend = OnePass
);
regex!(
    EqualNfa,
    r"=([0-9A-F]{2})",
    dialect = Rust,
    force_backend = Nfa
);
regex!(Percent, r"%([0-9A-F]{2})", dialect = Rust);
regex!(
    PercentCountDfa,
    r"%([0-9A-F]{2})",
    dialect = Rust,
    force_operation = CountDfa
);
regex!(
    PercentOnePass,
    r"%([0-9A-F]{2})",
    dialect = Rust,
    force_backend = OnePass
);
regex!(
    PercentNfa,
    r"%([0-9A-F]{2})",
    dialect = Rust,
    force_backend = Nfa
);
regex!(PercentLetter, r"%([%sdifoOc])", dialect = Rust);
regex!(Hyphen, r"-([a-z])", dialect = Rust);
regex!(CasePair, r"([a-z])'([A-Z])", dialect = Rust);
regex!(BranchSuffix, r"-(dev|beta|rc)(?:[.-]|$)", dialect = Rust);
regex!(NullableHex, r"=([0-9A-F]{0,2})", dialect = Rust);
regex!(Nullable, r"([A-F]{0,2})", dialect = Rust);
regex!(UnicodeWord, r"=(\w{2})", dialect = Rust);
regex!(EqualBytes, r"=([0-9A-F]{2})", bytes, dialect = Rust);
regex!(
    EqualBytesCountDfa,
    r"=([0-9A-F]{2})",
    bytes,
    dialect = Rust,
    force_operation = CountDfa
);
regex!(
    EqualBytesNfa,
    r"=([0-9A-F]{2})",
    bytes,
    dialect = Rust,
    force_backend = Nfa
);
regex!(NullableBytes, r"(?-u:([A-F]{0,2}))", bytes, dialect = Rust);
regex!(
    EqualIsMatchDfa,
    r"=([0-9A-F]{2})",
    dialect = Rust,
    force_operation = IsMatchDfa
);
regexes! {
    EqualShared, r"=([0-9A-F]{2})", dialect = Rust;
    EqualSharedSibling, r"=([0-9A-F]{2})", dialect = Rust;
}

type Spans = Vec<(usize, usize)>;
type Captures = Vec<Vec<Option<(usize, usize)>>>;
type StringCase = (
    &'static str,
    fn(&str) -> usize,
    fn(&str) -> bool,
    fn(&str) -> Spans,
    fn(&str) -> Captures,
);
type ByteCase = (
    &'static str,
    fn(&[u8]) -> usize,
    fn(&[u8]) -> bool,
    fn(&[u8]) -> Spans,
    fn(&[u8]) -> Captures,
);

fn samples() -> Vec<String> {
    let alphabet = ["=", "%", "0", "A", "x", "é", "\n"];
    let mut result = Vec::new();
    for len in 0..=4 {
        for mut ordinal in 0..alphabet.len().pow(len) {
            let mut text = String::new();
            for _ in 0..len {
                text.push_str(alphabet[ordinal % alphabet.len()]);
                ordinal /= alphabet.len();
            }
            result.push(text);
        }
    }
    result.extend([
        "=00=AF".to_owned(),
        "=AG".to_owned(),
        "%00".to_owned(),
        "%%".to_owned(),
        "-a =éé".to_owned(),
        "é=AF🙂%AA\u{301}".to_owned(),
        "\n=01\r%=FF".to_owned(),
    ]);
    for len in [256, 257, 4095, 4096, 4097, 8192, 65_536] {
        result.push(format!("{}=AF", "~".repeat(len - 3)));
        let dense = "=AF%AA -a".repeat(len / 9 + 1);
        result.push(dense[..len].to_owned());
        let mut unicode = "é~".repeat((len - 3) / 3);
        unicode.push_str(&"~".repeat(len - 3 - unicode.len()));
        unicode.push_str("=AF");
        assert_eq!(unicode.len(), len);
        result.push(unicode);
    }
    result
}

macro_rules! case {
    ($name:ident, $pattern:literal, $groups:literal) => {
        (
            $pattern,
            |text| $name.count(text),
            |text| $name.is_match(text),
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

pub(crate) fn bounded_string_screens() -> usize {
    let cases: [StringCase; 19] = [
        case!(Equal, r"=([0-9A-F]{2})", 2),
        case!(EqualCountDfa, r"=([0-9A-F]{2})", 2),
        case!(EqualCountCps, r"=([0-9A-F]{2})", 2),
        case!(EqualOnePass, r"=([0-9A-F]{2})", 2),
        case!(EqualNfa, r"=([0-9A-F]{2})", 2),
        case!(Percent, r"%([0-9A-F]{2})", 2),
        case!(PercentCountDfa, r"%([0-9A-F]{2})", 2),
        case!(PercentOnePass, r"%([0-9A-F]{2})", 2),
        case!(PercentNfa, r"%([0-9A-F]{2})", 2),
        case!(PercentLetter, r"%([%sdifoOc])", 2),
        case!(Hyphen, r"-([a-z])", 2),
        case!(CasePair, r"([a-z])'([A-Z])", 3),
        case!(BranchSuffix, r"-(dev|beta|rc)(?:[.-]|$)", 2),
        case!(NullableHex, r"=([0-9A-F]{0,2})", 2),
        case!(Nullable, r"([A-F]{0,2})", 2),
        case!(UnicodeWord, r"=(\w{2})", 2),
        case!(EqualIsMatchDfa, r"=([0-9A-F]{2})", 2),
        case!(EqualShared, r"=([0-9A-F]{2})", 2),
        case!(EqualSharedSibling, r"=([0-9A-F]{2})", 2),
    ];
    let samples = samples();
    let mut screens = 0;
    for (pattern, count, is_match, spans, captures) in cases {
        let reference = regex::Regex::new(pattern)
            .expect("test fixture must compile or produce the expected match");
        for text in &samples {
            let expected: Spans = reference
                .find_iter(text)
                .map(|m| (m.start(), m.end()))
                .collect();
            assert_eq!(count(text), expected.len(), "Count {pattern} on {text:?}");
            assert_eq!(
                is_match(text),
                reference.is_match(text),
                "IsMatch {pattern} on {text:?}"
            );
            assert_eq!(spans(text), expected, "Find {pattern} on {text:?}");
            let expected: Captures = reference
                .captures_iter(text)
                .map(|caps| {
                    (0..reference.captures_len())
                        .map(|group| caps.get(group).map(|m| (m.start(), m.end())))
                        .collect()
                })
                .collect();
            assert_eq!(captures(text), expected, "Captures {pattern} on {text:?}");
            screens += 1;
        }
    }
    screens
}

pub(crate) fn bounded_byte_screens() -> usize {
    let cases: [ByteCase; 4] = [
        case!(EqualBytes, r"=([0-9A-F]{2})", 2),
        case!(EqualBytesCountDfa, r"=([0-9A-F]{2})", 2),
        case!(EqualBytesNfa, r"=([0-9A-F]{2})", 2),
        case!(NullableBytes, r"(?-u:([A-F]{0,2}))", 2),
    ];
    let mut samples: Vec<Vec<u8>> = samples().into_iter().map(String::into_bytes).collect();
    samples.extend([
        b"\xff=AF".to_vec(),
        b"=AF\x80=00".to_vec(),
        b"\xc3=AF".to_vec(),
        b"=\xffAF".to_vec(),
        b"\x80".to_vec(),
        b"=A\xffF".to_vec(),
        b"\x00=AF\xff=00\x00".to_vec(),
    ]);
    let mut screens = 0;
    for (pattern, count, is_match, spans, captures) in cases {
        let reference = regex::bytes::Regex::new(pattern)
            .expect("test fixture must compile or produce the expected match");
        for bytes in &samples {
            let expected: Spans = reference
                .find_iter(bytes)
                .map(|m| (m.start(), m.end()))
                .collect();
            assert_eq!(count(bytes), expected.len(), "Count {pattern} on {bytes:?}");
            assert_eq!(
                is_match(bytes),
                reference.is_match(bytes),
                "IsMatch {pattern} on {bytes:?}"
            );
            assert_eq!(spans(bytes), expected, "Find {pattern} on {bytes:?}");
            let expected: Captures = reference
                .captures_iter(bytes)
                .map(|caps| {
                    (0..reference.captures_len())
                        .map(|group| caps.get(group).map(|m| (m.start(), m.end())))
                        .collect()
                })
                .collect();
            assert_eq!(captures(bytes), expected, "Captures {pattern} on {bytes:?}");
            screens += 1;
        }
    }
    screens
}

#[test]
fn transplanted_count_keeps_its_support_and_preserves_string_operations() {
    assert_eq!(bounded_string_screens(), 53_751);
}

#[test]
fn transplanted_count_preserves_byte_operations_and_invalid_utf8() {
    assert_eq!(bounded_byte_screens(), 11_344);
}
