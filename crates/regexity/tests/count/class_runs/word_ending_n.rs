#![allow(missing_docs, reason = "test code")]

use core::iter;

use regexity::{Regex, regex};

regex!(WordEndingN, r"\b\w+n\b", dialect = Rust);

#[test]
fn boundary_word_suffix_matches_reference_across_unicode_and_offsets() {
    let reference = regex::Regex::new(r"\b\w+n\b")
        .expect("test fixture must compile or produce the expected match");
    for haystack in [
        "",
        "n",
        "nn",
        "an",
        "anew",
        "alphan",
        "an n",
        "on n",
        "a_n",
        "a'na_n",
        "an\u{0301} en",
        "e\u{0301}n",
        "éæn",
        "a\u{200c}n",
        "a\u{200d}n",
        "an\u{200d}",
        "\u{0301}n",
        "an 1n\n💡n",
        "antonn\nin",
    ] {
        assert_eq!(
            WordEndingN.count(haystack),
            reference.find_iter(haystack).count(),
            "{haystack:?}"
        );
        assert_eq!(
            WordEndingN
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
                WordEndingN.is_match_at(haystack, from),
                reference.is_match_at(haystack, from),
                "{haystack:?} from={from}"
            );
            assert_eq!(
                WordEndingN.find_at(haystack, from).map(|m| m.range()),
                reference.find_at(haystack, from).map(|m| m.range()),
                "{haystack:?} from={from}"
            );
            assert_eq!(
                WordEndingN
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
