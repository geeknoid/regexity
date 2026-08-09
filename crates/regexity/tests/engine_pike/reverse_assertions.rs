//! Differential coverage for assertions evaluated by reverse NFA programs.

use regexity::{Regex as _, regex};

regex!(
    AsciiBoundary,
    r"(?s:.)*(?-u:\b)needle\z",
    force_backend = Reverse
);
regex!(
    LineBoundary,
    r"(?s:.)*(?m:^needle)\z",
    force_backend = Reverse
);
regex!(
    CrlfLineBoundary,
    r"(?s:.)*(?m:^needle)\z",
    crlf,
    force_backend = Reverse
);
regex!(
    JavaLineBoundary,
    r"(?s:.)*(?m:^needle)\z",
    dialect = Java,
    force_backend = Reverse
);
regex!(
    InnerEndZ,
    r"(?s:.)*\Z\n\z",
    dialect = Pcre,
    force_backend = Reverse
);
regex!(
    InnerEndZAny,
    "(?s:.)*\\Z\u{2028}\\z",
    dialect = Java,
    force_backend = Reverse
);
regex!(
    UnicodeBoundary,
    r"(?s:.)*\b[a-z]{1,8}\z",
    force_backend = Reverse
);

#[test]
fn ascii_word_context_is_mirrored_across_the_match_start() {
    let oracle = regex::Regex::new(r"(?s:.)*(?-u:\b)needle\z")
        .expect("test fixture must compile or produce the expected match");
    for haystack in ["needle", "a needle", "sneedle", "needle\n", "é needle"] {
        assert_eq!(
            AsciiBoundary.find(haystack).map(|m| (m.start(), m.end())),
            oracle.find(haystack).map(|m| (m.start(), m.end())),
            "{haystack:?}"
        );
    }
}

#[test]
fn single_byte_and_crlf_line_context_keep_the_between_pair_excluded() {
    let oracle = regex::Regex::new(r"(?s:.)*(?m:^needle)\z")
        .expect("test fixture must compile or produce the expected match");
    for haystack in ["needle", "a\nneedle", "a\rneedle", "a\r\nneedle"] {
        assert_eq!(
            LineBoundary.find(haystack).map(|m| (m.start(), m.end())),
            oracle.find(haystack).map(|m| (m.start(), m.end())),
            "single-byte {haystack:?}"
        );
    }

    assert!(CrlfLineBoundary.is_match("a\r\nneedle"));
    assert!(CrlfLineBoundary.is_match("a\rneedle"));
    assert!(!CrlfLineBoundary.is_match("a\r\nxneedle"));
}

#[test]
fn java_multibyte_line_context_is_evaluated_at_character_boundaries() {
    assert!(JavaLineBoundary.is_match("a\u{2028}needle"));
    assert!(JavaLineBoundary.is_match("a\u{85}needle"));
    assert!(JavaLineBoundary.is_match("a\r\nneedle"));
    assert!(!JavaLineBoundary.is_match("a\u{2028}xneedle"));
}

#[test]
fn nonterminal_end_z_assertions_keep_final_newline_semantics() {
    assert!(InnerEndZ.is_match("abc\n"));
    assert!(InnerEndZ.is_match("abc\n\n"));
    assert!(!InnerEndZ.is_match("abc\nx"));
    assert!(InnerEndZAny.is_match("abc\u{2028}"));
    assert!(!InnerEndZAny.is_match("abc\u{2028}\n"));
}

#[test]
fn unicode_word_boundaries_use_decoded_neighboring_characters_in_reverse() {
    let oracle = regex::Regex::new(r"(?s:.)*\b[a-z]{1,8}\z")
        .expect("test fixture must compile or produce the expected match");
    for haystack in [
        "word",
        "é word",
        "éword",
        "α word",
        "αword",
        "wordβ",
        "two words",
    ] {
        assert_eq!(
            UnicodeBoundary.find(haystack).map(|m| (m.start(), m.end())),
            oracle.find(haystack).map(|m| (m.start(), m.end())),
            "{haystack:?}"
        );
    }
}
