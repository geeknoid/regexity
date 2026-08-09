#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

regex!(
    Comments,
    r"(/\*([^*]|\*+[^*/*])*\*+/)|(--[^\n]*\n)",
    dialect = Rust
);
regex!(
    GenericSpans,
    r"(BEGIN(?:[^E]|E+[^EN])*E+ND)|(//[^\n]*\n)",
    dialect = Rust
);
regex!(ShortPrefixSpans, r"az.*|aq[\s\S]*?zx", dialect = Rust);
regex!(
    CapturedShortPrefixSpans,
    r"aq([\s\S]*?)zx|az.*",
    dialect = Rust
);
regex!(LineOrBlockComments, r"//.*|/\*[\s\S]*?\*/", dialect = Rust);
regex!(
    BlockOrLineComments,
    r"/\*([\s\S]*?)\*/|//.*",
    dialect = Rust
);

#[test]
fn short_alternative_prefix_guards_preserve_counts() {
    let references = [
        r"az.*|aq[\s\S]*?zx",
        r"aq([\s\S]*?)zx|az.*",
        r"//.*|/\*[\s\S]*?\*/",
        r"/\*([\s\S]*?)\*/|//.*",
    ]
    .map(|pattern| {
        regex::Regex::new(pattern).expect("test fixture must compile or produce the expected match")
    });
    for length in [0, 1, 2, 31, 32, 255, 256, 257, 4096] {
        for background in ["a", "/", "λ", "a/", "λ/ a"] {
            let prefix = background.repeat(length);
            for suffix in [
                "",
                "aztail\n",
                "aqunterminated azvalid\n",
                "aqouter azinner\nzxaztail",
                "//line /* not block */\n/*next*/",
                "/*unterminated //valid\n",
                "/*outer //inner\n*/ //tail",
            ] {
                let haystack = format!("{prefix}{suffix}");
                let actual = [
                    ShortPrefixSpans.count(&haystack),
                    CapturedShortPrefixSpans.count(&haystack),
                    LineOrBlockComments.count(&haystack),
                    BlockOrLineComments.count(&haystack),
                ];
                for (index, reference) in references.iter().enumerate() {
                    assert_eq!(
                        actual[index],
                        reference.find_iter(&haystack).count(),
                        "pattern {index}, input {haystack:?}"
                    );
                }
            }
        }
    }
}

fn assert_comment_parity(haystack: &str) {
    let reference = regex::Regex::new(r"(/\*([^*]|\*+[^*/*])*\*+/)|(--[^\n]*\n)")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        Comments.count(haystack),
        reference.find_iter(haystack).count(),
        "{haystack:?}"
    );
    assert_eq!(
        Comments.find(haystack).map(|matched| matched.as_str()),
        reference.find(haystack).map(|matched| matched.as_str()),
        "{haystack:?}"
    );
    let ours = Comments
        .captures(haystack)
        .and_then(|captures| captures.get(1))
        .map(|matched| matched.as_str());
    let theirs = reference
        .captures(haystack)
        .and_then(|captures| captures.get(1))
        .map(|matched| matched.as_str());
    assert_eq!(ours, theirs, "{haystack:?}");
}

#[test]
fn comment_span_count_preserves_edge_cases() {
    for haystack in [
        "",
        "/* one */",
        "-- one\n",
        "/* one *//* two */-- three\n",
        "/* unterminated -- valid\n",
        "/**/--x\n/***/",
        "/ not /* close / still */ -- tail\n",
        "-- no newline",
        "/* misleading ** / */",
        "-- /* not block */\n/* -- not line */",
    ] {
        assert_comment_parity(haystack);
    }
}

#[test]
fn multi_delimited_count_is_structural() {
    let reference = regex::Regex::new(r"(BEGIN(?:[^E]|E+[^EN])*E+ND)|(//[^\n]*\n)")
        .expect("test fixture must compile or produce the expected match");
    for haystack in [
        "BEGIN left END//right\n",
        "BEGIN unterminated // valid\n",
        "//one\n//two\n",
        "BEGINEEEND",
    ] {
        assert_eq!(
            GenericSpans.count(haystack),
            reference.find_iter(haystack).count(),
            "{haystack:?}"
        );
    }
}

#[test]
fn dense_and_unterminated_comment_openers_remain_linear_and_correct() {
    for haystack in [
        format!("{}--valid\n", "/*".repeat(16_384)),
        format!("{}/*closed*/", "/*unterminated ".repeat(8_192)),
        format!("{}--unterminated", "--".repeat(32_768)),
        format!("{}--closed\n", "/-".repeat(32_768)),
    ] {
        assert_comment_parity(&haystack);
    }
}
