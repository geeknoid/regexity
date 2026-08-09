#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::unwrap_used,
    reason = "test code"
)]

use regexity::{Regex, regex};

regex!(
    SpanText,
    r"(?:(?<one>a)|(b))(c(d))(e)?(f)(g)(h)(i)(j)(k)(l)(m)(n)(o)(p)",
    dialect = Pcre
);
regex!(SpanEmpty, r"()()()()()()()()()()()()()()()()|x");
regex!(
    SpanBytes,
    r"(a)(b)(c)(d)(e)(f)(g)(h)(i)(j)(k)(l)(m)(n)(o)(p)",
    bytes
);
regex!(
    SpanBackref,
    r"(a)(b)(c)(d)(e)(f)(g)(h)(i)(j)(k)(l)(m)(n)(o)(p)\1",
    dialect = Pcre
);

// The generated capture-free helper must not reserve this caller-visible name.
struct SpanTextSpanOnly;

#[test]
fn whole_match_apis_agree_with_capture_apis() {
    let _ = SpanTextSpanOnly;
    let haystack = "xxacdefghijklmnop yybcdfghijklmnop";
    let finds: Vec<_> = SpanText.find_iter(haystack).map(|m| m.range()).collect();
    let captures: Vec<_> = SpanText
        .captures_iter(haystack)
        .map(|c| {
            c.get(0)
                .expect("test fixture must compile or produce the expected match")
                .range()
        })
        .collect();

    assert_eq!(finds, vec![2..17, 20..34]);
    assert_eq!(finds, captures);
    assert_eq!(SpanText.count(haystack), finds.len());

    let first = SpanText
        .captures(haystack)
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(first.name_text("one"), Some("a"));
    assert_eq!(first.text(2), None);
    assert_eq!(first.text(4), Some("d"));
    assert_eq!(first.text(5), Some("e"));

    let second = SpanText
        .captures_at(haystack, 18)
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(second.name_text("one"), None);
    assert_eq!(second.text(2), Some("b"));
    assert_eq!(second.text(5), None);
}

#[test]
fn empty_matches_keep_utf8_iteration_progress() {
    let haystack = "éx";
    let finds: Vec<_> = SpanEmpty.find_iter(haystack).map(|m| m.range()).collect();
    let captures: Vec<_> = SpanEmpty
        .captures_iter(haystack)
        .map(|c| {
            c.get(0)
                .expect("test fixture must compile or produce the expected match")
                .range()
        })
        .collect();

    assert_eq!(finds, vec![0..0, 2..2, 3..3]);
    assert_eq!(finds, captures);
    assert_eq!(SpanEmpty.count(haystack), finds.len());
}

#[test]
fn span_only_matching_supports_byte_haystacks() {
    let haystack = b"\xffabcdefghijklmnop\xfeabcdefghijklmnop".as_slice();
    let finds: Vec<_> = SpanBytes.find_iter(haystack).map(|m| m.range()).collect();
    let captures: Vec<_> = SpanBytes
        .captures_iter(haystack)
        .map(|c| {
            c.get(0)
                .expect("test fixture must compile or produce the expected match")
                .range()
        })
        .collect();

    assert_eq!(finds, vec![1..17, 18..34]);
    assert_eq!(finds, captures);
    assert_eq!(SpanBytes.count(haystack), finds.len());
}

#[test]
fn capture_dependent_patterns_keep_the_capture_aware_matcher() {
    assert!(SpanBackref.is_match("xxabcdefghijklmnopa"));
    assert!(!SpanBackref.is_match("xxabcdefghijklmnopb"));
    assert_eq!(SpanBackref.count("abcdefghijklmnopa abcdefghijklmnopa"), 2);
    assert_eq!(
        SpanBackref
            .captures("abcdefghijklmnopa")
            .expect("test fixture must compile or produce the expected match")
            .text(1),
        Some("a")
    );
}
