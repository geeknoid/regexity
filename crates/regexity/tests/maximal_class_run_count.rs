#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

const LONG_TOKEN_PATTERN: &str = r"[A-Za-z0-9+/=_-]{32,}";
const BOUNDED_BASE64_PATTERN: &str =
    r"(?:^|[^A-Za-z0-9+/])(?:[A-Za-z0-9+/]{40,}={0,2})(?:$|[^A-Za-z0-9+/=])";

regex!(LongToken, r"[A-Za-z0-9+/=_-]{32,}", dialect = Rust);
regex!(HorizontalWhitespace, r"[ \t]{2,}", dialect = Rust);
regex!(SingleMinimum, r"[ab]+", dialect = Rust);
regex!(CapturedWhitespace, r"([ \t]{2,})", dialect = Rust);
regex!(
    BoundedBase64,
    r"(?:^|[^A-Za-z0-9+/])(?:[A-Za-z0-9+/]{40,}={0,2})(?:$|[^A-Za-z0-9+/=])",
    dialect = Rust
);

fn assert_parity(matcher: &impl Regex, pattern: &str, haystack: &str) {
    let reference = regex::Regex::new(pattern).unwrap();
    assert_eq!(
        matcher.count(haystack),
        reference.find_iter(haystack).count(),
        "{haystack:?}"
    );
    assert_eq!(
        matcher
            .find_iter(haystack)
            .map(|matched| matched.as_str())
            .collect::<Vec<_>>(),
        reference
            .find_iter(haystack)
            .map(|matched| matched.as_str())
            .collect::<Vec<_>>(),
        "{haystack:?}"
    );
}

#[test]
fn maximal_class_runs_count_each_run_once() {
    let below = "A".repeat(31);
    let exact = "A".repeat(32);
    let long = "A".repeat(65_536);
    let separated = format!("{}!{}?{}", exact, exact, below);
    for haystack in ["", "ordinary prose", &below, &exact, &long, &separated] {
        assert_parity(&LongToken, LONG_TOKEN_PATTERN, haystack);
    }
}

#[test]
fn small_ascii_runs_preserve_thresholds_and_capture_transparency() {
    let whitespace_reference = regex::Regex::new(r"[ \t]{2,}").unwrap();
    let captured_reference = regex::Regex::new(r"([ \t]{2,})").unwrap();
    for haystack in [
        "",
        " ",
        "  ",
        "\t\t",
        " \t \t",
        "a  b\t\tc \td",
        "ordinary prose with single spaces",
        &" \t".repeat(32_768),
    ] {
        assert_eq!(
            HorizontalWhitespace.count(haystack),
            whitespace_reference.find_iter(haystack).count(),
            "{haystack:?}"
        );
        assert_eq!(
            CapturedWhitespace.count(haystack),
            captured_reference.find_iter(haystack).count(),
            "{haystack:?}"
        );
        assert_eq!(
            CapturedWhitespace
                .find_iter(haystack)
                .map(|matched| matched.as_str())
                .collect::<Vec<_>>(),
            captured_reference
                .find_iter(haystack)
                .map(|matched| matched.as_str())
                .collect::<Vec<_>>(),
            "{haystack:?}"
        );
    }

    let single_reference = regex::Regex::new(r"[ab]+").unwrap();
    for haystack in ["", "a", "abba", "a!bb?aba", "ccc", &"ab!".repeat(16_384)] {
        assert_eq!(
            SingleMinimum.count(haystack),
            single_reference.find_iter(haystack).count(),
            "{haystack:?}"
        );
    }
}

#[test]
fn wrapped_runs_preserve_padding_boundaries_and_non_overlap() {
    let below = "A".repeat(39);
    let exact = "A".repeat(40);
    let long = "A".repeat(65_536);
    let adjacent = format!("!{}!{}?", exact, exact);
    let split_after_bad_padding = format!("{}==={}!", exact, exact);
    let one_padding = format!("{exact}=");
    let two_padding = format!("{exact}==");
    let three_padding = format!("{exact}===");
    let bounded = format!("!{exact}?");
    let unicode_bounded = format!("é{exact}。");
    let bounded_below = format!("!{below}?");
    for haystack in [
        "",
        &below,
        &exact,
        &one_padding,
        &two_padding,
        &three_padding,
        &bounded,
        &unicode_bounded,
        &bounded_below,
        &long,
        &adjacent,
        &split_after_bad_padding,
        "dense prose with AAAAA and symbols +/= but no sufficiently long token",
    ] {
        assert_parity(&BoundedBase64, BOUNDED_BASE64_PATTERN, haystack);
    }
}
