#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

const PATTERN: &str = r"(?i)(~|\b[a-z]:|[\w.*-]+)?[/\\][/\\\w.*-]*";
regex!(
    OptionalPath,
    r"(?i)(~|\b[a-z]:|[\w.*-]+)?[/\\][/\\\w.*-]*",
    dialect = Rust
);

#[test]
fn optional_path_matches_regex_across_prefixes_unicode_and_offsets() {
    let reference = regex::Regex::new(PATTERN).unwrap();
    for haystack in [
        "",
        "/",
        "\\",
        "abc/",
        "x.y-z/a\\b",
        "foo:bar/baz",
        "C:/users/docs",
        ".C:/users",
        "abc.C:/users",
        "abcC:/users",
        "K:/file",
        "ſ:/file",
        "~/home",
        "~ /home",
        "αβ/γδ",
        "α.C:/β",
        "/a!/b",
        "foo/a bar/baz",
        "/// abc/",
        "abc-def: /other",
    ] {
        assert_eq!(
            OptionalPath.count(haystack),
            reference.find_iter(haystack).count(),
            "{haystack:?}"
        );
        for from in haystack
            .char_indices()
            .map(|(index, _)| index)
            .chain(core::iter::once(haystack.len()))
        {
            assert_eq!(
                OptionalPath.is_match_at(haystack, from),
                reference.is_match_at(haystack, from),
                "{haystack:?} from={from}"
            );
            assert_eq!(
                OptionalPath.find_at(haystack, from).map(|m| m.range()),
                reference.find_at(haystack, from).map(|m| m.range()),
                "{haystack:?} from={from}"
            );
            assert_eq!(
                OptionalPath
                    .captures_at(haystack, from)
                    .map(|caps| (caps.overall().range(), caps.get(1).map(|m| m.range()),)),
                reference
                    .captures_at(haystack, from)
                    .map(|caps| (caps.get(0).unwrap().range(), caps.get(1).map(|m| m.range()),)),
                "{haystack:?} from={from}"
            );
        }
    }
}
