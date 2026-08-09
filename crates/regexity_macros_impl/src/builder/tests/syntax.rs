//! Pattern syntax accepted and rejected across every dialect.

use crate::RegexBuilder;
use crate::builder::compile_error::CompileErrorKind::Parse;
use crate::dialect::Dialect;

use super::support::*;

#[test]
fn literals_and_escapes() {
    for p in [
        r"abc",
        r"a\.c",
        r"\(\)\[\]\{\}",
        r"\$\^\*\+\?\|",
        r"\t\n\r\f\v\a\e",
        r"\x41\x7f",
        r"\u0041\u00e9",
        r"\0",
        r"\cA\cZ",
        r"\\",
        r"\d\D\w\W\s\S",
        // `\v` and `\V` are the vertical-whitespace class in the default
        // `Pcre` dialect; `\h`/`\H` are not implemented and are rejected.
        r"\v\V",
        // Literal-rich patterns to exercise the prefilter byte-frequency table.
        r"quiz",
        r"jazz",
        r"zebra",
        r"vortex",
        r"0123x",
        r"wxkpgy",
        r"buff",
        r"\bquixotic\b",
        r"foobar9z",
        r"a.*zebra",
        r"\d+jazz",
    ] {
        ok(p);
    }
}

#[test]
fn character_classes() {
    for p in [
        r"[abc]",
        r"[^abc]",
        r"[a-z]",
        r"[a-zA-Z0-9_]",
        r"[]a]",
        r"[a^]",
        r"[-a]",
        r"[a-]",
        r"[\d.]",
        r"[\w-]",
        r"[a\p{L}]",
        r"[[:alpha:]]",
        r"[[:alnum:]]",
        r"[[:digit:]]",
        r"[[:space:]]",
        r"[[:upper:]]",
        r"[[:lower:]]",
        r"[[:punct:]]",
        r"[[:cntrl:]]",
        r"[[:word:]]",
        r"[[:blank:]]",
        r"[[:xdigit:]]",
        r"[[:graph:]]",
        r"[[:print:]]",
        r"[[:ascii:]]",
        r"[[:^alpha:]]",
        r"[[:^digit:]]",
        r"[[:^space:]]",
        r"[[:^word:]]",
        r"[[:alpha:][:digit:]]",
        r"[a-z-[aeiou]]", // class subtraction
        r"(?i)[a-z-[b]]", // case-folding recurses into subtraction
        r"[\x00-\x1f]",
        r"[α-ω]",
        r"[[:^alnum:]]",
        r"[[:^ascii:]]",
        r"[[:^blank:]]",
        r"[[:^cntrl:]]",
        r"[[:^graph:]]",
        r"[[:^lower:]]",
        r"[[:^print:]]",
        r"[[:^punct:]]",
        r"[[:^upper:]]",
        r"[[:^xdigit:]]",
    ] {
        ok(p);
    }
}

/// General categories are resolved by the runtime and `Is<Block>` blocks from a
/// table no feature gates, so both compile whatever the build-time table features
/// are set to.
#[test]
fn unicode_properties_resolved_at_runtime() {
    for p in [
        r"\p{L}",
        r"\pL",
        r"\p{Lu}",
        r"\p{Ll}",
        r"\p{N}",
        r"\p{Nd}",
        r"\p{P}",
        r"\P{L}",
        r"\p{IsGreek}",
        r"\p{Alphabetic}",
        r"\p{White_Space}",
        r"\p{Uppercase}",
        // UCD value aliases and the `Is` prefix on a script, all of which
        // `regex::Regex::new` accepts.
        r"\p{LC}",
        r"\p{Cased_Letter}",
        r"\p{Uppercase_Letter}",
        r"\p{Combining_Mark}",
    ] {
        ok(p);
    }
}

/// A `\p{...}` name that resolves neither from a build-time table nor from the
/// runtime's own name lookup is rejected, rather than compiling into a class that
/// is silently unsatisfiable. This includes an unowned `key=value`, a misspelled
/// property, an unknown block, and a category code that does not exist.
#[test]
fn unresolvable_unicode_properties_are_rejected() {
    // The fragment is the property name rather than the reason, because the
    // reason depends on the build: with a category's tables compiled out the
    // diagnostic names the feature that would resolve the name, and with them in
    // it says the name resolves to nothing. Either way it must quote the name
    // back, which is what tells the author which of several properties is wrong.
    for p in [
        r"\p{Bogus=Latin}",
        r"\p{Alphabetc}",
        r"\p{IsNotAScript}",
        r"\p{Qq}",
        r"\p{Uppercase_Letters}",
        r"\P{Alphabetc}",
    ] {
        let name = p.trim_start_matches(['\\', 'p', 'P']);
        err(p, Parse, name);
    }
}

/// A capture name declared twice is rejected in every dialect but `DotNet`,
/// where both declarations share one number. PCRE without `(?J)`, Python and
/// JavaScript all reject it, and the remaining dialects follow the majority
/// rather than inventing a fourth behaviour.
#[test]
fn duplicate_capture_names_are_rejected_outside_dotnet() {
    for dialect in Dialect::all() {
        let result = RegexBuilder::new("T", "(?<a>x)(?<a>y)")
            .dialect(*dialect)
            .build();
        if *dialect == Dialect::DotNet {
            assert!(
                result.is_ok(),
                "DotNet shares the number between duplicate names: {:?}",
                result.err()
            );
        } else {
            assert!(
                result.is_err(),
                "expected a duplicate capture name to be rejected under {dialect:?}"
            );
        }
        // The control: distinct names compile in the same dialect.
        ok_in(*dialect, "(?<a>x)(?<b>y)");
    }
}

/// An alphabetic escape naming nothing this crate implements is rejected rather
/// than read as the bare letter, which is how `\N` becomes `N` and
/// `\Q a.b \E` used to become the sequence `Q a . b E` with the `.` still a
/// metacharacter — the exact opposite of what `\Q` means.
#[test]
fn unrecognized_alphabetic_escapes_are_rejected() {
    for (p, fragment) in [
        (r"\N", r"unrecognized escape `\N`"),
        (r"\X", r"unrecognized escape `\X`"),
        (r"\C", r"unrecognized escape `\C`"),
        (r"\y", r"unrecognized escape `\y`"),
        // `\R` is a *sequence*, so it exists outside a class and cannot be a
        // member of one; PCRE2 rejects `[\R]` for the same reason.
        (r"[\R]", r"unrecognized escape `\R`"),
        (r"[\K]", r"unrecognized escape `\K`"),
        // `\Q...\E` is implemented, but only outside a character class, and the
        // diagnostic has to say *that* rather than reporting an unknown escape:
        // the construct exists, and the author needs to be told where.
        (r"[\Q]", "not inside one"),
        (r"[\Qa.b\E]", "not inside one"),
        // Inside a class an unknown escape is still an unknown escape.
        (r"[\N]", r"unrecognized escape `\N`"),
    ] {
        err(p, Parse, fragment);
    }
    // The harness compiles under `Pcre`, which has `\Q...\E`. A stray `\E`
    // closes nothing and is ignored, as in PCRE2.
    for p in [r"\Q literal+ \E", r"\E", r"a\Eb", r"\Qunterminated"] {
        ok(p);
    }
    // The four PCRE escapes this crate does implement, as the control on the
    // other side: they must not be swept up by the rejection above.
    for p in [r"\h", r"\H", r"\R", r"\K", r"[\h\H]"] {
        ok(p);
    }
    // Non-alphabetic escapes stay literal, which is the control: the rejection
    // must not swallow `\.` or `\-`.
    for p in [r"\.", r"\-", r"\+", r"\ "] {
        ok(p);
    }
}

#[cfg(feature = "unicode-script")]
#[test]
fn unicode_scripts() {
    for p in [
        r"\p{Greek}",
        r"\p{Latin}",
        r"\p{Script=Latin}",
        r"\p{scx=Latin}",
    ] {
        ok(p);
    }
}

#[cfg(feature = "unicode-bool")]
#[test]
fn unicode_boolean_properties() {
    for p in [
        r"\p{Emoji}",
        r"\p{Dash}",
        r"\p{Math}",
        r"\p{Default_Ignorable_Code_Point}",
        r"\P{Dash}",
    ] {
        ok(p);
    }
}

#[cfg(feature = "unicode-age")]
#[test]
fn unicode_age() {
    for p in [r"\p{age=3.0}", r"\P{age=5.2}"] {
        ok(p);
    }
}

#[test]
fn quantifiers() {
    for p in [
        r"a*",
        r"a+",
        r"a?",
        r"a{3}",
        r"a{2,}",
        r"a{2,4}",
        r"a{0,3}",
        r"a*?",
        r"a+?",
        r"a??",
        r"a{2,4}?",
        r"a*+",
        r"a++",
        r"a?+",
        r"a{2,4}+",
        r"(?:ab)*",
        r"(ab)+",
        r"[a-z]{1,3}",
        r"\d+\.\d*",
        r"a{0}",
        r"a{1}",
        r"(?U)a+",
        r"(?U)a+?",
        r"(?:ab)*?",
        r"(?:ab){0,2}?",
        r"(?:ab){0,2}+",
        r"[^a]*",
        r"[^a]+",
        r"[^a]*+",
        r"[^a]{0,3}",
        r"(?s).+",
        r"(?s).*+",
    ] {
        ok(p);
    }
}

#[test]
fn groups_and_inline_flags() {
    for p in [
        r"(a)(b)(c)",
        r"(?:abc)",
        r"(?<name>a)",
        r"(?'name'a)",
        r"(?P<name>a)",
        r"(?>a+)",
        r"(?i)abc",
        r"(?i:abc)",
        r"(?-i:abc)",
        r"(?im)abc",
        r"(?n:abc)",
        r"(?R)^x$",
        r"(?mR)^x$",
        r"(?u:\w+)",
        r"(?i-s:abc)",
        r"(?#a comment)abc",
        r"(?x) a b c # comment",
        r"((a)(b(c)))",
    ] {
        ok(p);
    }
}

#[test]
fn alternation_and_anchors() {
    for p in [
        r"a|b|c",
        r"cat|car|cup",
        r"cat|dog|bird",
        r"abc|ab|a",
        r"|b",
        r"a|",
        r"(a|b|)",
        r"^abc$",
        r"\Aabc\z",
        r"\Gabc",
        r"abc\Z",
        r"\bword\b",
        r"\Bmid\B",
        r"(?m)^line$",
    ] {
        ok(p);
    }
}

#[test]
fn backreferences_lookaround_conditionals() {
    for p in [
        r"(a)\1",
        r"(?<c>\w)\k<c>",
        r"(?<c>\w)\k'c'",
        r"(?P<c>\w)(?P=c)",
        r"(?i)(a)\1",
        r"(?i:(a)\1)",
        r"foo(?=bar)",
        r"foo(?!bar)",
        r"(?<=\$)\d+",
        r"(?<!\d)\d{3}",
        r"(a)?(?(1)b|c)",
        r"(?<g>a)?(?(<g>)b|c)",
        r"(?(?=\d)\d+|[a-z]+)",
    ] {
        ok(p);
    }
    // Unbounded-width lookbehind is .NET/JavaScript syntax, not PCRE.
    ok_in(Dialect::DotNet, r"(?<=ab+)c");
    builder(r"(?i)(a)\1")
        .dialect(Dialect::DotNet)
        .right_to_left(true)
        .build()
        .unwrap();
    builder(r"(a)\1")
        .dialect(Dialect::DotNet)
        .right_to_left(true)
        .build()
        .unwrap();
}

#[test]
fn unterminated_class_after_a_set_operation() {
    // The operand loop stops at end-of-input, so the closing bracket is missing
    // for the *outer* bracket even though the last operand was well formed. The
    // message comes from `parse_class_atom`, which is where end-of-input inside
    // a class is caught; `parse_class_bracket`'s own bracket check carries the
    // same text but is never reached.
    let err = RegexBuilder::new("T", "[a-b&&[c-d]")
        .dialect(Dialect::Java)
        .build()
        .expect_err("the outer class is never closed");
    assert!(
        err.to_string().contains("unterminated character class"),
        "{err}"
    );
}
