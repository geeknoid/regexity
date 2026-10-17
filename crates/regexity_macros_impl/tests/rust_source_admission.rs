//! Rust source admission against the linked `regex` reference (TODO CON2).
//!
//! Builder success means frontend/code-generation admission, not that the
//! generated tokens have been compiled or executed. Reference capture checks
//! below describe the native oracle only; they are not generated-code parity.

use regexity_macros_impl::dialect::Dialect;
use regexity_macros_impl::{CompileError, CompileErrorKind, RegexBuilder};

fn assert_parse_error(error: &CompileError, pattern: &str) {
    assert_eq!(
        error.kind(),
        CompileErrorKind::Parse,
        "{pattern:?}: {error}"
    );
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
            for (haystack, expected) in
                [("", None), ("x", Some((0, 1))), ("\u{03b1}x", Some((2, 3)))]
            {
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

#[test]
fn rust_comment_groups_are_not_extended_mode_comments() {
    for pattern in ["(?#comment)", "(?#)", "a(?#comment)b", "(?x:a(?#comment)b)"] {
        assert_rust_admission(pattern, false);
    }
    for pattern in ["(?x)a #comment\nb", r"\(\?\#x\)", "[(?#)]"] {
        assert_rust_admission(pattern, true);
    }
    for dialect in [Dialect::Pcre, Dialect::Python] {
        let result = RegexBuilder::new("CommentGroup", "a(?#comment)b")
            .dialect(dialect)
            .build();
        assert!(result.is_ok(), "{dialect:?}: {result:?}");
    }
}

#[test]
fn rust_opening_braces_require_an_atom_and_valid_repetition() {
    let rejected = [
        "{", "{1}", "{1,2}", "{,2}", "{name}", "a{", "a{}", "a{,}", "a{,2}", "a{z}", "a{1", "a{1,",
        "a{1,z}", "(?:{)", "a|{",
    ];
    for pattern in rejected {
        assert_rust_admission(pattern, false);
    }
    assert_eq!(rejected.len(), 15);
    for pattern in [r"\{", "[{]", "a{0}", "a{1,2}", "(?:ab){2}"] {
        assert_rust_admission(pattern, true);
    }
    for dialect in [Dialect::Python, Dialect::JavaScript] {
        for pattern in ["{", "a{", "a{z}"] {
            let result = RegexBuilder::new("LiteralBrace", pattern)
                .dialect(dialect)
                .build();
            assert!(result.is_ok(), "{dialect:?} {pattern:?}: {result:?}");
        }
    }
}

#[test]
fn rust_character_escapes_reject_foreign_controls_and_default_octal() {
    for escape in [r"\e", r"\cA", r"\c", r"\0", r"\00", r"\077", "\\\u{00e9}"] {
        assert_rust_admission(escape, false);
        assert_rust_admission(&format!("[{escape}]"), false);
    }
    for pattern in [r"[\1]", r"[\7]", r"[\8]", r"[\9]", r"[\<]", r"[\>]"] {
        assert_rust_admission(pattern, false);
    }
    for pattern in [
        r"\a", r"\f", r"\n", r"\r", r"\t", r"\v", r"\#", r"\&", r"\_", r"\ ",
    ] {
        assert_rust_admission(pattern, true);
    }
}

#[test]
fn rust_uppercase_unicode_escapes_accept_scalar_boundaries_and_extended_mode() {
    for escape in [
        r"\U00000000",
        r"\U00000041",
        r"\U0001F600",
        r"\U0010FFFF",
        r"\U{41}",
        r"\U{1F600}",
        r"\U{000000000041}",
    ] {
        assert_rust_admission(escape, true);
        assert_rust_admission(&format!("[{escape}]"), true);
    }
    for pattern in [
        r"[\U00000041-\U0000005A]",
        r"\U000000410",
        r"(?x)\U 0 0 0 0 0 0 4 1",
        "(?x)[\\U{ 4 #comment\n1 }]",
        r"(?x)\x 4 1",
        r"(?x)\u{ 4 1 }",
    ] {
        assert_rust_admission(pattern, true);
    }
}

#[test]
fn rust_uppercase_unicode_escapes_reject_malformed_and_non_scalar_values() {
    let escapes = [
        r"\U0000004",
        r"\U0000004G",
        r"\U{}",
        r"\U{41",
        r"\U00110000",
        r"\U0000D800",
        r"\UFFFFFFFF",
        r"\U{100000000}",
    ];
    for escape in escapes {
        assert_rust_admission(escape, false);
        assert_rust_admission(&format!("[{escape}]"), false);
    }
}

#[test]
fn rust_extended_mode_trivia_is_supported_in_each_numeric_escape_form() {
    for pattern in [
        "(?x)\\x #before digits\n4 #between digits\n1",
        "(?x)\\x #before brace\n{4 #inside brace\n1}",
        "(?x)\\u #before digits\n0 0 4 #between digits\n1",
        "(?x)\\u #before brace\n{4 #inside brace\n1}",
        "(?x)\\U #before digits\n0 0 0 0 0 0 4 #between digits\n1",
        "(?x)\\U #before brace\n{4 #inside brace\n1}",
    ] {
        assert_rust_admission(pattern, true);
    }
    for pattern in [
        r"\x 41",
        r"\x{4 1}",
        r"\u 0041",
        r"\u{4 1}",
        r"\U 00000041",
        r"\U{4 1}",
    ] {
        assert_rust_admission(pattern, false);
    }
}

#[test]
fn rust_octal_is_opt_in_and_foreign_control_escapes_remain_dialect_local() {
    for pattern in [r"\0", r"\077", r"[\0]", r"[\141]"] {
        for enabled in [false, true] {
            let reference = regex::RegexBuilder::new(pattern).octal(enabled).build();
            let frontend = RegexBuilder::new("OctalOption", pattern)
                .dialect(Dialect::Rust)
                .octal(enabled)
                .build();
            assert_eq!(reference.is_ok(), enabled, "{pattern:?}");
            assert_eq!(frontend.is_ok(), enabled, "{pattern:?}: {frontend:?}");
            if !enabled {
                assert_parse_error(&frontend.expect_err("octal is disabled"), pattern);
            }
        }
    }
    for dialect in [Dialect::Pcre, Dialect::DotNet, Dialect::Java] {
        for pattern in [r"\e", r"\cA", r"\0"] {
            let result = RegexBuilder::new("ForeignControl", pattern)
                .dialect(dialect)
                .build();
            assert!(result.is_ok(), "{dialect:?} {pattern:?}: {result:?}");
        }
    }
    let result = RegexBuilder::new("PythonOctal", r"\0")
        .dialect(Dialect::Python)
        .build();
    assert!(result.is_ok(), "{result:?}");
}

#[test]
fn rust_class_ranges_require_literal_right_endpoints() {
    for pattern in [r"[a-\d]", r"[a-\D]", r"[a-\w]", r"[a-\s]", r"[a-\pL]"] {
        assert_rust_admission(pattern, false);
    }
    for pattern in [r"[a\d-]", r"[a\-\d]", r"[\d-]", "[a-z]", r"[\x41-\u005a]"] {
        assert_rust_admission(pattern, true);
    }
    let result = RegexBuilder::new("JavascriptClassUnion", r"[a-\d]")
        .dialect(Dialect::JavaScript)
        .build();
    assert!(
        result.is_ok(),
        "the non-Unicode JavaScript union reading is distinct: {result:?}"
    );
}

#[test]
fn rust_class_ranges_require_literal_left_endpoints_without_losing_set_operations() {
    for pattern in [
        r"[\d-a]",
        r"[\w-$]",
        r"[\D-a]",
        r"[\s-a]",
        r"[\p{L}-a]",
        r"[\d-\w]",
        r"[\d-a-z]",
        r"(?x)[\d - a]",
        "(?x)[\\d #comment\n-a]",
        "(?x)[\\d- #comment\n]",
    ] {
        assert_rust_admission(pattern, false);
    }
    for pattern in [
        r"[\d]",
        r"[\d-]",
        r"[\d--a]",
        r"[\d---a]",
        r"[\d&&a]",
        r"[\d~~a]",
        r"[\d\-a]",
        r"(?x)[\d- ]",
        r"(?x)[\d- -a]",
        r"[\d -a]",
        r"[\d - ]",
    ] {
        assert_rust_admission(pattern, true);
    }
    for dialect in [
        Dialect::Pcre,
        Dialect::Python,
        Dialect::DotNet,
        Dialect::JavaScript,
    ] {
        for pattern in [r"[\d-a]", r"[\d-]", r"[\d\-a]"] {
            let result = RegexBuilder::new("ForeignClass", pattern)
                .dialect(dialect)
                .build();
            assert!(
                result.is_ok(),
                "preserve existing frontend admission, not a native validity claim: \
                 {dialect:?} {pattern:?}: {result:?}"
            );
        }
    }

    #[test]
    fn rust_quote_named_groups_are_rejected_without_removing_supported_spellings() {
        for pattern in [
            "(?'a'x)",
            "(?'a')",
            "(?'a'\u{03b1})",
            "(?:(?'a'x))",
        ] {
            assert_rust_admission(pattern, false);
        }
        for pattern in ["(?<a>x)", "(?P<a>x)"] {
            assert_rust_admission(pattern, true);
        }
        for dialect in [Dialect::Pcre, Dialect::DotNet, Dialect::Python] {
            for pattern in ["(?'a'x)", "(?<a>x)", "(?P<a>x)"] {
                let result = RegexBuilder::new("ForeignNamedGroup", pattern)
                    .dialect(dialect)
                    .build();
                assert!(
                    result.is_ok(),
                    "preserve existing frontend admission, not a native validity claim: \
                     {dialect:?} {pattern:?}: {result:?}"
                );
            }
        }
    }
}
