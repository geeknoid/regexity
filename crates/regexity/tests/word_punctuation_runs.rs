#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

const PATTERN: &str = r"\w+|[^\w\s]+";

regex!(WordPunctuation, r"\w+|[^\w\s]+", dialect = Rust);

#[test]
fn word_and_punctuation_runs_preserve_boundaries() {
    let reference = regex::Regex::new(PATTERN).unwrap();
    for haystack in [
        "",
        " ",
        "abc",
        "abc-def",
        "abc-123 xyz",
        "$-_",
        "é中⚡β",
        "é\u{2003}--",
        "a\u{0301}.b",
        "Hello, 世界!\n",
    ] {
        assert_eq!(
            WordPunctuation.count(haystack),
            reference.find_iter(haystack).count(),
            "{haystack:?}"
        );
        assert_eq!(
            WordPunctuation
                .find_iter(haystack)
                .map(|m| m.range())
                .collect::<Vec<_>>(),
            reference
                .find_iter(haystack)
                .map(|m| m.range())
                .collect::<Vec<_>>(),
            "{haystack:?}"
        );
        for from in haystack
            .char_indices()
            .map(|(index, _)| index)
            .chain(core::iter::once(haystack.len()))
        {
            assert_eq!(
                WordPunctuation.is_match_at(haystack, from),
                reference.is_match_at(haystack, from),
                "{haystack:?} from={from}"
            );
            assert_eq!(
                WordPunctuation.find_at(haystack, from).map(|m| m.range()),
                reference.find_at(haystack, from).map(|m| m.range()),
                "{haystack:?} from={from}"
            );
        }
    }
}
