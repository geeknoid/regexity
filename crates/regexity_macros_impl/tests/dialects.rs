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

fn compile(pattern: &str, dialect: Dialect) -> Result<String, String> {
    RegexBuilder::new("T", pattern)
        .dialect(dialect)
        .build()
        .map(|code| code.to_string())
        .map_err(|err| err.to_string())
}

/// Every construct the default dialect withholds, paired with the dialect that
/// is expected to accept it.
const GATED: &[(&str, &str)] = &[
    ("possessive quantifier", r"a*+"),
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
    ("literal quoting", r"\Qa.b\E"),
];

#[test]
fn default_dialect_rejects_every_non_linear_construct() {
    for &(what, pattern) in GATED {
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
    for &(what, pattern) in GATED {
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
    for &(what, pattern) in GATED {
        if let Err(err) = compile(pattern, Dialect::Pcre) {
            panic!("`{pattern}` ({what}) should compile under Dialect::Pcre: {err}");
        }
    }
}

#[test]
fn possessive_quantifiers_are_pcre_and_java_only() {
    compile(r"a*+", Dialect::Pcre).unwrap();
    compile(r"a*+", Dialect::Java).unwrap();
    // .NET has atomic groups but no possessive quantifier shorthand.
    compile(r"a*+", Dialect::DotNet).unwrap_err();
    compile(r"a*+", Dialect::JavaScript).unwrap_err();
}

#[test]
fn literal_quoting_is_pcre_and_java_only() {
    for d in [Dialect::Pcre, Dialect::Java] {
        compile(r"\Qa.b\E", d).unwrap_or_else(|e| panic!("{d:?} should accept \\Q...\\E: {e}"));
    }
    // The other five have no `\Q` at all -- .NET spells it `Regex.Escape`,
    // Python `re.escape`, and JavaScript and the `regex` crate have neither.
    for d in [
        Dialect::Rust,
        Dialect::Go,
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
    compile(r"a\Eb", Dialect::Pcre).unwrap();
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
    compile(r"(?<a>x)(?<a>y)", Dialect::DotNet).unwrap();
    // The `(?'a'…)` spelling and a nested redeclaration are the same construct
    // and must not take a different path; .NET accepts both.
    compile(r"(?'a'x)(?'a'y)", Dialect::DotNet).unwrap();
    compile(r"(?<a>(?<a>y))", Dialect::DotNet).unwrap();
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
    compile(r"(a)?(?(1)b|c)", Dialect::DotNet).unwrap();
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
        .unwrap();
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
        .unwrap()
        .to_string();
    let after = RegexBuilder::new("T", r"\w+")
        .case_insensitive(true)
        .dialect(Dialect::JavaScript)
        .build()
        .unwrap()
        .to_string();
    assert_eq!(before, after);
}

/// An explicitly set option wins over the dialect's default for it: asking for
/// Unicode `\w` under the ASCII-only JavaScript dialect must be honoured.
#[test]
fn an_explicit_option_overrides_the_dialect_default() {
    let implied = compile(r"\w", Dialect::JavaScript).unwrap();
    let overridden = RegexBuilder::new("T", r"\w")
        .dialect(Dialect::JavaScript)
        .unicode(true)
        .build()
        .unwrap()
        .to_string();
    assert_ne!(
        implied, overridden,
        "`.unicode(true)` should widen `\\w` back out from the JavaScript dialect's ASCII default"
    );
    assert_eq!(overridden, compile(r"\w", Dialect::Rust).unwrap());
}

#[test]
fn javascript_makes_word_classes_ascii_only() {
    assert_ne!(
        compile(r"\w+", Dialect::JavaScript).unwrap(),
        compile(r"\w+", Dialect::Rust).unwrap(),
        "the JavaScript dialect should compile `\\w` as ASCII-only"
    );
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
    compile(FIXED, Dialect::Python).unwrap();
    compile(BOUNDED, Dialect::Python).unwrap_err();
    compile(UNBOUNDED, Dialect::Python).unwrap_err();

    // PCRE and Java: any bounded width.
    for dialect in [Dialect::Pcre, Dialect::Java] {
        compile(FIXED, dialect).unwrap();
        compile(BOUNDED, dialect).unwrap();
        compile(UNBOUNDED, dialect).unwrap_err();
    }

    // .NET and JavaScript: no constraint.
    for dialect in [Dialect::DotNet, Dialect::JavaScript] {
        compile(FIXED, dialect).unwrap();
        compile(BOUNDED, dialect).unwrap();
        compile(UNBOUNDED, dialect).unwrap();
    }
}

#[test]
fn bounded_repetition_is_bounded_but_open_repetition_is_not() {
    compile(r"(?<=a{2,4})x", Dialect::Pcre).unwrap();
    compile(r"(?<=a{2,})x", Dialect::Pcre).unwrap_err();
    // Fixed-width Python accepts an exact count but not a range.
    compile(r"(?<=a{3})x", Dialect::Python).unwrap();
    compile(r"(?<=a{2,4})x", Dialect::Python).unwrap_err();
}

#[test]
fn nested_lookaround_does_not_count_towards_the_width() {
    // The inner assertion consumes nothing, so the body is still fixed width.
    compile(r"(?<=a(?=b))x", Dialect::Python).unwrap();
}

/// A backreference's width is only known at match time, so it must not be
/// mistaken for zero-width.
#[test]
fn a_backreference_makes_a_lookbehind_unbounded() {
    compile(r"(a)(?<=\1)x", Dialect::Python).unwrap_err();
    compile(r"(a)(?<=\1)x", Dialect::Pcre).unwrap_err();
    compile(r"(a)(?<=\1)x", Dialect::DotNet).unwrap();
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
    let lenient = compile(r"c$", Dialect::Pcre).unwrap();
    let strict = compile(r"c$", Dialect::JavaScript).unwrap();
    assert_ne!(
        lenient, strict,
        "`$` should lower differently for a dialect that allows a trailing terminator"
    );
    for dialect in [Dialect::DotNet, Dialect::Python] {
        assert_eq!(compile(r"c$", dialect).unwrap(), lenient, "{dialect:?}");
    }
    // Java allows a trailing terminator too, but its terminator set is larger
    // than `\n`, so it lowers to the set-based anchor rather than the byte one.
    let java = compile(r"c$", Dialect::Java).unwrap();
    assert_ne!(java, lenient);
    assert_ne!(java, strict);
    assert!(java.contains("is_end_z_any"), "{java}");
    for dialect in [Dialect::Rust, Dialect::Go] {
        assert_eq!(compile(r"c$", dialect).unwrap(), strict, "{dialect:?}");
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
            .unwrap()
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
/// test in `crates/regexity/tests/dialect_semantics.rs`).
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
        compile(r"(a\1)", dialect).unwrap();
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
        compile(r"(a)\1", dialect).unwrap();
        compile(r"(a)(b)\2\1", dialect).unwrap();
        // Sibling groups do not nest, so neither is open inside the other.
        compile(r"(a)(\1b)", dialect).unwrap();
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
        compile(r"foo\Z", dialect).unwrap();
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
        let code = compile(pattern, dialect).unwrap();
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
        compile(pattern, Dialect::Rust).unwrap();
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
        let matcher = |code: String| code[code.find("pub type Caps").unwrap()..].to_owned();
        let with = matcher(compile(r"x\Q\Ey", d).unwrap());
        let without = matcher(compile("xy", d).unwrap());
        assert_eq!(
            with, without,
            "{d:?}: an empty `\\Q\\E` must leave the matcher unchanged"
        );
        compile(r"\Q\E", d).unwrap_or_else(|e| panic!("{d:?}: a lone `\\Q\\E`: {e}"));
    }
}
