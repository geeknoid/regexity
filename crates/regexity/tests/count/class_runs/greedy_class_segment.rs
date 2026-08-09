#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

regex!(
    Filename,
    r"[\w./\\+@-]*[\w-]{2,}\.[A-Za-z][A-Za-z0-9]{0,7}",
    dialect = Rust
);
regex!(
    AsciiFilename,
    r"[A-Za-z0-9_./\\+@-]*[A-Za-z0-9_-]{2,}\.[A-Za-z][A-Za-z0-9]{0,7}",
    dialect = Rust
);
regex!(
    CapturedFilename,
    r"([\w./\\+@-]*)([\w-]{2,})\.([A-Za-z])([A-Za-z0-9]{0,7})",
    dialect = Rust
);
regex!(Simple, r"[ab.]*[ab]{2,}\.a[ab]{0,3}", dialect = Rust);
regex!(
    MarkerInRequired,
    r"[ab.X]*[ab.]{2,}\.a[ab]{0,3}",
    dialect = Rust
);
regex!(MarkerInFirst, r"[ab.]*[ab]{2,}\.[ab.][ab]*", dialect = Rust);
regex!(
    BoundedRequired,
    r"[ab.]*[ab]{2,3}\.a[ab]{0,3}",
    dialect = Rust
);
regex!(LazyRequired, r"[ab.X]*[ab.]{1,3}?\.a[ab]*?", dialect = Rust);
regex!(UnicodeMarker, r"[aé界]*[aé]{2,}界a[aé]*", dialect = Rust);
regex!(UnicodeSuffix, r"[aé.]*[aé]{2,}\.é[aé]{0,3}", dialect = Rust);
regex!(LazyPrefix, r"[ab.]*?[ab]{2,}\.a[ab]{0,3}", dialect = Rust);
regex!(OutsideTail, r"[ab.]*[ab]{2,}\.a[ ]?[ab]?", dialect = Rust);
regex!(
    PositivePrefix,
    r"[ab.]+[ab]{2,}\.a[ab]{0,3}",
    dialect = Rust
);
regex!(EndAnchored, r"[ab.]*[ab]{2,}\.a[ab]{0,3}$", dialect = Rust);
regex!(
    ClassOperations,
    r"[ab.&&[^b]]*[ab]{2,}\.a[ab]{0,3}",
    dialect = Rust
);
regex!(
    SimpleNfa,
    r"[ab.]*[ab]{2,}\.a[ab]{0,3}",
    dialect = Rust,
    force_backend = Nfa
);

#[expect(
    clippy::needless_pass_by_value,
    reason = "the fixture helper accepts owned inputs to keep matcher and builder call sites uniform"
)]
fn check<R: Regex>(matcher: R, samples: &[String]) -> usize {
    let pattern = matcher.as_str();
    let reference = regex::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match");
    for text in samples {
        let expected: Vec<_> = reference
            .find_iter(text)
            .map(|m| (m.start(), m.end()))
            .collect();
        assert_eq!(
            matcher.count(text),
            expected.len(),
            "Count {pattern} {text:?}"
        );
        assert_eq!(
            matcher.is_match(text),
            !expected.is_empty(),
            "IsMatch {pattern} {text:?}"
        );
        let actual: Vec<_> = matcher
            .find_iter(text)
            .map(|m| (m.start(), m.end()))
            .collect();
        assert_eq!(actual, expected, "Find {pattern} {text:?}");
        let expected: Vec<Vec<_>> = reference
            .captures_iter(text)
            .map(|caps| {
                (0..reference.captures_len())
                    .map(|group| caps.get(group).map(|m| (m.start(), m.end())))
                    .collect()
            })
            .collect();
        let actual: Vec<Vec<_>> = matcher
            .captures_iter(text)
            .map(|caps| {
                (0..reference.captures_len())
                    .map(|group| caps.get(group).map(|m| (m.start(), m.end())))
                    .collect()
            })
            .collect();
        assert_eq!(actual, expected, "Captures {pattern} {text:?}");
    }
    samples.len()
}

pub(crate) fn bounded_string_screens() -> usize {
    let alphabet = ["a", "b", ".", " ", "é", "界", "\u{301}", "1"];
    let mut samples = Vec::new();
    for length in 0..=4 {
        for mut index in 0..alphabet.len().pow(length) {
            let mut text = String::new();
            for _ in 0..length {
                text.push_str(alphabet[index % alphabet.len()]);
                index /= alphabet.len();
            }
            samples.push(text);
        }
    }
    for text in [
        "ab.aab.a",
        "ab.a!ab.a",
        "ab.a.bb.a",
        "ab.aaaaa.bb.a",
        "ab.a ab.a",
        "ab.a b.ab.a",
        "ab.a!a.a!ab.a",
        "..ab..a",
        "ab.aXXab.a",
        "X.aXX.a",
        "ab.a/ab.a",
        "ab.a+ab.a",
        "éé.éaa.é",
        "éé界aéé界a",
        "a\u{301}.a",
        "\u{301}\u{301}.a",
        "工具.abc工具.def",
        "aa.a aa.a aa.a",
        "ab.a\nab.a",
        "ab.a\0ab.a",
    ] {
        samples.push(text.to_owned());
    }
    for length in [0, 1, 2, 7, 112, 256, 257, 1024, 4096] {
        for text in [
            format!("{}.a", "a".repeat(length)),
            format!("{}.1", "a".repeat(length)),
            format!("{}.é", "é".repeat(length)),
            format!("{}界a", "é".repeat(length)),
            format!("{}ab.a!ab.a", ".".repeat(length)),
            format!("ab.{}ab.a", "a".repeat(length)),
            "ab.a!".repeat(length / 5 + 1),
            "ab.a.".repeat(length / 5 + 1),
        ] {
            samples.push(text);
        }
    }
    assert_eq!(Simple.count("ab.aab.a"), 1);
    assert_eq!(Simple.count("ab.a!ab.a"), 2);
    assert_eq!(LazyPrefix.count("ab.a.ab.a"), 2);
    assert_eq!(Filename.count("工具.abc工具.def"), 1);
    assert_eq!(Filename.count("a\u{301}.a"), 1);
    assert_eq!(UnicodeMarker.count("éé界aéé界a"), 1);
    assert_eq!(UnicodeSuffix.count("éé.éaa.é"), 1);
    check(Filename, &samples)
        + check(AsciiFilename, &samples)
        + check(CapturedFilename, &samples)
        + check(Simple, &samples)
        + check(MarkerInRequired, &samples)
        + check(MarkerInFirst, &samples)
        + check(BoundedRequired, &samples)
        + check(LazyRequired, &samples)
        + check(UnicodeMarker, &samples)
        + check(UnicodeSuffix, &samples)
        + check(LazyPrefix, &samples)
        + check(OutsideTail, &samples)
        + check(PositivePrefix, &samples)
        + check(EndAnchored, &samples)
        + check(ClassOperations, &samples)
        + check(SimpleNfa, &samples)
}

#[test]
fn greedy_prefix_counts_one_eligible_suffix_per_class_segment() {
    assert_eq!(bounded_string_screens(), 76_368);
}
