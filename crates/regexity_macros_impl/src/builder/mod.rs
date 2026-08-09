//! Public builder types, compile errors, and build-time options.

pub(crate) mod batch_compile_error;
pub(crate) mod builder_options;
pub(crate) mod compile_error;
pub(crate) mod regex_batch_builder;
pub(crate) mod regex_builder;
pub(crate) mod regex_options;
pub(crate) mod regex_set_builder;

#[cfg(test)]
mod tests;

pub use batch_compile_error::BatchCompileError;
pub use compile_error::{CompileError, CompileErrorKind};
pub use regex_batch_builder::RegexBatchBuilder;
pub use regex_builder::RegexBuilder;
pub use regex_set_builder::RegexSetBuilder;
