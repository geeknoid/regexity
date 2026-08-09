#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

regex!(Percentage, r"\b(\d+(?:\.\d+)?)%", dialect = Rust);
regex!(PercentageTail, r"\b\d+(?:\.\d+)?\s*%.*$", dialect = Rust);
regex!(LineRange, r"\(lines (\d+)-(\d+|end)\)", dialect = Rust);
regex!(NextLoop, r"for (\w+)\.Next\(\)", dialect = Rust);

fn assert_parity(regex: &impl Regex, pattern: &str, haystack: &str) {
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

fn assert_count_parity(regex: &impl Regex, pattern: &str, haystack: &str) {
    let reference = regex::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        regex.count(haystack),
        reference.find_iter(haystack).count(),
        "{pattern:?} on {haystack:?}"
    );
}

#[test]
fn decimal_percentages_preserve_boundaries_and_unicode_digits() {
    const PATTERN: &str = r"\b(\d+(?:\.\d+)?)%";
    for haystack in [
        "",
        "12%",
        "12.5%",
        "１２.５%",
        ".12%",
        "a12%",
        "12.% 34%",
        "12.5%34%",
        "12% 34.5%",
        "%%12%%",
    ] {
        assert_parity(&Percentage, PATTERN, haystack);
    }
}

#[test]
fn percentage_tails_preserve_whitespace_dot_and_end_semantics() {
    const PATTERN: &str = r"\b\d+(?:\.\d+)?\s*%.*$";
    for haystack in [
        "",
        "12%",
        "12.5 % complete",
        "１２.５\u{2003}% 世界",
        "prefix 12% and 34%",
        "12.% trailing",
        "a12% trailing",
        "12% first\n34% last",
        "12% trailing\n",
        "12%\n34% trailing\n",
        &format!("{}12% trailing", "%".repeat(4096)),
    ] {
        assert_count_parity(&PercentageTail, PATTERN, haystack);
    }
}

#[test]
fn suffix_fields_preserve_finite_priority_unicode_and_adjacency() {
    const NEXT_LOOP: &str = r"for (\w+)\.Next\(\)";

    const LINE_RANGE: &str = r"\(lines (\d+)-(\d+|end)\)";
    for haystack in [
        "(lines 1-2)",
        "(lines １２-３４)",
        "(lines 1-end)",
        "(lines 1-END)",
        "(lines -2)",
        "(lines 1-)",
        "(lines 1-end)(lines 2-3)",
        &format!("{}(lines 1-end)", ")".repeat(4096)),
    ] {
        assert_parity(&LineRange, LINE_RANGE, haystack);
    }

    for haystack in [
        "for item.Next()",
        "for 名前.Next()",
        "for item.Next()for other.Next()",
        "for .Next()",
        "before.Next()",
        &format!("{}for item.Next()", ".Next()".repeat(4096)),
    ] {
        assert_parity(&NextLoop, NEXT_LOOP, haystack);
    }
}

#[test]
fn captures_remain_on_the_generic_matcher() {
    assert_eq!(
        Percentage
            .captures("12.5%")
            .and_then(|captures| captures.get(1))
            .map(|matched| matched.as_str()),
        Some("12.5")
    );
    let captures = LineRange
        .captures("(lines 12-end)")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        captures
            .get(1)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "12"
    );
    assert_eq!(
        captures
            .get(2)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "end"
    );
    assert_eq!(
        NextLoop
            .captures("for 名前.Next()")
            .and_then(|captures| captures.get(1))
            .map(|matched| matched.as_str()),
        Some("名前")
    );
}
