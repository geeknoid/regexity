#![allow(missing_docs, reason = "test code")]

use core::iter;

use regexity::{Regex, regex};

const PATTERN: &str = r"\/([\w\s~$.-]+\.\w+)+$";

regex!(EndPath, r"\/([\w\s~$.-]+\.\w+)+$", dialect = Rust);

#[test]
fn final_exclusive_prefix_preserves_captures_and_offsets() {
    let reference = regex::Regex::new(PATTERN)
        .expect("test fixture must compile or produce the expected match");
    for haystack in [
        "",
        "/",
        "/a.txt",
        "/a.txt\n",
        "/a.txt/a.jpg",
        "/a.txt.b.jpg",
        "/a.b.c",
        "prefix/a.txt",
        "prefix/a.txt extra",
        "/a.txt/é.txt",
        "/a.txt/é.β",
        "/a b.txt",
        "/a .txt",
        "prefix/a.txt\n",
    ] {
        assert_eq!(
            EndPath.count(haystack),
            reference.find_iter(haystack).count(),
            "{haystack:?}"
        );
        for from in haystack
            .char_indices()
            .map(|(index, _)| index)
            .chain(iter::once(haystack.len()))
        {
            assert_eq!(
                EndPath.is_match_at(haystack, from),
                reference.is_match_at(haystack, from),
                "{haystack:?} from={from}"
            );
            assert_eq!(
                EndPath.find_at(haystack, from).map(|m| m.range()),
                reference.find_at(haystack, from).map(|m| m.range()),
                "{haystack:?} from={from}"
            );
            assert_eq!(
                EndPath
                    .captures_at(haystack, from)
                    .map(|c| (c.overall().range(), c.get(1).map(|m| m.range()))),
                reference.captures_at(haystack, from).map(|c| (
                    c.get(0)
                        .expect("test fixture must compile or produce the expected match")
                        .range(),
                    c.get(1).map(|m| m.range())
                )),
                "{haystack:?} from={from}"
            );
        }
    }
}
