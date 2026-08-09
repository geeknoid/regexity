#![allow(missing_docs, reason = "test code")]

use core::iter;

use regexity::{Regex, regex};

const PATTERN: &str = r"(?s)(\s*)(?<name>\w+)(\s+)(?<desc>.*)$";

regex!(
    EndDescriptionRecord,
    r"(?s)(\s*)(?<name>\w+)(\s+)(?<desc>.*)$",
    dialect = Rust
);

#[test]
fn end_description_matches_regex_across_names_spaces_and_offsets() {
    let reference = regex::Regex::new(PATTERN)
        .expect("test fixture must compile or produce the expected match");
    for haystack in [
        "",
        "a",
        "a ",
        "a \n",
        "a\u{b}description",
        "\u{b}a\u{b}description",
        " a b",
        " \u{2003}β\tlong\nbody",
        "a! b c",
        " a! b c",
        "one\ntwo description",
        "one \u{2003}π! end",
        "ab_\t\nfoo",
        "abé  test",
        "abc\u{301}  test",
        "abc  ",
        " \t ! ",
    ] {
        assert_eq!(
            EndDescriptionRecord.count(haystack),
            reference.find_iter(haystack).count(),
            "{haystack:?}"
        );
        for from in haystack
            .char_indices()
            .map(|(index, _)| index)
            .chain(iter::once(haystack.len()))
        {
            assert_eq!(
                EndDescriptionRecord.is_match_at(haystack, from),
                reference.is_match_at(haystack, from),
                "{haystack:?} from={from}"
            );
            assert_eq!(
                EndDescriptionRecord
                    .find_at(haystack, from)
                    .map(|m| m.range()),
                reference.find_at(haystack, from).map(|m| m.range()),
                "{haystack:?} from={from}"
            );
            assert_eq!(
                EndDescriptionRecord
                    .captures_at(haystack, from)
                    .map(|caps| (
                        caps.overall().range(),
                        (1..=4)
                            .map(|index| caps.get(index).map(|m| m.range()))
                            .collect::<Vec<_>>()
                    )),
                reference.captures_at(haystack, from).map(|caps| (
                    caps.get(0)
                        .expect("test fixture must compile or produce the expected match")
                        .range(),
                    (1..=4)
                        .map(|index| caps.get(index).map(|m| m.range()))
                        .collect::<Vec<_>>()
                )),
                "{haystack:?} from={from}"
            );
        }
    }
}
