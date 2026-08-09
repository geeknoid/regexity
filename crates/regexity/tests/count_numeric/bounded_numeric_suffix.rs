#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

const TIME_PATTERN: &str = r"(?i)\b(\d{1,2})[:\.](\d{2})\s*(?:(am|pm|a\.m\.|p\.m\.|malam|petang))";

regex!(
    TimeForms,
    r"(?i)\b(\d{1,2})[:\.](\d{2})\s*(?:(am|pm|a\.m\.|p\.m\.|malam|petang))",
    dialect = Rust
);
regex!(
    GenericForms,
    r"(?i)\b(\d{1,2})[-/](\d{2})\s*(on|off|open|closed)",
    dialect = Rust
);

fn assert_time_parity(haystack: &str) {
    let reference = regex::Regex::new(TIME_PATTERN)
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        TimeForms.count(haystack),
        reference.find_iter(haystack).count(),
        "{haystack:?}"
    );
    assert_eq!(
        TimeForms.find(haystack).map(|matched| matched.as_str()),
        reference.find(haystack).map(|matched| matched.as_str()),
        "{haystack:?}"
    );
    let ours = TimeForms
        .captures(haystack)
        .and_then(|captures| captures.get(1))
        .map(|matched| matched.as_str());
    let theirs = reference
        .captures(haystack)
        .and_then(|captures| captures.get(1))
        .map(|matched| matched.as_str());
    assert_eq!(ours, theirs, "{haystack:?}");
}

#[test]
fn bounded_time_count_preserves_boundaries_folds_and_non_overlap() {
    for haystack in [
        "",
        "1:23am 12.34 PM",
        "x1:23am 2:34petang",
        "11:22a.m.12:33p.m.",
        "1:2am 123:45pm",
        "7:08\tMALAM 9.10  petang",
        "١:٢٣am १२.३४pm",
        ".:.. am 1.23 nope",
    ] {
        assert_time_parity(haystack);
    }
}

#[test]
fn bounded_numeric_suffix_count_is_structural() {
    let pattern = r"(?i)\b(\d{1,2})[-/](\d{2})\s*(on|off|open|closed)";
    let reference = regex::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match");
    for haystack in ["1-23ON", "12/34 closed 5-67off", "x1-23on", "١/٢٣open"] {
        assert_eq!(
            GenericForms.count(haystack),
            reference.find_iter(haystack).count(),
            "{haystack:?}"
        );
    }
}
