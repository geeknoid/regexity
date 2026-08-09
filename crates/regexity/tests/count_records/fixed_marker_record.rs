#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

const PATTERN: &str = r"#\s*SCOS-(?P<type>[A-Z]+):\s*(?:\[(?P<code>[A-Z0-9]+)\]\s*)?(?P<recipe>[a-z][a-z0-9_]+):\s*(?P<msg>.+)$";

regex!(
    FixedMarkerRecord,
    r"#\s*SCOS-(?P<type>[A-Z]+):\s*(?:\[(?P<code>[A-Z0-9]+)\]\s*)?(?P<recipe>[a-z][a-z0-9_]+):\s*(?P<msg>.+)$"
);

fn assert_parity(haystack: &str) {
    let reference = regex::Regex::new(PATTERN)
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        FixedMarkerRecord.count(haystack),
        reference.find_iter(haystack).count(),
        "{haystack:?}"
    );
    assert_eq!(
        FixedMarkerRecord
            .find(haystack)
            .map(|matched| matched.as_str()),
        reference.find(haystack).map(|matched| matched.as_str()),
        "{haystack:?}"
    );
}

#[test]
fn fixed_marker_records_cover_optional_fields_and_boundaries() {
    for haystack in [
        "",
        "#SCOS-TYPE: recipe_1: message",
        "# \tSCOS-WARN: [A19] recipe_1: message",
        "#\u{2003}\u{2009}SCOS-ABC:\u{2003}[CODE9]\u{2009}recipe_1:\u{2003}message",
        "#SCOS-A: ab: x",
        "#SCOS-A: [Z] ab: ",
        "#SCOS-A: [Z] ab:   ",
        "#SCOS-a: ab: message",
        "#SCOS-A1: ab: message",
        "#SCOS-A: [] ab: message",
        "#SCOS-A: [code] ab: message",
        "#SCOS-A: a: message",
        "#SCOS-A: Ab: message",
        "#SCOS-A: ab:",
        "#SCOS-A: ab: first\n",
        "#SCOS-A: ab: first\n#SCOS-B: cd: second",
        "#SCOS-A: [C] ab: first\n#SCOS-B: cd: second",
    ] {
        assert_parity(haystack);
    }
}

#[test]
fn malformed_dense_markers_and_long_inputs_remain_linear() {
    let malformed = "SCOS-A: ab: value # SCOS-a: [] A: ".repeat(16 * 1024);
    assert_parity(&malformed);

    let dense_then_valid = format!(
        "{}# SCOS-WARN: [A19] recipe_1: final",
        "SCOS-X ".repeat(16 * 1024)
    );
    assert_parity(&dense_then_valid);

    let a_run = "a".repeat(256 * 1024);
    assert_parity(&a_run);
}

#[test]
fn captures_and_multiple_candidates_match_reference() {
    let reference = regex::Regex::new(PATTERN)
        .expect("test fixture must compile or produce the expected match");
    let haystack = "#SCOS-BAD: x: first\n# SCOS-WARN: [A19] recipe_1: final";
    assert_parity(haystack);

    let ours = FixedMarkerRecord
        .captures(haystack)
        .expect("test fixture must compile or produce the expected match");
    let theirs = reference
        .captures(haystack)
        .expect("test fixture must compile or produce the expected match");
    for group in 0..FixedMarkerRecord.captures_len() {
        assert_eq!(
            ours.get(group).map(|matched| matched.as_str()),
            theirs.get(group).map(|matched| matched.as_str()),
            "group {group}"
        );
    }
}
