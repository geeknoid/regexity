#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

regex!(UnicodeUppercase, r"\p{Lu}", dialect = Rust);
regex!(BoundedQuotes, r#"["'][^"']{0,30}[?!.]["']"#, dialect = Rust);

fn check_parity<R: Regex<str>>(ours: &R, pattern: &str) {
    let reference = regex::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match");
    for haystack in [
        "",
        "AZ az \u{c9}\u{e9} \u{3a3}\u{3c3} \u{1c5}\u{1c4} \u{212a}k \u{130}i \u{17f}S",
        "A\u{301}B\u{2003}\u{2126}\u{1c8}\u{c6}\u{df}",
        "'Hello!' \"What?\" 'yes.' \"no!\"",
        "\"Hi?!\" 'a.b!' \"x\"'!\"",
        "\'a\u{301}!\' \'D\u{e9}j\u{e0}?\' \'all\"true!\'",
        "\"123456789012345678901234567890?\"",
        "\"1234567890123456789012345678901?\"",
        "\"a\"'b!' \"...\" 'a.b?'",
        "'hello\u{2003}world!'",
    ] {
        assert_eq!(
            ours.find_iter(haystack)
                .map(|matched| matched.range())
                .collect::<Vec<_>>(),
            reference
                .find_iter(haystack)
                .map(|matched| matched.range())
                .collect::<Vec<_>>(),
            "{pattern} spans {haystack:?}"
        );
        assert_eq!(
            ours.count(haystack),
            reference.find_iter(haystack).count(),
            "{pattern} count {haystack:?}"
        );
        for from in haystack
            .char_indices()
            .map(|(offset, _)| offset)
            .chain([haystack.len()])
        {
            assert_eq!(
                ours.find_at(haystack, from).map(|matched| matched.range()),
                reference
                    .find_at(haystack, from)
                    .map(|matched| matched.range()),
                "{pattern} find {haystack:?} from={from}"
            );
            assert_eq!(
                ours.is_match_at(haystack, from),
                reference.is_match_at(haystack, from),
                "{pattern} is_match {haystack:?} from={from}"
            );
            assert_eq!(
                ours.captures_at(haystack, from)
                    .map(|captures| captures.overall().range()),
                reference
                    .captures_at(haystack, from)
                    .map(|captures| captures
                        .get(0)
                        .expect("test fixture must compile or produce the expected match")
                        .range()),
                "{pattern} captures {haystack:?} from={from}"
            );
        }
    }
}

#[test]
fn unicode_single_class_and_bounded_delimiters_match_reference() {
    check_parity(&UnicodeUppercase, r"\p{Lu}");
    check_parity(&BoundedQuotes, r#"["'][^"']{0,30}[?!.]["']"#);
}
