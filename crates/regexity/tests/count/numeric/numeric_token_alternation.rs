#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

const PATTERN: &str = r"(?:0[xX][0-9A-Za-z_]+|0[bB][0-9A-Za-z_]+|0[oO][0-9A-Za-z_]+|[0-9]+(?:\.[0-9]+)?(?::[0-9]+(?:\.[0-9]+)?)+|[0-9]+(?:\.[0-9]+)?(?:/[0-9]+(?:\.[0-9]+)?)+|(?:[0-9]+(?:\.[0-9]+)?|\.[0-9]+)[eE][+-]?[0-9]+)";

regex!(
    NumericTokens,
    r"(?:0[xX][0-9A-Za-z_]+|0[bB][0-9A-Za-z_]+|0[oO][0-9A-Za-z_]+|[0-9]+(?:\.[0-9]+)?(?::[0-9]+(?:\.[0-9]+)?)+|[0-9]+(?:\.[0-9]+)?(?:/[0-9]+(?:\.[0-9]+)?)+|(?:[0-9]+(?:\.[0-9]+)?|\.[0-9]+)[eE][+-]?[0-9]+)",
    dialect = Go
);

fn assert_parity(haystack: &str) {
    let reference = regex::Regex::new(PATTERN)
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        NumericTokens.count(haystack),
        reference.find_iter(haystack).count(),
        "{haystack:?}"
    );
    assert_eq!(
        NumericTokens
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
fn every_numeric_branch_and_ambiguous_prefix_is_exact() {
    for haystack in [
        "",
        "0xFF",
        "0Xabc_123",
        "0b1010",
        "0Bxyz",
        "0o755",
        "0Oabc",
        "1:2",
        "1.5:2.75:3",
        "10/20",
        "1.5/2/3.25",
        "1e10",
        "1.5E-2",
        ".5e+3",
        "0x",
        "0b",
        "0o",
        "1:",
        "1/",
        "1.e2",
        ".e2",
        "1e",
        "1e+",
        "120xFF",
        "1:2/3",
        "1/2:3",
    ] {
        assert_parity(haystack);
    }
}

#[test]
fn ascii_digit_semantics_and_adjacent_values_are_preserved() {
    for haystack in [
        "١:٢ १२/३ １e２",
        "١1:2",
        "0xFF 1:2 3/4 .5e6",
        "0xFF0b10",
        "1e2e3",
        "1:2: 3/4/",
        "values=(1.25:2.5),0B_foo,.75E2",
    ] {
        assert_parity(haystack);
    }
}

#[test]
fn dense_near_misses_and_long_runs_remain_linear() {
    let digits = "1".repeat(65_536);
    assert_parity(&digits);

    let zeros = format!("{}0xFF", "0".repeat(65_536));
    assert_parity(&zeros);

    let prose =
        "ordinary alphabetic prose without numeric token structures or candidate punctuation "
            .repeat(2048);
    assert_parity(&prose);

    let malformed = "0x 0b 0o 123: 456/ .e 9e+ ".repeat(4096);
    assert_parity(&malformed);
}
