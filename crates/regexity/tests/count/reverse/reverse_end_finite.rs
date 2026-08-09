#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

regex!(EndPunctuation, r"(\.|\?|;|!|,|\-)$", dialect = Rust);
regex!(OptionalPlural, r"(detail|internal)s?$", dialect = Python);
regex!(HexField, r"-[0-9a-f]{8}$", dialect = Go);
regex!(StarParen, r"\*\)$", dialect = Rust);
regex!(Brace, r"\}$", dialect = Rust);
regex!(Widths, r"_(128N?|256N?|512)$", dialect = Go);
regex!(Date, r"-\d{4}-\d{2}(-\d{2})?$", dialect = Rust);
regex!(Dash, r"-$", dialect = Go);

fn assert_count_find_parity<R: Regex>(regex: &R, haystack: &str) {
    assert_eq!(
        regex.count(haystack),
        regex.find_iter(haystack).count(),
        "{haystack:?}"
    );
}

#[test]
fn literal_alternatives_and_optional_suffixes_match_find() {
    for haystack in [
        "",
        ".",
        "?",
        ";",
        "!",
        ",",
        "-",
        "x.",
        "x?\n",
        "detail",
        "details",
        "internal",
        "internals",
        "DETAIL",
        "_128",
        "_128N",
        "_256",
        "_256N",
        "_512",
        "_512N",
        "prefix_128N",
        "*)",
        "x*)",
        "}",
        "x}",
        "x-",
        "-\n",
    ] {
        assert_count_find_parity(&EndPunctuation, haystack);
        assert_count_find_parity(&OptionalPlural, haystack);
        assert_count_find_parity(&StarParen, haystack);
        assert_count_find_parity(&Brace, haystack);
        assert_count_find_parity(&Widths, haystack);
        assert_count_find_parity(&Dash, haystack);
    }
}

#[test]
fn bounded_fields_optional_dates_and_unicode_digits_match_find() {
    for haystack in [
        "-0123abcd",
        "prefix-0123abcd",
        "-0123abc",
        "-0123abcg",
        "-deadbeef\n",
        "-2026-08",
        "-2026-08-30",
        "prefix-2026-08-30",
        "-٢٠٢٦-٠٨",
        "-٢٠٢٦-٠٨-٣٠",
        "-2026-8",
        "-2026-08-",
        "-2026-08-300",
    ] {
        assert_count_find_parity(&HexField, haystack);
        assert_count_find_parity(&Date, haystack);
    }
}

#[test]
fn final_newlines_and_long_nonmatches_match_find() {
    let long = "ordinary Unicode prose 世界 ".repeat(64 * 1024);
    macro_rules! check {
        ($regex:expr, $haystack:expr) => {
            assert_eq!($regex.count($haystack), $regex.find_iter($haystack).count())
        };
    }
    for suffix in ["", "\n", "\r\n", "\u{2028}"] {
        let haystack = format!("{long}{suffix}");
        check!(EndPunctuation, &haystack);
        check!(OptionalPlural, &haystack);
        check!(HexField, &haystack);
        check!(StarParen, &haystack);
        check!(Brace, &haystack);
        check!(Widths, &haystack);
        check!(Date, &haystack);
        check!(Dash, &haystack);
    }
}

#[test]
fn captures_remain_on_generic_matchers() {
    let punctuation = EndPunctuation
        .captures("prefix!")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        punctuation.get(1).map(|matched| matched.as_str()),
        Some("!")
    );

    let plural = OptionalPlural
        .captures("internals")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        plural.get(1).map(|matched| matched.as_str()),
        Some("internal")
    );

    let date = Date
        .captures("prefix-2026-08-30")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(date.get(1).map(|matched| matched.as_str()), Some("-30"));
}
