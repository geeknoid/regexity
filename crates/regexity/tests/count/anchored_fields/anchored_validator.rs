#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

regex!(
    ThreadName,
    r"^(?P<thread_name>[a-z-_ :]+?)(-?\d)*$",
    dialect = Rust
);
regex!(GenericValidator, r"^([ab]+?)(x?\d)*$", dialect = Rust);

#[test]
fn anchored_run_tail_validator_preserves_count_and_captures() {
    let cases = [
        "",
        "worker",
        "worker-12",
        "worker١-٢",
        "worker:",
        "123",
        "worker!",
        "a".repeat(65_536).leak(),
    ];
    let reference = regex::Regex::new(r"^(?P<thread_name>[a-z-_ :]+?)(-?\d)*$")
        .expect("test fixture must compile or produce the expected match");
    for haystack in cases {
        assert_eq!(
            ThreadName.count(haystack),
            reference.find_iter(haystack).count(),
            "{haystack:?}"
        );
        let ours = ThreadName
            .captures(haystack)
            .and_then(|captures| captures.name("thread_name"))
            .map(|matched| matched.as_str());
        let theirs = reference
            .captures(haystack)
            .and_then(|captures| captures.name("thread_name"))
            .map(|matched| matched.as_str());
        assert_eq!(ours, theirs, "{haystack:?}");
    }
}

#[test]
fn anchored_run_tail_validator_is_structural() {
    let reference = regex::Regex::new(r"^([ab]+?)(x?\d)*$")
        .expect("test fixture must compile or produce the expected match");
    for haystack in ["", "a", "ab12", "abx1x2", "ab١x٢", "abx", "1"] {
        assert_eq!(
            GenericValidator.count(haystack),
            reference.find_iter(haystack).count(),
            "{haystack:?}"
        );
    }
}
