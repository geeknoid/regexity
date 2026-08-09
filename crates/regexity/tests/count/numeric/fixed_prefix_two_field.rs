#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

const PATTERN: &str = r"avg read rate: ([\d.]+) MB/s, avg write rate: ([\d.]+) MB/s";

regex!(
    AverageRates,
    r"avg read rate: ([\d.]+) MB/s, avg write rate: ([\d.]+) MB/s",
    dialect = Rust
);

fn assert_parity(haystack: &str) {
    let reference = regex::Regex::new(PATTERN)
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        AverageRates.count(haystack),
        reference.find_iter(haystack).count(),
        "{haystack:?}"
    );
    assert_eq!(
        AverageRates
            .find_iter(haystack)
            .map(|matched| matched.as_str())
            .collect::<Vec<_>>(),
        reference
            .find_iter(haystack)
            .map(|matched| matched.as_str())
            .collect::<Vec<_>>(),
        "{haystack:?}"
    );
    let ours = AverageRates.captures(haystack);
    let theirs = reference.captures(haystack);
    for group in 0..AverageRates.captures_len() {
        assert_eq!(
            ours.as_ref()
                .and_then(|captures| captures.get(group))
                .map(|matched| matched.as_str()),
            theirs
                .as_ref()
                .and_then(|captures| captures.get(group))
                .map(|matched| matched.as_str()),
            "{haystack:?}, group {group}"
        );
    }
}

#[test]
fn decimal_and_unicode_digit_fields_preserve_parity() {
    for haystack in [
        "",
        "avg read rate: 1 MB/s, avg write rate: 2 MB/s",
        "avg read rate: 12.5 MB/s, avg write rate: 3.75 MB/s",
        "avg read rate: ١٢.٥ MB/s, avg write rate: ३.७५ MB/s",
        "avg read rate: ... MB/s, avg write rate: . MB/s",
        "avg read rate: 1. MB/s, avg write rate: .2 MB/s",
        "avg read rate:  MB/s, avg write rate: 2 MB/s",
        "avg read rate: 1 MiB/s, avg write rate: 2 MB/s",
        "avg read rate: 1 MB/s, write rate: 2 MB/s",
        "avg read rate: 1 MB/s, avg write rate: 2 MiB/s",
        "avg read rate: 1 MB/s, avg write rate: 2 MB/s avg read rate: 3 MB/s, avg write rate: 4 MB/s",
    ] {
        assert_parity(haystack);
    }
}

#[test]
fn randomized_digit_dot_records_preserve_parity() {
    let digits = ["0", "7", ".", "12.5", "١٢.٥", "३.७", "..7", "9.."];
    for (left_index, left) in digits.iter().enumerate() {
        for (right_index, right) in digits.iter().enumerate() {
            let middle = if (left_index + right_index) % 5 == 0 {
                " MiB/s, avg write rate: "
            } else {
                " MB/s, avg write rate: "
            };
            let suffix = if (left_index * 3 + right_index) % 7 == 0 {
                " MiB/s"
            } else {
                " MB/s"
            };
            assert_parity(&format!("avg read rate: {left}{middle}{right}{suffix}"));
        }
    }
}

#[test]
fn dense_prefixes_and_malformed_records_preserve_parity() {
    let dense = "avg read rate: x avg read rate: 1 MB/x, avg write rate: 2 MB/s ".repeat(4_096);
    assert_parity(&dense);
}
