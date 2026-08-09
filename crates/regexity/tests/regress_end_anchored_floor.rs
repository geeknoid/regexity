#![allow(missing_docs, missing_debug_implementations)]

use regexity::{Regex, regex};

regex!(
    ReleaseSuffix,
    r"(\w+)[-_](release|version)$",
    dialect = Rust
);
regex!(TagSuffix, r"([a-z]+)[._](alpha|beta)$", dialect = Rust);

#[test]
fn end_anchored_count_and_search_match_the_reference() {
    fn check<R: Regex>(ours: &R, pattern: &str) {
        let reference = regex::Regex::new(pattern).unwrap();
        let long = "a_".repeat(4096);
        for input in [
            "",
            "foo-release",
            "foo_version\n",
            "zz_alpha",
            "zz.beta",
            "abc-def-alpha",
            long.as_str(),
        ] {
            assert_eq!(
                ours.find(input).map(|m| (m.start(), m.end())),
                reference.find(input).map(|m| (m.start(), m.end())),
                "{pattern}: {input:?}",
            );
            assert_eq!(
                ours.count(input),
                reference.find_iter(input).count(),
                "{pattern}"
            );
            assert_eq!(ours.is_match(input), reference.is_match(input), "{pattern}");
        }
    }
    check(&ReleaseSuffix, r"(\w+)[-_](release|version)$");
    check(&TagSuffix, r"([a-z]+)[._](alpha|beta)$");
}
