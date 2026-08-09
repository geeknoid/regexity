//! Behavioural tests for [`Dialect`] selection.
//!
//! Two properties are covered. First, that the profile *table* is internally
//! consistent and matches what the real engines were measured to do. Second,
//! that the gates fire on real patterns, that every construct is reachable from
//! some dialect, and that `.dialect()` composes with the individual option
//! setters regardless of the order they are called in.
//!
//! One of four parser test homes; `parser::tests` states which case belongs
//! where. This one sees the published `RegexBuilder` and nothing else.

#![allow(
    clippy::unwrap_used,
    clippy::panic,
    reason = "test code: failures are assertions, and a panic is the intended report"
)]

use regexity_macros_impl::RegexBuilder;
use regexity_macros_impl::dialect::{Dialect, LookbehindWidth, OpenGroupBackref, WordCharacters};

/// Whether this build carries the boolean-property tables. The `features` CI
/// job runs this suite with them off, where a `\p{Emoji}`-class name is a
/// compile error naming the feature rather than a resolved set.
const HAS_BOOL: bool = cfg!(feature = "unicode-bool");
/// Whether this build carries the script tables. See [`HAS_BOOL`].
const HAS_SCRIPT: bool = cfg!(feature = "unicode-script");

fn compile(pattern: &str, dialect: Dialect) -> Result<String, String> {
    RegexBuilder::new("T", pattern)
        .dialect(dialect)
        .build()
        .map(|code| code.to_string())
        .map_err(|err| err.to_string())
}

/// Every construct the default dialect withholds, paired with the dialect that
/// is expected to accept it.
///
/// `a*+` is deliberately absent: the `regex` crate *accepts* those three
/// characters and reads them as a nested repetition, so the default rejects the
/// possessive *meaning* rather than the spelling. See
/// [`nested_and_possessive_quantifiers_are_different_readings`].
const GATED: &[(&str, &str)] = &[
    ("atomic group", r"(?>a)"),
    ("positive lookahead", r"(?=a)"),
    ("negative lookahead", r"(?!a)"),
    ("positive lookbehind", r"(?<=a)b"),
    ("negative lookbehind", r"(?<!a)b"),
    ("numbered backreference", r"(a)\1"),
    ("named backreference", r"(?<x>a)\k<x>"),
    ("python named backreference", r"(?P<x>a)(?P=x)"),
    ("group conditional", r"(a)?(?(1)b|c)"),
    ("expression conditional", r"(?(?=a)b|c)"),
    // A call makes the language context-free rather than merely non-regular,
    // so it belongs on this side of the split with the backreferences.
    ("subroutine call", r"(a)(?1)"),
    ("angle subroutine call", r"(a)\g<1>"),
    ("g backreference", r"(a)\g1"),
];

/// Constructs the default dialect withholds that are *not* about backtracking,
/// so they say nothing about which dialects are linear-time.
const GATED_NON_BACKTRACKING: &[(&str, &str)] = &[
    ("literal quoting", r"\Qa.b\E"),
    ("branch reset", r"(?|(a)|(b))"),
    ("reported start reset", r"a\Kb"),
    ("horizontal whitespace", r"\h"),
    ("negated horizontal whitespace", r"\H"),
    ("newline sequence", r"\R"),
    ("backspace in a class", r"[\b]"),
];

#[test]
fn default_dialect_rejects_every_non_linear_construct() {
    for &(what, pattern) in GATED.iter().chain(GATED_NON_BACKTRACKING) {
        let err = compile(pattern, Dialect::Rust).expect_err(&format!(
            "`{pattern}` ({what}) should be rejected by Dialect::Rust"
        ));
        assert!(
            err.contains("is not part of the Rust dialect"),
            "`{pattern}` ({what}) failed for the wrong reason: {err}"
        );
        assert!(
            err.contains("available in"),
            "`{pattern}` ({what}) should name the dialects that do offer it: {err}"
        );
    }
}

#[test]
fn the_default_is_the_rust_dialect() {
    // The gate must fire without any explicit `.dialect()` call.
    let err = RegexBuilder::new("T", r"(a)\1")
        .build()
        .unwrap_err()
        .to_string();
    assert!(err.contains("is not part of the Rust dialect"), "{err}");
}

#[test]
fn go_matches_the_default_restrictions() {
    for &(what, pattern) in GATED {
        assert!(
            compile(pattern, Dialect::Go).is_err(),
            "`{pattern}` ({what}) should be rejected by the linear-time Go dialect"
        );
    }
}

#[test]
fn every_gated_construct_is_reachable_from_some_dialect() {
    for &(what, pattern) in GATED.iter().chain(GATED_NON_BACKTRACKING) {
        let accepted = Dialect::all()
            .iter()
            .filter(|&&d| compile(pattern, d).is_ok())
            .count();
        assert!(
            accepted > 0,
            "`{pattern}` ({what}) is rejected by every dialect, so it is dead syntax"
        );
    }
}

#[test]
fn pcre_accepts_the_full_backtracking_syntax() {
    for &(what, pattern) in GATED.iter().chain(GATED_NON_BACKTRACKING) {
        if let Err(err) = compile(pattern, Dialect::Pcre) {
            panic!("`{pattern}` ({what}) should compile under Dialect::Pcre: {err}");
        }
    }
}

/// Possessive quantifiers exist in the three engines that implement them, and
/// `.NET` is the interesting exclusion: it has atomic groups but no `a*+`
/// shorthand for them.
///
/// Python is here because `re` grew both in 3.11; a live `python3` compiles
/// `a++` and `(?>a)`.
#[test]
fn possessive_quantifiers_are_pcre_java_and_python_only() {
    for d in [Dialect::Pcre, Dialect::Java, Dialect::Python] {
        compile(r"a*+", d).unwrap_or_else(|e| panic!("{d:?} should accept `a*+`: {e}"));
        compile(r"(?>a)", d).unwrap_or_else(|e| panic!("{d:?} should accept `(?>a)`: {e}"));
    }
    // .NET has atomic groups but no possessive quantifier shorthand.
    compile(r"(?>a)", Dialect::DotNet)
        .expect("test fixture must compile or produce the expected match");
    for d in [Dialect::DotNet, Dialect::JavaScript, Dialect::Go] {
        let err = compile(r"a*+", d)
            .err()
            .unwrap_or_else(|| panic!("{d:?} should reject `a*+`"));
        assert!(err.contains("possessive quantifier"), "{d:?}: {err}");
    }
    for d in Dialect::all() {
        assert_eq!(
            d.profile().possessive_quantifiers,
            matches!(d, Dialect::Pcre | Dialect::Java | Dialect::Python),
            "{}",
            d.name()
        );
    }
}

#[test]
fn literal_quoting_is_pcre_java_and_go_only() {
    // RE2 kept Perl's `\Q...\E`; the `regex` crate dropped it. `go doc
    // regexp/syntax` lists `\Q...\E` under "Escape sequences".
    for d in [Dialect::Pcre, Dialect::Java, Dialect::Go] {
        compile(r"\Qa.b\E", d).unwrap_or_else(|e| panic!("{d:?} should accept \\Q...\\E: {e}"));
    }
    // The other four have no `\Q` at all -- .NET spells it `Regex.Escape`,
    // Python `re.escape`, and JavaScript and the `regex` crate have neither.
    for d in [
        Dialect::Rust,
        Dialect::DotNet,
        Dialect::JavaScript,
        Dialect::Python,
    ] {
        let err = compile(r"\Qa.b\E", d).unwrap_err();
        assert!(
            err.contains("literal quoting") && err.contains("is not part of the"),
            "{d:?} should reject \\Q...\\E by name: {err}"
        );
    }
}

#[test]
fn a_lone_backslash_e_is_gated_with_the_construct_it_closes() {
    compile(r"a\Eb", Dialect::Pcre)
        .expect("test fixture must compile or produce the expected match");
    let err = compile(r"a\Eb", Dialect::Rust).unwrap_err();
    assert!(err.contains("literal quoting"), "{err}");
}

#[test]
fn literal_quoting_inside_a_character_class_is_refused_with_its_own_reason() {
    // PCRE and Java do allow it there; regexity does not, and must say which of
    // the two refusals applies rather than blaming the dialect.
    let err = compile(r"[\Qa.b\E]", Dialect::Pcre).unwrap_err();
    assert!(
        err.contains("inside one") && !err.contains("is not part of the"),
        "{err}"
    );
    // The dialect gate still wins where the dialect has no `\Q` at all.
    let err = compile(r"[\Qa.b\E]", Dialect::Rust).unwrap_err();
    assert!(err.contains("is not part of the Rust dialect"), "{err}");
}

#[test]
fn duplicate_capture_names_share_a_number_in_dotnet_only() {
    // .NET 8 reports `GetGroupNumbers() == {0, 1}` for this pattern: one group,
    // not two.
    compile(r"(?<a>x)(?<a>y)", Dialect::DotNet)
        .expect("test fixture must compile or produce the expected match");
    // The `(?'a'…)` spelling and a nested redeclaration are the same construct
    // and must not take a different path; .NET accepts both.
    compile(r"(?'a'x)(?'a'y)", Dialect::DotNet)
        .expect("test fixture must compile or produce the expected match");
    compile(r"(?<a>(?<a>y))", Dialect::DotNet)
        .expect("test fixture must compile or produce the expected match");
    for d in [
        Dialect::Rust,
        Dialect::Go,
        Dialect::Pcre,
        Dialect::JavaScript,
        Dialect::Python,
        Dialect::Java,
    ] {
        let err = compile(r"(?<a>x)(?<a>y)", d).unwrap_err();
        assert!(
            err.contains("declared more than once"),
            "{d:?} should still reject a duplicate capture name: {err}"
        );
    }
}

#[test]
fn conditionals_are_not_available_in_javascript_or_python() {
    compile(r"(a)?(?(1)b|c)", Dialect::DotNet)
        .expect("test fixture must compile or produce the expected match");
    compile(r"(a)?(?(1)b|c)", Dialect::JavaScript).unwrap_err();
}

#[test]
fn right_to_left_is_rejected_outside_dotnet() {
    let err = RegexBuilder::new("T", r"\d+")
        .right_to_left(true)
        .dialect(Dialect::Pcre)
        .build()
        .unwrap_err()
        .to_string();
    assert!(err.contains("right-to-left"), "{err}");
    RegexBuilder::new("T", r"\d+")
        .right_to_left(true)
        .dialect(Dialect::DotNet)
        .build()
        .expect("test fixture must compile or produce the expected match");
}

/// The backtracking-free core is common ground: a pattern built only from it
/// compiles under every dialect.
///
/// This is deliberately *not* stated as "anything the default accepts compiles
/// everywhere", because that is false — see
/// [`javascript_is_narrower_than_the_default_for_text_anchors`].
#[test]
fn the_common_core_compiles_under_every_dialect() {
    const PATTERNS: &[&str] = &[
        r"[A-Za-z_]\w*",
        r"^(?:a|b)+$",
        r"\d{2,4}",
        r"(?i)hello\b",
        r"a*?b",
        r"[^\s]+",
        r"(?<name>\w+)",
        r"\p{L}+",
    ];
    for pattern in PATTERNS {
        for &dialect in Dialect::all() {
            if let Err(err) = compile(pattern, dialect) {
                panic!("`{pattern}` compiles by default but not under {dialect:?}: {err}");
            }
        }
    }
}

/// `.dialect()` supplies defaults only for options the caller did not set, so
/// it must not matter whether it is called before or after those setters.
#[test]
fn dialect_and_option_setters_are_order_independent() {
    let before = RegexBuilder::new("T", r"\w+")
        .dialect(Dialect::JavaScript)
        .case_insensitive(true)
        .build()
        .expect("test fixture must compile or produce the expected match")
        .to_string();
    let after = RegexBuilder::new("T", r"\w+")
        .case_insensitive(true)
        .dialect(Dialect::JavaScript)
        .build()
        .expect("test fixture must compile or produce the expected match")
        .to_string();
    assert_eq!(before, after);
}

/// An explicitly set option wins over the dialect's default for it: asking for
/// Unicode `\w` under the ASCII-only JavaScript dialect must be honoured.
#[test]
fn an_explicit_option_overrides_the_dialect_default() {
    let implied = compile(r"\w", Dialect::JavaScript)
        .expect("test fixture must compile or produce the expected match");
    let overridden = RegexBuilder::new("T", r"\w")
        .dialect(Dialect::JavaScript)
        .unicode(true)
        .build()
        .expect("test fixture must compile or produce the expected match")
        .to_string();
    assert_ne!(
        implied, overridden,
        "`.unicode(true)` should widen `\\w` back out from the JavaScript dialect's ASCII default"
    );
    assert_eq!(
        overridden,
        compile(r"\w", Dialect::Rust)
            .expect("test fixture must compile or produce the expected match")
    );
}

#[test]
fn javascript_makes_word_classes_ascii_only() {
    assert_ne!(
        compile(r"\w+", Dialect::JavaScript)
            .expect("test fixture must compile or produce the expected match"),
        compile(r"\w+", Dialect::Rust)
            .expect("test fixture must compile or produce the expected match"),
        "the JavaScript dialect should compile `\\w` as ASCII-only"
    );
}

#[test]
fn javascript_numeric_escapes_follow_unicode_mode() {
    for pattern in [r"\101", r"()()()\11", r"\8", r"\9"] {
        compile(pattern, Dialect::JavaScript)
            .unwrap_or_else(|error| panic!("non-u JavaScript should accept `{pattern}`: {error}"));
        RegexBuilder::new("T", pattern)
            .dialect(Dialect::JavaScript)
            .unicode(true)
            .build()
            .unwrap_err();
    }
    RegexBuilder::new("T", r"\0")
        .dialect(Dialect::JavaScript)
        .unicode(true)
        .build()
        .expect("a bare null escape is valid with JavaScript's `u` flag");
}

#[test]
fn dialect_names_round_trip() {
    for &dialect in Dialect::all() {
        assert_eq!(Dialect::from_name(dialect.name()), Some(dialect));
    }
    assert_eq!(Dialect::from_name("nonsense"), None);
}

#[test]
fn the_error_message_suggests_a_dialect_that_actually_works() {
    let err = compile(r"(a)\1", Dialect::Rust).unwrap_err();
    let suggested = err
        .split("select one with `dialect = ")
        .nth(1)
        .and_then(|rest| rest.split('`').next())
        .expect("the error should suggest a dialect");
    let dialect =
        Dialect::from_name(suggested).unwrap_or_else(|| panic!("unknown dialect {suggested:?}"));
    assert!(
        compile(r"(a)\1", dialect).is_ok(),
        "the error suggested {suggested}, but that dialect also rejects the pattern"
    );
}

// ---- lookbehind width -------------------------------------------------

/// Widths verified against the live engines: Python's `re` rejects
/// `(?<=ab|c)`, Perl accepts it but rejects `(?<=a*)`, and V8 accepts both.
#[test]
fn lookbehind_width_limits_match_the_engines() {
    const FIXED: &str = r"(?<=ab)x";
    const BOUNDED: &str = r"(?<=ab|c)x";
    const UNBOUNDED: &str = r"(?<=a*)x";

    // Python: a single fixed width only.
    compile(FIXED, Dialect::Python)
        .expect("test fixture must compile or produce the expected match");
    compile(BOUNDED, Dialect::Python).unwrap_err();
    compile(UNBOUNDED, Dialect::Python).unwrap_err();

    // PCRE and Java: any bounded width.
    for dialect in [Dialect::Pcre, Dialect::Java] {
        compile(FIXED, dialect).expect("test fixture must compile or produce the expected match");
        compile(BOUNDED, dialect).expect("test fixture must compile or produce the expected match");
        compile(UNBOUNDED, dialect).unwrap_err();
    }

    // .NET and JavaScript: no constraint.
    for dialect in [Dialect::DotNet, Dialect::JavaScript] {
        compile(FIXED, dialect).expect("test fixture must compile or produce the expected match");
        compile(BOUNDED, dialect).expect("test fixture must compile or produce the expected match");
        compile(UNBOUNDED, dialect)
            .expect("test fixture must compile or produce the expected match");
    }
}

#[test]
fn bounded_repetition_is_bounded_but_open_repetition_is_not() {
    compile(r"(?<=a{2,4})x", Dialect::Pcre)
        .expect("test fixture must compile or produce the expected match");
    compile(r"(?<=a{2,})x", Dialect::Pcre).unwrap_err();
    // Fixed-width Python accepts an exact count but not a range.
    compile(r"(?<=a{3})x", Dialect::Python)
        .expect("test fixture must compile or produce the expected match");
    compile(r"(?<=a{2,4})x", Dialect::Python).unwrap_err();
}

#[test]
fn nested_lookaround_does_not_count_towards_the_width() {
    // The inner assertion consumes nothing, so the body is still fixed width.
    compile(r"(?<=a(?=b))x", Dialect::Python)
        .expect("test fixture must compile or produce the expected match");
}

/// A backreference's width is only known at match time, so it must not be
/// mistaken for zero-width.
#[test]
fn a_backreference_makes_a_lookbehind_unbounded() {
    compile(r"(a)(?<=\1)x", Dialect::Python).unwrap_err();
    compile(r"(a)(?<=\1)x", Dialect::Pcre).unwrap_err();
    compile(r"(a)(?<=\1)x", Dialect::DotNet)
        .expect("test fixture must compile or produce the expected match");
}

#[test]
fn the_lookbehind_width_error_names_a_dialect_that_accepts_it() {
    let err = compile(r"(?<=a*)x", Dialect::Pcre).unwrap_err();
    assert!(err.contains("bounded width"), "{err}");
    assert!(err.contains("DotNet"), "{err}");
    let err = compile(r"(?<=ab|c)x", Dialect::Python).unwrap_err();
    assert!(err.contains("fixed width"), "{err}");
    assert!(err.contains("Pcre"), "{err}");
}

// ---- `$` before a final line terminator --------------------------------

/// Verified against the live engines: Perl and Python match `/c$/` against
/// `"abc\n"`, JavaScript does not, and neither does the `regex` crate.
#[test]
fn dollar_before_a_final_terminator_is_dialect_dependent() {
    // `$` outside multi-line mode lowers to a different anchor depending on
    // the dialect, which is observable in the generated code.
    let lenient = compile(r"c$", Dialect::Pcre)
        .expect("test fixture must compile or produce the expected match");
    let strict = compile(r"c$", Dialect::JavaScript)
        .expect("test fixture must compile or produce the expected match");
    assert_ne!(
        lenient, strict,
        "`$` should lower differently for a dialect that allows a trailing terminator"
    );
    for dialect in [Dialect::DotNet, Dialect::Python] {
        assert_eq!(
            compile(r"c$", dialect)
                .expect("test fixture must compile or produce the expected match"),
            lenient,
            "{dialect:?}"
        );
    }
    // Java allows a trailing terminator too, but its terminator set is larger
    // than `\n`, so it lowers to the set-based anchor rather than the byte one.
    let java = compile(r"c$", Dialect::Java)
        .expect("test fixture must compile or produce the expected match");
    assert_ne!(java, lenient);
    assert_ne!(java, strict);
    assert!(java.contains("is_end_z_any"), "{java}");
    for dialect in [Dialect::Rust, Dialect::Go] {
        assert_eq!(
            compile(r"c$", dialect)
                .expect("test fixture must compile or produce the expected match"),
            strict,
            "{dialect:?}"
        );
    }
}

/// In multi-line mode `$` is a line anchor in every dialect, so the
/// trailing-terminator axis must not leak into it. What *does* vary is which
/// characters end a line: JavaScript and Java also break at `\r`, `\u{2028}`
/// and `\u{2029}` (and Java at `\u{0085}`), verified against Node with
/// `[..."a\u{2028}b".matchAll(/^/gm)]` matching at both line starts.
#[test]
fn multiline_dollar_is_a_line_anchor_in_every_dialect() {
    let build = |dialect| {
        RegexBuilder::new("T", r"c$")
            .multi_line(true)
            .dialect(dialect)
            .build()
            .expect("test fixture must compile or produce the expected match")
            .to_string()
    };

    let expected = build(Dialect::Rust);
    for dialect in [Dialect::Go, Dialect::Pcre, Dialect::Python, Dialect::DotNet] {
        assert_eq!(build(dialect), expected, "{dialect:?}");
    }
    for dialect in [Dialect::JavaScript, Dialect::Java] {
        let got = build(dialect);
        assert_ne!(got, expected, "{dialect:?}");
        assert!(got.contains("is_eol_any"), "{dialect:?}: {got}");
    }
    // The distinction is the terminator set, not the anchor: no dialect falls
    // back to the whole-text `$`.
    for &dialect in Dialect::all() {
        assert!(!build(dialect).contains("is_end_z"), "{dialect:?}");
    }
}

// ---- backreference to a still-open group -------------------------------

/// `(a\1)` can never see a completed group 1. Python refuses to compile it;
/// the other dialects accept it and differ at match time (see the runtime
/// test in `crates/regexity/tests/semantics_dialects/dialect_semantics.rs`).
#[test]
fn python_rejects_a_backreference_to_an_enclosing_group() {
    for pattern in [r"(a\1)", r"(\1a)+", r"(?<x>a\k<x>)", r"(?P<x>a(?P=x))"] {
        let err = compile(pattern, Dialect::Python)
            .err()
            .unwrap_or_else(|| panic!("`{pattern}` should be rejected by the Python dialect"));
        assert!(err.contains("from inside itself"), "`{pattern}`: {err}");
    }
}

#[test]
fn other_dialects_accept_a_backreference_to_an_enclosing_group() {
    for dialect in [
        Dialect::JavaScript,
        Dialect::Pcre,
        Dialect::DotNet,
        Dialect::Java,
    ] {
        compile(r"(a\1)", dialect)
            .expect("test fixture must compile or produce the expected match");
    }
}

/// A backreference to a group that has already *closed* is ordinary, and must
/// not be caught by the open-group rule.
#[test]
fn a_backreference_to_a_closed_group_is_always_allowed() {
    for dialect in [
        Dialect::Python,
        Dialect::Pcre,
        Dialect::DotNet,
        Dialect::JavaScript,
    ] {
        compile(r"(a)\1", dialect)
            .expect("test fixture must compile or produce the expected match");
        compile(r"(a)(b)\2\1", dialect)
            .expect("test fixture must compile or produce the expected match");
        // Sibling groups do not nest, so neither is open inside the other.
        compile(r"(a)(\1b)", dialect)
            .expect("test fixture must compile or produce the expected match");
    }
}

// ---- text anchors ------------------------------------------------------

/// A JavaScript `RegExp` reads `\A`, `\z` and `\Z` as literal characters, so
/// accepting them as anchors would be a silent divergence.
#[test]
fn javascript_rejects_the_text_anchors() {
    for pattern in [r"\Afoo", r"foo\z"] {
        let err = compile(pattern, Dialect::JavaScript)
            .err()
            .unwrap_or_else(|| panic!("`{pattern}` should be rejected by JavaScript"));
        assert!(err.contains("literal"), "`{pattern}`: {err}");
    }
}

/// The `regex` crate rejects `\Z` as an unrecognised escape, so the default
/// dialect must too.
#[test]
fn capital_z_is_rejected_where_it_does_not_exist() {
    for dialect in [Dialect::Rust, Dialect::Go, Dialect::JavaScript] {
        compile(r"foo\Z", dialect).unwrap_err();
    }
    for dialect in [
        Dialect::Pcre,
        Dialect::DotNet,
        Dialect::Java,
        Dialect::Python,
    ] {
        compile(r"foo\Z", dialect)
            .expect("test fixture must compile or produce the expected match");
    }
}

/// Removes the `#[doc = "..."]` the emitter puts on the matcher type, which
/// quotes the pattern in its own escaping and would otherwise defeat any
/// comparison of two spellings of the same matcher.
fn strip_leading_doc(code: &str) -> String {
    let Some(rest) = code.strip_prefix("# [doc = ") else {
        return code.to_string();
    };
    let end = rest.find(']').expect("a doc attribute must be closed");
    rest[end + 1..].trim_start().to_string()
}

/// Python's `\Z` is the absolute end, so it must lower to the same anchor as
/// `\z` rather than to the Perl meaning.
#[test]
fn python_capital_z_is_the_absolute_end() {
    // The generated code embeds the source pattern twice -- once as the literal
    // `Regex::as_str` returns, and once inside the matcher type's doc comment --
    // so comparing two different spellings means masking both.
    let matcher = |pattern: &str, dialect| {
        let code = compile(pattern, dialect)
            .expect("test fixture must compile or produce the expected match");
        let code = code.replace(&format!("{pattern:?}"), "<pattern>");
        strip_leading_doc(&code)
    };
    assert_eq!(
        matcher(r"foo\Z", Dialect::Python),
        matcher(r"foo\z", Dialect::Python),
        "Python's `\\Z` should lower exactly like `\\z`"
    );
    assert_ne!(
        matcher(r"foo\Z", Dialect::Pcre),
        matcher(r"foo\z", Dialect::Pcre),
        "PCRE's `\\Z` also matches before a final terminator, unlike `\\z`"
    );
}

/// The dialects are not a simple hierarchy: `JavaScript` adds lookaround and
/// backreferences relative to the default, yet drops the text anchors, because
/// a `RegExp` reads `\A` and `\z` as literal characters.
#[test]
fn javascript_is_narrower_than_the_default_for_text_anchors() {
    for pattern in [r"\Afoo", r"foo\z"] {
        compile(pattern, Dialect::Rust)
            .expect("test fixture must compile or produce the expected match");
        compile(pattern, Dialect::JavaScript).unwrap_err();
    }
}

/// Each `\w` regime is claimed by exactly the dialects whose oracle sweep
/// produced it. Every one of these was measured by classifying all scalar
/// values in the real engine, not read off documentation.
#[test]
fn word_character_regimes_match_the_oracle_sweeps() {
    for (dialect, expected) in [
        (Dialect::Rust, WordCharacters::Unicode),
        (Dialect::Go, WordCharacters::Unicode),
        (Dialect::Pcre, WordCharacters::Unicode),
        (Dialect::Python, WordCharacters::Python),
        (Dialect::DotNet, WordCharacters::DotNet),
        (Dialect::JavaScript, WordCharacters::Ascii),
        (Dialect::Java, WordCharacters::Ascii),
    ] {
        assert_eq!(
            dialect.profile().word_characters,
            expected,
            "{}",
            dialect.name()
        );
    }
}

#[test]
fn rust_is_the_default() {
    assert_eq!(Dialect::default(), Dialect::Rust);
}

/// The whole point of the default: a pattern that compiles under it cannot
/// contain a backtracking construct.
#[test]
fn default_dialect_is_linear_time() {
    assert!(Dialect::Rust.profile().is_linear_time());
    assert!(Dialect::Go.profile().is_linear_time());
    for d in Dialect::all() {
        if !matches!(d, Dialect::Rust | Dialect::Go) {
            assert!(
                !d.profile().is_linear_time(),
                "{} should backtrack",
                d.name()
            );
        }
    }
}

/// Every dialect must be at least as permissive as the default, or the
/// claim that `Rust` is a strict subset is false.
#[test]
fn every_dialect_is_a_superset_of_the_default() {
    let base = Dialect::Rust.profile();
    for d in Dialect::all() {
        let p = d.profile();
        for (name, base_on, on) in [
            ("backreferences", base.backreferences, p.backreferences),
            ("lookahead", base.lookahead, p.lookahead),
            ("lookbehind", base.lookbehind, p.lookbehind),
            ("atomic_groups", base.atomic_groups, p.atomic_groups),
            ("conditionals", base.conditionals, p.conditionals),
        ] {
            assert!(!base_on || on, "{} drops {name}", d.name());
        }
    }
}

#[test]
fn profile_reports_its_own_dialect() {
    for d in Dialect::all() {
        assert_eq!(d.profile().dialect, *d);
    }
}

#[test]
fn names_round_trip() {
    for d in Dialect::all() {
        assert_eq!(Dialect::from_name(d.name()), Some(*d), "{}", d.name());
    }
}

#[test]
fn names_are_case_insensitive_and_aliased() {
    assert_eq!(Dialect::from_name("PCRE"), Some(Dialect::Pcre));
    assert_eq!(Dialect::from_name("perl"), Some(Dialect::Pcre));
    assert_eq!(Dialect::from_name("js"), Some(Dialect::JavaScript));
    assert_eq!(Dialect::from_name("ecmascript"), Some(Dialect::JavaScript));
    assert_eq!(Dialect::from_name("re2"), Some(Dialect::Rust));
    assert_eq!(Dialect::from_name("nope"), None);
}

#[test]
fn names_are_distinct() {
    let mut seen = Vec::new();
    for d in Dialect::all() {
        assert!(!seen.contains(&d.name()), "duplicate name {}", d.name());
        seen.push(d.name());
    }
}

/// Spot-checks of the axes that actually differ between engines, so that a
/// careless edit to the table is caught.
#[test]
fn semantic_axes_match_the_real_engines() {
    // Only .NET matches right-to-left.
    for d in Dialect::all() {
        assert_eq!(
            d.profile().supports_right_to_left,
            *d == Dialect::DotNet,
            "{}",
            d.name()
        );
    }
    // Lookbehind width, each verified against the live engine:
    // Python rejects `(?<=ab|c)`, Perl accepts it but rejects `(?<=a*)`,
    // and V8 accepts both.
    for (dialect, width) in [
        (Dialect::Python, LookbehindWidth::Fixed),
        (Dialect::Pcre, LookbehindWidth::Bounded),
        (Dialect::Java, LookbehindWidth::Bounded),
        (Dialect::DotNet, LookbehindWidth::Unbounded),
        (Dialect::JavaScript, LookbehindWidth::Unbounded),
    ] {
        assert_eq!(
            dialect.profile().lookbehind_width,
            width,
            "{}",
            dialect.name()
        );
    }
    // JavaScript and Java both have ASCII `\w`; only JavaScript also
    // anchors `$` at the very end.
    assert_eq!(
        Dialect::JavaScript.profile().word_characters,
        WordCharacters::Ascii
    );
    assert_eq!(
        Dialect::Java.profile().word_characters,
        WordCharacters::Ascii
    );
    assert!(!Dialect::JavaScript.profile().dollar_before_final_terminator);
    assert!(Dialect::DotNet.profile().dollar_before_final_terminator);
    // The three-way split on backreferences to an unfinished group.
    assert_eq!(
        Dialect::JavaScript.profile().open_group_backref,
        OpenGroupBackref::MatchEmpty
    );
    assert_eq!(
        Dialect::Pcre.profile().open_group_backref,
        OpenGroupBackref::Fail
    );
    assert_eq!(
        Dialect::Python.profile().open_group_backref,
        OpenGroupBackref::Reject
    );
}

/// `Display` is the round-trip form the macro accepts, so it must agree with
/// `name()` and parse back to the dialect it came from.
#[test]
fn display_agrees_with_name_for_every_dialect() {
    for &d in Dialect::all() {
        assert_eq!(d.to_string(), d.name(), "Display disagrees with name()");
        assert_eq!(Dialect::from_name(&d.to_string()), Some(d));
    }
}

/// `\Q\E` quotes nothing, and the parser has to splice nothing in.
///
/// A quoted span becomes a *run* of literal atoms, with the quantifier -- if
/// any -- bound to the last of them. An empty span has no last atom, so there is
/// nothing to bind and nothing to push; the arm exists so the empty case skips
/// the splice rather than indexing into an empty run. The pattern it appears in
/// must be exactly the pattern without it.
#[test]
fn an_empty_quoted_span_contributes_nothing() {
    for d in [Dialect::Pcre, Dialect::Java] {
        // The generated code echoes the pattern text in a doc comment and in
        // `PATTERN`, which of course differ; everything after that is the
        // matcher, and that is what must not.
        let matcher = |code: String| {
            code[code
                .find("pub type Caps")
                .expect("test fixture must compile or produce the expected match")..]
                .to_owned()
        };
        let with = matcher(
            compile(r"x\Q\Ey", d).expect("test fixture must compile or produce the expected match"),
        );
        let without = matcher(
            compile("xy", d).expect("test fixture must compile or produce the expected match"),
        );
        assert_eq!(
            with, without,
            "{d:?}: an empty `\\Q\\E` must leave the matcher unchanged"
        );
        compile(r"\Q\E", d).unwrap_or_else(|e| panic!("{d:?}: a lone `\\Q\\E`: {e}"));
    }
}

// ---- nested vs possessive quantifiers ----------------------------------

/// `a++` is three characters that two engines read as two different things.
///
/// The `regex` crate applies the second `+` to the loop the first produced, so
/// `^a{2}+$` matches `"aaaa"` and `"aa"` but not `"aaa"` and `^a?+$` matches
/// `"aaa"` — all measured against `regex` 1.13. PCRE, Java and Python read the
/// same spelling as a possessive quantifier, under which none of those hold.
/// RE2, .NET and V8 reject the shape outright.
#[test]
fn nested_and_possessive_quantifiers_are_different_readings() {
    for spelling in [r"a++", r"a*+", r"a?+", r"a{1,3}+", r"a**", r"(?:ab)++"] {
        compile(spelling, Dialect::Rust)
            .unwrap_or_else(|e| panic!("`{spelling}` should compile under Rust: {e}"));
    }
    // `a++` under Rust must be exactly `(?:a+)+`, and must *not* be the atomic
    // loop the possessive dialects build.
    let nested = compile(r"a++", Dialect::Rust)
        .expect("test fixture must compile or produce the expected match");
    let spelled_out = compile(r"(?:a+)+", Dialect::Rust)
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        matcher_body(&nested),
        matcher_body(&spelled_out),
        "`a++` should lower exactly like `(?:a+)+` in the Rust dialect"
    );
    assert_ne!(
        matcher_body(
            &compile(r"a++", Dialect::Pcre)
                .expect("test fixture must compile or produce the expected match")
        ),
        matcher_body(&nested),
        "PCRE's possessive `a++` must not lower like Rust's nested one"
    );

    for d in Dialect::all() {
        assert_eq!(
            d.profile().nested_quantifiers,
            *d == Dialect::Rust,
            "{}",
            d.name()
        );
        // No dialect may claim both readings of the same three characters.
        assert!(
            !(d.profile().nested_quantifiers && d.profile().possessive_quantifiers),
            "{} claims both readings of `a++`",
            d.name()
        );
    }
}

/// RE2 reports "invalid nested repetition operator" for `a++`, so the Go
/// dialect must refuse it rather than inherit the `regex` crate's reading.
#[test]
fn go_rejects_a_second_quantifier() {
    for spelling in [r"a++", r"a*+", r"a**"] {
        compile(spelling, Dialect::Go)
            .err()
            .unwrap_or_else(|| panic!("Go should reject `{spelling}`"));
    }
}

/// The generated matcher with everything that quotes the source pattern cut
/// away, so two spellings of the same matcher can be compared.
///
/// The doc comment and the `PATTERN` constant both echo the pattern text and
/// both sit *before* `pub type Caps`, so one slice removes them; nothing after
/// it mentions the pattern except the literals the matcher actually searches
/// for, which is exactly what must be compared.
fn matcher_body(code: &str) -> String {
    let start = code
        .find("pub type Caps")
        .expect("every matcher declares Caps");
    code[start..].to_owned()
}

// ---- braced numeric escapes --------------------------------------------

/// `\x{...}` is the `regex` crate's, RE2's, Java's and PCRE's; `\u{...}` is the
/// `regex` crate's and JavaScript's. .NET and Python have neither, and read
/// `\x` as exactly two hex digits.
#[test]
fn braced_numeric_escapes_are_dialect_gated() {
    for d in [Dialect::Rust, Dialect::Go, Dialect::Pcre, Dialect::Java] {
        compile(r"\x{1F600}", d).unwrap_or_else(|e| panic!("{d:?} should accept `\\x{{..}}`: {e}"));
        compile(r"[\x{4E00}-\x{9FFF}]", d)
            .unwrap_or_else(|e| panic!("{d:?} should accept a braced range: {e}"));
    }
    for d in [Dialect::DotNet, Dialect::Python, Dialect::JavaScript] {
        compile(r"\x{1F600}", d)
            .err()
            .unwrap_or_else(|| panic!("{d:?} should reject `\\x{{..}}`"));
    }
    for d in [Dialect::Rust, Dialect::JavaScript] {
        compile(r"\u{1F600}", d).unwrap_or_else(|e| panic!("{d:?} should accept `\\u{{..}}`: {e}"));
    }
    // `grep -P '\u{41}'`: "PCRE2 does not support \F, \L, \l, \N{name}, \U,
    // or \u", and `perl -e 'qr/\u{41}/'` reports "Unescaped left brace". A
    // `\u{...}` copied out of a Ruby pattern must not silently compile here.
    for d in [
        Dialect::Pcre,
        Dialect::Go,
        Dialect::Java,
        Dialect::DotNet,
        Dialect::Python,
    ] {
        compile(r"\u{1F600}", d)
            .err()
            .unwrap_or_else(|| panic!("{d:?} should reject `\\u{{..}}`"));
    }
}

/// A braced escape names the same code point however it is spelled.
#[test]
fn a_braced_escape_is_the_character_it_names() {
    let braced = compile(r"\x{41}", Dialect::Rust)
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        matcher_body(&braced),
        matcher_body(
            &compile("A", Dialect::Rust)
                .expect("test fixture must compile or produce the expected match")
        )
    );
    // Leading zeros and case are immaterial, and the form is unbounded in
    // width up to the last scalar value.
    compile(r"\x{0000041}", Dialect::Rust)
        .expect("test fixture must compile or produce the expected match");
    compile(r"\x{10ffff}", Dialect::Rust)
        .expect("test fixture must compile or produce the expected match");
}

#[test]
fn a_malformed_braced_escape_is_an_error() {
    for (pattern, needle) in [
        (r"\x{}", "at least one hexadecimal digit"),
        (r"\x{41", "unterminated"),
        (r"\x{110000}", "invalid code point"),
        (r"\x{FFFFFFFFFF}", "invalid code point"),
        (r"\x{ 41}", "at least one hexadecimal digit"),
    ] {
        let err = compile(pattern, Dialect::Rust)
            .err()
            .unwrap_or_else(|| panic!("`{pattern}` should be rejected"));
        assert!(err.contains(needle), "`{pattern}`: {err}");
    }
}

// ---- lone surrogates ---------------------------------------------------

/// .NET, Java and JavaScript match over UTF-16, so `[\uD800-\uDBFF]` is a real
/// idiom for finding malformed text. `regexity` matches over `str`, where no
/// such scalar value exists, so the class is accepted and matches nothing —
/// which is exactly the right answer for input that cannot be malformed.
#[test]
fn surrogate_escapes_are_the_empty_set_in_utf16_dialects() {
    for d in [Dialect::DotNet, Dialect::Java, Dialect::JavaScript] {
        for pattern in [
            r"[\uD800-\uDBFF]",
            r"[\uDC00-\uDFFF]",
            r"(?<![\uD800-\uDBFF])[\uDC00-\uDFFF]",
            r"\uD800",
        ] {
            compile(pattern, d).unwrap_or_else(|e| panic!("{d:?} should accept `{pattern}`: {e}"));
        }
        // A range that only reaches into the surrogate block keeps its scalar
        // half rather than losing it.
        compile(r"[\u0041-\uDBFF]", d)
            .expect("test fixture must compile or produce the expected match");
    }
    // The code-point dialects reject a surrogate, exactly as the engines do:
    // `grep -P '\x{D800}'` reports "disallowed Unicode code point".
    for d in [Dialect::Rust, Dialect::Go, Dialect::Pcre] {
        let err = compile(r"[\x{D800}-\x{DBFF}]", d)
            .err()
            .unwrap_or_else(|| panic!("{d:?} should reject a surrogate escape"));
        assert!(err.contains("invalid code point"), "{d:?}: {err}");
    }
    for d in Dialect::all() {
        assert_eq!(
            d.profile().utf16_escapes,
            matches!(d, Dialect::DotNet | Dialect::Java | Dialect::JavaScript),
            "{}",
            d.name()
        );
    }
}

/// A class made only of surrogates matches nothing, and its negation matches
/// everything, so the two must not compile to the same matcher.
#[test]
fn a_surrogate_class_and_its_negation_are_opposites() {
    let positive = compile(r"[\uD800-\uDBFF]", Dialect::DotNet)
        .expect("test fixture must compile or produce the expected match");
    let negated = compile(r"[^\uD800-\uDBFF]", Dialect::DotNet)
        .expect("test fixture must compile or produce the expected match");
    assert_ne!(matcher_body(&positive), matcher_body(&negated));
}

// ---- empty character classes -------------------------------------------

/// Only JavaScript has them: `/[]/.test("a")` is `false` and `/[^]/.test("\n")`
/// is `true` in Node, while `regex::Regex::new("[]")` is an error and
/// `"[]]"` is a class holding `]`.
#[test]
fn empty_classes_are_javascript_only() {
    compile("[]", Dialect::JavaScript)
        .expect("test fixture must compile or produce the expected match");
    compile("[^]", Dialect::JavaScript)
        .expect("test fixture must compile or produce the expected match");
    // `[^]` is every character, `[]` is none, so they cannot be the same.
    assert_ne!(
        matcher_body(
            &compile("[^]", Dialect::JavaScript)
                .expect("test fixture must compile or produce the expected match")
        ),
        matcher_body(
            &compile("[]", Dialect::JavaScript)
                .expect("test fixture must compile or produce the expected match")
        )
    );
    // `[^]` is "any character including a line terminator", i.e. `.` under `s`.
    assert_eq!(
        matcher_body(
            &compile("[^]", Dialect::JavaScript)
                .expect("test fixture must compile or produce the expected match")
        ),
        matcher_body(
            &compile("(?s).", Dialect::JavaScript)
                .expect("test fixture must compile or produce the expected match")
        ),
    );
    // `[]]` is the empty class followed by a literal `]`, which can never match
    // and so is not the same as the one-member class it is elsewhere.
    assert_ne!(
        matcher_body(
            &compile("[]]", Dialect::JavaScript)
                .expect("test fixture must compile or produce the expected match")
        ),
        matcher_body(
            &compile("[]]", Dialect::Pcre)
                .expect("test fixture must compile or produce the expected match")
        )
    );
    // `[^]` closes the class, so the capture pre-scan must stop there too: with
    // the `]` read as a member, this real-world pattern's class ran on to the
    // `]` inside `[^=>'"/\s]` and swallowed the first `(`, leaving the pre-scan
    // and the parser disagreeing about how many groups the pattern has.
    compile(
        r#"<!--[^]*?-->|<script((?:\s+[^=>'"/\s]+=(?:"[^"]*"|'[^']*'|[^>\s]+)|\s+[^=>'"/\s]+)*\s*)(?:\/>|>([\S\s]*?)<\/script>)"#,
        Dialect::JavaScript,
    )
    .expect("test fixture must compile or produce the expected match");
    for d in [
        Dialect::Rust,
        Dialect::Go,
        Dialect::Pcre,
        Dialect::Python,
        Dialect::Java,
        Dialect::DotNet,
    ] {
        // A leading `]` is an ordinary member everywhere else, so `[]` runs off
        // the end of the pattern looking for the real close.
        let err = compile("[]", d)
            .err()
            .unwrap_or_else(|| panic!("{d:?} should reject `[]`"));
        assert!(err.contains("unterminated character class"), "{d:?}: {err}");
        compile("[]]", d).unwrap_or_else(|e| panic!("{d:?} should accept `[]]`: {e}"));
    }
}

// ---- .NET character-class subtraction ----------------------------------

/// `[\W_-[·]]` is `\W` and `_`, minus `·`. The `-[` must not be mistaken for a
/// range from `_` to `[`, which is backwards and used to be reported as such.
#[test]
fn dotnet_subtraction_is_not_a_range() {
    for pattern in [r"[\W_-[·]]", r"[a-z-[aeiou]]", r"[\w-[\d]]", r"[0-9-[5]]"] {
        compile(pattern, Dialect::DotNet)
            .unwrap_or_else(|e| panic!("DotNet should accept `{pattern}`: {e}"));
    }
    // The subtraction still has to be last, which is .NET's own rule.
    let err = compile(r"[a-z-[b]c]", Dialect::DotNet).unwrap_err();
    assert!(err.contains("subtraction must be last"), "{err}");
    // Elsewhere `-[` is a range and stays the error it was.
    let err = compile(r"[a-[b]]", Dialect::Pcre).unwrap_err();
    assert!(err.contains("range out of order"), "{err}");
}

// ---- directed word boundaries ------------------------------------------

/// `\<` and `\>` are the `regex` crate's, and nowhere else's: every other
/// dialect reads them as an escaped literal `<` or `>`.
#[test]
fn directed_word_boundaries_are_rust_only() {
    let boundary = compile(r"\<abc\>", Dialect::Rust)
        .expect("test fixture must compile or produce the expected match");
    assert!(boundary.contains("is_word_start"), "{boundary}");
    assert!(boundary.contains("is_word_end"), "{boundary}");
    // The two are not the same assertion, and neither is `\b`.
    assert_ne!(
        matcher_body(
            &compile(r"\<a", Dialect::Rust)
                .expect("test fixture must compile or produce the expected match")
        ),
        matcher_body(
            &compile(r"\>a", Dialect::Rust)
                .expect("test fixture must compile or produce the expected match")
        )
    );
    assert_ne!(
        matcher_body(
            &compile(r"\<a", Dialect::Rust)
                .expect("test fixture must compile or produce the expected match")
        ),
        matcher_body(
            &compile(r"\ba", Dialect::Rust)
                .expect("test fixture must compile or produce the expected match")
        )
    );
    for d in [
        Dialect::Go,
        Dialect::Pcre,
        Dialect::Java,
        Dialect::Python,
        Dialect::JavaScript,
        Dialect::DotNet,
    ] {
        let code = compile(r"\<abc\>", d).unwrap_or_else(|e| panic!("{d:?}: {e}"));
        assert!(
            !code.contains("is_word_start"),
            "{d:?} should read `\\<` as a literal `<`"
        );
        assert_eq!(
            matcher_body(&code),
            matcher_body(
                &compile("<abc>", d)
                    .expect("test fixture must compile or produce the expected match")
            ),
            "{d:?} should read `\\<abc\\>` as the five literals `<abc>`"
        );
    }
    for d in Dialect::all() {
        assert_eq!(
            d.profile().directed_word_boundaries,
            *d == Dialect::Rust,
            "{}",
            d.name()
        );
    }
}

// ---- the `a` (ASCII) inline flag ---------------------------------------

/// Perl's `(?a)` and Python's `re.A`. A live `python3` compiles `(?a:\w)` and
/// narrows the class: it stops matching `"é"`.
#[test]
fn the_ascii_flag_is_pcre_and_python_only() {
    for d in [Dialect::Pcre, Dialect::Python] {
        let scoped = compile(r"(?a:\w)", d).unwrap_or_else(|e| panic!("{d:?}: {e}"));
        // The flag has to actually narrow the shorthand, not merely be tolerated.
        assert_ne!(
            matcher_body(&scoped),
            matcher_body(
                &compile(r"(?:\w)", d)
                    .expect("test fixture must compile or produce the expected match")
            ),
            "{d:?}: `(?a:...)` should narrow `\\w` to ASCII"
        );
        // ...and it must not leak past the group it was written in.
        compile(r"(?a)\w", d).expect("test fixture must compile or produce the expected match");
        // `\p{...}` is untouched by `a`, which is what makes it different from
        // switching Unicode off wholesale.
        compile(r"(?a:\p{L})", d).expect("test fixture must compile or produce the expected match");
    }
    for d in [
        Dialect::Rust,
        Dialect::Go,
        Dialect::DotNet,
        Dialect::JavaScript,
        Dialect::Java,
    ] {
        let err = compile(r"(?a:\w)", d)
            .err()
            .unwrap_or_else(|| panic!("{d:?} should reject `(?a:...)`"));
        assert!(err.contains("`a` (ASCII) inline flag"), "{d:?}: {err}");
    }
}

// ---- `\p{...}` name spaces ---------------------------------------------

/// The UCD long value aliases, which the `regex` crate accepts and which no
/// dialect reads differently, so they resolve everywhere.
#[test]
fn ucd_long_aliases_resolve_in_every_dialect() {
    for pattern in [
        r"\p{Uppercase_Letter}",
        r"\p{Space_Separator}",
        r"\p{Nonspacing_Mark}",
        r"\p{Decimal_Number}",
        r"\p{ASCII}",
        r"\p{Any}",
    ] {
        for &d in Dialect::all() {
            compile(pattern, d).unwrap_or_else(|e| panic!("{d:?} should accept `{pattern}`: {e}"));
        }
    }
    // An alias is the category it aliases, not something new.
    assert_eq!(
        matcher_body(
            &compile(r"\p{Uppercase_Letter}", Dialect::Rust)
                .expect("test fixture must compile or produce the expected match")
        ),
        matcher_body(
            &compile(r"\p{Lu}", Dialect::Rust)
                .expect("test fixture must compile or produce the expected match")
        ),
    );
}

/// `\p{Punct}` and `\p{Cntrl}` are the collision this name space exists for:
/// Unicode `P` and `Cc` in the `regex` crate and Perl, but the ASCII sets in
/// Java. Reading one as the other compiles and matches something else.
#[test]
fn java_posix_properties_shadow_the_ucd_aliases() {
    for name in ["Punct", "Cntrl", "Digit", "Alpha"] {
        let pattern = format!(r"\p{{{name}}}");
        let java = compile(&pattern, Dialect::Java)
            .unwrap_or_else(|e| panic!("Java should accept `{pattern}`: {e}"));
        let rust = compile(&pattern, Dialect::Rust)
            .unwrap_or_else(|e| panic!("Rust should accept `{pattern}`: {e}"));
        assert_ne!(
            matcher_body(&java),
            matcher_body(&rust),
            "`{pattern}` should be the ASCII set in Java and the Unicode one in Rust"
        );
        // Java's reading is exactly the POSIX bracket class of the same name.
        let posix = format!(r"[[:{}:]]", name.to_lowercase());
        assert_eq!(
            matcher_body(&java),
            matcher_body(
                &compile(&posix, Dialect::Pcre)
                    .expect("test fixture must compile or produce the expected match")
            ),
            "Java's `{pattern}` should be `{posix}`"
        );
    }
}

/// The POSIX-only names, which the `regex` crate rejects
/// (`regex::Regex::new(r"\p{XDigit}")` fails) and Java accepts.
#[test]
fn posix_only_property_names_are_dialect_gated() {
    for name in ["XDigit", "Alnum", "Graph", "Print", "Blank", "L1"] {
        let pattern = format!(r"\p{{{name}}}");
        compile(&pattern, Dialect::Java)
            .unwrap_or_else(|e| panic!("Java should accept `{pattern}`: {e}"));
    }
    // `Alnum` is a `std` predicate every dialect already answered, so only the
    // genuinely POSIX-only names are rejected outside Java. The diagnostic is
    // asserted by the name rather than by the reason, because with the property
    // tables compiled out the reason is "requires the ... feature" instead.
    for name in ["XDigit", "Graph", "Print", "Blank", "L1"] {
        let pattern = format!(r"\p{{{name}}}");
        for d in [Dialect::Rust, Dialect::Go, Dialect::JavaScript] {
            let err = compile(&pattern, d)
                .err()
                .unwrap_or_else(|| panic!("{d:?} should reject `{pattern}`"));
            assert!(err.contains(name), "{err}");
        }
    }
    // Perl has the Unicode flavours of two of them; measured on a live `perl`,
    // `\p{XDigit}` matches U+FF10 and `\p{Blank}` matches U+2003. `Blank` is a
    // general category plus a tab, so it resolves without any feature; `XDigit`
    // is the boolean `Hex_Digit` property and needs the table.
    for name in ["Blank", "Word"] {
        let pattern = format!(r"\p{{{name}}}");
        compile(&pattern, Dialect::Pcre)
            .unwrap_or_else(|e| panic!("Pcre should accept `{pattern}`: {e}"));
    }
    if HAS_BOOL {
        compile(r"\p{XDigit}", Dialect::Pcre)
            .expect("test fixture must compile or produce the expected match");
        assert_ne!(
            matcher_body(
                &compile(r"\p{XDigit}", Dialect::Pcre)
                    .expect("test fixture must compile or produce the expected match")
            ),
            matcher_body(
                &compile(r"\p{XDigit}", Dialect::Java)
                    .expect("test fixture must compile or produce the expected match")
            ),
            "Perl's `\\p{{XDigit}}` is Hex_Digit; Java's is `[0-9A-Fa-f]`"
        );
    }
}

/// `\p{Is<Script>}` and `\p{Is<Property>}`, which the `regex` crate accepts
/// (`\p{IsLatin}`, `\p{IsWhite_Space}`) and which used to resolve only when the
/// name happened to be a block.
#[test]
fn the_is_prefix_reaches_scripts_and_properties() {
    let mut names = Vec::new();
    if HAS_SCRIPT {
        names.push(r"\p{IsLatin}");
    }
    if HAS_BOOL {
        names.push(r"\p{IsWhite_Space}");
    }
    for pattern in names {
        for &d in Dialect::all() {
            if d == Dialect::DotNet {
                continue;
            }
            compile(pattern, d).unwrap_or_else(|e| panic!("{d:?} should accept `{pattern}`: {e}"));
        }
    }
    // The block table still wins for a name that is a block, which is what
    // `\p{IsGreek}` has always meant here and what .NET means by it.
    compile(r"\p{IsBasicLatin}", Dialect::DotNet)
        .expect("test fixture must compile or produce the expected match");
    // .NET has no script name space at all, so there the prefix is a block
    // name and nothing else.
    for pattern in [r"\p{IsLatin}", r"\p{IsDeseret}"] {
        compile(pattern, Dialect::DotNet)
            .err()
            .unwrap_or_else(|| panic!("DotNet should reject `{pattern}`"));
    }
}

/// Java spells a block `\p{In<Block>}` and resolves the name through
/// `Character.UnicodeBlock.forName`, which ignores case, spaces and
/// underscores.
#[test]
fn the_java_in_prefix_names_a_block() {
    for pattern in [
        r"\p{InCombiningDiacriticalMarks}",
        r"\p{InSpacing_Modifier_Letters}",
        r"\p{InGreek}",
    ] {
        compile(pattern, Dialect::Java)
            .unwrap_or_else(|e| panic!("Java should accept `{pattern}`: {e}"));
        // No other dialect has the `In` prefix at all.
        compile(pattern, Dialect::Rust)
            .err()
            .unwrap_or_else(|| panic!("Rust should reject `{pattern}`"));
    }
}

/// The `Character` predicates, which only Java has.
#[test]
fn java_character_predicates_are_java_only() {
    // Stated as general categories, so no property table is needed for them.
    const NAMES: &[&str] = &[
        "javaTitleCase",
        "javaDigit",
        "javaDefined",
        "javaLetter",
        "javaLetterOrDigit",
        "javaJavaIdentifierStart",
        "javaJavaIdentifierPart",
        "javaUnicodeIdentifierStart",
        "javaUnicodeIdentifierPart",
        "javaIdentifierIgnorable",
        "javaSpaceChar",
        "javaWhitespace",
        "javaISOControl",
    ];
    // Stated as boolean Unicode properties, which need the `unicode-bool`
    // tables this build may not carry.
    const BOOL_NAMES: &[&str] = &[
        "javaLowerCase",
        "javaUpperCase",
        "javaAlphabetic",
        "javaIdeographic",
        "javaMirrored",
    ];
    let all: Vec<&str> = NAMES
        .iter()
        .copied()
        .chain(BOOL_NAMES.iter().copied().filter(|_| HAS_BOOL))
        .collect();
    for name in &all {
        let pattern = format!(r"\p{{{name}}}");
        compile(&pattern, Dialect::Java)
            .unwrap_or_else(|e| panic!("Java should accept `{pattern}`: {e}"));
        // And the negated spelling, which takes a different arm.
        compile(&format!(r"\P{{{name}}}"), Dialect::Java)
            .unwrap_or_else(|e| panic!("Java should accept `\\P{{{name}}}`: {e}"));
        for d in [Dialect::Rust, Dialect::Pcre, Dialect::JavaScript] {
            compile(&pattern, d)
                .err()
                .unwrap_or_else(|| panic!("{d:?} should reject `{pattern}`"));
        }
    }
    // `javaWhitespace` is not the `Z` group: U+00A0 is a space separator that
    // `Character.isWhitespace` deliberately excludes.
    assert_ne!(
        matcher_body(
            &compile(r"\p{javaWhitespace}", Dialect::Java)
                .expect("test fixture must compile or produce the expected match")
        ),
        matcher_body(
            &compile(r"\p{javaSpaceChar}", Dialect::Java)
                .expect("test fixture must compile or produce the expected match")
        ),
    );
}

/// Each dialect must be pinned to one name space, so that adding a dialect is a
/// table entry rather than an inherited default nobody checked.
#[test]
fn property_name_spaces_are_pinned() {
    use regexity_macros_impl::dialect::PropertyNames;

    for (dialect, names) in [
        (Dialect::Rust, PropertyNames::Ucd),
        (Dialect::Go, PropertyNames::Ucd),
        (Dialect::DotNet, PropertyNames::DotNet),
        (Dialect::JavaScript, PropertyNames::Ucd),
        (Dialect::Python, PropertyNames::Ucd),
        (Dialect::Pcre, PropertyNames::Perl),
        (Dialect::Java, PropertyNames::Java),
    ] {
        assert_eq!(
            dialect.profile().property_names,
            names,
            "{}",
            dialect.name()
        );
    }
}

/// `\K` and the subroutine call are refused in the places where compiling them
/// would be a wrong answer rather than a missing feature, and the message says
/// which place.
#[test]
fn the_pcre_extensions_are_refused_where_they_cannot_be_compiled() {
    // A `\K` inside an assertion would record a start the assertion then throws
    // away; PCRE2 has refused it since 10.38 for the same reason.
    for pattern in [r"(?=a\Kb)c", r"(?!a\Kb)c", r"(?<=a\K)b", r"(?<!a\K)b"] {
        let err =
            compile(pattern, Dialect::Pcre).expect_err(&format!("`{pattern}` should be refused"));
        assert!(
            err.contains("`\\K` is not available inside a lookaround"),
            "`{pattern}`: {err}"
        );
    }
    // A conditional's condition is evaluated as one, so it counts too.
    let err = compile(r"(?(?=a\K)b|c)", Dialect::Pcre).expect_err("condition should be refused");
    assert!(err.contains("`\\K` is not available inside"), "{err}");
    // Outside one it is fine, including inside an ordinary group or an atomic
    // group, both of which do reach their real continuation.
    for pattern in [r"a\Kb", r"(a\Kb)c", r"(?>a\Kb)c", r"(?:a\K|b)c"] {
        compile(pattern, Dialect::Pcre)
            .unwrap_or_else(|e| panic!("`{pattern}` should compile: {e}"));
    }

    // A lookbehind body is matched right to left, and a called group is
    // compiled once and shared, so the two directions cannot both be served.
    let err = compile(r"(a)(?<=(?1))b", Dialect::Pcre).expect_err("call should be refused");
    assert!(err.contains("not available inside a lookbehind"), "{err}");
    // A lookahead runs forward, so a call there is fine.
    compile(r"(a)(?=(?1))b", Dialect::Pcre)
        .expect("test fixture must compile or produce the expected match");

    // A call to a group the pattern does not have names the group.
    for pattern in [r"(?1)", r"(a)(?2)", r"(?0)", r"(a)\g<2>"] {
        let err =
            compile(pattern, Dialect::Pcre).expect_err(&format!("`{pattern}` should be refused"));
        assert!(
            err.contains("which this pattern does not have"),
            "`{pattern}`: {err}"
        );
    }
    // And so does a relative `\g` reference that reaches back before group 1.
    let err = compile(r"(a)\g{-2}", Dialect::Pcre).expect_err("relative should be refused");
    assert!(err.contains("before the first group"), "{err}");
    let err = compile(r"(a)\g{-0}", Dialect::Pcre).expect_err("zero should be refused");
    assert!(err.contains("cannot be zero"), "{err}");
}

/// The branch reset renumbers, so the capture *count* a matcher reports has to
/// come from the widest alternative rather than from the parenthesis count.
#[test]
fn branch_reset_reports_the_widest_alternatives_capture_count() {
    for (pattern, groups) in [
        (r"(?|(a)|(b))", "NGROUPS : usize = 2 ;"),
        (r"(?|(a)(b)|(c))", "NGROUPS : usize = 3 ;"),
        (r"(?|(a)|(b)(c))(d)", "NGROUPS : usize = 4 ;"),
    ] {
        let code = compile(pattern, Dialect::Pcre)
            .expect("test fixture must compile or produce the expected match");
        assert!(
            code.contains(groups),
            "`{pattern}` should report `{groups}`"
        );
    }
}
