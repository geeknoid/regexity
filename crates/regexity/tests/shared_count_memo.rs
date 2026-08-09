#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

regex!(Quadratic, r".*[^A-Z]|[A-Z]");
regex!(AmbiguousEmpty, r"(?:a?)*b|");
regex!(BroadSuffix, r".*[^A-Z]Z|.");
regex!(ByteBroadSuffix, r".*[^A-Z]Z|.", bytes);

#[test]
fn count_reuses_failures_without_changing_matches() {
    for haystack in [
        "",
        "A",
        "AAAA",
        "AAA!",
        "AAAA BBBB",
        "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA",
    ] {
        assert_eq!(
            Quadratic.count(haystack),
            Quadratic.find_iter(haystack).count(),
            "{haystack:?}"
        );
    }
}

#[test]
fn shared_failures_preserve_empty_match_progress() {
    for haystack in ["", "a", "aaaa", "aaab", "éa"] {
        assert_eq!(
            AmbiguousEmpty.count(haystack),
            AmbiguousEmpty.find_iter(haystack).count(),
            "{haystack:?}"
        );
    }
}

#[test]
fn broad_suffix_backtracking_preserves_order_and_unicode_boundaries() {
    let reference = regex::Regex::new(r".*[^A-Z]Z|.").unwrap();
    for haystack in ["", "AAAA", "AAA!Z", "AAéZ", "éZAA", "A!ZA?Z"] {
        let ours: Vec<_> = BroadSuffix
            .find_iter(haystack)
            .map(|found| found.range())
            .collect();
        let theirs: Vec<_> = reference
            .find_iter(haystack)
            .map(|found| found.range())
            .collect();
        assert_eq!(ours, theirs, "{haystack:?}");
        assert_eq!(BroadSuffix.count(haystack), theirs.len(), "{haystack:?}");
    }
}

#[test]
fn broad_suffix_backtracking_supports_byte_haystacks() {
    let reference = regex::bytes::RegexBuilder::new(r".*[^A-Z]Z|.")
        .unicode(false)
        .build()
        .unwrap();
    for haystack in [b"".as_slice(), b"AAAA", b"AAA!Z", b"AA\xffZ", b"\xffZAA"] {
        let ours: Vec<_> = ByteBroadSuffix
            .find_iter(haystack)
            .map(|found| found.range())
            .collect();
        let theirs: Vec<_> = reference
            .find_iter(haystack)
            .map(|found| found.range())
            .collect();
        assert_eq!(ours, theirs, "{haystack:?}");
        assert_eq!(
            ByteBroadSuffix.count(haystack),
            theirs.len(),
            "{haystack:?}"
        );
    }
}
