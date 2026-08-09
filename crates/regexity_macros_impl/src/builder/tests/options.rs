//! Builder options: what each one resolves to, and what it rejects.

use crate::builder::regex_options::RegexOptions;
use crate::dialect::Dialect;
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

/// A regular pattern whose continuation-passing search has no proven work
/// bound must never be *emitted* as one, in any invocation mode.
///
/// Left to right, `crate::emit::regex`'s `bounded_floor` re-lowers it onto the
/// Pike-VM floor's `O(bytes × states)` walk. A right-to-left matcher has no
/// such floor to lower into -- the tier builds a forward program only -- so
/// the pair is refused at build time instead, by
/// `RegexBuilder::refuse_unbounded_without_a_floor`. Between the two, this
/// shape is bounded or it does not compile; what it must not be is a search a
/// haystack can drive arbitrarily.
///
/// The pattern is the one `emit::plan::cps_bound`'s own tests pin as
/// `CpsWorkBound::Unbounded`: a fixed-width loop body whose two branches both
/// match `aa`, so every iteration doubles the paths a backtracker must try.
#[test]
fn an_unbounded_regular_pattern_is_bounded_or_refused_in_every_mode() {
    const UNBOUNDED: &str = r"\A(?:(a.)|(.a))+b\z";

    let facts = RegexBuilder::new("UnboundedForward", UNBOUNDED)
        .dialect(Dialect::DotNet)
        .codegen_facts()
        .expect("a left-to-right build has the bounded floor available");
    let chosen = facts
        .backends
        .iter()
        .find(|attempt| attempt.backend == facts.backends.chosen)
        .expect("the chosen backend records its own attempt");
    assert!(
        !matches!(
            chosen.complexity,
            crate::emit::ComplexityBound::Backtracking
        ),
        "a regular AST must not be emitted with an unproven work bound: {chosen:?}"
    );

    let e = RegexBuilder::new("UnboundedRtl", UNBOUNDED)
        .dialect(Dialect::DotNet)
        .right_to_left(true)
        .build()
        .expect_err("a right-to-left build has no bounded lowering for this pattern");
    assert_eq!(e.kind(), CompileErrorKind::Options);
    assert!(
        e.message().contains("right-to-left"),
        "the diagnostic must name the mode that has no floor: {e}"
    );

    // The refusal is about the *pair*, not about the mode: the same
    // right-to-left build of a pattern whose search does have a proven bound
    // still compiles, and so does the same pattern left to right.
    RegexBuilder::new("BoundedRtl", r"(?:ab|cd)+e\z")
        .dialect(Dialect::DotNet)
        .right_to_left(true)
        .build()
        .expect("a bounded loop keeps its right-to-left matcher");
}

/// Neither backend forcing nor disabling heuristics may reopen an unbounded
/// regular path when the selected direction has no bounded fallback.
#[test]
fn forcing_does_not_suspend_the_unbounded_mode_refusal() {
    for configure in [
        |b: RegexBuilder| b.force_backend(crate::emit::PlanBackend::Cps),
        |b: RegexBuilder| b.heuristics(false),
    ] {
        configure(
            RegexBuilder::new("UnboundedRtlForced", r"\A(?:(a.)|(.a))+b\z")
                .dialect(Dialect::DotNet)
                .right_to_left(true),
        )
        .build()
        .expect_err("an option cannot bypass the bounded-execution contract");
    }
}
