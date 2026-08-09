#![allow(missing_docs, reason = "test code")]

use std::sync::OnceLock;

use regexity::{Regex, regex};

regex!(
    ClosingThoughtTag,
    r"</(?:think(?:ing)?|thought|reasoning|internal[_-]?thought)>",
    dialect = Python
);

fn assert_parity(haystack: &str) {
    static REFERENCE: OnceLock<regex::Regex> = OnceLock::new();
    let reference = REFERENCE.get_or_init(|| {
        regex::Regex::new(r"</(?:think(?:ing)?|thought|reasoning|internal[_-]?thought)>")
            .expect("test fixture must compile or produce the expected match")
    });
    assert_eq!(
        ClosingThoughtTag.count(haystack),
        reference.find_iter(haystack).count(),
        "{haystack:?}"
    );
    assert_eq!(
        ClosingThoughtTag.count(haystack),
        ClosingThoughtTag.find_iter(haystack).count(),
        "{haystack:?}"
    );
}

#[test]
fn all_nested_optional_variants_match_in_priority_order() {
    for haystack in [
        "</thinking>",
        "</think>",
        "</thought>",
        "</reasoning>",
        "</internal_thought>",
        "</internal-thought>",
        "</internalthought>",
        "</thinking></think></internal_thought>",
        "</thinkinging>",
        "</internal--thought>",
        "</internal_thought",
    ] {
        assert_parity(haystack);
    }

    let matches = ClosingThoughtTag
        .find_iter("</thinking></think>")
        .map(|matched| matched.as_str())
        .collect::<Vec<_>>();
    assert_eq!(matches, ["</thinking>", "</think>"]);
}

#[test]
fn dense_prefixes_and_near_misses_match_reference() {
    for haystack in [
        "</think".repeat(8 * 1024),
        "</thinkingx>".repeat(4 * 1024),
        "</internal+thought>".repeat(4 * 1024),
        "</reasoning".repeat(4 * 1024),
        "ordinary Unicode prose 世界 ".repeat(4 * 1024),
    ] {
        assert_parity(&haystack);
    }
}
