//! Character-class set operations: `&&`, `--`, `~~` and nested classes.
//!
//! The failure mode these guard against is parsing the operators as ordinary
//! class members, which turns `[\w--\d]` into a *union* of `\w`, `-` and `\d`
//! that silently matches the wrong characters. Every case here is checked against the `regex` crate, which defines
//! `Dialect::Rust`. Operands are ASCII-stable (POSIX classes rather than `\w`)
//! so that a difference in the two crates' Unicode table *versions* cannot be
//! mistaken for a set-operation bug.

use regexity::{Regex, regex};

/// Declare a matcher per pattern and check each against `regex` over every
/// scalar value. A spot-check would not catch an operand-boundary error.
macro_rules! agree {
    ($($name:ident => $pat:literal),* $(,)?) => {
        $( regex!($name, $pat); )*
        #[test]
        fn matches_the_regex_crate_for_every_code_point() {
            $( check(&|c| $name.is_match(c), $pat); )*
        }
    };
}

fn check(ours: &dyn Fn(&str) -> bool, pattern: &str) {
    let oracle = regex::Regex::new(&format!("^(?s:{pattern})$"))
        .expect("test fixture must compile or produce the expected match");
    let mut buf = [0u8; 4];
    for cp in (0..=0x10_FFFFu32).filter(|c| !(0xD800..=0xDFFF).contains(c)) {
        let s = char::from_u32(cp)
            .expect("test fixture must compile or produce the expected match")
            .encode_utf8(&mut buf);
        assert_eq!(ours(s), oracle.is_match(s), "{pattern} on U+{cp:04X}");
    }
}

agree! {
    Inter        => r"[a-e&&c-g]",
    InterNested  => r"[[:word:]&&[^[:digit:]]]",
    Diff         => r"[[:word:]--[:digit:]]",
    DiffTight    => r"[a--b]",
    DiffRange    => r"[a-c--b]",
    Sym          => r"[a-g~~c-j]",
    Nested       => r"[a[bc]d]",
    NestedNeg    => r"[a[^b-z]]",
    NestedUnion  => r"[[a-c][e-g]]",
    // Equal precedence, left-associative: `((a-e && c-g) -- d)`.
    Chain        => r"[a-e&&c-g--d]",
    ChainOther   => r"[a-e--c-g&&d]",
    // An empty operand is the empty set, not a syntax error.
    EmptyLeft    => r"[&&a]",
    EmptyRight   => r"[a~~]",
    // Negation is outermost: `!(a-c && b)`.
    NegatedInter => r"[^a-c&&b]",
    // A lone `-` is still a literal, and `-[` is *not* .NET subtraction here.
    LoneDash     => r"[a-c-b]",
    DotNetShape  => r"[a-z-[b]]",
    // Set operations compose with the rest of the class syntax.
    WithPosix    => r"[[:alpha:]--[a-f]]",
    WithProp     => r"[\p{Greek}&&\p{Lu}]",
}
