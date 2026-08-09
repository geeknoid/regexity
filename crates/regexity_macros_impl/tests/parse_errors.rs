//! Snapshot tests for parse/compile error messages, in the style of oxidizer's
//! macro-impl crates: drive [`RegexBuilder`] with invalid patterns and snapshot
//! the resulting error text. This pins the diagnostics and exercises the many
//! error-reporting branches in the parser/`char_class` code that valid patterns
//! never reach.
//!
//! One of four parser test homes; `parser::tests` states which case belongs
//! where. This one sees the published `RegexBuilder` and nothing else.

#![allow(
    clippy::unwrap_used,
    clippy::panic,
    reason = "test code: every case asserts an error, and insta's macro panics on mismatch"
)]

use core::fmt::Write as _;

use regexity_macros_impl::RegexBuilder;
use regexity_macros_impl::dialect::Dialect;

/// Compile each pattern, expect an error, and return a stable `pattern => message`
/// report for one combined snapshot.
fn errors(patterns: &[&str]) -> String {
    // These snapshots pin *parse* diagnostics, so they use a permissive
    // dialect; otherwise a pattern using a construct the dialect lacks would
    // report the dialect error instead of the syntax error the case was
    // written for.
    errors_in(Dialect::DotNet, patterns)
}

/// [`errors`] for a case whose diagnostic is only reachable in one dialect.
fn errors_in(dialect: Dialect, patterns: &[&str]) -> String {
    let mut out = String::new();
    for pat in patterns {
        let err = RegexBuilder::new("T", *pat)
            .dialect(dialect)
            .build()
            .expect_err("pattern should fail to compile");
        let _ = writeln!(out, "{pat:?}\n  => {err}");
    }
    out
}

#[test]
fn group_and_paren_errors() {
    insta::assert_snapshot!(errors(&[
        "(",
        ")",
        "(?:",
        "(a",
        "(?<a>x",
        "(?'a'x",
        "(?P<a>x",
        "(?<>a)",
        "(?",
        "(?P)",
        "(?P=missing)",
        "(?#unterminated",
    ]));
}

#[test]
fn quantifier_errors() {
    insta::assert_snapshot!(errors(&["*", "+", "?", "a**", "a{2,1}"]));
}

#[test]
fn class_errors() {
    insta::assert_snapshot!(errors(&[
        "[a",
        "[]",
        "[z-a]",
        "[a-[b]c]",
        "[a-z-[b]c]",
        // .NET has no POSIX bracket classes, so this is rejected rather than
        // being read as the set `[:alph]` followed by a literal `]`.
        "[[:alpha:]]",
    ]));
}

/// POSIX bracket-class diagnostics, which are only reachable in a dialect that
/// has the syntax at all.
#[test]
fn posix_class_errors() {
    insta::assert_snapshot!(errors_in(
        Dialect::Pcre,
        &["[[:bogus:]]", "[[:^bogus:]]", "[[:alpha"]
    ));
}

/// A class that runs off the end of the pattern *after* a set operator.
///
/// The operand loop consumes `&&` and then parses a second operand, which runs
/// off the end of the pattern. The diagnostic comes from `parse_class_atom`,
/// which is the only place end-of-input inside a class is reported -- the
/// bracket check in `parse_class_bracket` never sees these, despite carrying the
/// same message. Only a dialect with set operations reaches the second operand
/// at all: .NET's subtraction spelling reports its own more specific error.
#[test]
fn set_operation_class_errors() {
    insta::assert_snapshot!(errors_in(
        Dialect::Rust,
        &["[a-z&&b", "[a-z&&", "[a-z&&[b-c]", "[&&"]
    ));
}

#[test]
fn escape_and_flag_errors() {
    insta::assert_snapshot!(errors(&[
        "\\xZZ",
        "\\x",
        "a\\",
        "(?z)",
        "(?i",
        "\\p",
        "\\p{",
        "\\kmissing",
        "\\k<missing>",
        "\\k<>",
    ]));
}

/// A `\\p{key=value}` whose key this crate resolves at build time but whose value
/// is unknown must be a hard error. Falling through to runtime general-category
/// resolution would compile fine and then silently never match.
///
/// Needs the tables: without them a bad value is indistinguishable from a good
/// one, and the actionable diagnostic becomes the missing feature instead. That
/// case is covered by `disabled_property_feature_errors`.
#[cfg(all(feature = "unicode-age", feature = "unicode-script"))]
#[test]
fn unknown_property_value_errors() {
    insta::assert_snapshot!(errors(&[
        "\\p{age=99.0}",
        "\\p{age=}",
        "\\p{Age=nope}",
        "\\p{sc=NotAScript}",
        "\\p{scx=NotAScript}",
    ]));
}

/// A `\p{...}` name that no build-time table and no runtime lookup recognizes is
/// rejected, so a typo surfaces as a compile error instead of a class that
/// silently matches nothing.
///
/// Needs the bare-name tables, for the same reason as
/// `unknown_property_value_errors`: with them off, a name that is merely
/// misspelled is indistinguishable from one this build cannot resolve, and the
/// actionable diagnostic becomes the missing feature. That case is
/// `disabled_property_feature_errors`.
#[cfg(all(feature = "unicode-bool", feature = "unicode-script"))]
#[test]
fn unknown_property_name_errors() {
    insta::assert_snapshot!(errors(&[
        "\\p{Alphabetc}",
        "\\p{IsDeseret}",
        "\\p{Bogus=Latin}",
        "\\p{Qq}",
        "\\P{Alphabetc}",
    ]));
}

/// A capture name declared twice is rejected everywhere but `DotNet`, which
/// gives both groups the same number. Names are recorded by a map insert, so
/// accepting it elsewhere would make the last writer win: the earlier group
/// would keep its number and silently lose its name. PCRE without `(?J)`,
/// Python and JavaScript all reject the pattern, which is why the snapshot is
/// taken under `Pcre` -- `errors` defaults to `DotNet`, where these compile.
#[test]
fn duplicate_capture_name_errors() {
    insta::assert_snapshot!(errors_in(
        Dialect::Pcre,
        &[
            "(?<a>x)(?<a>y)",
            "(?'a'x)(?'a'y)",
            "(?P<a>x)(?P<a>y)",
            // Across alternatives, and mixed spellings of the same name.
            "(?<a>x)|(?<a>y)",
            "(?<a>x)(?P<a>y)",
            // Nested, and the third occurrence of a name.
            "(?<a>(?<a>y))",
            "(?<a>x)(?<b>y)(?<a>z)",
            // Only the first duplicate is reported, whether the later ones
            // repeat the same name or introduce a second clash: the prescan
            // records one and keeps counting, so a pattern with several does
            // not turn into a wall of errors that all say the same thing.
            "(?<a>x)(?<a>y)(?<a>z)",
            "(?<a>x)(?<a>y)(?<b>z)(?<b>w)",
        ]
    ));
}

/// `(?n)` (explicit capture) exists only in .NET and PCRE. In the other five
/// dialects it must be an error: Python raises "unknown extension ?n" and Node
/// "Invalid group", and accepting it silently — which is what used to happen —
/// let a ported pattern compile clean with every capture number shifted.
#[test]
fn explicit_capture_flag_errors_where_the_dialect_lacks_it() {
    let mut out = String::new();
    for dialect in [
        Dialect::Rust,
        Dialect::Go,
        Dialect::JavaScript,
        Dialect::Python,
        Dialect::Java,
    ] {
        out.push_str(&errors_in(dialect, &["(?n)(a)", "(?n:(a))", "(?-n)a"]));
    }
    insta::assert_snapshot!(out);
}

/// An alphabetic escape naming nothing this crate implements is a hard error.
/// Reading it as the bare letter — which is what the catch-all used to do — made
/// `\Qa.b\E` the sequence `Q a . b E` with the `.` still a metacharacter, and
/// turned `\N` and `\X` into ordinary letters.
///
/// The escapes this crate *does* implement in some dialect and not in this one —
/// `\h`, `\H`, `\R`, `\g`, `\K` — are reported as the dialect gates they are,
/// naming the dialect that has them, rather than as escapes nobody implements.
#[test]
fn unrecognized_escape_errors() {
    insta::assert_snapshot!(errors(&[
        "\\h",
        "\\H",
        "\\R",
        "\\g1",
        "\\N",
        "\\X",
        "\\K",
        "\\C",
        "\\y",
        // The dialect gate, on a dialect that has no `\\Q` at all.
        "[\\Qa.b\\E]",
        "[\\h]",
    ]));
    // Under `Pcre`, which has all five, the same escapes are accepted outside a
    // class and only `\R` and `\K` are refused inside one -- a sequence and a
    // position have no reading as a class member.
    insta::assert_snapshot!(errors_in(Dialect::Pcre, &["[\\R]", "[\\K]"]));
}

/// `\Q...\E` compiles under `Pcre` -- but not inside a character class, where
/// the message has to blame the position rather than the dialect.
#[test]
fn literal_quoting_inside_a_class_errors() {
    insta::assert_snapshot!(errors_in(
        Dialect::Pcre,
        &["[\\Qa.b\\E]", "[a\\Eb]", "[\\Q]"]
    ));
}

/// Byte mode has no code points, so anything that can only be expressed as one
/// must be rejected at compile time rather than silently matching bytes.
#[test]
fn byte_mode_errors() {
    let mut out = String::new();
    for pat in ["[é]", "\\p{L}", "(?u)a", "[\\u00e9]"] {
        let err = RegexBuilder::new("T", pat)
            .dialect(Dialect::Pcre)
            .bytes(true)
            .build()
            .expect_err("pattern should fail to compile in byte mode");
        let _ = writeln!(out, "{pat:?}\n  => {err}");
    }
    insta::assert_snapshot!(out);
}

/// `bytes` forces Unicode off, so asking for both is a contradiction rather
/// than a silent win for one of them.
#[test]
fn byte_mode_conflicts_with_explicit_unicode() {
    let err = RegexBuilder::new("T", "a")
        .bytes(true)
        .unicode(true)
        .build()
        .expect_err("conflicting options should fail");
    insta::assert_snapshot!(err.to_string());
}

/// With a category's tables switched off, a `\p{...}` that needs them must name
/// the feature that would resolve it -- not the umbrella, which would ask for
/// three sets of tables to get one.
///
/// Written with `cfg!` rather than `#[cfg]` so that **every arm is compiled in
/// every configuration**. The previous version was four `#[cfg(not(feature))]`
/// assertions, which meant that under the one configuration CI actually built
/// -- `--all-features` -- the body was empty. It passed, it was counted among
/// this file's tests, and it asserted nothing. Deleting a whole
/// `#[cfg(not(feature))]` arm of `bare_name_feature`, turning a promised
/// diagnostic into exactly the silently-empty match the manifest promises never
/// happens, failed no job.
///
/// Now each case asserts one of two things depending on the build: with the
/// feature off, the diagnostic names *that* feature; with it on, the pattern
/// compiles. Both are worth asserting, so there is no configuration in which
/// this test checks nothing -- and the case count is asserted too, so an arm
/// that stops being compiled is a failure rather than a silence.
#[test]
fn disabled_property_feature_errors() {
    /// One `(pattern, the feature that resolves it, is that feature on)` case.
    #[derive(Clone, Copy)]
    struct Case(&'static str, &'static str, bool);

    // A bare name is a script or a boolean property, and with both off nothing
    // left in the build can say which -- so the umbrella is the honest answer.
    let bare_name_feature = if cfg!(feature = "unicode-script") {
        "unicode-bool"
    } else {
        "unicode-properties"
    };

    let cases = [
        Case("\\p{age=3.0}", "unicode-age", cfg!(feature = "unicode-age")),
        Case(
            "\\p{sc=Latin}",
            "unicode-script",
            cfg!(feature = "unicode-script"),
        ),
        Case(
            "\\p{Emoji}",
            bare_name_feature,
            cfg!(feature = "unicode-bool"),
        ),
    ];

    for &Case(pattern, feature, enabled) in &cases {
        let built = RegexBuilder::new("T", pattern)
            .dialect(Dialect::DotNet)
            .build();
        if enabled {
            assert!(
                built.is_ok(),
                "`{pattern}` must compile with `{feature}` on: {:?}",
                built.err()
            );
        } else {
            let message = built
                .expect_err(&format!(
                    "`{pattern}` must be rejected with `{feature}` off, not \
                     silently compiled to a class that matches nothing"
                ))
                .to_string();
            assert!(
                message.contains(&format!("requires the `{feature}` feature")),
                "the diagnostic must name the one feature that would resolve \
                 `{pattern}`, so the reader does not have to enable three sets \
                 of tables to get one: {message}"
            );
        }
    }

    assert_eq!(
        cases.len(),
        3,
        "all three property categories must be checked in every build"
    );
}

/// `push` rejects any pattern whose match, or whose lookbehind, has no static
/// upper bound: a push matcher sizes its inline window from those bounds, so an
/// unbounded one has no window size that is always large enough.
///
/// The diagnostic has to name the construct responsible, because the pattern is
/// otherwise perfectly valid and the author has no other clue as to which part
/// of it is the problem.
fn push_errors(patterns: &[&str]) -> String {
    let mut out = String::new();
    for pat in patterns {
        let err = RegexBuilder::new("T", *pat)
            .dialect(Dialect::DotNet)
            .push(true)
            .build()
            .expect_err("pattern should be rejected for push matching");
        let _ = writeln!(out, "{pat:?}\n  => {err}");
    }
    out
}

#[test]
fn unbounded_patterns_are_rejected_for_push() {
    insta::assert_snapshot!(push_errors(&[
        // Unbounded quantifiers, in each spelling.
        ".*",
        "\\w+",
        "a{2,}",
        "(?:ab)*",
        "[a-z]+?",
        // Unbounded through nesting, where no single quantifier is unbounded.
        "(?:a{1,2}){1,3}b*",
        "(a|b*)c",
        // Unbounded lookbehind: bounded match, but reaches arbitrarily far left.
        "(?<=\\w*)a",
        "(?<=(?<=b*)a)c",
        // Unbounded lookahead: bounded match, but reads arbitrarily far right.
        "a(?=\\w*)",
        "a(?=b(?=c*))",
        // Backreferences repeat a capture of unbounded width.
        "(a)\\1",
        // Unbounded by arithmetic rather than by syntax: every quantifier here
        // has a finite upper bound, but multiplying them saturates the width to
        // the same value that stands for infinity, so the width is unusable
        // while no single subexpression is the culprit. This is the case the
        // generic message exists for -- the search for a named construct to
        // blame comes back empty.
        "(?:(?:a{65535}){65535}){2}",
    ]));
}

#[test]
fn right_to_left_is_rejected_for_push() {
    // The pattern is bounded, so the rejection can only be about the direction:
    // a right-to-left search starts at the end of the haystack, which a push
    // matcher does not know until the final block has arrived. Left unrejected,
    // the pair compiled and reported no matches at all.
    let err = RegexBuilder::new("T", "a[bc]{1,2}")
        .dialect(Dialect::DotNet)
        .right_to_left(true)
        .push(true)
        .build()
        .expect_err("right-to-left push matching should be rejected");
    let text = err.to_string();
    assert!(text.contains("right_to_left"), "{text}");
    assert!(text.contains("push"), "{text}");

    RegexBuilder::new("T", "a[bc]{1,2}")
        .dialect(Dialect::DotNet)
        .right_to_left(true)
        .build()
        .expect("right-to-left alone is still accepted");
}

#[test]
fn bounded_patterns_are_accepted_for_push() {
    for pat in [
        "abc",
        "\\d{4}-\\d{2}-\\d{2}",
        "a{0,64}",
        "(?<=ab)c",
        "^x$",
        "(?:foo|barbaz){1,3}",
        "\\bword\\b",
        "(?!x)[a-z]{1,8}",
        "",
    ] {
        RegexBuilder::new("T", pat)
            .dialect(Dialect::DotNet)
            .push(true)
            .build()
            .unwrap_or_else(|e| panic!("{pat:?} has a static bound but was rejected: {e}"));
    }
}
