//! Rust source admission against the linked `regex` reference (TODO CON2).
//!
//! Builder success means frontend/code-generation admission, not that the
//! generated tokens have been compiled or executed. Reference capture checks
//! below describe the native oracle only; they are not generated-code parity.

use regexity_macros_impl::dialect::Dialect;
use regexity_macros_impl::{CompileError, CompileErrorKind, RegexBuilder};

fn assert_parse_error(error: &CompileError, pattern: &str) {
    assert_eq!(error.kind(), CompileErrorKind::Parse, "{pattern:?}: {error}");
    let position = error.pos().expect("a source error must carry a position");
    assert!(
        position <= pattern.chars().count(),
        "{pattern:?}: source position {position} is outside the pattern"
    );
    assert!(!error.message().is_empty(), "{pattern:?}");
}

fn assert_rust_admission(pattern: &str, accepted: bool) {
    let reference = regex::Regex::new(pattern);
    assert_eq!(
        reference.is_ok(),
        accepted,
        "reference admission for {pattern:?}: {reference:?}"
    );
    let builder = RegexBuilder::new("SourceAdmission", pattern).dialect(Dialect::Rust);
    let built = builder.build();
    let reported = builder.build_reporting();
    let facts = builder.codegen_facts();
    assert_eq!(built.is_ok(), accepted, "build: {pattern:?}: {built:?}");
    assert_eq!(
        reported.is_ok(),
        accepted,
        "build_reporting: {pattern:?}: {reported:?}"
    );
    assert_eq!(
        facts.is_ok(),
        accepted,
        "codegen_facts: {pattern:?}: {facts:?}"
    );
    if !accepted {
        assert_parse_error(&built.expect_err("invalid source"), pattern);
        assert_parse_error(&reported.expect_err("invalid source"), pattern);
        assert_parse_error(&facts.expect_err("invalid source"), pattern);
    }
}

fn named_patterns(name: &str) -> [String; 2] {
    [format!("(?<{name}>x)"), format!("(?P<{name}>x)")]
}

#[test]
fn rust_capture_names_reject_invalid_initial_and_continuation_characters() {
    let names = ["1", "a-b", "", ".a", "[a", "a b", "a\u{0301}", "a\u{200c}"];
    let mut cases = 0;
    for name in names {
        for pattern in named_patterns(name) {
            assert_rust_admission(&pattern, false);
            cases += 1;
        }
    }
    assert_eq!(cases, 16);
}

#[test]
fn rust_capture_names_accept_reference_unicode_and_punctuation_grammar() {
    // Alphabetic is not just Letter; alphanumeric is not just ASCII decimal.
    let names = [
        "_",
        "_1",
        "a.b[c]",
        "\u{03b1}\u{00b2}",
        "\u{4e2d}\u{2167}",
        "\u{0345}",
    ];
    let mut cases = 0;
    for name in names {
        for pattern in named_patterns(name) {
            assert_rust_admission(&pattern, true);
            let reference = regex::Regex::new(&pattern).expect("reference accepts valid name");
            assert_eq!(
                reference.capture_names().collect::<Vec<_>>(),
                [None, Some(name)],
                "{pattern:?}"
            );
            for (haystack, expected) in [
                ("", None),
                ("x", Some((0, 1))),
                ("\u{03b1}x", Some((2, 3))),
            ] {
                let actual = reference.captures(haystack).map(|captures| {
                    let whole = captures.get(0).expect("whole match");
                    let named = captures.name(name).expect("named capture");
                    assert_eq!(whole.range(), named.range(), "{pattern:?}");
                    assert_eq!(named.as_str(), "x", "{pattern:?}");
                    (named.start(), named.end())
                });
                assert_eq!(actual, expected, "{pattern:?} on {haystack:?}");
            }
            cases += 1;
        }
    }
    assert_eq!(cases, 12);
}

#[test]
fn rust_valid_capture_names_still_reject_duplicates_across_both_spellings() {
    for pattern in [
        "(?<a>x)(?<a>x)",
        "(?P<a>x)(?P<a>x)",
        "(?<a>x)(?P<a>x)",
        "(?P<a>x)(?<a>x)",
    ] {
        assert_rust_admission(pattern, false);
    }
}

#[test]
fn ordinary_named_captures_remain_available_in_other_dialects() {
    for (dialect, pattern) in [
        (Dialect::DotNet, "(?<name>x)"),
        (Dialect::Pcre, "(?<name>x)"),
        (Dialect::Python, "(?P<name>x)"),
        (Dialect::JavaScript, "(?<name>x)"),
        (Dialect::Java, "(?<name>x)"),
        (Dialect::Go, "(?P<name>x)"),
    ] {
        let result = RegexBuilder::new("OtherDialect", pattern)
            .dialect(dialect)
            .build();
        assert!(result.is_ok(), "{dialect:?} {pattern:?}: {result:?}");
    }
}
