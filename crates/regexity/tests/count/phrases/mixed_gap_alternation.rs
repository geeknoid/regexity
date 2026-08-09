#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

const PATTERN: &str = r"2\s*\+\s*2|two plus two";

regex!(TwoPlusTwo, r"2\s*\+\s*2|two plus two", dialect = Rust);
regex!(
    PaddedKeywordOrDelimiter,
    r"(;?[_ ]+(?:plus|then)[_ ]+)|(;[ ]*)",
    dialect = Rust
);
regex!(
    BoundedKeywordOrDelimiter,
    r"(;?[_ ]+(?:plus|then)[_ ]+)|(;[ ]{0,2})",
    dialect = Rust
);
regex!(
    BoundaryKeywordOrDelimiter,
    r"\b(?:(;?[_ ]+(?:plus|then)[_ ]+)|(;[ ]*))\b",
    dialect = Rust
);
regex!(
    OverlappingDelimiterPadding,
    r"(;?[_ ]+(?:plus|then)[_ ]+)|(;[ ;]*)",
    dialect = Rust
);
regex!(
    DirectiveAlternation,
    r"// *no-check-names|#error",
    dialect = Python
);

fn assert_parity(haystack: &str) {
    let reference = regex::Regex::new(PATTERN)
        .expect("test fixture must compile or produce the expected match");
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
fn branch_literal_gates_keep_contexts_priorities_and_single_byte_alternatives() {
    fn assert_count(pattern: &impl Regex, text: &str) {
        let oracle = regex::Regex::new(pattern.as_str())
            .expect("test fixture must compile or produce the expected match");
        assert_eq!(
            pattern.count(text),
            oracle.find_iter(text).count(),
            "{}: {text:?}",
            pattern.as_str(),
        );
    }

    let reference = regex::Regex::new(PaddedKeywordOrDelimiter.as_str())
        .expect("test fixture must compile or produce the expected match");
    let near_misses = "plush thinner thenar café _plush _thenar ".repeat(512);
    for text in [
        String::new(),
        PaddedKeywordOrDelimiter.as_str().to_owned(),
        ";".to_owned(),
        ";;; ; ;;;".to_owned(),
        "a;b ;c;d;;e".to_owned(),
        "; plus ; then ;".to_owned(),
        " then plus ".to_owned(),
        "_plus_ _then_".to_owned(),
        "界 plus 世界 then \u{2003}".to_owned(),
        near_misses.clone(),
        format!("{near_misses} then "),
        format!("{near_misses};"),
        format!("{near_misses}_plus_"),
    ] {
        assert_count(&PaddedKeywordOrDelimiter, &text);
        assert_count(&BoundedKeywordOrDelimiter, &text);
        assert_count(&BoundaryKeywordOrDelimiter, &text);
        assert_count(&OverlappingDelimiterPadding, &text);
        assert_eq!(
            PaddedKeywordOrDelimiter
                .find_iter(&text)
                .map(|matched| matched.range())
                .collect::<Vec<_>>(),
            reference
                .find_iter(&text)
                .map(|matched| matched.range())
                .collect::<Vec<_>>(),
            "{text:?}",
        );
    }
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
    let reference = regex::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match");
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
    let reference = regex::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match");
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
