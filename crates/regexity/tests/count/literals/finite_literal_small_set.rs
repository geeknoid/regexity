#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

regex!(MixedUtf8Ascii, r"⸻|%E2%B8%BB", dialect = Python);
regex!(SharedPrefixSuffix, r"\*\.(?:js|css)", dialect = Rust);
regex!(SmallAsciiClass, r"jap[ao]n", dialect = Rust);
regex!(PriorityOverlap, r"ab|a", dialect = Rust);
regex!(DisjointClassPairs, r"[aceg]|z{2}", dialect = Rust);
regex!(DisjointClassWidths, r"[02468]{2}|q{3}", dialect = Rust);
regex!(DisjointEqualWidths, r"[aceg]{2}|[02468]{2}", dialect = Rust);
regex!(DisjointLongWidth, r"[aceg]|z{40}", dialect = Rust);
regex!(DisjointCaptured, r"([aceg])|(z{2})", dialect = Rust);
regex!(OverlappingClasses, r"[a-d]{2}|[c-f]", dialect = Rust);

#[expect(
    clippy::needless_pass_by_value,
    reason = "the fixture helper accepts owned inputs to keep matcher and builder call sites uniform"
)]
fn assert_count_parity<R: Regex>(compiled: R, pattern: &str, haystacks: &[&str]) {
    let reference = regex::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match");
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

#[expect(
    clippy::needless_pass_by_value,
    reason = "the fixture helper accepts owned inputs to keep matcher and builder call sites uniform"
)]
fn assert_disjoint_counts<R: Regex>(compiled: R, pattern: &str) {
    let reference = regex::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match");
    let check = |text: &str| {
        assert_eq!(
            compiled.count(text),
            reference.find_iter(text).count(),
            "{pattern:?} on {text:?}"
        );
    };
    let alphabet = ['a', 'z', '0', 'q', 'λ'];
    for len in 0..=5 {
        for mut spelling in 0..alphabet.len().pow(len) {
            let mut text = String::new();
            for _ in 0..len {
                text.push(alphabet[spelling % alphabet.len()]);
                spelling /= alphabet.len();
            }
            check(&text);
        }
    }
    for len in 0..=96 {
        check(&format!("λ{}!aceg02468qqq", "z".repeat(len)));
        check(&format!("{}λ{}", "02468".repeat(len), "q".repeat(len)));
    }
}

#[test]
fn disjoint_class_counts_match_ordered_search_across_runs_and_utf8() {
    assert_disjoint_counts(DisjointClassPairs, r"[aceg]|z{2}");
    assert_disjoint_counts(DisjointClassWidths, r"[02468]{2}|q{3}");
    assert_disjoint_counts(DisjointEqualWidths, r"[aceg]{2}|[02468]{2}");
    assert_disjoint_counts(DisjointLongWidth, r"[aceg]|z{40}");
    assert_disjoint_counts(DisjointCaptured, r"([aceg])|(z{2})");
    assert_disjoint_counts(OverlappingClasses, r"[a-d]{2}|[c-f]");
}
