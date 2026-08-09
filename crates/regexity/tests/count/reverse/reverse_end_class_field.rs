#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

const REGION_PATTERN: &str = r"(?i)(?:^|[, ])\s*[A-Z]{2}\s*$";
const UPPER_DIGITS_PATTERN: &str = r"([A-Z]+\d+)$";

regex!(
    RegionField,
    r"(?i)(?:^|[, ])\s*[A-Z]{2}\s*$",
    dialect = Rust
);
regex!(UpperDigits, r"([A-Z]+\d+)$", dialect = Rust);
regex!(UpperDigitsEndZ, r"([A-Z]+\d+)$", dialect = Python);

fn assert_parity(matcher: &impl Regex, pattern: &str, haystack: &str) {
    let reference = regex::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        matcher.count(haystack),
        reference.find_iter(haystack).count(),
        "{haystack:?}"
    );
    assert_eq!(
        matcher.find(haystack).map(|matched| matched.as_str()),
        reference.find(haystack).map(|matched| matched.as_str()),
        "{haystack:?}"
    );
}

#[test]
fn bounded_folded_field_preserves_delimiters_and_unicode_whitespace() {
    for haystack in [
        "",
        "US",
        "us",
        ",CA",
        ",\u{2003}gb\u{00a0}",
        "prefix NY",
        "prefix, DE",
        "U",
        "USA",
        "prefix: US",
        "prefix, U2",
        "US trailing",
        "US\n",
    ] {
        assert_parity(&RegionField, REGION_PATTERN, haystack);
    }
}

#[test]
fn long_adjacent_ascii_suffixes_preserve_bounds_unicode_and_soft_ends() {
    regex!(AsciiRuns, r"([D-J]{2,}[3-7]{4,})$", dialect = Rust);
    regex!(LargeMinimum, r"([D-J]{2,}[3-7]{517,})$", dialect = Rust);
    regex!(
        UnicodePrefix,
        r"([\u{394}-\u{3a9}]{2,}[3-7]{4,})$",
        dialect = Rust
    );
    regex!(
        UnicodeSuffix,
        r"([D-J]{2,}[\u{3b1}-\u{3c9}]{4,})$",
        dialect = Rust
    );
    regex!(SoftEnd, r"([D-J]{2,}[3-7]{517,})$", dialect = Python);
    for length in [0, 3, 4, 511, 512, 513, 516, 517, 518, 545, 4096] {
        let suffix = "5".repeat(length);
        for prefix in ["", "D", "DD", "xDD", "\u{394}\u{394}", "\u{1f600}DD"] {
            let haystack = format!("{prefix}{suffix}");
            assert_parity(&AsciiRuns, AsciiRuns.as_str(), &haystack);
            assert_parity(&LargeMinimum, LargeMinimum.as_str(), &haystack);
            assert_parity(&UnicodePrefix, UnicodePrefix.as_str(), &haystack);
        }
        let unicode = format!("DD{}", "\u{3b1}".repeat(length));
        assert_parity(&UnicodeSuffix, UnicodeSuffix.as_str(), &unicode);
        let soft = format!("DD{suffix}\n");
        assert_eq!(SoftEnd.count(&soft), usize::from(length >= 517), "{length}");
        assert_parity(&LargeMinimum, LargeMinimum.as_str(), &soft);
    }
}

#[test]
fn adjacent_class_runs_preserve_embedded_start_and_end_semantics() {
    for haystack in [
        "",
        "A1",
        "ABC123",
        "prefixABC123",
        "prefix-ABC123",
        "ABC١٢٣",
        "ABC123\n",
        "abc123",
        "ABC",
        "123",
        "ABC12x",
        "ABC_123",
    ] {
        assert_parity(&UpperDigits, UPPER_DIGITS_PATTERN, haystack);
    }
    let long = format!("{}{}", "A".repeat(4096), "9".repeat(4096));
    assert_parity(&UpperDigits, UPPER_DIGITS_PATTERN, &long);

    assert_eq!(UpperDigitsEndZ.count("ABC123\n"), 1);
    assert_eq!(
        UpperDigits
            .captures("prefix-ABC123")
            .and_then(|captures| captures.get(1))
            .map(|matched| matched.as_str()),
        Some("ABC123")
    );
}
