#![allow(missing_docs, reason = "test code")]

use core::iter;

use regexity::{Regex, regex};

const PATTERN: &str = r"\w+|[^\w\s]+";

regex!(WordPunctuation, r"\w+|[^\w\s]+", dialect = Rust);
regex!(WholeWordPunctuation, r"\A[\w:/-]+\z", dialect = Rust);
regex!(WholeWordWhitespace, r"\A[\w\s,;]+\z", dialect = Rust);
regex!(WholeNonspaceQuestion, r"\A[^\s?]+\z", dialect = Rust);

#[test]
fn whole_unicode_class_runs_preserve_terminal_and_scalar_validation() {
    #[expect(
        clippy::needless_pass_by_value,
        reason = "the fixture helper accepts owned inputs to keep matcher and builder call sites uniform"
    )]
    fn check_matcher(compiled: impl Regex<str>, reference: &regex::Regex, haystack: &str) {
        assert_eq!(
            compiled.count(haystack),
            reference.find_iter(haystack).count(),
            "{haystack:?}"
        );
        for from in haystack
            .char_indices()
            .map(|(index, _)| index)
            .chain(iter::once(haystack.len()))
        {
            assert_eq!(
                compiled.is_match_at(haystack, from),
                reference.is_match_at(haystack, from),
                "{haystack:?} from={from}"
            );
            assert_eq!(
                compiled
                    .find_at(haystack, from)
                    .map(|matched| matched.range()),
                reference
                    .find_at(haystack, from)
                    .map(|matched| matched.range()),
                "{haystack:?} from={from}"
            );
        }
    }

    let reference = regex::Regex::new(r"\A[\w:/-]+\z")
        .expect("test fixture must compile or produce the expected match");
    let whitespace = regex::Regex::new(r"\A[\w\s,;]+\z")
        .expect("test fixture must compile or produce the expected match");
    let nonspace = regex::Regex::new(r"\A[^\s?]+\z")
        .expect("test fixture must compile or produce the expected match");

    let check = |haystack: &str| {
        check_matcher(WholeWordPunctuation, &reference, haystack);
        check_matcher(WholeWordWhitespace, &whitespace, haystack);
        check_matcher(WholeNonspaceQuestion, &nonspace, haystack);
    };
    for haystack in [
        "",
        "a",
        "/",
        "αβ:/-",
        "é中",
        "\u{10400}",
        "\u{0661}",
        "\u{0301}",
        "\u{200c}",
        "\u{200b}",
        "α?β",
        "αβ?",
        "αβ\n",
        "\nαβ",
        "α\u{2003}β",
        "α⚡β",
        "Ж字αβ,; \u{2003}",
    ] {
        check(haystack);
    }
    for length in [0, 1, 15, 16, 17, 31, 32, 63, 64, 65, 255, 256, 4096] {
        let prefix = "a".repeat(length);
        for haystack in [
            format!("{prefix}αβ:/"),
            format!("{prefix}αβ?"),
            format!("{prefix}α?β"),
            format!("{prefix}α\u{2003}β"),
            format!("{prefix}\u{10400}"),
        ] {
            check(&haystack);
        }
    }
}

#[test]
fn word_and_punctuation_runs_preserve_boundaries() {
    let reference = regex::Regex::new(PATTERN)
        .expect("test fixture must compile or produce the expected match");
    for haystack in [
        "",
        " ",
        "abc",
        "abc-def",
        "abc-123 xyz",
        "$-_",
        "é中⚡β",
        "é\u{2003}--",
        "a\u{0301}.b",
        "Hello, 世界!\n",
    ] {
        assert_eq!(
            WordPunctuation.count(haystack),
            reference.find_iter(haystack).count(),
            "{haystack:?}"
        );
        assert_eq!(
            WordPunctuation
                .find_iter(haystack)
                .map(|m| m.range())
                .collect::<Vec<_>>(),
            reference
                .find_iter(haystack)
                .map(|m| m.range())
                .collect::<Vec<_>>(),
            "{haystack:?}"
        );
        for from in haystack
            .char_indices()
            .map(|(index, _)| index)
            .chain(iter::once(haystack.len()))
        {
            assert_eq!(
                WordPunctuation.is_match_at(haystack, from),
                reference.is_match_at(haystack, from),
                "{haystack:?} from={from}"
            );
            assert_eq!(
                WordPunctuation.find_at(haystack, from).map(|m| m.range()),
                reference.find_at(haystack, from).map(|m| m.range()),
                "{haystack:?} from={from}"
            );
        }
    }
}
