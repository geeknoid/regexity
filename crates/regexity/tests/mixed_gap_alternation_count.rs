#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

const PATTERN: &str = r"2\s*\+\s*2|two plus two";

regex!(TwoPlusTwo, r"2\s*\+\s*2|two plus two", dialect = Rust);
regex!(
    DirectiveAlternation,
    r"// *no-check-names|#error",
    dialect = Python
);

fn assert_parity(haystack: &str) {
    let reference = regex::Regex::new(PATTERN).unwrap();
    assert_eq!(
        TwoPlusTwo.count(haystack),
        reference.find_iter(haystack).count(),
        "{haystack:?}"
    );
    assert_eq!(
        TwoPlusTwo.find(haystack).map(|matched| matched.as_str()),
        reference.find(haystack).map(|matched| matched.as_str()),
        "{haystack:?}"
    );
}

#[test]
fn mixed_gap_alternation_preserves_whitespace_and_non_overlap() {
    for haystack in [
        "",
        "2+2",
        "2 \t+\n 2",
        "2\u{2003}+\u{00a0}2",
        "two plus two",
        "2+2two plus two2 + 2",
        "two plus tw",
        "22++22",
        "two plus two plus two",
        "12+2",
    ] {
        assert_parity(haystack);
    }
}

#[test]
fn dense_candidates_and_near_misses_remain_correct() {
    let dense = format!("{}2 + 2{}", "+".repeat(8_192), "+".repeat(8_192));
    assert_parity(&dense);

    let near_misses = "2 + x ".repeat(2_048);
    assert_parity(&near_misses);
}

#[test]
fn literal_space_gap_and_exact_branch_match_reference() {
    let pattern = r"// *no-check-names|#error";
    let reference = regex::Regex::new(pattern).unwrap();
    for haystack in [
        "//no-check-names",
        "// no-check-names",
        "//        no-check-names",
        "#error",
        "//\tno-check-names",
        "// no-check-name",
        "x#error// no-check-names",
        "//  no-check-names#error",
        &format!(
            "{}// no-check-names#error",
            "//                     no-check-name #erro ".repeat(4_096)
        ),
    ] {
        assert_eq!(
            DirectiveAlternation.count(haystack),
            reference.find_iter(haystack).count(),
            "{haystack:?}"
        );
        assert_eq!(
            DirectiveAlternation
                .find(haystack)
                .map(|matched| matched.range()),
            reference.find(haystack).map(|matched| matched.range()),
            "{haystack:?}"
        );
    }
}

#[test]
fn directive_openers_preserve_priority_and_dense_retry() {
    let pattern = r"// *no-check-names|#error";
    let reference = regex::Regex::new(pattern).unwrap();
    let haystack = format!(
        "{}// no-check-names#error//no-check-names",
        "//                   no-check-name #erro ".repeat(8_192)
    );
    assert_eq!(
        DirectiveAlternation
            .find_iter(&haystack)
            .map(|matched| matched.range())
            .collect::<Vec<_>>(),
        reference
            .find_iter(&haystack)
            .map(|matched| matched.range())
            .collect::<Vec<_>>()
    );
    assert_eq!(
        DirectiveAlternation.count(&haystack),
        reference.find_iter(&haystack).count()
    );
}
