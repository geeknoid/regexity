#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

regex!(Quadratic, r".*[^A-Z]|[A-Z]");
regex!(AmbiguousEmpty, r"(?:a?)*b|");
regex!(BroadSuffix, r".*[^A-Z]Z|.");
regex!(ByteBroadSuffix, r".*[^A-Z]Z|.", bytes);
regex!(
    LazyLineSuffix,
    r"(?im)^([\s\S]+?)(?:\s+collate\s+([\w]+))?(?:\s+(asc|desc))?$"
);
regex!(
    OptionalPrefixSuffix,
    r"(?s)(.+ )?(?<preview>([a-z0-9]+-)+)?(?<chapter>[1-9][0-9]*)(?<section>[0-9a-z_.]*)( .*)?$"
);
regex!(
    OptionalAssignment,
    r"(?:(?P<kwname>[a-zA-Z_]\w*)\s*=(?=[^=]|$))?",
    dialect = Python
);
regex!(CapturedGreedySuffix, r"([^-]+)-(\d+[^-]*)(?:-(\d+[^-]*))?$");
regex!(BoundedEnd, r"[^;]$");
regex!(DashRun, r"-{3,}");
regex!(SlashRun, r"/+");
regex!(HorizontalSpaceRun, r"[ \t]{2,}");
regex!(LineSeparator, r"(?:\x0c|\n-{3,}\n|\n\* \* \*\n)");
regex!(
    UnboundedEnd,
    r"(?i)(?:^|[, ])\s*[A-Z]{2}\s*$",
    dialect = Rust
);
regex!(DottedVersion, r"\d+(\.\d+){1,2}", dialect = Rust);
regex!(
    BoundedDottedVersion,
    r"\b\d+(\.\d+)+(-\w+)?\b",
    dialect = Go
);
regex!(
    OptionalVersionPrefix,
    r"(?:PowerShell\s+)?(\d+\.\d+)",
    dialect = Go
);
regex!(Nanoseconds, r"([0-9]+(?:\.[0-9]+)?)ns", dialect = Python);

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
fn unbounded_single_byte_runs_count_greedy_matches() {
    for haystack in ["", "-", "---", "------", "x---y------z", "////x//"] {
        assert_eq!(DashRun.count(haystack), DashRun.find_iter(haystack).count());
        assert_eq!(
            SlashRun.count(haystack),
            SlashRun.find_iter(haystack).count()
        );
    }
}

#[test]
fn unbounded_small_ascii_runs_count_greedy_matches() {
    assert_count_parity(
        &HorizontalSpaceRun,
        r"[ \t]{2,}",
        ["", " ", "\t", " \t", "   ", "\t\t\t", "x \t y\t\tz"],
    );
}

#[test]
fn common_line_separators_count_nonoverlapping_matches() {
    assert_count_parity(
        &LineSeparator,
        r"(?:\x0c|\n-{3,}\n|\n\* \* \*\n)",
        [
            "",
            "\u{c}",
            "\n---\n",
            "\n* * *\n",
            "\n---\n---\n",
            "\n--\n\n****\n",
            "text\u{c}\n-----\ntext\n* * *\n",
        ],
    );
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
    let reference = regex::Regex::new(r".*[^A-Z]Z|.")
        .expect("test fixture must compile or produce the expected match");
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
        .expect("test fixture must compile or produce the expected match");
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

fn assert_count_parity(
    ours: &impl Regex<str>,
    pattern: &str,
    haystacks: impl IntoIterator<Item = &'static str>,
) {
    let reference = regex::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match");
    for haystack in haystacks {
        assert_eq!(
            ours.count(haystack),
            reference.find_iter(haystack).count(),
            "{pattern:?} on {haystack:?}"
        );
    }
}

#[test]
fn specialized_end_anchored_counts_preserve_find_results() {
    assert_count_parity(
        &LazyLineSuffix,
        r"(?im)^([\s\S]+?)(?:\s+collate\s+([\w]+))?(?:\s+(asc|desc))?$",
        ["", " ", "\n\n\n", "name collate utf8 desc", "a\nb\n"],
    );
    assert_count_parity(
        &OptionalPrefixSuffix,
        r"(?s)(.+ )?(?<preview>([a-z0-9]+-)+)?(?<chapter>[1-9][0-9]*)(?<section>[0-9a-z_.]*)( .*)?$",
        ["", "1", "prefix preview-12.3 tail", "ab01_- ", "x\n2_a"],
    );
}

#[test]
fn nullable_count_skips_impossible_nonempty_branch() {
    for haystack in [
        "",
        "aaaa",
        "ééé",
        "name=value",
        "a=b c=d",
        "not = = assignment",
    ] {
        assert_eq!(
            OptionalAssignment.count(haystack),
            OptionalAssignment.find_iter(haystack).count(),
            "{haystack:?}"
        );
    }
}

#[test]
fn captured_greedy_loop_uses_suffix_candidates() {
    assert_count_parity(
        &CapturedGreedySuffix,
        r"([^-]+)-(\d+[^-]*)(?:-(\d+[^-]*))?$",
        [
            "",
            "package-1",
            "package-1-build",
            "package-name-12",
            "package-name-12-build7",
            "package-name-not-a-version",
            "\n\n\n\n",
        ],
    );
}

#[test]
fn bounded_end_anchor_starts_near_the_end() {
    assert_count_parity(
        &BoundedEnd,
        r"[^;]$",
        ["", "a", ";", "prefix-a", "prefix-;", "é", "prefix-é"],
    );
}

#[test]
fn unbounded_end_anchor_count_runs_backward() {
    assert_count_parity(
        &UnboundedEnd,
        r"(?i)(?:^|[, ])\s*[A-Z]{2}\s*$",
        [
            "",
            "US",
            "prefix, US ",
            "not a suffix",
            "prefix, united states",
        ],
    );
}

#[test]
fn dotted_numeric_counts_preserve_unicode_and_nonoverlap() {
    fn check(ours: &impl Regex<str>, pattern: &str) {
        let reference = regex::Regex::new(pattern)
            .expect("test fixture must compile or produce the expected match");
        for haystack in [
            "",
            "1.2",
            "1.2.3.4",
            "x1.2 3.4y",
            "PowerShell 7.4 and 8.0",
            "1.2-release 3.4",
            "1.2-abc3.4",
            "12ns 1.5ns 1.2.3ns",
            "١.٢ १२.३",
            "Шерлок 1.2 世界 3.4",
        ] {
            assert_eq!(
                ours.count(haystack),
                reference.find_iter(haystack).count(),
                "{pattern:?} on {haystack:?}"
            );
        }
    }

    check(&DottedVersion, r"\d+(\.\d+){1,2}");
    check(&BoundedDottedVersion, r"\b\d+(\.\d+)+(-\w+)?\b");
    check(&OptionalVersionPrefix, r"(?:PowerShell\s+)?(\d+\.\d+)");
    check(&Nanoseconds, r"([0-9]+(?:\.[0-9]+)?)ns");
}
