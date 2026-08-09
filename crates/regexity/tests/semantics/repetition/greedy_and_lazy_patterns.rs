#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

const GREEDY_CAPTURED_PREFIX_PATTERN: &str = r"(.+)\[([^\]]+)\]\.?(.*)$";
const LAZY_CAPTURED_RUN_PATTERN: &str = r"([a-z]+?){1}";
const QUOTED_TEXT_PATTERN: &str = r#"["'“”‘’][^"'“”‘’]*["'“”‘’]"#;

regex!(
    GreedyCapturedPrefix,
    r"(.+)\[([^\]]+)\]\.?(.*)$",
    dialect = Rust
);
regex!(LazyCapturedRun, r"([a-z]+?){1}", dialect = Rust);
regex!(QuotedText, r#"["'“”‘’][^"'“”‘’]*["'“”‘’]"#, dialect = Rust);

#[expect(
    clippy::single_range_in_vec_init,
    reason = "the expected value contains one match range rather than the range's individual indices"
)]
#[test]
fn greedy_captured_prefix_matches_the_original_pattern_text() {
    let reference = regex::Regex::new(GREEDY_CAPTURED_PREFIX_PATTERN)
        .expect("test fixture must compile or produce the expected match");
    let expected = reference
        .find_iter(GREEDY_CAPTURED_PREFIX_PATTERN)
        .map(|matched| matched.range())
        .collect::<Vec<_>>();
    let actual = GreedyCapturedPrefix
        .find_iter(GREEDY_CAPTURED_PREFIX_PATTERN)
        .map(|matched| matched.range())
        .collect::<Vec<_>>();

    assert_eq!(expected, [0..GREEDY_CAPTURED_PREFIX_PATTERN.len()]);
    assert_eq!(actual, expected);
}

#[test]
fn explicit_single_repeat_preserves_lazy_inner_enumeration() {
    let reference = regex::Regex::new(LAZY_CAPTURED_RUN_PATTERN)
        .expect("test fixture must compile or produce the expected match");

    for haystack in ["abc", "abc xyz", "aaaaaaaa", "123abc456def"] {
        let expected = reference
            .find_iter(haystack)
            .map(|matched| matched.range())
            .collect::<Vec<_>>();
        let actual = LazyCapturedRun
            .find_iter(haystack)
            .map(|matched| matched.range())
            .collect::<Vec<_>>();

        assert_eq!(actual, expected, "{haystack:?}");
        assert!(actual.iter().all(|range| range.len() == 1), "{haystack:?}");
    }
}

#[test]
fn mixed_quote_delimiters_enumerate_every_non_overlapping_match() {
    let reference = regex::Regex::new(QUOTED_TEXT_PATTERN)
        .expect("test fixture must compile or produce the expected match");

    for haystack in [
        QUOTED_TEXT_PATTERN,
        r#""one" 'two' “three” ‘four’"#,
        r#"prefix "one" middle 'two' suffix"#,
    ] {
        let expected = reference
            .find_iter(haystack)
            .map(|matched| matched.range())
            .collect::<Vec<_>>();
        let actual = QuotedText
            .find_iter(haystack)
            .map(|matched| matched.range())
            .collect::<Vec<_>>();

        assert_eq!(actual, expected, "{haystack:?}");
    }

    assert_eq!(QuotedText.count(r#""one" 'two' “three” ‘four’"#), 4);
}
