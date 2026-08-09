use proc_macro2::TokenStream;
use quote::quote;

use crate::fast_hash::FastHashMap;
use std::cell::OnceCell;
use std::rc::Rc;

use crate::backend_programs::BackendPrograms;
use crate::builder::builder_options::BuilderOptions;
use crate::builder::compile_error::CompileError;
use crate::builder::regex_options::RegexOptions;
use crate::dialect::Dialect;
use crate::dir::Dir;
use crate::emit::{
    BackendDecline, EmitContext, PatternFacts, RequiredFacts, SemanticProfile, SetComponent,
    SetEmitContext, emit_regex_set, generated_code_attr,
};
use crate::{parser, reduce};

/// Builder that compiles several static regex patterns into Rust source for a
/// dedicated [`RegexSet`](../regexity/trait.RegexSet.html) matcher type.
///
/// The generated set reports, in one call, which of its patterns match a haystack
/// (`matches`) or whether any do (`is_match`). Options apply to every pattern in
/// the set (mirroring `regex`'s `RegexSetBuilder`).
///
/// ```rust
/// # fn main() -> Result<(), regexity_macros_impl::CompileError> {
/// use regexity_macros_impl::RegexSetBuilder;
///
/// let tokens = RegexSetBuilder::new("MySet", [r"\d+", r"[a-z]+", r"foo"]).build()?;
/// assert!(!tokens.is_empty());
/// # Ok(())
/// # }
/// ```
#[derive(Clone, Debug)]
pub struct RegexSetBuilder {
    type_name: String,
    patterns: Vec<String>,
    visibility: TokenStream,
    attributes: TokenStream,
    runtime_path: TokenStream,
    opts: BuilderOptions,
}

impl RegexSetBuilder {
    /// Start a builder for a set named `type_name` over `patterns`. The generated
    /// type is `pub` and references the runtime as `::regexity` by default.
    pub fn new(
        type_name: impl Into<String>,
        patterns: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        Self {
            type_name: type_name.into(),
            patterns: patterns.into_iter().map(Into::into).collect(),
            visibility: quote! { pub },
            attributes: TokenStream::new(),
            runtime_path: quote! { ::regexity },
            opts: BuilderOptions::default(),
        }
    }

    /// Set the visibility of the generated set type (default `pub`).
    #[must_use]
    pub fn visibility(mut self, visibility: TokenStream) -> Self {
        self.visibility = visibility;
        self
    }

    /// Set outer attributes to place on the generated set type (default none),
    /// e.g. `quote! { #[derive(Clone)] }`.
    #[must_use]
    pub fn attributes(mut self, attributes: TokenStream) -> Self {
        self.attributes = attributes;
        self
    }

    /// Set the path the generated code uses to reach the runtime (default
    /// `::regexity`).
    #[must_use]
    pub fn runtime_path(mut self, runtime_path: TokenStream) -> Self {
        self.runtime_path = runtime_path;
        self
    }

    /// Case-insensitive matching (`i`), applied to every pattern.
    #[must_use]
    pub fn case_insensitive(mut self, yes: bool) -> Self {
        self.opts.set(RegexOptions::IGNORE_CASE, yes);
        self
    }

    /// `^` and `$` match at line boundaries (`m`), applied to every pattern.
    #[must_use]
    pub fn multi_line(mut self, yes: bool) -> Self {
        self.opts.set(RegexOptions::MULTILINE, yes);
        self
    }

    /// `.` matches any character including `\n` (`s`), applied to every pattern.
    #[must_use]
    pub fn dot_matches_new_line(mut self, yes: bool) -> Self {
        self.opts.set(RegexOptions::SINGLELINE, yes);
        self
    }

    /// Ignore unescaped whitespace and allow `#` comments (`x`), every pattern.
    #[must_use]
    pub fn ignore_whitespace(mut self, yes: bool) -> Self {
        self.opts.set(RegexOptions::IGNORE_PATTERN_WHITESPACE, yes);
        self
    }

    /// Match every pattern from right to left.
    #[must_use]
    pub fn right_to_left(mut self, yes: bool) -> Self {
        self.opts.set(RegexOptions::RIGHT_TO_LEFT, yes);
        self
    }

    /// Use ECMAScript-compliant `\w`/`\d`/`\s`/word-boundary behavior, every pattern.
    ///
    /// # Deprecated
    ///
    /// See [`RegexBuilder::ecma_script`](crate::RegexBuilder::ecma_script) for the
    /// migration note; the dialect is
    /// stricter about `\A`/`\z`/`\Z`.
    #[must_use]
    #[deprecated(
        since = "0.1.0",
        note = "use `.dialect(Dialect::JavaScript)` instead. Note that the dialect is stricter: it also rejects `\\A`, `\\z` and `\\Z`, which JavaScript does not have. To keep those anchors, use `.dialect(Dialect::Rust).unicode(false)`."
    )]
    pub fn ecma_script(mut self, yes: bool) -> Self {
        self.opts.set(RegexOptions::ECMA_SCRIPT, yes);
        self
    }

    /// Swap the meaning of greedy and lazy quantifiers (`(?U)`), every pattern.
    #[must_use]
    pub fn swap_greed(mut self, yes: bool) -> Self {
        self.opts.set(RegexOptions::SWAP_GREED, yes);
        self
    }

    /// Treat CRLF (`\r\n`) as a line terminator, every pattern.
    #[must_use]
    pub fn crlf(mut self, yes: bool) -> Self {
        self.opts.set(RegexOptions::CRLF, yes);
        self
    }

    /// Enable or disable Unicode mode (default enabled), every pattern.
    #[must_use]
    pub fn unicode(mut self, yes: bool) -> Self {
        self.opts.set(RegexOptions::NON_UNICODE, !yes);
        self
    }

    /// Parse octal escapes (`\141` == `a`), every pattern.
    #[must_use]
    pub fn octal(mut self, yes: bool) -> Self {
        self.opts.set(RegexOptions::OCTAL, yes);
        self
    }

    /// Match `&[u8]` haystacks instead of `&str`, so the matcher can search data
    /// that is not valid UTF-8. The generated type implements
    /// [`bytes::Regex`](../regexity/bytes/trait.Regex.html) rather than `Regex`.
    ///
    /// This forces Unicode mode off, because a byte haystack has no code points
    /// to test: the matcher reads one byte at a time, `.` matches any byte,
    /// `\w`/`\d`/`\s`/`\b` take their ASCII definitions, and `(?i)` folds ASCII
    /// only. `\p{...}` and non-ASCII characters inside a character class are
    /// rejected; a non-ASCII character elsewhere in the pattern matches the bytes
    /// of its UTF-8 encoding, and `\xNN` matches the single byte `NN`.
    #[must_use]
    pub fn bytes(mut self, yes: bool) -> Self {
        self.opts.set(RegexOptions::BYTES, yes);
        self
    }

    /// Set the line-terminator byte for `^`/`$`/`.` (default `b'\n'`), every pattern.
    ///
    /// # Panics
    ///
    /// A non-ASCII byte is reported by [`build`](Self::build) rather than here,
    /// so that every way of misconfiguring the builder surfaces through the same
    /// `Result`.
    #[must_use]
    pub fn line_terminator(mut self, byte: u8) -> Self {
        self.opts.set_line_terminator(byte);
        self
    }

    /// Select the regex dialect the pattern is written in (default
    /// [`Dialect::Rust`]).
    ///
    /// This decides which constructs exist at all — the default rejects
    /// backreferences, lookaround, atomic groups, possessive quantifiers and
    /// conditionals — as well as the meaning of `$` and `\w`.
    ///
    /// Individual option setters win over the dialect no matter which order
    /// they are called in, so `.dialect(Dialect::JavaScript).unicode(true)` and
    /// `.unicode(true).dialect(Dialect::JavaScript)` behave identically.
    #[must_use]
    pub fn dialect(mut self, dialect: Dialect) -> Self {
        self.opts.set_dialect(dialect);
        self
    }

    /// Compile the configured set, returning the generated matcher source.
    ///
    /// # Errors
    ///
    /// Returns [`CompileErrorKind::Options`] if the builder was configured with
    /// options the selected dialect does not offer, or with a non-ASCII line
    /// terminator; and [`CompileErrorKind::Parse`] if any pattern is not valid
    /// syntax for that dialect. Emission itself cannot fail: every pattern the
    /// parser accepts has a matcher.
    ///
    /// [`CompileErrorKind::Options`]: crate::CompileErrorKind::Options
    /// [`CompileErrorKind::Parse`]: crate::CompileErrorKind::Parse
    pub fn build(&self) -> Result<TokenStream, CompileError> {
        crate::builder::builder_options::validate_type_name(&self.type_name)?;
        crate::builder::builder_options::validate_runtime_path(&self.runtime_path)?;
        let type_lower = self.type_name.to_lowercase();
        let options = self.opts.resolved();
        let profile = self.opts.profile();
        let semantic_profile = SemanticProfile::new(profile, options, self.opts.line_terminator());
        self.opts.check(options)?;
        let mut components = Vec::with_capacity(self.patterns.len());
        for (i, pattern) in self.patterns.iter().enumerate() {
            let direct_literal = !options.contains(RegexOptions::IGNORE_CASE)
                && !options.contains(RegexOptions::IGNORE_PATTERN_WHITESPACE)
                && (!options.contains(RegexOptions::BYTES) || pattern.is_ascii())
                && !pattern
                    .chars()
                    .any(|character| r".^$*+?{}[]\|()".contains(character));
            let (parsed_root, reduced, capture_count, capture_names) = if direct_literal {
                (
                    None,
                    crate::ast::Node::Multi(pattern.clone()),
                    0,
                    FastHashMap::default(),
                )
            } else {
                let parsed =
                    parser::parse_with(pattern, options, self.opts.line_terminator(), profile)
                        .map_err(|e| CompileError::from(e).in_set_pattern(i, pattern))?;
                let parsed_root =
                    (!crate::emit::simple_literal_tree(&parsed.root)).then(|| parsed.root.clone());
                let reduced = reduce::reduce(
                    parsed.root,
                    Dir::from(options.contains(RegexOptions::RIGHT_TO_LEFT)),
                );
                (
                    parsed_root,
                    reduced,
                    parsed.capture_count,
                    parsed.capture_names,
                )
            };
            let required_facts =
                RequiredFacts::analyze_for_set(&reduced, options.contains(RegexOptions::BYTES));
            let pattern_facts = if required_facts.pure_literals.is_some() {
                PatternFacts::pure_literal(false, Some(0))
            } else {
                PatternFacts::matching(parsed_root.as_ref().unwrap_or(&reduced), &reduced)
            };
            let ctx = EmitContext {
                // A set member is emitted for its `run_from`; the tier's
                // whole-matcher shape has no place in a set.
                dfa: None,
                dfa_decline: Some(BackendDecline::Other(
                    "a set member is emitted for its `run_from`, which the table walk does not \
                     provide",
                )),
                dfa_floor_rescue: false,
                type_name: format!("__regexity_set_{type_lower}_re{i}"),
                pattern: pattern.clone(),
                visibility: quote! {},
                // A set's component types are named `__regexity_set_*`, which is
                // not camel case. That is deliberate — the name must not collide
                // with anything a caller writes — but it makes the generated
                // file noisy when a build script writes it out, so silence the
                // lint at the source rather than asking every caller to.
                //
                // Use the same suppression every other generated item carries.
                // A bespoke `#[allow(non_camel_case_types)]` covered the naming
                // but nothing else, so this struct was the one generated item
                // still tripping a consumer's lint config — including
                // `clippy::allow_attributes_without_reason`, which the bespoke
                // attribute itself triggered.
                attributes: generated_code_attr(),
                runtime_path: crate::emit::private_runtime_path(&self.runtime_path),
                public_runtime_path: self.runtime_path.clone(),
                capture_count,
                capture_names,
                right_to_left: options.contains(RegexOptions::RIGHT_TO_LEFT),
                line_terminator: self.opts.line_terminator(),
                unset_backref: profile.unset_backref,
                bytes: options.contains(RegexOptions::BYTES),
                // A set's components are driven by the set's own scan loop, not
                // by a push buffer; `push` is a single-pattern option.
                push: None,
                // `RegexSetBuilder` exposes no optimization knobs (it always reduces
                // too); the twin-oracle comparison is a `RegexBuilder` affair.
                heuristics: true,
                bounded_cps_start_admission: false,
                specialized_count: false,
                semantic_profile,
                pattern_facts,
                required_facts,
                programs: Rc::new(BackendPrograms::none()),
                forced_backend: None,
                internal_span_fallback: false,
                forced_operation: None,
                cps_bound: OnceCell::new(),
            };
            components.push(SetComponent { ctx, root: reduced });
        }
        let set_ctx = SetEmitContext {
            type_name: self.type_name.clone(),
            visibility: self.visibility.clone(),
            attributes: self.attributes.clone(),
            runtime_path: self.runtime_path.clone(),
            components,
            bytes: options.contains(RegexOptions::BYTES),
        };
        Ok(emit_regex_set(&set_ctx))
    }
}
