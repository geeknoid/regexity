#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

regex!(GreedyClassSuffix, "[a-zA-Z]+ing", dialect = Rust);
regex!(
    WordSpaceMarkerBetween,
    r"\w+\s+Holmes\s+\w+",
    dialect = Rust
);

fn check_parity<R: Regex<str>>(ours: &R, pattern: &str) {
    let reference = regex::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match");
    for haystack in [
        "",
        "ing inging singing singingbird singinging",
        "ainging Xinging2 zing_king \u{017f}ing",
        "aingb ingingx aingingenious",
        "Sherlock Holmes Watson Sherlock  Holmes and",
        "Émile\u{2003}Holmes\u{00a0}Watson",
        "Straße\nHolmes\tſally",
        "Holmes\u{2003}Holmes\u{2003}Holmes Sherlock Holmes",
        "xHolmes Holmes yHolmes y",
    ] {
        assert_eq!(
            ours.count(haystack),
            reference.find_iter(haystack).count(),
            "{pattern} count {haystack:?}"
        );
        assert_eq!(
            ours.find_iter(haystack)
                .map(|matched| matched.range())
                .collect::<Vec<_>>(),
            reference
                .find_iter(haystack)
                .map(|matched| matched.range())
                .collect::<Vec<_>>(),
            "{pattern} spans {haystack:?}"
        );
        for from in haystack
            .char_indices()
            .map(|(offset, _)| offset)
            .chain([haystack.len()])
        {
            assert_eq!(
                ours.find_at(haystack, from).map(|matched| matched.range()),
                reference
                    .find_at(haystack, from)
                    .map(|matched| matched.range()),
                "{pattern} find {haystack:?} from={from}"
            );
            assert_eq!(
                ours.is_match_at(haystack, from),
                reference.is_match_at(haystack, from),
                "{pattern} is_match {haystack:?} from={from}"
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
                "{pattern} captures {haystack:?} from={from}"
            );
        }
    }
}

#[test]
fn suffix_and_boundary_scanners_match_regex() {
    check_parity(&GreedyClassSuffix, "[a-zA-Z]+ing");
    check_parity(&WordSpaceMarkerBetween, r"\w+\s+Holmes\s+\w+");
}
