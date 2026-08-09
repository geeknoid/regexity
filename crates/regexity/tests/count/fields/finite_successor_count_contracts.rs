#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};
use regexity_macros_impl::{RegexBuilder, dialect::Dialect};

regex!(OptionalPlural, r"(detail|internal)s?$", dialect = Python);
regex!(SendRecord, r"send\s*\[\s*(\S+)\s+(\d+)\s*\]", dialect = Go);
regex!(AdrenoModel, r"adreno[-_](\d+)", dialect = Rust);

fn assert_oracle(matcher: &impl Regex, pattern: &str, text: &str) {
    let reference = regex::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match");
    let expected: Vec<_> = reference
        .find_iter(text)
        .map(|m| (m.start(), m.end()))
        .collect();
    let actual: Vec<_> = matcher
        .find_iter(text)
        .map(|m| (m.start(), m.end()))
        .collect();
    assert_eq!(matcher.count(text), expected.len(), "{pattern}: {text:?}");
    assert_eq!(actual, expected, "{pattern}: {text:?}");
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
    assert_eq!(actual, expected, "{pattern}: {text:?}");
}

#[test]
fn python_bounded_suffix_count_is_zero_or_one_with_exact_final_newline_semantics() {
    for padding in [String::new(), "x".repeat(12), "\u{e9}".repeat(2048)] {
        for (suffix, expected, captured) in [
            ("", 0, None),
            ("detail", 1, Some("detail")),
            ("details", 1, Some("detail")),
            ("internal", 1, Some("internal")),
            ("internals", 1, Some("internal")),
            ("detail\n", 1, Some("detail")),
            ("internals\n", 1, Some("internal")),
            ("detail\n\n", 0, None),
            ("detail\r\n", 0, None),
            ("detail\u{2028}", 0, None),
            ("detail!", 0, None),
            ("DETAIL", 0, None),
            ("detail internal", 1, Some("internal")),
            ("detail\ninternal\n", 1, Some("internal")),
        ] {
            let text = format!("{padding}{suffix}");
            assert_eq!(OptionalPlural.count(&text), expected, "{text:?}");
            assert_eq!(
                OptionalPlural.find_iter(&text).count(),
                expected,
                "{text:?}"
            );
            assert_eq!(
                OptionalPlural.captures_iter(&text).count(),
                expected,
                "{text:?}"
            );
            assert_eq!(
                OptionalPlural
                    .captures(&text)
                    .and_then(|caps| caps.get(1))
                    .map(|m| m.as_str()),
                captured,
                "{text:?}"
            );
        }
    }
}

fn assert_dispatch_oracle(
    matcher: &impl Regex,
    name: &str,
    pattern: &str,
    dialect: Dialect,
    samples: &[&str],
) {
    let facts = RegexBuilder::new(name, pattern)
        .dialect(dialect)
        .codegen_facts()
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(facts.operations.find().dispatch.density_probe, None);
    // A single-backend dispatch has no boundary, so the samples are padded
    // across the short band's usual limit instead.
    let threshold = facts
        .operations
        .find()
        .dispatch
        .thresholds()
        .next()
        .map_or(256, |threshold| {
            usize::try_from(threshold)
                .expect("test fixture must compile or produce the expected match")
        });
    for sample in samples {
        assert_oracle(matcher, pattern, sample);
        for bytes in [threshold - 1, threshold, threshold + 1] {
            assert!(bytes >= sample.len());
            let text = format!("{}{sample}", "x".repeat(bytes - sample.len()));
            assert_eq!(text.len(), bytes);
            assert_oracle(matcher, pattern, &text);
        }
    }
}

#[test]
fn send_record_count_and_captures_agree_across_the_actual_dispatch_boundary() {
    assert_dispatch_oracle(
        &SendRecord,
        "SendRecord",
        r"send\s*\[\s*(\S+)\s+(\d+)\s*\]",
        Dialect::Go,
        &[
            "",
            "send",
            "send[]",
            "send[item 12]",
            "send [ item 12 ]",
            "send[\u{e9} 12]",
            "send[item x]",
            "send[item 12",
            "send[item12]",
            "send[x 1]send[y 2]",
            "send[bad x]send[good 2]",
            "send[x 1]\nsend[y 2]",
        ],
    );
}

#[test]
fn adreno_count_and_captures_agree_across_the_actual_dispatch_boundary() {
    assert_dispatch_oracle(
        &AdrenoModel,
        "AdrenoModel",
        r"adreno[-_](\d+)",
        Dialect::Rust,
        &[
            "",
            "adreno",
            "adreno-",
            "adreno-x",
            "adreno-12",
            "adreno_34",
            "adreno-\u{660}\u{661}",
            "adreno-1adreno_2",
            "adreno-xadreno_2",
            "\u{e9}adreno-12",
        ],
    );
}
