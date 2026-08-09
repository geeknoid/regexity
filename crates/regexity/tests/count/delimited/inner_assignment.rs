#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

const PATTERN: &str = r"([?&][^=\s&`]+)=[^&#\s`]+";

regex!(
    QueryAssignment,
    r"([?&][^=\s&`]+)=[^&#\s`]+",
    dialect = Python
);

fn assert_parity(haystack: &str) {
    let reference = regex::Regex::new(PATTERN)
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        QueryAssignment.count(haystack),
        reference.find_iter(haystack).count(),
        "{haystack:?}"
    );
    assert_eq!(
        QueryAssignment
            .find(haystack)
            .map(|matched| matched.as_str()),
        reference.find(haystack).map(|matched| matched.as_str()),
        "{haystack:?}"
    );
    assert_eq!(
        QueryAssignment
            .captures(haystack)
            .and_then(|captures| captures.get(1))
            .map(|matched| matched.as_str()),
        reference
            .captures(haystack)
            .and_then(|captures| captures.get(1))
            .map(|matched| matched.as_str()),
        "{haystack:?}"
    );
}

#[test]
fn assignments_preserve_malformed_and_delimiter_semantics() {
    for haystack in [
        "",
        "?a=b",
        "&name=value",
        "?=value",
        "?name=",
        "?a=b&c=d",
        "?a=b=c",
        "??a=value",
        "?a=x\u{2003}&b=y",
        "?a\u{2003}=x",
        "?a=`bad`&b=good",
        "?a=x#fragment&b=y",
        "?a=x&&b=y",
    ] {
        assert_parity(haystack);
    }
}

#[test]
fn long_assignment_runs_remain_linear() {
    let left = "a".repeat(65_536);
    let right = "b".repeat(65_536);
    assert_parity(&format!("?{left}={right}"));
    assert_parity(&format!("?{left}\u{2003}={right}"));
}
