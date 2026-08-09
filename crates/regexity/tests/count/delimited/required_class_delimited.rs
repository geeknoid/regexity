#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

const PATTERN: &str = r"_([🔴🟠🟡🟢🔵][^_]*)_";

regex!(FindingSpan, r"_([🔴🟠🟡🟢🔵][^_]*)_", dialect = Python);
regex!(RustFindingSpan, r"_([🔴🟠🟡🟢🔵][^_]*)_", dialect = Rust);

fn assert_parity(haystack: &str) {
    let reference = regex::Regex::new(PATTERN)
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        FindingSpan.count(haystack),
        reference.find_iter(haystack).count(),
        "{haystack:?}"
    );
    assert_eq!(
        RustFindingSpan.count(haystack),
        reference.find_iter(haystack).count(),
        "Rust-compatible matcher on {haystack:?}"
    );
    assert_eq!(
        FindingSpan.find(haystack).map(|matched| matched.as_str()),
        reference.find(haystack).map(|matched| matched.as_str()),
        "{haystack:?}"
    );
    assert_eq!(
        FindingSpan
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
fn required_class_spans_preserve_delimiter_semantics() {
    for haystack in [
        "",
        "__",
        "_🔴_",
        "_🔴details_",
        "_x__🔵valid_",
        "_🔴unterminated",
        "__🔴_",
        "_🔴a__🟢b_",
        "prefix_🟠one_suffix_🟡two_tail",
        "_🟣wrong__🔵right_",
    ] {
        assert_parity(haystack);
    }
}

#[test]
fn dense_misleading_delimiters_remain_correct() {
    let ascii_only = "_x".repeat(65_536);
    assert_parity(&ascii_only);

    let haystack = format!("{}_🔴match_{}", "_x".repeat(8_192), "__".repeat(8_192));
    assert_parity(&haystack);
}
