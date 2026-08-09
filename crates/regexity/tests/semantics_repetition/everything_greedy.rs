#![allow(missing_docs, reason = "test code")]

use core::iter;

use regexity::{Regex, regex};

regex!(EverythingGreedy, ".*", dialect = Rust);
regex!(EverythingGreedyNl, "(?s).*", dialect = Rust);

fn check_parity<R: Regex<str>>(ours: &R, pattern: &str) {
    let reference = regex::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match");
    for haystack in [
        "",
        "abc",
        "\n",
        "a\n",
        "\na",
        "a\n\nb\n",
        "a\r\nb",
        "\r",
        "é中\nβ",
        "a\u{0301}\n💡",
    ] {
        assert_eq!(
            ours.count(haystack),
            reference.find_iter(haystack).count(),
            "{pattern} {haystack:?}"
        );
        assert_eq!(
            ours.find_iter(haystack)
                .map(|matched| matched.range())
                .collect::<Vec<_>>(),
            reference
                .find_iter(haystack)
                .map(|matched| matched.range())
                .collect::<Vec<_>>(),
            "{pattern} {haystack:?}"
        );
        for from in haystack
            .char_indices()
            .map(|(index, _)| index)
            .chain(iter::once(haystack.len()))
        {
            assert_eq!(
                ours.is_match_at(haystack, from),
                reference.is_match_at(haystack, from),
                "{pattern} {haystack:?} from={from}"
            );
            assert_eq!(
                ours.find_at(haystack, from).map(|matched| matched.range()),
                reference
                    .find_at(haystack, from)
                    .map(|matched| matched.range()),
                "{pattern} {haystack:?} from={from}"
            );
            assert_eq!(
                ours.captures_at(haystack, from)
                    .map(|captures| captures.overall().range()),
                reference
                    .captures_at(haystack, from)
                    .map(|captures| captures
                        .get(0)
                        .expect("test fixture must compile or produce the expected match")
                        .range()),
                "{pattern} {haystack:?} from={from}"
            );
        }
    }
}

#[test]
fn greedy_wildcard_preserves_empty_match_enumeration_and_unicode_spans() {
    check_parity(&EverythingGreedy, ".*");
    check_parity(&EverythingGreedyNl, "(?s).*");
}
