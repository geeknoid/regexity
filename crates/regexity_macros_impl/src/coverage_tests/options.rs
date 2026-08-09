//! Builder options: what each one resolves to, and what it rejects.

use crate::dialect::Dialect;
use crate::regex_options::RegexOptions;
use crate::{CompileErrorKind, RegexBuilder, RegexSetBuilder};

use super::support::*;

#[test]
fn builder_options_single() {
    let opts: &[fn(RegexBuilder) -> RegexBuilder] = &[
        |b| b.case_insensitive(true),
        |b| b.multi_line(true),
        |b| b.dot_matches_new_line(true),
        |b| b.ignore_whitespace(true),
        |b| b.dialect(Dialect::DotNet).right_to_left(true),
        |b| {
            #[expect(
                deprecated,
                reason = "the flag is deprecated but still supported, so it must keep working and stay tested"
            )]
            b.ecma_script(true)
        },
        |b| b.swap_greed(true),
        |b| b.crlf(true),
        |b| b.unicode(false),
        |b| b.octal(true),
        |b| b.line_terminator(0),
        |b| b.case_insensitive(false).multi_line(false), // exercise the `false` branch
        |b| b.visibility(quote::quote! { pub(crate) }),
        |b| b.runtime_path(quote::quote! { crate::rt }),
    ];
    for configure in opts {
        let b = configure(builder(r"\w+\d*[a-z]"));
        b.build().unwrap();
    }
    // Octal escapes need the option.
    builder(r"\101\102").octal(true).build().unwrap();
    builder(r"\8").octal(true).build().unwrap();
    builder(r"\D\W\S\b\B").unicode(false).build().unwrap();
    builder(r"^.$").multi_line(true).crlf(true).build().unwrap();
    builder(r".").crlf(true).build().unwrap();
    // Right-to-left with captures.
    builder(r"(\d)(\d)")
        .dialect(Dialect::DotNet)
        .right_to_left(true)
        .build()
        .unwrap();
    builder(r"(?:ab){0,2}?z")
        .dialect(Dialect::DotNet)
        .right_to_left(true)
        .build()
        .unwrap();
    builder(r"[a-z]{1,3}z")
        .dialect(Dialect::DotNet)
        .right_to_left(true)
        .build()
        .unwrap();
    // Same atomic bounded loop as above, spelled the .NET way, since the
    // possessive `+` shorthand is PCRE/Java-only and RTL is .NET-only.
    builder(r"(?>[a-z]{1,3})z")
        .dialect(Dialect::DotNet)
        .right_to_left(true)
        .build()
        .unwrap();
    // The Unicode toggle is observable: `\p{...}` is only accepted in Unicode
    // mode.
    assert!(builder(r"\p{L}").unicode(true).build().is_ok());
    assert!(builder(r"\p{L}").unicode(false).build().is_err());
    // `\p{L}` is still rejected when `unicode(false)` is combined with another
    // flag.
    assert!(
        builder(r"\p{L}")
            .case_insensitive(true)
            .unicode(false)
            .build()
            .is_err()
    );
}

#[test]
#[expect(
    deprecated,
    reason = "the flag is deprecated but still supported, so it must keep working and stay tested"
)]
fn set_builder_options() {
    RegexSetBuilder::new("S", [r"foo", r"\d+", r"^bar$"])
        .build()
        .unwrap();
    RegexSetBuilder::new("S", [r"(?i:cat|dog|pig|cow|hen)", r"[A-Z]+z", r"foo\d+"])
        .build()
        .unwrap();
    RegexSetBuilder::new("S", [r"(?i:alpha)", r"(?i:bravo)", r"(?i:charlie)"])
        .build()
        .unwrap();
    // A broken pattern in a set must say *which* pattern: the offset in the
    // diagnostic is an offset into that member, and without the member named it
    // reads as an offset into whichever pattern the author is looking at.
    let err = RegexSetBuilder::new("S", ["ok", "fine", "a{2,1}"])
        .build()
        .expect_err("a set with a malformed member cannot compile");
    assert_eq!(err.kind(), CompileErrorKind::Parse);
    assert!(
        err.message().contains("set pattern 2") && err.message().contains("a{2,1}"),
        "the diagnostic must name the failing member: {err}"
    );
    assert!(
        err.message().contains("n > m"),
        "and must keep the reason it failed: {err}"
    );
    assert!(RegexSetBuilder::new("S", ["("]).build().is_err());
    RegexSetBuilder::new("S", Vec::<String>::new())
        .build()
        .unwrap(); // empty set
    let b = RegexSetBuilder::new("S", [r"foo", r"bar"])
        .case_insensitive(true)
        .multi_line(true)
        .dot_matches_new_line(true)
        .ignore_whitespace(false)
        .right_to_left(false)
        .ecma_script(false)
        .swap_greed(false)
        .crlf(true)
        .unicode(false)
        .octal(false)
        .line_terminator(b'\n')
        .visibility(quote::quote! { pub(crate) })
        .runtime_path(quote::quote! { ::regexity });
    b.build().unwrap();
    // Unicode toggle is observable on the set builder too.
    assert!(
        RegexSetBuilder::new("S", [r"\p{L}"])
            .unicode(true)
            .build()
            .is_ok()
    );
    assert!(
        RegexSetBuilder::new("S", [r"\p{L}"])
            .unicode(false)
            .build()
            .is_err()
    );
    assert!(
        RegexSetBuilder::new("S", [r"\p{L}"])
            .case_insensitive(true)
            .unicode(false)
            .build()
            .is_err()
    );
}

#[test]
fn regex_options_ops_and_debug() {
    let a = RegexOptions::IGNORE_CASE | RegexOptions::MULTILINE;
    assert!(a.contains(RegexOptions::IGNORE_CASE));
    assert!((a & RegexOptions::MULTILINE).contains(RegexOptions::MULTILINE));
    assert!(!(a & RegexOptions::OCTAL).contains(RegexOptions::OCTAL));

    let mut b = RegexOptions::NONE;
    b |= RegexOptions::CRLF;
    assert!(b.contains(RegexOptions::CRLF));
    let cleared = b.without(RegexOptions::CRLF);
    assert!(!cleared.contains(RegexOptions::CRLF));

    // Debug: NONE and a multi-flag combination.
    assert_eq!(format!("{:?}", RegexOptions::NONE), "NONE");
    let all = RegexOptions::IGNORE_CASE
        | RegexOptions::MULTILINE
        | RegexOptions::SINGLELINE
        | RegexOptions::IGNORE_PATTERN_WHITESPACE
        | RegexOptions::RIGHT_TO_LEFT
        | RegexOptions::ECMA_SCRIPT
        | RegexOptions::CULTURE_INVARIANT
        | RegexOptions::SWAP_GREED
        | RegexOptions::CRLF
        | RegexOptions::NON_UNICODE
        | RegexOptions::OCTAL;
    let s = format!("{all:?}");
    assert!(s.contains("IGNORE_CASE") && s.contains("OCTAL"));
}

#[test]
fn line_terminator_rejects_non_ascii() {
    let err = builder("a").line_terminator(0x80).build().unwrap_err();
    assert_eq!(err.kind(), CompileErrorKind::Options);
    assert!(err.message().contains("ASCII"), "{err}");
}

#[test]
fn set_line_terminator_rejects_non_ascii() {
    let err = RegexSetBuilder::new("S", ["a"])
        .line_terminator(0xff)
        .build()
        .unwrap_err();
    assert_eq!(err.kind(), CompileErrorKind::Options);
    assert!(err.message().contains("ASCII"), "{err}");
}

#[test]
fn set_builder_resolves_dialect_implied_options() {
    // The dialect selects the construct surface for every pattern in the set.
    RegexSetBuilder::new("S", [r"(?<=a)b", r"(?>c)"])
        .dialect(Dialect::Pcre)
        .build()
        .expect("PCRE has lookbehind and atomic groups");
    assert!(
        RegexSetBuilder::new("S", [r"(?>c)"])
            .dialect(Dialect::JavaScript)
            .build()
            .is_err(),
        "JavaScript has no atomic groups"
    );

    // An ASCII-word dialect implies ECMA_SCRIPT unless `unicode` was set
    // explicitly, in which case the explicit choice wins whichever order it came
    // in.
    RegexSetBuilder::new("S", [r"\w+"])
        .dialect(Dialect::JavaScript)
        .build()
        .unwrap();
    RegexSetBuilder::new("S", [r"\w+"])
        .unicode(true)
        .dialect(Dialect::JavaScript)
        .build()
        .unwrap();
    // Byte mode forces Unicode off rather than merely implying it.
    RegexSetBuilder::new("S", [r"\w+"])
        .bytes(true)
        .build()
        .unwrap();
}

#[test]
fn set_builder_rejects_options_the_dialect_does_not_offer() {
    // A byte haystack has no code points, so asking for Unicode as well conflicts.
    let err = RegexSetBuilder::new("S", ["a"])
        .bytes(true)
        .unicode(true)
        .build()
        .expect_err("bytes and unicode(true) conflict");
    assert!(err.to_string().contains("conflict"), "{err}");

    // Right-to-left matching is a .NET extension.
    let err = RegexSetBuilder::new("S", ["a"])
        .right_to_left(true)
        .dialect(Dialect::Pcre)
        .build()
        .expect_err("PCRE has no right-to-left matching");
    assert!(err.to_string().contains("right-to-left"), "{err}");
    RegexSetBuilder::new("S", ["a"])
        .right_to_left(true)
        .dialect(Dialect::DotNet)
        .build()
        .unwrap();
}
