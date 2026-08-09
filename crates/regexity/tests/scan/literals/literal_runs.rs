#![allow(missing_docs, reason = "test code")]

use core::iter;

use regexity::{Regex, regex};

regex!(TwoNames, "Sherlock|Holmes", dialect = Rust);
regex!(ThreeNames, "Sherlock|Holmes|Watson", dialect = Rust);
regex!(NameTailRuns, "Sher[a-z]+|Hol[a-z]+", dialect = Rust);
regex!(NameSpaceSuffix, r"Sherlock\s+Holmes", dialect = Rust);

fn check_parity<R: Regex<str>>(ours: &R, pattern: &str) {
    let reference = regex::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match");
    for haystack in [
        "",
        "Sherlock Holmes Watson SHERLOCK HOLMES",
        "Sherlock\nHolmes Sherlock\u{2003}Holmes",
        "Sherlock  Holmes Sherlock \u{00a0}Holmes",
        "SherlockHolmesWatson HolmesSherlock",
        "Shera Hola Sher Hol Sher123 Hol-abc",
        "Sherlock Holmes\u{17f} \u{17f}herlock Hol\u{212a}es",
    ] {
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
        assert_eq!(
            ours.count(haystack),
            reference.find_iter(haystack).count(),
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
fn literal_runs_keep_regex_priority_and_unicode_class_parity() {
    check_parity(&TwoNames, "Sherlock|Holmes");
    check_parity(&ThreeNames, "Sherlock|Holmes|Watson");
    check_parity(&NameTailRuns, "Sher[a-z]+|Hol[a-z]+");
    check_parity(&NameSpaceSuffix, r"Sherlock\s+Holmes");
}
