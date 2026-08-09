//! Rust POSIX fallback must not hide subsequent capture declarations.

use regexity_macros_impl::{RegexBuilder, dialect::Dialect};

fn admitted(pattern: &str) {
    let reference = regex::Regex::new(pattern).expect("reference must admit this regression");
    assert!(reference.captures_len() > 1, "{pattern}");
    RegexBuilder::new("PrescanRegression", pattern)
        .dialect(Dialect::Rust)
        .build()
        .expect("a reference-admitted fallback must compile without a prescan panic");
}

#[test]
fn later_colon_class_does_not_hide_capture() {
    admitted(r"[[:bogus]](a)[:]");
}

#[test]
fn later_literal_colon_bracket_does_not_hide_capture() {
    admitted(r"[[:bogus]](a):]");
}

#[test]
fn named_and_optional_captures_survive_fallback() {
    admitted(r"[[:bogus]](?<first>a)(b)?[:]");
}

#[test]
fn multiple_named_captures_survive_literal_terminator() {
    admitted(r"[[:bogus]](?<first>a)(?<second>b):]");
}

#[test]
fn tentative_fallback_admission_matches_reference() {
    for pattern in [
        r"[[:^bogus]](a)[:]",
        r"[[:\x62ogus]](a)[:]",
        r"(?x)[[: bogus ]](a)[:]",
        r"[[:bogus:]](a)[:]",
        r"[[:^bogus:]](a)[:]",
        r"[[:digitx:]](a)[:]",
        r"[[:DIGIT:]](a)[:]",
        r"[[:]](a)[:]",
        r"[[:bogus]](a)[:",
        r"[[:bogus]](a",
    ] {
        let expected = regex::Regex::new(pattern);
        eprintln!("reference admission {pattern:?}: {}", expected.is_ok());
        let actual = RegexBuilder::new("PrescanAdmission", pattern)
            .dialect(Dialect::Rust)
            .build();
        assert_eq!(actual.is_ok(), expected.is_ok(), "{pattern}: {actual:?}");
    }
}

#[test]
fn reference_probe_for_native_fallback_variants() {
    for (pattern, input) in [
        (r"[[:^bogus]](a)[:]", "ba:"),
        (r"[[:\x62ogus]](a)[:]", "ba:"),
        (r"(?x)[[: bogus ]](a)[:]", "ba:"),
        (r"[[:bogus]](?<first>a)(b)?[:]", "bab:"),
        (r"[[:bogus]](?<first>a)(?<second>b):]", "bab:]"),
    ] {
        let reference = regex::Regex::new(pattern).expect("reference admits native fixture");
        let captures = reference.captures(input).expect("fixture has a match");
        assert_eq!(captures.get(1).map(|m| m.range()), Some(1..2));
        eprintln!("native fixture {pattern:?}: {captures:?}");
    }
}

#[test]
fn known_posix_builtins_keep_their_capture_boundary() {
    for name in [
        "alnum", "alpha", "ascii", "blank", "cntrl", "digit", "graph", "lower", "print", "punct",
        "space", "upper", "word", "xdigit",
    ] {
        for negation in ["", "^"] {
            admitted(&format!("[[:{negation}{name}:]](a)[:]"));
        }
    }
}

#[test]
fn non_rust_posix_controls_keep_their_dialect_rules() {
    for dialect in [Dialect::Pcre, Dialect::Go] {
        RegexBuilder::new("KnownPosix", r"[[:digit:]](a)[:]")
            .dialect(dialect)
            .build()
            .expect("POSIX-capable dialect accepts known builtin");
        assert!(
            RegexBuilder::new("UnknownPosix", r"[[:bogus:]](a)[:]")
                .dialect(dialect)
                .build()
                .is_err(),
            "{dialect:?} must not acquire Rust's unknown-name fallback"
        );
    }
}
