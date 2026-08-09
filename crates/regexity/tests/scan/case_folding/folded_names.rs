#![allow(missing_docs, reason = "test code")]

use core::iter;

use regexity::{Regex, regex};

regex!(FoldedHolmes, "Holmes", case_insensitive, dialect = Rust);
regex!(FoldedSherlock, "Sherlock", case_insensitive, dialect = Rust);
regex!(
    FoldedSherlockHolmes,
    "Sherlock Holmes",
    case_insensitive,
    dialect = Rust
);
regex!(
    FoldedLiteralNames,
    "Sherlock|Holmes|Watson",
    case_insensitive,
    dialect = Rust
);
regex!(
    FoldedPrefixRun,
    "Sher[a-z]+|Hol[a-z]+",
    case_insensitive,
    dialect = Rust
);

fn check_parity<R: Regex<str>>(ours: &R, pattern: &str) {
    let reference = regex::RegexBuilder::new(pattern)
        .case_insensitive(true)
        .build()
        .expect("test fixture must compile or produce the expected match");
    for haystack in [
        "",
        "holmes HOLMES HoLmEs",
        "Holmesſ HOLMEſ",
        "ſherlock SHERLOCK",
        "\u{17f}heR\u{212a} Hol\u{212a}",
        "Hol\u{212a}e\u{17f}",
        "Sher Hol",
        "Shera Hola",
        "Sher中 Holβ",
        "aHolmeS SHer_",
        "\u{212a} k K",
        "Hølmes Hоlmes",
        "Shera\u{301} Hola",
        "H\nolmes",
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
fn folded_name_search_matches_reference_with_unicode_variants() {
    check_parity(&FoldedHolmes, "Holmes");
    check_parity(&FoldedSherlock, "Sherlock");
    check_parity(&FoldedSherlockHolmes, "Sherlock Holmes");
    check_parity(&FoldedLiteralNames, "Sherlock|Holmes|Watson");
    check_parity(&FoldedPrefixRun, "Sher[a-z]+|Hol[a-z]+");
}
