//! The set operators are dialect-specific: in PCRE, Python and JavaScript the
//! operator characters are ordinary class members, and reading them as operators
//! would silently change what the class matches.

use regexity::{Regex, regex};

regex!(PcreAmp, r"[a&&b]", dialect = Pcre);
regex!(PcreDash, r"[a-c-x]", dialect = Pcre);
regex!(RustAmp, r"[a&&b]");
regex!(DotNetSub, r"[a-z-[b]]", dialect = DotNet);
regex!(RustSubShape, r"[a-z-[b]]");

#[test]
fn pcre_treats_the_operators_as_literals() {
    // PCRE: `[a&&b]` is the set {a, &, b}.
    for c in ["a", "&", "b"] {
        assert!(PcreAmp.is_match(c), "{c}");
    }
    // Rust: `[a&&b]` is `{a} ∩ {b}` = empty.
    for c in ["a", "&", "b"] {
        assert!(!RustAmp.is_match(c), "{c}");
    }
    // A trailing lone `-` stays a literal in every dialect.
    for c in ["a", "b", "c", "-", "x"] {
        assert!(PcreDash.is_match(c), "{c}");
    }
}

#[test]
fn dotnet_subtraction_is_dotnet_only() {
    // .NET: `[a-z-[b]]` is `a-z` minus `b`.
    assert!(DotNetSub.is_match("a") && !DotNetSub.is_match("b"));
    // Rust: the same text is `a-z` plus a literal `-`; `b` still matches and
    // the trailing `]` is a separate literal, so a bare "b" matches.
    assert!(RustSubShape.is_match("b") && RustSubShape.is_match("-"));
}
