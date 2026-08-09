//! The error and error-formatting paths.

use crate::builder::compile_error::CompileErrorKind::Parse;
use crate::{CompileError, CompileErrorKind};

use super::support::*;

/// One rejection per parse-error site, pinned by the message the author sees.
///
/// The fragment is the part of the diagnostic that names the construct at fault.
/// Asserting only `is_err()` here made the suite greener for deleting a
/// validation, and could not tell a rejection for the right reason from one for
/// the wrong reason -- `[]`, listed for years as "empty class", is in fact
/// rejected as an *unterminated* one, because `[]` opens a class whose first
/// member is a literal `]`.
#[test]
fn error_paths() {
    for (pattern, fragment) in [
        (r"(", "expected ')'"),
        (r")", "unexpected ')'"),
        (r"[a", "unterminated character class"),
        (r"[]", "unterminated character class"),
        (r"*", "quantifier with nothing to repeat"),
        (r"a**", "quantifier with nothing to repeat"),
        (r"a{2,1}", "quantifier {n,m} has n > m"),
        (r"[z-a]", "character class range out of order"),
        (r"(?<>a)", "empty group name"),
        (r"\k<missing>", "reference to undefined group name"),
        (r"(?z)", "invalid inline options group"),
        (r"\xZZ", "malformed hex escape"),
        (r"a\", "trailing backslash"),
    ] {
        err(pattern, Parse, fragment);
    }
}

/// The three things a `CompileError` carries, on a pattern whose diagnostic is
/// fully determined: the kind, the message, and the position.
///
/// The position is the part most easily lost -- it is an `Option`, and a
/// refactor that drops it leaves a message that still reads correctly while the
/// caller's caret lands at the start of the pattern.
#[test]
fn compile_error_display() {
    let e: CompileError = builder(r"(").build().unwrap_err();
    assert_eq!(e.kind(), CompileErrorKind::Parse);
    assert_eq!(e.message(), "expected ')'");
    assert_eq!(e.pos(), Some(1));
    assert_eq!(e.to_string(), "parse error at 1: expected ')'");
    // Debug is derived; this pins that it is present and mentions the message.
    assert!(format!("{e:?}").contains("expected ')'"));
}
