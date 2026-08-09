#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

const UNICODE_VERSION: &str = r"(\d+)\.(\d+)\.(\d+|x)";
const ASCII_VERSION: &str = r"([0-9]+)\.(\d+)";
const PATH_MARKER: &str = r"([a-z]{2,})::(\w+)";

regex!(UnicodeVersion, r"(\d+)\.(\d+)\.(\d+|x)");
regex!(AsciiVersion, r"([0-9]+)\.(\d+)");
regex!(PathMarker, r"([a-z]{2,})::(\w+)");
regex!(ReverseClassTail, r"([@#%])(.*?)(?:stop)?$", dialect = Rust);
regex!(
    ReverseClassAnyTail,
    r"(?s)([!?;])(.*?)(?:end)?\z",
    dialect = Rust
);

fn assert_parity(matcher: &impl Regex, pattern: &str, haystack: &str) {
    let reference = regex::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        matcher.count(haystack),
        reference.find_iter(haystack).count(),
        "{pattern} {haystack:?}"
    );
    assert_eq!(
        matcher.find(haystack).map(|matched| matched.range()),
        reference.find(haystack).map(|matched| matched.range()),
        "{pattern} {haystack:?}"
    );
}

#[test]
fn reverse_class_presence_preserves_nullable_tails_and_end_context() {
    for len in [0, 1, 31, 63, 64, 65, 255, 256, 1_023, 1_024, 1_025, 4_096] {
        let padding = "a".repeat(len);
        for haystack in [
            padding.clone(),
            format!("@{padding}stop"),
            format!("{padding}#λ界"),
            format!("{padding};λ\n界end"),
            format!("!{padding}λ\n界end"),
            format!("@{padding}\n"),
            format!("{padding}\n#{padding}"),
        ] {
            assert_parity(&ReverseClassTail, ReverseClassTail.as_str(), &haystack);
            assert_parity(
                &ReverseClassAnyTail,
                ReverseClassAnyTail.as_str(),
                &haystack,
            );
        }
    }
}

#[test]
fn the_pair_gate_keeps_markers_that_follow_wide_members() {
    let dots = ".".repeat(300);
    let sparse = format!("{dots}1.2.3{dots}٤.٥.x{dots}");
    for haystack in [
        "",
        "....",
        "1.2.3",
        "a.1.2.3",
        ".1.2.3",
        "12..3.4.5",
        "1.2.3.4.5.6",
        "١٢.٣.x",
        "é.1.2.x",
        "x1.2.3x 4.5.6",
        "1.2",
        dots.as_str(),
        sparse.as_str(),
    ] {
        assert_parity(&UnicodeVersion, UNICODE_VERSION, haystack);
    }
}

#[test]
fn the_pair_gate_skips_markers_after_non_members() {
    let dense = "a.".repeat(200);
    let tail = format!("{dense}9.9");
    for haystack in [
        "",
        "1.2",
        "é.5 ٣.٤ 7.8",
        ".5 5. 5.5",
        "1..2",
        "12.34.56",
        dense.as_str(),
        tail.as_str(),
    ] {
        assert_parity(&AsciiVersion, ASCII_VERSION, haystack);
    }
}

#[test]
fn a_multi_byte_marker_needs_the_whole_needle_and_the_minimum_run() {
    for haystack in [
        "",
        "a::b",
        "ab::c",
        "ab:c ab::",
        "ab:::c",
        "::ab::cd",
        "x:ab::cd",
        "éab::x",
        "xyz::abc::def",
        "ab:x:y ab::é",
        ":::::::::::::::::::::::::::::::::::::ab::z",
    ] {
        assert_parity(&PathMarker, PATH_MARKER, haystack);
    }
}
