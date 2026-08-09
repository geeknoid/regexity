use proc_macro2::TokenStream;
use quote::quote;

use crate::ast::{INFINITE, Node};
use crate::builder_options::BuilderOptions;
use crate::compile_error::CompileError;
use crate::dialect::Dialect;
use crate::dir::Dir;
use crate::emit::{
    CodegenFacts, EmitContext, PushBounds, dfa_beats_the_alternative, emit_regex_reporting,
};
use crate::regex_options::RegexOptions;
use crate::{dfa, parser, reduce};

/// Builder that compiles a single static regex pattern into Rust source for a
/// dedicated matcher type.
///
/// Configure the type name, pattern, and options, then call [`build`](Self::build)
/// to run the full pipeline (parse → reduce/optimize → emit). The returned token
/// push defines a matcher type named after the builder. Intended for use from a
/// `build.rs` (write the tokens to a file and `include!` them).
///
/// ```
/// # fn main() -> Result<(), regexity_macros_impl::CompileError> {
/// use regexity_macros_impl::RegexBuilder;
///
/// let tokens = RegexBuilder::new("Ident", r"[A-Za-z_][A-Za-z0-9_]*").build()?;
/// // write `tokens` to `$OUT_DIR/generated.rs`, then `include!` it.
/// assert!(tokens.to_string().contains("struct Ident"));
/// # Ok(())
/// # }
/// ```
///
/// The setters chain, and each one either narrows what the pattern may contain
/// or changes the shape of the generated type:
///
/// ```
/// # fn main() -> Result<(), regexity_macros_impl::CompileError> {
/// use regexity_macros_impl::RegexBuilder;
/// use regexity_macros_impl::dialect::Dialect;
/// use regexity_macros_impl::proc_macro2::TokenStream;
///
/// let tokens = RegexBuilder::new("Tag", r"<(\w{1,32})>")
///     .case_insensitive(true)
///     .dialect(Dialect::JavaScript)
///     .visibility("pub(crate)".parse::<TokenStream>().unwrap())
///     .push(true)
///     .build()?;
///
/// let source = tokens.to_string();
/// assert!(source.contains("pub (crate) struct Tag"));
/// # Ok(())
/// # }
/// ```
///
/// Misconfiguration is reported by [`build`](Self::build), never by a setter, so
/// there is exactly one place to handle it:
///
/// ```
/// use regexity_macros_impl::RegexBuilder;
///
/// // `push` needs a statically bounded match width; `+` is unbounded.
/// let err = RegexBuilder::new("Loose", r"a+").push(true).build().unwrap_err();
/// assert!(err.to_string().contains("statically-bounded"));
/// ```
#[derive(Clone, Debug)]
#[allow(
    clippy::struct_excessive_bools,
    clippy::allow_attributes,
    reason = "a builder of independent on/off switches is the shape the lint exempts by intent"
)]
pub struct RegexBuilder {
    type_name: String,
    pattern: String,
    visibility: TokenStream,
    attributes: TokenStream,
    runtime_path: TokenStream,
    opts: BuilderOptions,
    reduce: bool,
    heuristics: bool,
    push: bool,
    dfa: bool,
}

impl RegexBuilder {
    /// Start a builder for a matcher named `type_name` matching `pattern`. The
    /// generated type is `pub` and references the runtime as `::regexity` by default.
    pub fn new(type_name: impl Into<String>, pattern: impl Into<String>) -> Self {
        Self {
            type_name: type_name.into(),
            pattern: pattern.into(),
            visibility: quote! { pub },
            attributes: TokenStream::new(),
            runtime_path: quote! { ::regexity },
            opts: BuilderOptions::default(),
            reduce: true,
            heuristics: true,
            push: false,
            dfa: true,
        }
    }

    /// Also generate a companion push matcher, `<TypeName>Push` (default
    /// `false`).
    ///
    /// The companion implements [`Push`], which takes blocks of input through
    /// `push` and reports matches at absolute offsets, holding an inline window
    /// sized from the pattern. Sans-io: it does no reading and allocates
    /// nothing.
    ///
    /// Sizing that window means knowing how much already-pushed input to keep so
    /// that a match spanning a block boundary is not lost. That bound is the
    /// pattern's maximum match width plus its maximum lookbehind width, so a
    /// pattern whose width is not statically known **fails to compile** under
    /// this flag rather than matching approximately: `\d{3}-\d{4}` is accepted,
    /// `.*` and `\w+` are not.
    ///
    /// The rejected alternative was capping unbounded quantifiers at a
    /// caller-supplied window. That applies to every pattern, but a run longer
    /// than the window stops matching, so the push and non-push matchers
    /// disagree on the same input with no way for the caller to notice. Refusing
    /// to compile is the same trade [`Self::dialect`] makes.
    ///
    /// [`Push`]: https://docs.rs/regexity/latest/regexity/trait.Push.html
    #[must_use]
    pub fn push(mut self, yes: bool) -> Self {
        self.push = yes;
        self
    }

    /// Whether to run the AST reduction pass before emitting (default `true`).
    ///
    /// Reduction merges alternation branches into character classes, factors
    /// common prefixes, collapses quantifiers, and makes loops atomic where it
    /// can prove doing so is unobservable. It is purely an optimization: a
    /// matcher built with it disabled must agree with one built with it enabled
    /// on every haystack, for spans and captures alike.
    ///
    /// That equivalence is the reason this switch is public. Several of the
    /// rewrites are only sound under a hand-written side condition, and a bug in
    /// one of those gates enables an unsound rewrite silently rather than
    /// failing. Building both ways and comparing turns that into a test --
    /// `reduce_parity` in `regexity_fuzz` does exactly this over the whole
    /// generated pattern pool.
    ///
    /// There is no reason to disable it in production code; the unreduced
    /// matcher is slower and no more correct.
    #[must_use]
    pub fn reduce(mut self, yes: bool) -> Self {
        self.reduce = yes;
        self
    }

    /// Whether to let the emit stage choose search heuristics (default `true`).
    ///
    /// Where [`Self::reduce`] optimizes the AST, this optimizes the *search*:
    /// leading-literal and multi-literal prefilters, the reverse inner-literal
    /// walk, the trailing class-pair anchor, the start-position analysis, and the
    /// fusion of a leading class run into the entry point. Disabled, every
    /// candidate position is attempted in order and the matcher falls back to the
    /// straight-line CPS engine.
    ///
    /// Like reduction, this is purely an optimization: a matcher built with it
    /// disabled must agree with one built with it enabled on every haystack, for
    /// spans and captures alike. And for the same reason, that equivalence is
    /// worth being able to test. These heuristics carry real semantics -- a
    /// prefilter decides which positions are *skipped*, so one that skips too
    /// much is a silent wrong answer rather than a crash, and each is guarded by
    /// a hand-written side condition. Building both ways and comparing turns that
    /// into a test: `heuristic_parity` in `regexity_fuzz` does exactly this over
    /// the whole generated pattern pool.
    ///
    /// There is no reason to disable it in production code; the resulting matcher
    /// is dramatically slower and no more correct.
    #[must_use]
    pub fn heuristics(mut self, yes: bool) -> Self {
        self.heuristics = yes;
        self
    }

    /// Set the visibility of the generated type (default `pub`), e.g.
    /// `quote! { pub(crate) }`.
    ///
    /// ```
    /// # fn main() -> Result<(), regexity_macros_impl::CompileError> {
    /// use regexity_macros_impl::RegexBuilder;
    /// use regexity_macros_impl::proc_macro2::TokenStream;
    ///
    /// let tokens = RegexBuilder::new("Ident", r"\w{1,32}")
    ///     .visibility(TokenStream::new()) // empty: private to the module
    ///     .build()?;
    /// assert!(tokens.to_string().contains("struct Ident"));
    /// assert!(!tokens.to_string().contains("pub struct Ident"));
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn visibility(mut self, visibility: TokenStream) -> Self {
        self.visibility = visibility;
        self
    }

    /// Set outer attributes to place on the generated type (default none), e.g.
    /// `quote! { #[derive(Clone)] }`.
    ///
    /// The tokens are emitted verbatim immediately before the type, so anything
    /// valid on a unit struct is accepted and anything else is a compile error
    /// at the generated item rather than here.
    ///
    /// ```
    /// # fn main() -> Result<(), regexity_macros_impl::CompileError> {
    /// use regexity_macros_impl::RegexBuilder;
    /// use regexity_macros_impl::proc_macro2::TokenStream;
    ///
    /// let attrs = "#[allow(dead_code)]".parse::<TokenStream>().unwrap();
    /// let tokens = RegexBuilder::new("Ident", r"\w{1,32}")
    ///     .attributes(attrs)
    ///     .build()?;
    /// assert!(tokens.to_string().contains("dead_code"));
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn attributes(mut self, attributes: TokenStream) -> Self {
        self.attributes = attributes;
        self
    }

    /// Set the path the generated code uses to reach the runtime (default
    /// `::regexity`). Only needed when the runtime crate is renamed or re-exported.
    ///
    /// ```
    /// # fn main() -> Result<(), regexity_macros_impl::CompileError> {
    /// use regexity_macros_impl::RegexBuilder;
    /// use regexity_macros_impl::proc_macro2::TokenStream;
    ///
    /// let path = "::my_crate::re".parse::<TokenStream>().unwrap();
    /// let tokens = RegexBuilder::new("Ident", r"\w{1,32}")
    ///     .runtime_path(path)
    ///     .build()?;
    /// let source = tokens.to_string();
    /// assert!(source.contains(":: my_crate :: re"));
    /// assert!(!source.contains(":: regexity"));
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn runtime_path(mut self, runtime_path: TokenStream) -> Self {
        self.runtime_path = runtime_path;
        self
    }

    /// Case-insensitive matching (`i`).
    #[must_use]
    pub fn case_insensitive(mut self, yes: bool) -> Self {
        self.opts.set(RegexOptions::IGNORE_CASE, yes);
        self
    }

    /// `^` and `$` match at line boundaries (`m`).
    #[must_use]
    pub fn multi_line(mut self, yes: bool) -> Self {
        self.opts.set(RegexOptions::MULTILINE, yes);
        self
    }

    /// `.` matches any character including `\n` (`s`).
    #[must_use]
    pub fn dot_matches_new_line(mut self, yes: bool) -> Self {
        self.opts.set(RegexOptions::SINGLELINE, yes);
        self
    }

    /// Ignore unescaped whitespace and allow `#` comments in the pattern (`x`).
    #[must_use]
    pub fn ignore_whitespace(mut self, yes: bool) -> Self {
        self.opts.set(RegexOptions::IGNORE_PATTERN_WHITESPACE, yes);
        self
    }

    /// Match from right to left.
    #[must_use]
    pub fn right_to_left(mut self, yes: bool) -> Self {
        self.opts.set(RegexOptions::RIGHT_TO_LEFT, yes);
        self
    }

    /// Use ECMAScript-compliant behavior for `\w`, `\d`, `\s`, and word boundaries.
    ///
    /// # Deprecated
    ///
    /// [`Dialect::JavaScript`] subsumes this flag and models the rest of the
    /// dialect too, so prefer `.dialect(Dialect::JavaScript)`.
    ///
    /// The two are **not** interchangeable: the dialect additionally rejects
    /// `\A`, `\z` and `\Z`, because JavaScript has no such anchors. If a pattern
    /// needs those *and* ASCII word semantics, use
    /// `.dialect(Dialect::Rust).unicode(false)`.
    #[must_use]
    #[deprecated(
        since = "0.1.0",
        note = "use `.dialect(Dialect::JavaScript)` instead. Note that the dialect is stricter: it also rejects `\\A`, `\\z` and `\\Z`, which JavaScript does not have. To keep those anchors, use `.dialect(Dialect::Rust).unicode(false)`."
    )]
    pub fn ecma_script(mut self, yes: bool) -> Self {
        self.opts.set(RegexOptions::ECMA_SCRIPT, yes);
        self
    }

    /// Swap the meaning of greedy and lazy quantifiers (`(?U)`): `a+` becomes lazy
    /// and `a+?` becomes greedy.
    #[must_use]
    pub fn swap_greed(mut self, yes: bool) -> Self {
        self.opts.set(RegexOptions::SWAP_GREED, yes);
        self
    }

    /// Treat CRLF (`\r\n`) as a line terminator: in multi-line mode `^`/`$` match at
    /// `\r\n` boundaries (never between the `\r` and `\n`), and `.` (without
    /// dot-matches-new-line) matches neither `\r` nor `\n`.
    #[must_use]
    pub fn crlf(mut self, yes: bool) -> Self {
        self.opts.set(RegexOptions::CRLF, yes);
        self
    }

    /// Enable or disable Unicode mode (default enabled). When disabled, `\w`/`\d`/
    /// `\s`/`\b` use ASCII definitions, case-insensitivity is ASCII-only, and
    /// `\p{...}` is rejected.
    #[must_use]
    pub fn unicode(mut self, yes: bool) -> Self {
        self.opts.set(RegexOptions::NON_UNICODE, !yes);
        self
    }

    /// Parse octal escapes (`\141` == `a`). When enabled, `\1`..`\7` that do not
    /// name an existing capture group are read as octal (up to three octal digits);
    /// references to existing groups remain backreferences.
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

    /// Set the byte that terminates a line for `^`/`$`/`.` (default `b'\n'`). Must
    /// be ASCII (`< 0x80`); the matcher operates on UTF-8 `&str`, so a non-ASCII
    /// byte could never appear on a char boundary. Has no effect in `crlf` mode,
    /// which treats `\r\n` as the terminator.
    ///
    /// # Panics
    ///
    /// A non-ASCII byte is reported by [`build`](Self::build) rather than here,
    /// so that every way of misconfiguring the builder surfaces through the same
    /// `Result`.
    ///
    /// ```
    /// use regexity_macros_impl::RegexBuilder;
    ///
    /// assert!(
    ///     RegexBuilder::new("Line", r"^\w{1,32}$")
    ///         .multi_line(true)
    ///         .line_terminator(b'\0')
    ///         .build()
    ///         .is_ok()
    /// );
    ///
    /// // Non-ASCII is refused, but by `build`, not by this setter.
    /// assert!(
    ///     RegexBuilder::new("Line", r"^\w{1,32}$")
    ///         .line_terminator(0x80)
    ///         .build()
    ///         .is_err()
    /// );
    /// ```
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
    ///
    /// ```
    /// use regexity_macros_impl::RegexBuilder;
    /// use regexity_macros_impl::dialect::Dialect;
    ///
    /// // Lookahead does not exist in the default Rust dialect...
    /// assert!(RegexBuilder::new("Pw", r"(?=.{0,8}\d)\w{1,16}").build().is_err());
    ///
    /// // ...but it does in the .NET one.
    /// assert!(
    ///     RegexBuilder::new("Pw", r"(?=.{0,8}\d)\w{1,16}")
    ///         .dialect(Dialect::DotNet)
    ///         .build()
    ///         .is_ok()
    /// );
    /// ```
    #[must_use]
    pub fn dialect(mut self, dialect: Dialect) -> Self {
        self.opts.set_dialect(dialect);
        self
    }

    /// Reject options this builder cannot honour, on top of the dialect's own.
    fn check_options(&self, options: RegexOptions) -> Result<(), CompileError> {
        self.opts.check(options)?;
        if options.contains(RegexOptions::RIGHT_TO_LEFT) && self.push {
            return Err(CompileError::options(
                "`right_to_left` and `push` conflict: a right-to-left matcher \
                 searches backwards from the end of the haystack, which is not \
                 known until the last block has been pushed"
                    .to_string(),
            ));
        }
        Ok(())
    }

    /// Compile the configured pattern, returning the generated matcher source.
    ///
    /// # Errors
    ///
    /// Returns [`CompileErrorKind::Options`] if the builder was configured with
    /// options the selected dialect does not offer, or with a non-ASCII line
    /// terminator; and [`CompileErrorKind::Parse`] if the pattern is not valid
    /// syntax for that dialect. Emission itself cannot fail: every pattern the
    /// parser accepts has a matcher.
    ///
    /// [`CompileErrorKind::Options`]: crate::CompileErrorKind::Options
    /// [`CompileErrorKind::Parse`]: crate::CompileErrorKind::Parse
    pub fn build(&self) -> Result<TokenStream, CompileError> {
        self.build_reporting().map(|(tokens, _)| tokens)
    }

    /// Compile the pattern and report which codegen decisions the emitter took,
    /// discarding the generated tokens.
    ///
    /// The optimisation passes pick between search strategies whose *answers*
    /// are identical and whose costs are not, so no behavioural test can tell
    /// which one a pattern took. A regression test that exists to pin a strategy
    /// therefore reaches it by guessing a pattern shape, and stays green when a
    /// threshold moves and the pattern quietly compiles down some other path --
    /// still correct, by a route the test was not written for. This turns the
    /// guess into an assertion.
    ///
    /// The facts are reported by the sites that make the choices, so they cannot
    /// disagree with the code that was emitted.
    ///
    /// # Errors
    ///
    /// The same errors [`Self::build`] returns, for the same reasons.
    pub fn codegen_facts(&self) -> Result<CodegenFacts, CompileError> {
        self.build_reporting().map(|(_, facts)| facts)
    }

    /// Check the direction property of the atomicity passes on this pattern:
    /// run over the reversed tree for a right-to-left matcher, they must give
    /// the reverse of what they give a left-to-right one.
    ///
    /// Returns `Ok(None)` when it holds, and `Ok(Some(report))` naming both
    /// sides when it does not.
    ///
    /// This exists because the defect family that dominates this codebase --
    /// a fact computed for one direction and consumed for the other -- has no
    /// class-level detector. The defence has been one regression file per
    /// incident, so each instance has to be found in the wild first, and the fix
    /// pins the reported input rather than the property it established. See
    /// `reduce::mirror`.
    ///
    /// Hidden because it is a testing seam, not part of compiling a regex. It
    /// lives here rather than in a test because `reduce` and the AST are private
    /// to this crate, and the pattern pool worth running it over lives in
    /// `regexity_fuzz`.
    ///
    /// # Errors
    ///
    /// When the pattern does not parse. The same errors [`Self::build`] returns.
    #[doc(hidden)]
    pub fn direction_property_violation(&self) -> Result<Option<String>, CompileError> {
        let options = self.opts.resolved();
        let profile = self.opts.profile();
        let parsed =
            parser::parse_with(&self.pattern, options, self.opts.line_terminator(), profile)?;
        Ok(reduce::direction_property_violation(parsed.root)
            .map(|report| format!("`{}`: {report}", self.pattern)))
    }

    /// [`Self::build`] and [`Self::codegen_facts`] in one pass.
    ///
    /// # Errors
    ///
    /// The same errors [`Self::build`] returns, for the same reasons.
    pub fn build_reporting(&self) -> Result<(TokenStream, CodegenFacts), CompileError> {
        let options = self.opts.resolved();
        let profile = self.opts.profile();
        self.check_options(options)?;
        let parsed =
            parser::parse_with(&self.pattern, options, self.opts.line_terminator(), profile)?;
        // The DFA is built from the tree *as parsed*. The atomicity pass
        // rewrites greedy loops into atomic ones wherever it can prove
        // backtracking into them cannot change the answer, and afterwards those
        // are indistinguishable from the atomic loops the user wrote. Only the
        // latter change the language, so only the latter must be refused -- and
        // that distinction survives only here.
        let bytes = options.contains(RegexOptions::BYTES);
        let dfa = (self.dfa_eligible(options) && dfa_beats_the_alternative(&parsed.root, bytes))
            .then(|| dfa::compile(&parsed.root, self.opts.line_terminator(), bytes).ok())
            .flatten()
            .map(Box::new);
        let reduced = if self.reduce {
            reduce::reduce(
                parsed.root,
                Dir::from(options.contains(RegexOptions::RIGHT_TO_LEFT)),
            )
        } else {
            parsed.root
        };
        let push = self
            .push
            .then(|| push_bounds(&reduced, bytes))
            .transpose()?;
        let ctx = EmitContext {
            type_name: self.type_name.clone(),
            pattern: self.pattern.clone(),
            visibility: self.visibility.clone(),
            attributes: self.attributes.clone(),
            runtime_path: self.runtime_path.clone(),
            capture_count: parsed.capture_count,
            capture_names: parsed.capture_names,
            right_to_left: options.contains(RegexOptions::RIGHT_TO_LEFT),
            line_terminator: self.opts.line_terminator(),
            unset_backref: profile.unset_backref,
            bytes,
            heuristics: self.heuristics,
            push,
            dfa,
        };
        Ok(emit_regex_reporting(&reduced, &ctx))
    }

    /// Whether the DFA tier may claim this pattern (default `true`).
    ///
    /// Turning it off is not an optimisation switch for callers -- the tier is
    /// only ever chosen where it wins -- it is what lets a test ask which
    /// *prefilter* the backtracker would pick for a pattern the table would
    /// otherwise take. The alternative, perturbing the pattern until the tier
    /// declines it, changes the very analysis such a test is pinning: wrapping
    /// `[^a]{1,3}[0-2][a-c]` in a group hides the trailing class pair from its
    /// detector.
    ///
    /// Like every other switch here it is an optimisation only: a matcher built
    /// with it disabled must agree with one built with it enabled on every
    /// haystack.
    #[must_use]
    pub const fn dfa(mut self, on: bool) -> Self {
        self.dfa = on;
        self
    }

    /// May the DFA tier be offered this pattern at all?
    ///
    /// These are the things the tier has no answer for, as opposed to the
    /// things it declines. Captures are eligible: the table finds the span and
    /// the existing matcher resolves groups once inside that span. A table
    /// cannot run right to left or resume mid-match the way a push matcher must.
    /// Byte patterns use a separate one-byte class lowering rather than the
    /// text path's UTF-8 lowering.
    /// `heuristics(false)` promises every position is attempted in order, and
    /// swapping the engine underneath that promise would make the flag mean
    /// nothing.
    fn dfa_eligible(&self, options: RegexOptions) -> bool {
        self.dfa && self.heuristics && !self.push && !options.contains(RegexOptions::RIGHT_TO_LEFT)
    }
}

/// Characters of leading context to retain regardless of what the pattern asks
/// for. `\b` and multiline `^` read the character before the match, and CRLF
/// mode reads two.
const MIN_LEADING_CONTEXT: u32 = 2;

/// The window bounds for a push matcher, in bytes, or a compile error naming the
/// construct that made them unknowable.
fn push_bounds(root: &Node, bytes: bool) -> Result<PushBounds, CompileError> {
    // Widths are in characters; the buffer is bytes. Over-retaining costs memory,
    // under-retaining is a wrong answer, so round the conversion up.
    //
    // The multiplier is the widest character the *pattern* can match, not the
    // widest character UTF-8 has. An all-ASCII push pattern retains a quarter of
    // what a flat 4x would give it, which is a quarter of the inline window, a
    // quarter of the zeroing `Window::new` does, and a match reportable four
    // times sooner -- `Partial::decided` holds a match back until
    // `start + max_match <= len`.
    let per_char = if bytes { 1 } else { root.max_char_bytes() };
    let to_bytes = |chars: u32| (chars as usize).saturating_mul(per_char);

    let max_width = root.width().1;
    if max_width == INFINITE {
        let what = root.describe_unbounded().unwrap_or_else(|| {
            "a subexpression whose maximum width is not statically known".to_string()
        });
        return Err(CompileError::options(format!(
            "`push` requires a statically-bounded match width, but this pattern contains {what}. A push matcher sizes its window from the maximum match width, because that is how much already-pushed input it has to keep for a match spanning a block boundary. Either bound the pattern, or match it against a contiguous haystack."
        )));
    }

    let lookbehind = root.max_lookbehind();
    if lookbehind == INFINITE {
        return Err(CompileError::options(
            "`push` requires a statically-bounded lookbehind width, but this pattern contains a variable-width lookbehind. The bytes before a match have to still be in the window for the assertion to be decidable, and an unbounded lookbehind gives no bound on how many that is."
                .to_string(),
        ));
    }

    // A lookahead reads past the end of the match without consuming, so
    // `width()` does not count it -- but the window still has to be holding
    // those characters when the match is decided. Retaining only the consumed
    // width discards them, and the failure mode is a silently missed match at a
    // block boundary rather than a wrong one.
    let lookahead = root.max_lookahead();
    if lookahead == INFINITE {
        return Err(CompileError::options(
            "`push` requires a statically-bounded lookahead width, but this pattern contains an unbounded one. A lookahead reads past the end of the match, so the window has to hold those characters until the match is decided, and an unbounded lookahead gives no bound on how many that is. Give the quantifier inside the lookahead an upper bound such as `{0,64}`."
                .to_string(),
        ));
    }

    Ok(PushBounds {
        max_match_len: to_bytes(max_width.saturating_add(lookahead)),
        max_lookbehind: to_bytes(lookbehind.max(MIN_LEADING_CONTEXT)),
    })
}
