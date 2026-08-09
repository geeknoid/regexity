use proc_macro2::TokenStream;

use crate::builder::batch_compile_error::BatchCompileError;
use crate::builder::regex_builder::RegexBuilder;
use crate::emit::{BatchCodegenFacts, BatchMember, emit_regex_batch};

/// Builder that compiles several independently configured expressions into one
/// batch of separate matcher types.
///
/// Each member is an ordinary [`RegexBuilder`], so every member carries its own
/// visibility, attributes, dialect, flags, byte/text mode and push requirement
/// rather than inheriting one option profile from the batch. What batching adds
/// is *order*: every member is parsed, analyzed and planned before any member is
/// lowered, which is what lets the batch recognize that two members would emit
/// the same immutable artifact and emit it once.
///
/// # What batching does not change
///
/// Nothing about a member's public contract. Each generated type is the type a
/// separate declaration would have produced, with the same `Regex` or byte-regex
/// implementation, the same captures, `find`/`count`, replacement and optional
/// push surfaces, and no dependence on its siblings at run time. A batch is not
/// a [`RegexSetBuilder`](crate::RegexSetBuilder): a set answers one combined
/// membership question, and a batch answers nothing at all -- its members do.
///
/// # Examples
///
/// ```
/// # fn main() -> Result<(), regexity_macros_impl::BatchCompileError> {
/// use regexity_macros_impl::{RegexBatchBuilder, RegexBuilder};
/// use regexity_macros_impl::dialect::Dialect;
///
/// let tokens = RegexBatchBuilder::new()
///     .member(RegexBuilder::new("Ident", r"[A-Za-z_][A-Za-z0-9_]*"))
///     .member(
///         RegexBuilder::new("Tag", r"<(\w{1,32})>")
///             .case_insensitive(true)
///             .dialect(Dialect::JavaScript),
///     )
///     .build()?;
///
/// let source = tokens.to_string();
/// assert!(source.contains("struct Ident"));
/// assert!(source.contains("struct Tag"));
/// # Ok(())
/// # }
/// ```
///
/// A one-member batch is the one-member declaration:
///
/// ```
/// # fn main() -> Result<(), Box<dyn std::error::Error>> {
/// use regexity_macros_impl::{RegexBatchBuilder, RegexBuilder};
///
/// let alone = RegexBuilder::new("Digits", r"\d{4}-\d{2}").build()?;
/// let batched = RegexBatchBuilder::new()
///     .member(RegexBuilder::new("Digits", r"\d{4}-\d{2}"))
///     .build()?;
///
/// assert_eq!(alone.to_string(), batched.to_string());
/// # Ok(())
/// # }
/// ```
#[derive(Clone, Debug, Default)]
pub struct RegexBatchBuilder {
    members: Vec<RegexBuilder>,
}

impl RegexBatchBuilder {
    /// Start an empty batch.
    #[must_use]
    pub fn new() -> Self {
        Self {
            members: Vec::new(),
        }
    }

    /// Add one fully configured member to the batch.
    #[must_use]
    pub fn member(mut self, member: RegexBuilder) -> Self {
        self.members.push(member);
        self
    }

    /// Add several fully configured members to the batch.
    #[must_use]
    pub fn members(mut self, members: impl IntoIterator<Item = RegexBuilder>) -> Self {
        self.members.extend(members);
        self
    }

    /// How many members the batch holds.
    #[must_use]
    pub fn len(&self) -> usize {
        self.members.len()
    }

    /// Whether the batch holds no members. An empty batch compiles to no
    /// tokens rather than to an error: a caller assembling members in a loop
    /// should not have to special-case having found none.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.members.is_empty()
    }

    /// Compile every member, returning the generated source for all of them.
    ///
    /// # Errors
    ///
    /// The first member that cannot be compiled, wrapped in a
    /// [`BatchCompileError`] naming its position and type name. The underlying
    /// errors are exactly those [`RegexBuilder::build`] returns, for the same
    /// reasons.
    pub fn build(&self) -> Result<TokenStream, BatchCompileError> {
        self.build_reporting().map(|(tokens, _)| tokens)
    }

    /// Compile every member and report which codegen decisions were taken,
    /// discarding the generated tokens.
    ///
    /// # Errors
    ///
    /// The same errors [`Self::build`] returns, for the same reasons.
    pub fn codegen_facts(&self) -> Result<BatchCodegenFacts, BatchCompileError> {
        self.build_reporting().map(|(_, facts)| facts)
    }

    /// [`Self::build`] and [`Self::codegen_facts`] in one pass.
    ///
    /// Analysis runs over every member first, so a rejected member is reported
    /// before any sibling has emitted a token, and the batch-level pass sees
    /// every selected plan before the first one is lowered.
    ///
    /// # Errors
    ///
    /// The same errors [`Self::build`] returns, for the same reasons.
    pub fn build_reporting(&self) -> Result<(TokenStream, BatchCodegenFacts), BatchCompileError> {
        let mut analyzed = Vec::with_capacity(self.members.len());
        let mut cache = crate::builder::regex_builder::BatchCompilationCache::default();
        for (index, member) in self.members.iter().enumerate() {
            let member = cache.analyze(member).map_err(|error| {
                BatchCompileError::new(index, self.members[index].type_name(), error)
            })?;
            analyzed.push(BatchMember {
                ctx: member.ctx,
                root: member.root,
            });
        }
        Ok(emit_regex_batch(analyzed))
    }
}
