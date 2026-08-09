use alloc::string::String;
use alloc::vec::Vec;
use regexity::{Regex, regex};

regex!(Num, r"\d{3}-\d{4}");
regex!(Words, r"\w+");
regex!(
    Names,
    r"Sherlock|Holmes|Watson|Irene|Adler",
    case_insensitive
);
regex!(Kv, r"(\w+)=(\w+)");
regex!(Balanced, r"^(\((?:[^()]++|(?1))*+\))$", dialect = Pcre);
regex!(SubCall, r"(a(.)c)(?1)", dialect = Pcre);
regex!(NullableCall, r"^(a?)(?1){3}$", dialect = Pcre);
regex!(NumPush2, r"\d{3}-\d{4}", push);
regex!(NativeStart, r"\d+[A-Za-z]", force_backend = Nfa);
regex!(UnicodeVersion, r"\b\d+(\.\d+)+(-\w+)?\b", dialect = Rust);
regex!(
    Integer,
    r"[-+]?(?:0[bB][0-1_]+|0[oO][0-7_]+|0[xX][0-9a-fA-F_]+|[0-9][0-9_]*)",
    dialect = Rust
);
regex!(
    NumericAlternation,
    "\\b\\d+(?:-\\d+)?(\\\\\\.\\d+)+(-\\w+)?\\b|\\b\\d+-\\d{6,8}(\\\\\\.\\d+)?\\b|\\b(19|20)\\d{2}\\d{2}\\d{2}(\\\\\\.\\d+)?\\b|\\b\\d{6,8}(\\\\\\.\\d+)?\\b",
    dialect = Rust
);
regex!(
    ErrorDetector,
    r#"(?i)(\b(ERROR|ERR|FATAL|PANIC|EXCEPTION|TRACEBACK|FAIL|FAILED|FAILURE|WARN|WARNING)\b|[A-Za-z]+Error\b|[A-Za-z]+Exception\b|^\s+at\s|^\s+File "|\.go:\d+|:\d+:\d+:|^\s*--->|caused by|\bexit status [1-9])"#,
    dialect = Rust
);
regex!(
    SemanticVersion,
    r"(?i:v?)\d+\.\d+\.\d+(?:-[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?(?:\+[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?",
    dialect = Rust
);
/// Exercise every generated entry point so nothing is dead-code-eliminated before
/// type-checking.
#[must_use]
pub fn exercise(input: &str) -> (bool, usize, Vec<&str>, String) {
    let is = Num.is_match(input);
    let n = Words.count(input);
    let parts = Words.split(input).collect();
    let replaced = Kv.replace_all(input, "${1}:${2}").into_owned();
    let _ = Names.find(input);
    let _ = Kv.captures(input);
    let _ = Balanced.is_match(input);
    let _ = NativeStart.count(input);
    let _ = UnicodeVersion.count(input);
    let _ = Integer.count(input);
    let _ = NumericAlternation.count(input);
    let _ = ErrorDetector.count(input);
    let _ = SemanticVersion.count(input);
    (is, n, parts, replaced)
}

/// Match a recursively balanced parenthesized string.
#[must_use]
pub fn balanced(input: &str) -> bool {
    Balanced.is_match(input)
}

/// Return the nested capture after a subroutine call has restored it.
#[must_use]
pub fn subroutine_capture(input: &str) -> Option<&str> {
    SubCall
        .captures(input)?
        .get(2)
        .map(|capture| capture.as_str())
}

/// Match a nullable subroutine without zero-progress re-entry.
#[must_use]
pub fn nullable_subroutine(input: &str) -> bool {
    NullableCall.is_match(input)
}

/// Drives the push matcher without touching `alloc`.
pub fn push_count(blocks: &[&str]) -> usize {
    use regexity::{Push as _, Pushable as _};

    let mut p = NumPush2::pusher();
    let mut n = 0;
    for b in blocks {
        p.push(b, |_| n += 1);
    }
    p.finish(|_| n += 1);
    n
}
