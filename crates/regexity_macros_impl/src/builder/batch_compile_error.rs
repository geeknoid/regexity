use core::fmt;
use std::error::Error;

use crate::builder::compile_error::{CompileError, CompileErrorKind};

/// Error produced when one member of a batch cannot be compiled to Rust source.
///
/// A batch compiles several independently configured expressions, so "this
/// pattern is invalid" is only half a diagnostic: the other half is *which*
/// declaration it was. This carries both, plus the member's declaration index,
/// which is what a proc macro uses to point `rustc` at the offending pattern
/// literal rather than at the whole invocation.
///
/// The first rejected member ends the batch. That is deliberate: a batch is
/// analyzed member by member and nothing is lowered until every member has been
/// accepted, so a rejected declaration cannot produce partially emitted
/// siblings whose errors would bury the real one.
///
/// # Examples
///
/// ```
/// use regexity_macros_impl::{CompileErrorKind, RegexBatchBuilder, RegexBuilder};
///
/// let error = RegexBatchBuilder::new()
///     .member(RegexBuilder::new("Good", r"\d+"))
///     .member(RegexBuilder::new("Bad", r"a("))
///     .build()
///     .unwrap_err();
///
/// assert_eq!(error.index(), 1);
/// assert_eq!(error.type_name(), "Bad");
/// assert_eq!(error.kind(), CompileErrorKind::Parse);
/// assert!(error.to_string().contains("Bad"));
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BatchCompileError {
    index: usize,
    type_name: String,
    error: CompileError,
}

impl BatchCompileError {
    /// Attribute `error` to the `index`th member of a batch, which generates
    /// `type_name`.
    pub(crate) fn new(index: usize, type_name: impl Into<String>, error: CompileError) -> Self {
        Self {
            index,
            type_name: type_name.into(),
            error,
        }
    }

    /// The zero-based position of the failing member in the batch, in
    /// declaration order.
    ///
    /// This is what maps a rejected pattern back to the source that wrote it:
    /// the caller holds the declarations, and the compiler holds no spans.
    #[must_use]
    pub fn index(&self) -> usize {
        self.index
    }

    /// The name of the matcher type the failing member would have generated.
    #[must_use]
    pub fn type_name(&self) -> &str {
        &self.type_name
    }

    /// Which stage rejected the member's pattern.
    #[must_use]
    pub fn kind(&self) -> CompileErrorKind {
        self.error.kind()
    }

    /// The character offset into the member's pattern at which the problem was
    /// detected, when one is known. See [`CompileError::pos`].
    #[must_use]
    pub fn pos(&self) -> Option<usize> {
        self.error.pos()
    }

    /// The underlying single-expression error, unchanged.
    ///
    /// A member is compiled exactly as it would be on its own, so this is the
    /// error a lone [`RegexBuilder`](crate::RegexBuilder) would have returned
    /// for the same declaration.
    #[must_use]
    pub fn error(&self) -> &CompileError {
        &self.error
    }

    /// Take the underlying single-expression error.
    #[must_use]
    pub fn into_error(self) -> CompileError {
        self.error
    }
}

impl fmt::Display for BatchCompileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "in batch member {} (`{}`): {}",
            self.index, self.type_name, self.error
        )
    }
}

impl Error for BatchCompileError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.error)
    }
}
