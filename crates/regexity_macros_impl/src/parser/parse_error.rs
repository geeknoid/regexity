//! The parser's error type and the advice it appends for dialect-gated
//! constructs.

use core::fmt;
use std::error::Error;

/// An error produced while parsing a pattern.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ParseError {
    /// Human-readable message.
    pub(crate) message: String,
    /// Character offset into the pattern where the error was detected.
    pub(crate) pos: usize,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "regex parse error at {}: {}", self.pos, self.message)
    }
}

impl Error for ParseError {}

pub(super) type PResult<T> = Result<T, ParseError>;

/// The parenthetical advice appended to a "construct not in this dialect" error,
/// naming the dialects that do support it.
pub(super) fn dialect_hint(supported: &[&str]) -> String {
    let Some(first) = supported.first() else {
        return "no dialect supports it".to_string();
    };
    let plural = if supported.len() == 1 {
        "dialect"
    } else {
        "dialects"
    };
    format!(
        "available in the {} {plural}; select one with `dialect = {first}` in the macro, \
         or `.dialect(Dialect::{first})` on the builder",
        supported.join(", "),
    )
}
