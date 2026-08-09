#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

regex!(MixedUtf8Ascii, r"⸻|%E2%B8%BB", dialect = Python);
regex!(SharedPrefixSuffix, r"\*\.(?:js|css)", dialect = Rust);
regex!(SmallAsciiClass, r"jap[ao]n", dialect = Rust);
regex!(PriorityOverlap, r"ab|a", dialect = Rust);

fn assert_count_parity<R: Regex>(compiled: R, pattern: &str, haystacks: &[&str]) {
    let reference = regex::Regex::new(pattern).unwrap();
    for haystack in haystacks {
        assert_eq!(
            compiled.count(haystack),
            reference.find_iter(haystack).count(),
            "{pattern:?} on {haystack:?}"
        );
    }
}

#[test]
fn finite_small_literal_sets_match_reference_counts() {
    let dense_percent_misses = "%E2%B8%BA".repeat(4_096);
    let dense_prefix_misses = "*.jsx *.csx ".repeat(4_096);
    let dense_class_misses = "japxn japanx japon ".repeat(4_096);

    assert_count_parity(
        MixedUtf8Ascii,
        r"⸻|%E2%B8%BB",
        &[
            "",
            "⸻",
            "%E2%B8%BB",
            "⸻%E2%B8%BB⸻",
            "%E2%B8%BA%E2%B8%BB",
            dense_percent_misses.as_str(),
        ],
    );
    assert_count_parity(
        SharedPrefixSuffix,
        r"\*\.(?:js|css)",
        &[
            "",
            "*.js",
            "*.css",
            "*.js*.css",
            "**.js *.jsx *.css",
            dense_prefix_misses.as_str(),
        ],
    );
    assert_count_parity(
        SmallAsciiClass,
        r"jap[ao]n",
        &[
            "",
            "japan",
            "japon",
            "japanjapon",
            "japxn japanx japon",
            dense_class_misses.as_str(),
        ],
    );
}

#[test]
fn finite_literal_find_preserves_branch_priority() {
    assert_eq!(
        PriorityOverlap.find("ab").map(|matched| matched.as_str()),
        Some("ab")
    );
    assert_eq!(
        MixedUtf8Ascii
            .find("%E2%B8%BB⸻")
            .map(|matched| matched.as_str()),
        Some("%E2%B8%BB")
    );
}
