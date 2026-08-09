#![allow(missing_docs, reason = "test code")]

use core::iter;

use regexity::{Regex, regex};

const PATTERN: &str = r"\A[a-z]\w*(?:::[a-z]\w*)*\z";

regex!(
    SegmentedWord,
    r"\A[a-z]\w*(?:::[a-z]\w*)*\z",
    dialect = Rust
);

#[test]
fn segmented_unicode_words_require_complete_anchored_fields() {
    let reference = regex::Regex::new(PATTERN)
        .expect("test fixture must compile or produce the expected match");
    for haystack in [
        "",
        "a",
        "abc",
        "a_b",
        "a:",
        "a::b",
        "a::b_c",
        "a::é",
        "aé::b",
        "a::b::c",
        "a::::b",
        "a::b\n",
        "A",
        "a b",
        "a::x\u{0301}",
    ] {
        assert_eq!(
            SegmentedWord.count(haystack),
            reference.find_iter(haystack).count(),
            "{haystack:?}"
        );
        for from in haystack
            .char_indices()
            .map(|(index, _)| index)
            .chain(iter::once(haystack.len()))
        {
            assert_eq!(
                SegmentedWord.is_match_at(haystack, from),
                reference.is_match_at(haystack, from),
                "{haystack:?} from={from}"
            );
            assert_eq!(
                SegmentedWord.find_at(haystack, from).map(|m| m.range()),
                reference.find_at(haystack, from).map(|m| m.range()),
                "{haystack:?} from={from}"
            );
            assert_eq!(
                SegmentedWord
                    .captures_at(haystack, from)
                    .map(|c| c.overall().range()),
                reference.captures_at(haystack, from).map(|c| c
                    .get(0)
                    .expect("test fixture must compile or produce the expected match")
                    .range()),
                "{haystack:?} from={from}"
            );
        }
    }
}
