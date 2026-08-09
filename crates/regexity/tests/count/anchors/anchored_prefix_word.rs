#![allow(missing_docs, reason = "test code")]

use core::iter;

use regexity::{Regex, regex};

const PATTERN: &str = r"^(?:const |in |out )*(\w+)";

regex!(
    AnchoredPrefixWord,
    r"^(?:const |in |out )*(\w+)",
    dialect = Rust
);

#[test]
fn disjoint_prefix_backtracking_preserves_captures() {
    let reference = regex::Regex::new(PATTERN)
        .expect("test fixture must compile or produce the expected match");
    for haystack in [
        "",
        "a",
        "a!",
        "const ",
        "const x",
        "const in ",
        "const in out x",
        "const in out ",
        "in β",
        "out café",
        "const π more",
        "const const ",
        "out _",
        "const in out abc\n",
    ] {
        assert_eq!(
            AnchoredPrefixWord.count(haystack),
            reference.find_iter(haystack).count(),
            "{haystack:?}"
        );
        for from in haystack
            .char_indices()
            .map(|(index, _)| index)
            .chain(iter::once(haystack.len()))
        {
            assert_eq!(
                AnchoredPrefixWord.is_match_at(haystack, from),
                reference.is_match_at(haystack, from),
                "{haystack:?} from={from}"
            );
            assert_eq!(
                AnchoredPrefixWord
                    .find_at(haystack, from)
                    .map(|m| m.range()),
                reference.find_at(haystack, from).map(|m| m.range()),
                "{haystack:?} from={from}"
            );
            assert_eq!(
                AnchoredPrefixWord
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
