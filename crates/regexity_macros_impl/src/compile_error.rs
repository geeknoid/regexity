use crate::parser::ParseError;
use core::fmt;
use std::error::Error;

/// What stage of compilation rejected the pattern.
///
/// Matching on this lets a caller tell a malformed pattern apart from a
/// well-formed one the code generator cannot express, without parsing the
/// rendered message.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum CompileErrorKind {
    /// The builder was configured with options that contradict each other, so
    /// the pattern was never parsed.
    Options,

    /// The pattern is not valid syntax for the selected dialect.
    Parse,

    /// The pattern is valid, but no semantics-preserving implementation is
    /// available.
    Unsupported,
}

impl fmt::Display for CompileErrorKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Options => "invalid options",
            Self::Parse => "parse error",
            Self::Unsupported => "unsupported pattern",
        })
    }
}

/// Error produced when a pattern cannot be compiled to Rust source.
///
/// This is a build-time error: it surfaces from [`RegexBuilder::build`] in a
/// `build.rs`, or as a compiler diagnostic from the `regex!` macro. It is not
/// returned by a generated matcher; accepted non-regular matchers retry an
/// exhausted bounded attempt from clean state until they have a complete answer.
///
/// [`RegexBuilder::build`]: crate::RegexBuilder::build
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompileError {
    message: String,
    kind: CompileErrorKind,
    pos: Option<usize>,
}

impl CompileError {
    pub(crate) fn options(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            kind: CompileErrorKind::Options,
            pos: None,
        }
    }

    /// Which stage rejected the pattern.
    #[must_use]
    pub fn kind(&self) -> CompileErrorKind {
        self.kind
    }

    /// The character offset into the pattern at which the problem was detected,
    /// when one is known. Only [`CompileErrorKind::Parse`] errors carry an
    /// offset; the others concern the pattern as a whole.
    #[must_use]
    pub fn pos(&self) -> Option<usize> {
        self.pos
    }

    /// The problem on its own, without the kind prefix that `Display` prepends.
    #[must_use]
    pub fn message(&self) -> &str {
        &self.message
    }

    /// Re-attribute this error to one pattern of a set.
    ///
    /// A set builder compiles many patterns and reports one error, whose `pos`
    /// is an offset into whichever of them failed. On its own that offset is
    /// worse than none: it reads as an offset into the pattern the author is
    /// looking at. Naming the member is what makes the rest of the diagnostic
    /// usable, so the kind and the offset are kept and only the message grows.
    pub(crate) fn in_set_pattern(mut self, index: usize, pattern: &str) -> Self {
        self.message = format!("in set pattern {index} (`{pattern}`): {}", self.message);
        self
    }
}

impl fmt::Display for CompileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.pos {
            Some(pos) => write!(f, "{} at {}: {}", self.kind, pos, self.message),
            None => write!(f, "{}: {}", self.kind, self.message),
        }
    }
}

impl Error for CompileError {}

impl From<ParseError> for CompileError {
    fn from(e: ParseError) -> Self {
        Self {
            message: e.message,
            kind: CompileErrorKind::Parse,
            pos: Some(e.pos),
        }
    }
}
