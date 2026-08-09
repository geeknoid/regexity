#![allow(missing_docs, reason = "test code")]

use core::iter;

use regexity::{Regex, regex};

regex!(BeforeHolmes, r"\w+\s+Holmes", dialect = Rust);

#[test]
fn suffix_search_preserves_unicode_words_whitespace_and_offsets() {
    let reference = regex::Regex::new(r"\w+\s+Holmes")
        .expect("test fixture must compile or produce the expected match");
    for haystack in [
        "",
        "Holmes",
        "Sherlock Holmes",
        "Sherlock \nHolmes",
        "Sherlock \u{b}Holmes",
        "αβ\u{2003}Holmes",
        "a\u{301}\tHolmes",
        "x Holmes Holmes",
        "x Holmes y Holmes",
        "a Holmes b \nHolmes",
        "a Holmex b Holmes",
        "é Holmes",
        "x HolmesHolmes",
        "x \u{2003}Holmes y Holmes",
    ] {
        assert_eq!(
            BeforeHolmes.count(haystack),
            reference.find_iter(haystack).count(),
            "{haystack:?}"
        );
        assert_eq!(
            BeforeHolmes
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
            .chain(iter::once(haystack.len()))
        {
            assert_eq!(
                BeforeHolmes.is_match_at(haystack, from),
                reference.is_match_at(haystack, from),
                "{haystack:?} from={from}"
            );
            assert_eq!(
                BeforeHolmes.find_at(haystack, from).map(|m| m.range()),
                reference.find_at(haystack, from).map(|m| m.range()),
                "{haystack:?} from={from}"
            );
            assert_eq!(
                BeforeHolmes
                    .captures_at(haystack, from)
                    .map(|caps| caps.overall().range()),
                reference.captures_at(haystack, from).map(|caps| caps
                    .get(0)
                    .expect("test fixture must compile or produce the expected match")
                    .range()),
                "{haystack:?} from={from}"
            );
        }
    }
}
