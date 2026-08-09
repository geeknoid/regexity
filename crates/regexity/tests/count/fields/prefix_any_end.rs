#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

const PREFIX: &str = "/apis/datasource.grafana.app/v0alpha1";

regex!(
    GoPrefixTail,
    r"/apis/datasource.grafana.app/v0alpha1(.*$)",
    dialect = Go
);
regex!(
    PythonPrefixTail,
    r"/apis/datasource.grafana.app/v0alpha1(.*$)",
    dialect = Python
);
regex!(LabelTail, r"FW Version:\s*(.*?)$");
regex!(LabelFields, r"Base MAC:\s+([[:alnum:]]+?)\s+(.*?)$");
regex!(SlashFields, r"// *@([a-z]*) *(.*)$", dialect = Go);
regex!(NumberedTail, r"SRCFG\d+: (.*)$");
regex!(WordMarkerTail, r"STATE[a-z]+=> (.*)$");

#[test]
fn required_field_markers_preserve_unicode_digits_and_terminal_semantics() {
    let long_miss = format!("SRCFG{}: payload", "x".repeat(4096));
    let long_match = format!("SRCFG12: {}", "x".repeat(4096));
    for haystack in [
        "",
        "SRCFG1: ",
        "SRCFG١٢: payload",
        "SRCFG１２: payload",
        "SRCFG1: payload\n",
        "SRCFG1: payload\nextra",
        "SRCFG: payload",
        "SRCFGx: payload",
        "SRCFG1:value",
        "SRCFG1: first\nSRCFG2: final",
        "wrong1: SRCFG2: final",
        long_miss.as_str(),
        long_match.as_str(),
    ] {
        assert_parity(NumberedTail, r"SRCFG\d+: (.*)$", haystack);
    }
    for haystack in [
        "STATEa=> ",
        "STATEabc=> payload",
        "STATE=> payload",
        "STATE1=> payload",
        "STATEé=> payload",
        "STATEa=> payload\n",
        "STATEa=> first\nSTATEb=> final",
    ] {
        assert_parity(WordMarkerTail, r"STATE[a-z]+=> (.*)$", haystack);
    }
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "the fixture helper accepts owned inputs to keep matcher and builder call sites uniform"
)]
fn assert_parity<R: Regex>(regex: R, pattern: &str, haystack: &str) {
    let reference = regex::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        regex.count(haystack),
        reference.find_iter(haystack).count(),
        "{pattern:?} on {haystack:?}"
    );
    assert_eq!(
        regex.find(haystack).map(|matched| matched.as_str()),
        reference.find(haystack).map(|matched| matched.as_str()),
        "{pattern:?} on {haystack:?}"
    );
}

#[test]
fn literal_any_end_count_handles_candidates_and_line_endings() {
    let long_tail = format!("{PREFIX}{}", "a".repeat(256 * 1024));
    let dense_miss = "/apis/datasource.grafana.app/v0alphaX".repeat(8 * 1024);
    for (haystack, expected) in [
        ("", 0),
        ("unrelated text", 0),
        (PREFIX, 1),
        ("/apis/datasource.grafana.app/v0alpha1tail", 1),
        ("/apis/datasource界grafana/app/v0alpha1tail", 1),
        (
            "first /apis/datasource.grafana.app/v0alpha1 second /apis/datasource.grafana.app/v0alpha1tail",
            1,
        ),
        ("before\n/apis/datasource.grafana.app/v0alpha1tail", 1),
        ("/apis/datasource.grafana.app/v0alpha1tail\nafter", 0),
        ("/apis/datasource.grafana.app/v0alpha1\n", 0),
        (long_tail.as_str(), 1),
        (dense_miss.as_str(), 0),
    ] {
        assert_eq!(GoPrefixTail.count(haystack), expected, "{haystack:?}");
    }
    assert_eq!(PythonPrefixTail.count(format!("{PREFIX}\n")), 1);
}

#[test]
fn literal_any_end_find_apis_preserve_captures() {
    let haystack = format!("before {PREFIX}tail");
    let expected = format!("{PREFIX}tail");
    assert_eq!(
        GoPrefixTail.find(&haystack).map(|matched| matched.as_str()),
        Some(expected.as_str())
    );
    assert_eq!(
        GoPrefixTail
            .captures(&haystack)
            .and_then(|captures| captures.get(1))
            .map(|matched| matched.as_str()),
        Some("tail")
    );
}

#[test]
fn fixed_prefix_field_variants_preserve_count_and_find_semantics() {
    let long_false_labels = "FW VersioX: value ".repeat(8192);
    let dense_labels = "FW Version:x\n".repeat(4096) + "FW Version:\u{2003}final";
    let dense_slashes = "// x@alpha text\n".repeat(4096) + "// @token final";
    let spaces = " ".repeat(65_536);
    let a_run = "a".repeat(65_536);

    for haystack in [
        "",
        "FW Version:",
        "FW Version: value",
        "FW Version:\u{2003}\u{2009}value",
        "before FW Version: first\nFW Version: final",
        "FW Version: value\n",
        long_false_labels.as_str(),
        dense_labels.as_str(),
        spaces.as_str(),
        a_run.as_str(),
    ] {
        assert_parity(LabelTail, r"FW Version:\s*(.*?)$", haystack);
    }

    for haystack in [
        "",
        "Base MAC: A value",
        "Base MAC:\u{2003}A9\u{2009}value",
        "Base MAC:  value",
        "Base MAC: A ",
        "Base MAC: é value",
        "Base MAC: A value\n",
        "Base MAC: A first\nBase MAC: B final",
        long_false_labels.as_str(),
        spaces.as_str(),
        a_run.as_str(),
    ] {
        assert_parity(
            LabelFields,
            r"Base MAC:\s+([[:alnum:]]+?)\s+(.*?)$",
            haystack,
        );
    }

    for haystack in [
        "",
        "// @",
        "// @name",
        "//    @name   value",
        "// @   value",
        "// @name value\n",
        "before // @first\n// @second final",
        dense_slashes.as_str(),
        spaces.as_str(),
        a_run.as_str(),
    ] {
        assert_parity(SlashFields, r"// *@([a-z]*) *(.*)$", haystack);
    }
}

#[test]
fn fixed_prefix_field_find_captures_remain_generic() {
    let reference = regex::Regex::new(r"Base MAC:\s+([[:alnum:]]+?)\s+(.*?)$")
        .expect("test fixture must compile or produce the expected match");
    let haystack = "before Base MAC:\u{2003}A9\u{2009}payload";
    let ours = LabelFields
        .captures(haystack)
        .expect("test fixture must compile or produce the expected match");
    let theirs = reference
        .captures(haystack)
        .expect("test fixture must compile or produce the expected match");
    for group in 0..LabelFields.captures_len() {
        assert_eq!(
            ours.get(group).map(|matched| matched.as_str()),
            theirs.get(group).map(|matched| matched.as_str())
        );
    }
}
