#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::unwrap_used,
    clippy::panic,
    reason = "test/bench/example code"
)]
//! An escape the parser did not recognise used to become the bare letter.
//!
//! `parse_escaped_char` ended with `other => other`, so `\h` was `h`, `\K` was
//! `K`, and `\Qa.b\E` was the sequence `Q a . b E` with the `.` still a
//! metacharacter — the exact opposite of what `\Q` means. A pattern copied from
//! a PCRE codebase compiled without complaint and matched different text.
//!
//! PCRE, Perl, Python and the `regex` crate all reject an unrecognised
//! alphabetic escape for precisely this reason (verified live: `python3` raises
//! "bad escape \h", the `regex` crate errors on `\h`, `\V`, `\e`, `\R` and
//! `\K`). A JavaScript `RegExp` without `u` does read it as the letter, but so
//! does it read `\A`, which this crate already rejects rather than accept the
//! silent divergence.
//!
//! `\v` is the separate half: it *is* defined everywhere, and it means two
//! different things. PCRE/Perl and Java (since 8) read it as the
//! vertical-whitespace class; .NET, JavaScript, Python and the `regex` crate
//! read it as U+000B. The PCRE set was confirmed live with `grep -P`, one code
//! point at a time.

use regexity::{Regex, regex};

// The escapes that used to become bare letters are now compile errors, so they
// can only be exercised through `trybuild`-style negative tests; what is
// testable here is that the escapes with a real meaning still work, and that
// `\v` resolves per dialect.

regex!(PcreV, r"\v", dialect = Pcre);
regex!(PcreNotV, r"\V", dialect = Pcre);
regex!(JavaV, r"\v", dialect = Java);
regex!(DotNetV, r"\v", dialect = DotNet);
regex!(JsV, r"\v", dialect = JavaScript);
regex!(PythonV, r"\v", dialect = Python);
regex!(RustV, r"\v");
regex!(PcreClassV, r"[\vx]", dialect = Pcre);

// The controls: escapes that were always recognised must keep their meaning,
// and a non-alphabetic escape must still be the literal character.
regex!(Controls, r"\t\n\r\f\a\e", dialect = Pcre);
regex!(Punctuation, r"\.\-\+\*", dialect = Pcre);

/// In PCRE and Java, `\v` is `[\n\x0B\f\r\x85\u{2028}\u{2029}]`.
#[test]
fn vertical_whitespace_is_a_class_in_pcre_and_java() {
    for c in [
        '\n', '\u{0B}', '\u{0C}', '\r', '\u{85}', '\u{2028}', '\u{2029}',
    ] {
        let s = c.to_string();
        assert!(
            PcreV.is_match(&s),
            "Pcre \\v should match U+{:04X}",
            c as u32
        );
        assert!(
            JavaV.is_match(&s),
            "Java \\v should match U+{:04X}",
            c as u32
        );
    }
    // Horizontal whitespace is not in the set.
    for c in [' ', '\t'] {
        let s = c.to_string();
        assert!(!PcreV.is_match(&s), "Pcre \\v should not match {c:?}");
        assert!(!JavaV.is_match(&s), "Java \\v should not match {c:?}");
    }
}

/// `\V` is its negation, and exists only where the class does.
#[test]
fn capital_v_is_the_negated_class() {
    assert!(PcreNotV.is_match("a"));
    assert!(PcreNotV.is_match(" "));
    assert!(!PcreNotV.is_match("\n"));
    assert!(!PcreNotV.is_match("\u{2028}"));
}

/// The class reading reaches inside a bracketed class too.
#[test]
fn the_class_reading_applies_inside_a_character_class() {
    assert!(PcreClassV.is_match("x"));
    assert!(PcreClassV.is_match("\r"));
    assert!(!PcreClassV.is_match("y"));
}

/// Everywhere else `\v` is the single character U+000B, which is the reading
/// that used to be applied to every dialect.
#[test]
fn vertical_whitespace_is_a_single_character_elsewhere() {
    fn check(r: &impl Regex<str>, name: &str) {
        assert!(r.is_match("\u{0B}"), "{name}: \\v should match U+000B");
        assert!(!r.is_match("\n"), "{name}: \\v should not match a newline");
        assert!(
            !r.is_match("\r"),
            "{name}: \\v should not match a carriage return"
        );
    }
    check(&DotNetV, "DotNet");
    check(&JsV, "JavaScript");
    check(&PythonV, "Python");
    check(&RustV, "Rust");
}

/// The control: the recognised escapes are untouched by the rejection.
#[test]
fn recognized_escapes_keep_their_meaning() {
    assert!(Controls.is_match("\t\n\r\u{0C}\u{07}\u{1B}"));
    assert!(Punctuation.is_match(".-+*"));
    assert!(!Punctuation.is_match("xyzw"));
}
