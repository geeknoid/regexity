#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

regex!(AwsKey, r"(?:ASIA|AKIA|AROA|AIDA)[A-Z0-7]{16}");
regex!(AsciiRun, r"[A-Z0-7]{2,4}");
regex!(LongAsciiRun, r"[A-Z0-7]{8,16}!");

#[test]
fn ascii_units_reject_non_ascii_without_losing_boundaries() {
    let aws_reference = regex::Regex::new(r"(?:ASIA|AKIA|AROA|AIDA)[A-Z0-7]{16}")
        .expect("test fixture must compile or produce the expected match");
    let run_reference = regex::Regex::new(r"[A-Z0-7]{2,4}")
        .expect("test fixture must compile or produce the expected match");
    let long_run_reference = regex::Regex::new(r"[A-Z0-7]{8,16}!")
        .expect("test fixture must compile or produce the expected match");

    for haystack in [
        "",
        "éAKIA0123456789ABCDEFß",
        "ASIA0123456789ABCDEé",
        "ЖA0Z7éABCD",
        "AROA0000000000000000",
    ] {
        let ours: Vec<_> = AwsKey
            .find_iter(haystack)
            .map(|found| found.range())
            .collect();
        let theirs: Vec<_> = aws_reference
            .find_iter(haystack)
            .map(|found| found.range())
            .collect();
        assert_eq!(ours, theirs, "AWS pattern on {haystack:?}");

        let ours: Vec<_> = AsciiRun
            .find_iter(haystack)
            .map(|found| found.range())
            .collect();
        let theirs: Vec<_> = run_reference
            .find_iter(haystack)
            .map(|found| found.range())
            .collect();
        assert_eq!(ours, theirs, "ASCII run on {haystack:?}");

        let ours: Vec<_> = LongAsciiRun
            .find_iter(haystack)
            .map(|found| found.range())
            .collect();
        let theirs: Vec<_> = long_run_reference
            .find_iter(haystack)
            .map(|found| found.range())
            .collect();
        assert_eq!(ours, theirs, "long ASCII run on {haystack:?}");
    }
}
