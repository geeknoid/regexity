//! `regexity_macros`: a thin proc-macro wrapper over [`regexity_macros_impl`].
//!
//! Implementation detail of the `regexity` crate; the `regex!` macro is
//! re-exported as `regexity::regex` and should be used from there:
//!
//! ```ignore
//! use regexity::{regex, Regex};
//!
//! regex!(Email, r"[a-z0-9._%+-]+@[a-z0-9.-]+\.[a-z]{2,}", case_insensitive);
//!
//! assert!(Email.is_match("a@b.com"));
//! ```
//!
//! The macro shares the exact same codegen pipeline as the `build.rs` workflow.

#![forbid(unsafe_code)]

use proc_macro::TokenStream;
use proc_macro2::{Span, TokenStream as TokenStream2};
use quote::{quote, quote_spanned};
use regexity_macros_impl::dialect::Dialect;
use regexity_macros_impl::{
    CompileError, CompileErrorKind, CountKernel, PlanBackend, RegexBatchBuilder, RegexBuilder,
    RegexOperation, RegexSetBuilder,
};
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::{Attribute, Ident, LitStr, Token, Visibility, bracketed};

struct MacroInput {
    attrs: Vec<Attribute>,
    vis: Visibility,
    name: Ident,
    pattern: LitStr,
    flags: Vec<Ident>,
    dialect: Option<Ident>,
    force_backend: Option<Ident>,
    force_operation: Option<Ident>,
}

impl Parse for MacroInput {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let attrs = input.call(Attribute::parse_outer)?;
        let vis: Visibility = input.parse()?;
        let name: Ident = input.parse()?;
        input.parse::<Token![,]>()?;
        let pattern: LitStr = input.parse()?;
        let TrailingArgs {
            flags,
            dialect,
            force_backend,
            force_operation,
        } = parse_trailing_args(input)?;
        Ok(Self {
            attrs,
            vis,
            name,
            pattern,
            flags,
            dialect,
            force_backend,
            force_operation,
        })
    }
}

/// The trailing arguments shared by `regex!` and `regex_set!`: bare flag
/// identifiers, plus at most one `dialect = Name` and at most one
/// `force_backend = Name`.
struct TrailingArgs {
    flags: Vec<Ident>,
    dialect: Option<Ident>,
    force_backend: Option<Ident>,
    force_operation: Option<Ident>,
}

/// Parse `, flag, ..., dialect = Name, force_backend = Name` after the pattern.
///
/// Both are key-value rather than bare identifiers because each selects one of
/// several values instead of switching a single thing on, which also keeps
/// their value names out of the flag namespace.
///
/// Stops at a `;` as well as at the end of the input, because that is what
/// separates one [`regexes!`](regexes) declaration from the next; a lone
/// `regex!` never sees one.
fn parse_trailing_args(input: ParseStream) -> syn::Result<TrailingArgs> {
    let mut flags = Vec::new();
    let mut dialect: Option<Ident> = None;
    let mut force_backend: Option<Ident> = None;
    let mut force_operation: Option<Ident> = None;
    while input.parse::<Token![,]>().is_ok() {
        if input.is_empty() || input.peek(Token![;]) {
            break; // tolerate a trailing comma
        }
        let ident: Ident = input.parse()?;
        if ident == "dialect" {
            input.parse::<Token![=]>()?;
            let value: Ident = input.parse()?;
            if dialect.is_some() {
                return Err(syn::Error::new(
                    value.span(),
                    "`dialect` given more than once",
                ));
            }
            dialect = Some(value);
        } else if ident == "force_backend" {
            input.parse::<Token![=]>()?;
            let value: Ident = input.parse()?;
            if force_backend.is_some() {
                return Err(syn::Error::new(
                    value.span(),
                    "`force_backend` given more than once",
                ));
            }
            force_backend = Some(value);
        } else if ident == "force_operation" {
            input.parse::<Token![=]>()?;
            let value: Ident = input.parse()?;
            if force_operation.is_some() {
                return Err(syn::Error::new(
                    value.span(),
                    "`force_operation` given more than once",
                ));
            }
            force_operation = Some(value);
        } else {
            flags.push(ident);
        }
    }
    Ok(TrailingArgs {
        flags,
        dialect,
        force_backend,
        force_operation,
    })
}

/// Resolve a `dialect = Name` identifier, listing the valid names on failure.
fn resolve_dialect(ident: &Ident) -> Result<Dialect, syn::Error> {
    Dialect::from_name(&ident.to_string()).ok_or_else(|| {
        let names: Vec<&str> = Dialect::all().iter().map(|d| Dialect::name(*d)).collect();
        syn::Error::new(
            ident.span(),
            format!(
                "unknown regex dialect `{ident}`; expected one of: {}",
                names.join(", ")
            ),
        )
    })
}

/// Every backend `force_backend = Name` can pin, in the spelling
/// [`RegexBuilder::force_backend`] documents.
const FORCEABLE_BACKENDS: &[(&str, PlanBackend)] = &[
    ("Cps", PlanBackend::Cps),
    ("Dfa", PlanBackend::Dfa),
    ("Nfa", PlanBackend::Nfa),
    ("OnePass", PlanBackend::OnePass),
    ("Reverse", PlanBackend::Reverse),
    ("LazyDfa", PlanBackend::LazyDfa),
    ("Literal", PlanBackend::Literal),
    ("ShiftAnd", PlanBackend::ShiftAnd),
    ("BranchCandidates", PlanBackend::BranchCandidates),
    ("Span", PlanBackend::Span),
    ("NotGenerated", PlanBackend::NotGenerated),
    (
        "CountDeterministic",
        PlanBackend::CountKernel(CountKernel::Deterministic),
    ),
    (
        "CountAnchored",
        PlanBackend::CountKernel(CountKernel::Anchored),
    ),
    (
        "CountEndAnchored",
        PlanBackend::CountKernel(CountKernel::EndAnchored),
    ),
    (
        "CountReverse",
        PlanBackend::CountKernel(CountKernel::Reverse),
    ),
    (
        "CountReverseAutomaton",
        PlanBackend::CountKernel(CountKernel::ReverseAutomaton),
    ),
    (
        "CountLiteral",
        PlanBackend::CountKernel(CountKernel::Literal),
    ),
    (
        "CountCommonPrefixClassSuffix",
        PlanBackend::CountKernel(CountKernel::CommonPrefixClassSuffix),
    ),
    (
        "CountDisjointSuffixLiterals",
        PlanBackend::CountKernel(CountKernel::DisjointSuffixLiterals),
    ),
    (
        "CountOptionalPrefixLiterals",
        PlanBackend::CountKernel(CountKernel::OptionalPrefixLiterals),
    ),
    (
        "CountFoldedLiteralProbe",
        PlanBackend::CountKernel(CountKernel::FoldedLiteralProbe),
    ),
    (
        "CountLiteralSet",
        PlanBackend::CountKernel(CountKernel::LiteralSet),
    ),
    (
        "CountExactLiteral",
        PlanBackend::CountKernel(CountKernel::ExactLiteral),
    ),
    (
        "CountNumericToken",
        PlanBackend::CountKernel(CountKernel::NumericToken),
    ),
    (
        "CountCapturedLiteralSet",
        PlanBackend::CountKernel(CountKernel::CapturedLiteralSet),
    ),
    (
        "CountLazySuffix",
        PlanBackend::CountKernel(CountKernel::LazySuffix),
    ),
    (
        "CountUnicodeWordRuns",
        PlanBackend::CountKernel(CountKernel::UnicodeWordRuns),
    ),
    (
        "CountUnicodePairRuns",
        PlanBackend::CountKernel(CountKernel::UnicodePairRuns),
    ),
    (
        "CountShiftAnd",
        PlanBackend::CountKernel(CountKernel::ShiftAnd),
    ),
    (
        "CountClassRun",
        PlanBackend::CountKernel(CountKernel::ClassRun),
    ),
    ("CountRecord", PlanBackend::CountKernel(CountKernel::Record)),
];

/// Resolve a `force_backend = Name` identifier, listing the valid names on
/// failure.
fn resolve_forced_backend(ident: &Ident) -> Result<PlanBackend, syn::Error> {
    let name = ident.to_string();
    FORCEABLE_BACKENDS
        .iter()
        .find(|(candidate, _)| *candidate == name)
        .map(|(_, backend)| *backend)
        .ok_or_else(|| {
            let names: Vec<&str> = FORCEABLE_BACKENDS.iter().map(|(name, _)| *name).collect();
            syn::Error::new(
                ident.span(),
                format!(
                    "unknown regex backend `{ident}`; expected one of: {}",
                    names.join(", ")
                ),
            )
        })
}

fn resolve_forced_operation(ident: &Ident) -> Result<(RegexOperation, PlanBackend), syn::Error> {
    let name = ident.to_string();
    let prefixes = [
        ("IsMatch", RegexOperation::IsMatch),
        ("Find", RegexOperation::Find),
        ("Captures", RegexOperation::Captures),
        ("Count", RegexOperation::Count),
    ];
    for (prefix, operation) in prefixes {
        if let Some(backend_name) = name.strip_prefix(prefix)
            && let Some((_, backend)) = FORCEABLE_BACKENDS.iter().find(|(candidate, _)| {
                *candidate == backend_name
                    || (operation == RegexOperation::Count && *candidate == name)
            })
        {
            return Ok((operation, *backend));
        }
    }
    Err(syn::Error::new(
        ident.span(),
        "unknown forced operation; expected IsMatch/Find/Captures/Count followed by a forceable backend name",
    ))
}

/// Apply a flag identifier (named like a `RegexBuilder` option) to `builder`.
fn apply_flag(builder: RegexBuilder, flag: &Ident) -> Result<RegexBuilder, syn::Error> {
    Ok(match flag.to_string().as_str() {
        "case_insensitive" => builder.case_insensitive(true),
        "multi_line" => builder.multi_line(true),
        "dot_matches_new_line" => builder.dot_matches_new_line(true),
        "ignore_whitespace" => builder.ignore_whitespace(true),
        "swap_greed" => builder.swap_greed(true),
        "crlf" => builder.crlf(true),
        "right_to_left" => builder.right_to_left(true),
        "push" => builder.push(true),
        "ecma_script" =>
        {
            #[expect(
                deprecated,
                reason = "the flag is deprecated but still supported, so it must keep working and stay tested"
            )]
            builder.ecma_script(true)
        }
        "octal" => builder.octal(true),
        "bytes" => builder.bytes(true),
        other => {
            return Err(syn::Error::new(
                flag.span(),
                format!(
                    "unknown regex flag `{other}`; expected one of: case_insensitive, \
                     multi_line, dot_matches_new_line, ignore_whitespace, swap_greed, crlf, \
                     right_to_left, push, ecma_script, octal, bytes"
                ),
            ));
        }
    })
}

/// Generate a dedicated matcher type at compile time.
///
/// # Syntax
///
/// ```text
/// regex!([#[attr]...] [vis] TypeName, "pattern" [, flag, ...]);
/// ```
///
/// `TypeName` is the name of the generated zero-sized matcher type, `"pattern"` is a
/// string literal (use a raw string `r"…"` to avoid double-escaping backslashes), and
/// each `flag` is a bare identifier enabling a matching option.
///
/// # Visibility and attributes
///
/// The generated type follows the ordinary rules for a Rust item: it is
/// **private by default**, and an optional leading visibility makes it wider.
/// Outer attributes written before the visibility are forwarded onto the type,
/// which is how a derive is applied — writing `#[derive(Clone)]` above the
/// invocation instead does not work, because the compiler sees a function-like
/// macro call rather than a struct (`E0774`).
///
/// The type derives [`Debug`](core::fmt::Debug) already -- it is public whenever
/// the caller says so, and a `pub` type without a `Debug` impl trips
/// `missing_debug_implementations` in the crate it lands in. Writing
/// `#[derive(Debug)]` yourself is still accepted and simply replaces it, so an
/// invocation that forwarded `Debug` before continues to compile.
///
/// ```
/// # use regexity::{regex, Regex};
/// mod patterns {
///     use regexity::regex;
///
///     regex!(#[derive(Clone, Copy)] pub(crate) Digits, r"\d+");
///     regex!(Internal, r"\s+");   // private to this module
/// }
///
/// assert!(patterns::Digits.is_match("42"));
/// let _copy = patterns::Digits;
/// ```
///
/// # Flags
///
/// | Flag | Inline equivalent | Meaning |
/// |---|---|---|
/// | `case_insensitive` | `(?i)` | Case-insensitive matching. |
/// | `multi_line` | `(?m)` | `^`/`$` match at line boundaries. |
/// | `dot_matches_new_line` | `(?s)` | `.` also matches the line terminator. |
/// | `ignore_whitespace` | `(?x)` | Ignore unescaped whitespace; allow `#` comments. |
/// | `swap_greed` | `(?U)` | Swap greedy and lazy quantifiers. |
/// | `crlf` | `(?R)` | Treat `\r\n` as a line terminator. |
/// | `right_to_left` | — | Match from right to left. |
/// | `push` | — | Also implement [`Pushable`](../regexity/trait.Pushable.html) for `<Name>`, so `<Name>::pusher()` yields a sans-io [`Push`](../regexity/trait.Push.html) matcher fed blocks of input, which can search, replace and split a stream. Rejects patterns of statically-unbounded width, and conflicts with `right_to_left`. |
/// | `ecma_script` (deprecated) | — | ASCII `\w`/`\d`/`\s`/`\b`. Use `dialect = JavaScript`, which also rejects `\A`/`\z`/`\Z` as JavaScript does; if those anchors are needed, use `dialect = Rust` with `(?-u)`. |
/// | `octal` | — | Parse octal escapes such as `\141`. |
///
/// A trailing `dialect = Name` selects the regex dialect the pattern is written
/// in; see the [crate-level docs](crate#dialects). The default is
/// `dialect = Rust`, the linear-time subset shared with the `regex` crate, so
/// constructs such as backreferences and lookaround must be opted into:
///
/// ```
/// # use regexity::{regex, Regex};
/// regex!(Doubled, r"(\w)\1", case_insensitive, dialect = Pcre);
/// assert_eq!(Doubled.find("success").unwrap().as_str(), "cc");
/// ```
///
/// # Pinning a backend
///
/// A trailing `force_backend = Name` lowers the matcher through exactly one
/// engine or count lowering named by [`PlanBackend`](https://docs.rs/regexity_macros_impl)
/// instead of letting cost comparison choose one. It is the same testing seam
/// [`RegexBuilder::force_backend`](https://docs.rs/regexity_macros_impl)
/// exposes to a `build.rs`, surfaced here so a test or benchmark that must
/// exercise a *named* engine can declare one inline. Like that seam, it
/// changes which engine answers, never what it answers, and a backend that
/// cannot accept the pattern is not an error: the matcher still compiles
/// through the ordinary decision.
///
/// ```
/// # use regexity::{regex, Regex};
/// regex!(Fields, r"\A(\w+)=(\w+)", force_backend = OnePass);
/// assert!(Fields.is_match("key=value"));
/// ```
///
/// Calibration and conformance tests can instead pin one independently
/// selected operation with `force_operation = <Operation><Backend>`, for
/// example `FindDfa`, `CapturesSpan`, or `CountExactLiteral`. This uses the
/// same operation portfolio as ordinary planning and leaves every other
/// operation unchanged.
///
/// ```
/// # use regexity::{regex, Regex};
/// regex!(
///     DfaFind,
///     r"\A(a)(b)(c)(d)",
///     force_operation = FindDfa
/// );
/// assert_eq!(DfaFind.find("abcd").unwrap().as_str(), "abcd");
/// ```
///
/// Unicode mode is on by default; disable it with the inline `(?-u)` flag or, from a
/// `build.rs`, [`RegexBuilder::unicode`](https://docs.rs/regexity). A custom line
/// terminator is only available via [`RegexBuilder::line_terminator`].
///
/// # Generated API
///
/// The macro defines a zero-sized type `TypeName` implementing the
/// [`regexity::Regex`](https://docs.rs/regexity) trait — bring it into scope with
/// `use regexity::Regex`. Because the type is a unit struct, the matcher value is
/// just its name (`TypeName.is_match(s)`). See the
/// [`regexity` crate docs](https://docs.rs/regexity) for the full search / capture /
/// replace / split API and the supported pattern syntax.
///
/// # Examples
///
/// ```
/// use regexity::{regex, Regex};
///
/// regex!(Kv, r"(?<key>\w+)=(?<val>\w+)");
///
/// // Capture-group references in a replacement template.
/// assert_eq!(Kv.replace_all("a=1, b=2", "${val}:${key}"), "1:a, 2:b");
/// assert_eq!(Kv.replace("a=1", "$2 <- $1"), "1 <- a");
///
/// regex!(Ws, r"\s+");
/// assert_eq!(Ws.split("one two\tthree").collect::<Vec<_>>(), ["one", "two", "three"]);
///
/// // Flags as bare identifiers.
/// regex!(Greeting, r"hello|hi", case_insensitive);
/// assert!(Greeting.is_match("Oh HI"));
/// ```
#[proc_macro]
pub fn regex(input: TokenStream) -> TokenStream {
    regex_impl(input.into()).into()
}

/// The body of [`regex!`](regex), over `proc_macro2` tokens so it is callable
/// outside a macro expansion.
fn regex_impl(input: TokenStream2) -> TokenStream2 {
    let declaration = match syn::parse2::<MacroInput>(input) {
        Ok(parsed) => parsed,
        Err(e) => return e.to_compile_error(),
    };
    let builder = match configure(&declaration) {
        Ok(builder) => builder,
        Err(ts) => return ts,
    };
    match builder.build() {
        Ok(ts) => ts,
        Err(e) => compile_error_at(
            blame(&e, declaration.pattern.span()),
            &format!("regex compile error: {e}"),
        ),
    }
}

/// Turn one parsed declaration into the builder that compiles it.
///
/// Shared by [`regex!`](regex) and [`regexes!`](regexes) so that a member of a
/// batch is configured by the same code, from the same grammar, as the same
/// declaration written on its own -- which is what makes a one-member batch and
/// a lone `regex!` the same compilation rather than two that merely agree.
fn configure(declaration: &MacroInput) -> Result<RegexBuilder, TokenStream2> {
    let MacroInput {
        attrs,
        vis,
        name,
        pattern,
        flags,
        dialect,
        force_backend,
        force_operation,
    } = declaration;
    let mut builder = RegexBuilder::new(name.to_string(), pattern.value())
        .visibility(quote! { #vis })
        .attributes(quote! { #( #attrs )* });
    if let Some(ident) = dialect {
        builder = builder.dialect(resolve_dialect(ident).map_err(|e| e.to_compile_error())?);
    }
    if let Some(ident) = force_backend {
        builder =
            builder.force_backend(resolve_forced_backend(ident).map_err(|e| e.to_compile_error())?);
    }
    if let Some(ident) = force_operation {
        let (operation, backend) =
            resolve_forced_operation(ident).map_err(|e| e.to_compile_error())?;
        builder = builder.force_operation_backend(operation, backend);
    }
    for flag in flags {
        builder = apply_flag(builder, flag).map_err(|e| e.to_compile_error())?;
    }
    Ok(builder)
}

/// Where a rejected pattern's diagnostic should point.
///
/// A [`CompileErrorKind::Parse`] error is a complaint about the pattern text --
/// it even carries a character offset -- so it belongs on the string literal,
/// where the reader can see what was written. Everything else is a complaint
/// about the invocation as a whole (a flag that is not allowed here, a
/// combination of options that cannot be honoured) and belongs at the call
/// site, which is what `Span::call_site` gives.
fn blame(error: &CompileError, pattern: Span) -> Span {
    if error.kind() == CompileErrorKind::Parse {
        pattern
    } else {
        Span::call_site()
    }
}

/// A `compile_error!` invocation carrying `span`, so `rustc` underlines the
/// offending source rather than the whole macro call.
fn compile_error_at(span: Span, message: &str) -> TokenStream2 {
    quote_spanned! { span => ::core::compile_error!(#message); }
}

/// Several [`regex!`] declarations, separated by `;`.
struct BatchInput {
    declarations: Vec<MacroInput>,
}

impl Parse for BatchInput {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let declarations: Punctuated<MacroInput, Token![;]> =
            input.parse_terminated(MacroInput::parse, Token![;])?;
        Ok(Self {
            declarations: declarations.into_iter().collect(),
        })
    }
}

/// Generate several dedicated matcher types at compile time, as one batch.
///
/// # Syntax
///
/// ```text
/// regexes! {
///     [#[attr]...] [vis] TypeName, "pattern" [, flag, ...];
///     [#[attr]...] [vis] TypeName, "pattern" [, flag, ...];
/// }
/// ```
///
/// Each declaration is exactly a [`regex!`] invocation without the macro name:
/// same visibility, same attributes, same flags, same `dialect = Name`. They are
/// separated by `;`, and the last one may keep or drop its separator. Every
/// member is configured *independently* — this is not
/// [`regex_set!`](regex_set), which applies one option profile to every pattern
/// it holds:
///
/// ```
/// use regexity::{regexes, Regex};
///
/// regexes! {
///     pub Ident, r"[A-Za-z_][A-Za-z0-9_]*";
///     Greeting, r"hello|hi", case_insensitive;
///     Doubled, r"(\w)\1", dialect = Pcre;
/// }
///
/// assert!(Ident.is_match("some_name"));
/// assert!(Greeting.is_match("Oh HI"));
/// assert_eq!(Doubled.find("success").unwrap().as_str(), "cc");
/// ```
///
/// # What a batch is, and is not
///
/// It is the same matchers. Every generated type is what the same declaration
/// written on its own would have produced: the same [`Regex`] or byte-regex
/// implementation, the same captures, `find`/`count`, replacement and optional
/// `push` surfaces, and no dependence on its siblings at run time. Batching
/// changes nothing a caller can observe — a member is usable without ever
/// naming the others, and a one-member batch generates what `regex!` generates.
///
/// What it buys is that the compiler sees every member's plan before it lowers
/// any of them, so an immutable artifact two members would each have emitted a
/// copy of — today, a DFA transition table — is emitted once and shared. That
/// is a code-size decision made on byte-identical data; it is not a combined
/// scan. For one search answering *which* of several patterns matched, use
/// [`regex_set!`](regex_set).
///
/// # Diagnostics
///
/// A rejected pattern is reported against the declaration that wrote it, on the
/// span of its own string literal, and nothing else in the batch is emitted —
/// so one bad expression produces one error rather than a cascade from
/// half-generated siblings.
///
/// # Examples
///
/// Members carry their own modes, so a byte matcher and a text matcher can be
/// declared together:
///
/// ```
/// use regexity::{bytes, regexes, Regex};
///
/// regexes! {
///     Words, r"\w+";
///     Raw, r"(?-u)[\x80-\xff]+", bytes;
/// }
///
/// assert_eq!(Words.find("hello there").unwrap().as_str(), "hello");
/// assert!(bytes::Regex::is_match(&Raw, &[0xff, 0xfe]));
/// ```
///
/// [`Regex`]: ../regexity/trait.Regex.html
#[proc_macro]
pub fn regexes(input: TokenStream) -> TokenStream {
    regexes_impl(input.into()).into()
}

/// The body of [`regexes!`](regexes), over `proc_macro2` tokens so it is
/// callable outside a macro expansion.
fn regexes_impl(input: TokenStream2) -> TokenStream2 {
    let BatchInput { declarations } = match syn::parse2::<BatchInput>(input) {
        Ok(parsed) => parsed,
        Err(e) => return e.to_compile_error(),
    };

    let mut batch = RegexBatchBuilder::new();
    for declaration in &declarations {
        match configure(declaration) {
            Ok(builder) => batch = batch.member(builder),
            Err(ts) => return ts,
        }
    }
    match batch.build() {
        Ok(ts) => ts,
        Err(e) => {
            // The builder knows *which* member failed but holds no spans; the
            // declarations are here and hold nothing else. Putting the two
            // together is what points `rustc` at the pattern the author wrote
            // rather than at the whole invocation.
            let span = declarations
                .get(e.index())
                .map_or_else(Span::call_site, |declaration| {
                    blame(e.error(), declaration.pattern.span())
                });
            compile_error_at(span, &format!("regexes compile error: {e}"))
        }
    }
}

struct RegexSetInput {
    attrs: Vec<Attribute>,
    vis: Visibility,
    name: Ident,
    patterns: Vec<LitStr>,
    flags: Vec<Ident>,
    dialect: Option<Ident>,
}

impl Parse for RegexSetInput {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let attrs = input.call(Attribute::parse_outer)?;
        let vis: Visibility = input.parse()?;
        let name: Ident = input.parse()?;
        input.parse::<Token![,]>()?;
        // The patterns are a bracketed, comma-separated list of string literals.
        let content;
        bracketed!(content in input);
        let patterns: Punctuated<LitStr, Token![,]> =
            content.parse_terminated(syn::parse::ParseBuffer::parse::<LitStr>, Token![,])?;
        // Trailing flags and an optional `dialect = Name`, applied to every pattern.
        let TrailingArgs {
            flags,
            dialect,
            force_backend,
            force_operation,
        } = parse_trailing_args(input)?;
        // A set is one combined automaton over every member, so there is no
        // per-member backend to pin; `RegexSetBuilder` has no counterpart to
        // `RegexBuilder::force_backend` and silently ignoring the request
        // would be worse than refusing it.
        if let Some(ident) = force_backend {
            return Err(syn::Error::new(
                ident.span(),
                "`force_backend` is not available for a regex set",
            ));
        }
        if let Some(ident) = force_operation {
            return Err(syn::Error::new(
                ident.span(),
                "`force_operation` is not available for a regex set",
            ));
        }
        Ok(Self {
            attrs,
            vis,
            name,
            patterns: patterns.into_iter().collect(),
            flags,
            dialect,
        })
    }
}

/// Apply a flag identifier (named like a `RegexSetBuilder` option) to `builder`.
fn apply_set_flag(builder: RegexSetBuilder, flag: &Ident) -> Result<RegexSetBuilder, syn::Error> {
    Ok(match flag.to_string().as_str() {
        "case_insensitive" => builder.case_insensitive(true),
        "multi_line" => builder.multi_line(true),
        "dot_matches_new_line" => builder.dot_matches_new_line(true),
        "ignore_whitespace" => builder.ignore_whitespace(true),
        "swap_greed" => builder.swap_greed(true),
        "crlf" => builder.crlf(true),
        "right_to_left" => builder.right_to_left(true),
        "ecma_script" =>
        {
            #[expect(
                deprecated,
                reason = "the flag is deprecated but still supported, so it must keep working and stay tested"
            )]
            builder.ecma_script(true)
        }
        "octal" => builder.octal(true),
        "bytes" => builder.bytes(true),
        "push" => {
            return Err(syn::Error::new(
                flag.span(),
                "`push` is not available on `regex_set!`: a set answers which of \
                 its patterns matched, and the set scan drives its components \
                 itself rather than through a window, so there is no single \
                 match to hold back or report. Use a separate \
                 `regex!(.., push)` matcher per pattern and combine the results",
            ));
        }
        other => {
            return Err(syn::Error::new(
                flag.span(),
                format!(
                    "unknown regex flag `{other}`; expected one of: case_insensitive, \
                     multi_line, dot_matches_new_line, ignore_whitespace, swap_greed, crlf, \
                     right_to_left, ecma_script, octal, bytes"
                ),
            ));
        }
    })
}

/// Generate a dedicated [`RegexSet`](https://docs.rs/regexity) matcher type at
/// compile time.
///
/// # Syntax
///
/// ```text
/// regex_set!([#[attr]...] [vis] TypeName, ["pattern1", "pattern2", ...] [, flag, ...]);
/// ```
///
/// `TypeName` is the generated zero-sized set type, followed by a bracketed list of
/// pattern string literals, then zero or more flag identifiers applied to **every**
/// pattern in the set.
///
/// As with [`regex!`], the generated type is **private by default**, accepts an
/// optional leading visibility, and forwards any outer attributes onto itself.
///
/// # Flags
///
/// The same flag identifiers as [`regex!`]: `case_insensitive`, `multi_line`,
/// `dot_matches_new_line`, `ignore_whitespace`, `swap_greed`, `crlf`,
/// `right_to_left`, `ecma_script`, and `octal`. They apply uniformly to all
/// patterns.
///
/// # Generated API
///
/// `TypeName` implements the [`regexity::RegexSet`](https://docs.rs/regexity) trait —
/// bring it into scope with `use regexity::RegexSet`. A set reports, in one call,
/// whether **any** pattern matches (`is_match`) or **which** patterns match
/// (`matches`, returning a
/// [`SetMatches`](https://docs.rs/regexity)); it does not report match positions
/// (use individual [`regex!`] matchers for that).
///
/// # Examples
///
/// ```
/// use regexity::{regex_set, RegexSet};
///
/// regex_set!(Kinds, [r"^\d+$", r"^[a-z]+$", r"\bfoo\b"]);
///
/// let m = Kinds.matches("foo");
/// assert!(m.matched(1));                          // all lowercase
/// assert!(m.matched(2));                          // contains `foo`
/// assert!(!m.matched(0));                         // not all digits
/// assert_eq!(m.iter().collect::<Vec<_>>(), [1, 2]);
///
/// assert!(Kinds.is_match("123"));                 // any pattern matches?
/// assert!(!Kinds.is_match("FOO!"));
///
/// // Flags apply to every pattern.
/// regex_set!(Names, ["alice", "bob"], case_insensitive);
/// assert!(Names.is_match("Hello ALICE"));
/// ```
///
/// The same trailing flags as [`regex!`] are accepted, as is a
/// `dialect = Name` selector, which likewise applies to every pattern in the
/// set; see the [crate-level docs](crate#dialects).
///
/// The one exception is `push`. A set answers *which of its patterns matched*,
/// and it drives its components from its own scan loop rather than through a
/// window, so there is no single match for it to hold back or report
/// incrementally. Pushing a set is therefore a compile error rather than a
/// silently missing method; to match a stream against several patterns, use one
/// `regex!(.., push)` matcher per pattern and combine the results.
///
/// ```
/// # use regexity::{regex_set, RegexSet};
/// regex_set!(Tags, [r"(?<=<)\w+", r"\w+(?=>)"], dialect = DotNet);
/// assert!(Tags.is_match("<span>"));
/// ```
#[proc_macro]
pub fn regex_set(input: TokenStream) -> TokenStream {
    regex_set_impl(input.into()).into()
}

/// The body of [`regex_set!`](regex_set), over `proc_macro2` tokens so it is
/// callable outside a macro expansion.
fn regex_set_impl(input: TokenStream2) -> TokenStream2 {
    let RegexSetInput {
        attrs,
        vis,
        name,
        patterns,
        flags,
        dialect,
    } = match syn::parse2::<RegexSetInput>(input) {
        Ok(parsed) => parsed,
        Err(e) => return e.to_compile_error(),
    };

    let pats: Vec<String> = patterns.iter().map(LitStr::value).collect();
    // Configuring the builder is done through a closure because the error path
    // needs to do it a second time, one pattern at a time; see below.
    let configure = |pats: Vec<String>| -> Result<RegexSetBuilder, TokenStream2> {
        let mut builder = RegexSetBuilder::new(name.to_string(), pats)
            .visibility(quote! { #vis })
            .attributes(quote! { #( #attrs )* });
        if let Some(ident) = &dialect {
            builder = builder.dialect(resolve_dialect(ident).map_err(|e| e.to_compile_error())?);
        }
        for flag in &flags {
            builder = apply_set_flag(builder, flag).map_err(|e| e.to_compile_error())?;
        }
        Ok(builder)
    };
    let builder = match configure(pats.clone()) {
        Ok(builder) => builder,
        Err(ts) => return ts,
    };
    match builder.build() {
        Ok(ts) => ts,
        Err(e) => {
            // A set's builder reports *that* a pattern was rejected, not which
            // one, so the offending literal has to be found by re-running the
            // build over each pattern alone -- cheap, because it only happens on
            // the way to failing the compile. Only a parse error is worth
            // attributing: an options error fails for every pattern equally, and
            // pinning it on the first one would name an innocent literal.
            let culprit = (e.kind() == CompileErrorKind::Parse)
                .then(|| {
                    patterns.iter().zip(&pats).find_map(|(lit, pat)| {
                        let alone = configure(vec![pat.clone()]).ok()?;
                        alone.build().is_err().then(|| lit.span())
                    })
                })
                .flatten()
                .unwrap_or_else(Span::call_site);
            compile_error_at(culprit, &format!("regex_set compile error: {e}"))
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::panic, clippy::unwrap_used, reason = "test code")]

    use quote::quote;

    use super::{TokenStream2, regex_impl, regex_set_impl, regexes_impl};

    /// Every flag identifier both macros accept.
    const FLAGS: &[&str] = &[
        "case_insensitive",
        "multi_line",
        "dot_matches_new_line",
        "ignore_whitespace",
        "swap_greed",
        "crlf",
        "right_to_left",
        "ecma_script",
        "octal",
        "bytes",
    ];

    /// The rendered expansion, for substring assertions.
    fn render(ts: &TokenStream2) -> String {
        ts.to_string()
    }

    #[track_caller]
    fn assert_expands(ts: &TokenStream2) {
        let s = render(ts);
        assert!(
            !s.contains("compile_error"),
            "expected a successful expansion, got: {s}"
        );
        assert!(!s.is_empty(), "expansion is empty");
    }

    #[track_caller]
    fn assert_error(ts: &TokenStream2, needle: &str) {
        let s = render(ts);
        assert!(
            s.contains("compile_error"),
            "expected a compile error, got: {s}"
        );
        assert!(s.contains(needle), "expected `{needle}` in: {s}");
    }

    #[test]
    fn regex_expands_a_valid_pattern() {
        assert_expands(&regex_impl(quote! { Digits, r"\d+" }));
        assert_expands(&regex_impl(quote! { Digits, r"\d+", }));
        assert_expands(&regex_impl(quote! { Tag, r"(?<=<)\w+", dialect = DotNet }));
    }

    #[test]
    fn regex_accepts_every_flag_identifier() {
        for flag in FLAGS {
            let flag = syn::Ident::new(flag, proc_macro2::Span::call_site());
            let out = regex_impl(quote! { T, r"a+", #flag });
            assert!(
                !render(&out).contains("unknown regex flag"),
                "flag `{flag}` was rejected"
            );
        }
    }

    #[test]
    fn regex_set_accepts_every_flag_identifier() {
        for flag in FLAGS {
            let flag = syn::Ident::new(flag, proc_macro2::Span::call_site());
            let out = regex_set_impl(quote! { S, [r"a+", r"b+"], #flag });
            assert!(
                !render(&out).contains("unknown regex flag"),
                "flag `{flag}` was rejected"
            );
        }
    }

    /// `push` is refused for sets, but it has to be refused *with a reason*. The
    /// generic "unknown regex flag" arm would be a silent exclusion: the flag is
    /// perfectly real, it just cannot mean anything for a set.
    #[test]
    fn regex_set_rejects_push_and_says_why() {
        let out = render(&regex_set_impl(quote! { S, [r"a+", r"b+"], push }));
        assert!(
            !out.contains("unknown regex flag"),
            "`push` should not be reported as unknown: {out}"
        );
        assert!(
            out.contains("not available on") && out.contains("regex_set"),
            "the error should name the reason: {out}"
        );
        // The same flag on a single pattern still compiles, so the refusal is
        // about sets and has not leaked onto `regex!`.
        assert!(
            !render(&regex_impl(quote! { T, r"\d{4}", push })).contains("compile error"),
            "`push` should still work on a single bounded pattern"
        );
    }

    #[test]
    fn generated_type_is_private_by_default_and_takes_a_visibility() {
        for (input, expect) in [
            (quote! { T, r"a+" }, "struct T"),
            (quote! { pub T, r"a+" }, "pub struct T"),
            (quote! { pub(crate) T, r"a+" }, "pub (crate) struct T"),
        ] {
            let out = render(&regex_impl(input));
            assert!(out.contains(expect), "expected `{expect}` in: {out}");
        }
        // Private is the default, so no visibility keyword may precede the type.
        assert!(!render(&regex_impl(quote! { T, r"a+" })).contains("pub struct T"));
    }

    #[test]
    fn generated_type_carries_forwarded_attributes() {
        let out = render(&regex_impl(
            quote! { #[derive(Clone)] #[doc = "hi"] pub T, r"a+" },
        ));
        assert!(out.contains("derive (Clone)"), "missing derive in: {out}");
        assert!(out.contains("doc = \"hi\""), "missing doc attr in: {out}");
        // Attributes attach to the type, not to the generated module.
        let struct_at = out.find("struct T").expect("no struct");
        let derive_at = out.find("derive (Clone)").expect("no derive");
        assert!(
            derive_at < struct_at,
            "derive must precede the struct: {out}"
        );
    }

    #[test]
    fn regex_set_takes_a_visibility_and_attributes() {
        let out = render(&regex_set_impl(
            quote! { #[derive(Clone)] pub(crate) S, [r"a+", r"b+"] },
        ));
        assert!(out.contains("pub (crate) struct S"), "bad vis in: {out}");
        assert!(out.contains("derive (Clone)"), "missing derive in: {out}");
        assert!(
            !render(&regex_set_impl(quote! { S, [r"a+"] })).contains("pub struct S"),
            "sets must be private by default"
        );
    }

    #[test]
    fn regex_reports_a_malformed_invocation() {
        assert_error(&regex_impl(quote! {}), "compile_error");
        assert_error(&regex_impl(quote! { Missing }), "compile_error");
        assert_error(
            &regex_impl(quote! { T, r"a", dialect = Pcre, dialect = Rust }),
            "more than once",
        );
    }

    /// P7/T1: the forcing seam `RegexBuilder::force_backend` exposes, reachable
    /// from a declaration so a test or benchmark can pin a named engine.
    #[test]
    fn regex_expands_a_forced_backend() {
        assert_expands(&regex_impl(
            quote! { Forced, r"\A(a)(b)", force_backend = OnePass },
        ));
        assert_expands(&regex_impl(
            quote! { Forced, r"a[0-9]+b", case_insensitive, force_backend = Nfa, dialect = Rust },
        ));
        // A backend that cannot take the pattern is not an error: the matcher
        // still compiles, through the ordinary decision.
        assert_expands(&regex_impl(
            quote! { Forced, r"(a)(b)", force_backend = Dfa },
        ));
    }

    #[test]
    fn regex_reports_an_unknown_or_repeated_forced_backend() {
        assert_error(
            &regex_impl(quote! { T, r"a", force_backend = Quantum }),
            "unknown regex backend",
        );
        assert_error(
            &regex_impl(quote! { T, r"a", force_backend = Nfa, force_backend = Dfa }),
            "`force_backend` given more than once",
        );
    }

    #[test]
    fn regex_expands_operation_scoped_forcing() {
        for operation in [
            quote! { IsMatchOnePass },
            quote! { FindDfa },
            quote! { CapturesSpan },
            quote! { CountExactLiteral },
            quote! { CountReverseAutomaton },
            quote! { CountNotGenerated },
        ] {
            assert_expands(&regex_impl(
                quote! { ForcedOperation, r"\A(a)(b)", force_operation = #operation },
            ));
        }
    }

    #[test]
    fn regex_reports_an_unknown_or_repeated_forced_operation() {
        assert_error(
            &regex_impl(quote! { T, r"a", force_operation = CountQuantum }),
            "unknown forced operation",
        );
        assert_error(
            &regex_impl(
                quote! { T, r"a", force_operation = FindDfa, force_operation = CapturesSpan },
            ),
            "`force_operation` given more than once",
        );
    }

    #[test]
    fn a_regex_set_refuses_a_forced_backend_rather_than_ignoring_it() {
        assert_error(
            &regex_set_impl(quote! { S, [r"a"], force_backend = Nfa }),
            "`force_backend` is not available for a regex set",
        );
    }

    #[test]
    fn a_regex_set_refuses_operation_scoped_forcing() {
        assert_error(
            &regex_set_impl(quote! { S, [r"a"], force_operation = FindDfa }),
            "`force_operation` is not available for a regex set",
        );
    }

    #[test]
    fn regex_reports_an_unknown_dialect_and_flag() {
        assert_error(
            &regex_impl(quote! { T, r"a", dialect = Klingon }),
            "unknown regex dialect",
        );
        assert_error(&regex_impl(quote! { T, r"a", loud }), "unknown regex flag");
    }

    #[test]
    fn regex_reports_a_pattern_that_does_not_compile() {
        assert_error(&regex_impl(quote! { T, r"a(" }), "regex compile error");
    }

    #[test]
    fn regex_set_expands_and_reports_its_own_errors() {
        assert_expands(&regex_set_impl(quote! { S, [r"a+", r"b+"] }));
        assert_expands(&regex_set_impl(quote! { S, [r"a+",] }));
        assert_expands(&regex_set_impl(
            quote! { S, [r"(?<=<)\w+"], dialect = DotNet },
        ));
        assert_error(&regex_set_impl(quote! { S }), "compile_error");
        assert_error(
            &regex_set_impl(quote! { S, [r"a"], dialect = Klingon }),
            "unknown regex dialect",
        );
        assert_error(
            &regex_set_impl(quote! { S, [r"a"], loud }),
            "unknown regex flag",
        );
        assert_error(
            &regex_set_impl(quote! { S, [r"a("] }),
            "regex_set compile error",
        );
        assert_error(
            &regex_set_impl(quote! { S, [r"a"], dialect = Pcre, dialect = Rust }),
            "more than once",
        );
    }

    /// A batch of one is the same compilation as the lone declaration.
    ///
    /// This is the property that makes `regexes!` safe to reach for: an author
    /// who wraps a declaration in a batch, or lifts one out of it, must not
    /// have to re-check what the matcher does. Token equality is the strongest
    /// available statement of that -- not "equivalent", the same code.
    #[test]
    fn a_batch_of_one_expands_to_exactly_what_regex_expands_to() {
        for decl in [
            quote! { Digits, r"\d+" },
            quote! { pub Word, r"\w+", case_insensitive },
            quote! { #[derive(Clone)] pub(crate) Tag, r"(?<=<)\w+", dialect = DotNet },
        ] {
            let alone = render(&regex_impl(decl.clone()));
            let batched = render(&regexes_impl(decl.clone()));
            assert_eq!(batched, alone, "for `{decl}`");
        }
    }

    /// The separator is `;`, and a trailing one is optional.
    #[test]
    fn regexes_parses_semicolon_separated_declarations() {
        for input in [
            quote! { A, r"a+"; B, r"b+" },
            quote! { A, r"a+"; B, r"b+"; },
            quote! { A, r"a+",; B, r"b+", },
        ] {
            let out = regexes_impl(input.clone());
            assert_expands(&out);
            let s = render(&out);
            for name in ["A", "B"] {
                assert!(s.contains(&format!("struct {name}")), "for `{input}`");
            }
        }
    }

    /// Each member carries its own visibility, attributes, flags and dialect --
    /// the whole point of a batch over a set.
    #[test]
    fn regexes_configures_every_member_independently() {
        let out = regexes_impl(quote! {
            pub Loud, r"hi", case_insensitive;
            #[derive(Clone)] Raw, r"(?-u)[\x80-\xff]", bytes;
            Tag, r"(?<=<)\w+", dialect = DotNet;
        });
        assert_expands(&out);
        let s = render(&out);
        assert!(s.contains("pub struct Loud"), "visibility is kept: {s}");
        assert!(s.contains("derive (Clone)"), "attributes are kept: {s}");
        assert!(s.contains("struct Raw"));
        assert!(s.contains("struct Tag"));
    }

    /// An empty batch is legal and generates nothing, so a macro fed by another
    /// macro need not special-case having produced no declarations.
    #[test]
    fn regexes_accepts_an_empty_batch() {
        assert!(render(&regexes_impl(quote! {})).is_empty());
    }

    /// A bad member is reported as *that* member, not as the batch.
    #[test]
    fn regexes_blames_the_offending_member() {
        assert_error(
            &regexes_impl(quote! { Ok1, r"a+"; Bad, r"a("; Ok2, r"b+" }),
            "regexes compile error",
        );
        assert_error(&regexes_impl(quote! { Ok1, r"a+"; Bad, r"a(" }), "`Bad`");
        assert_error(&regexes_impl(quote! { Ok1, r"a+"; Bad, r"a(" }), "member 1");
        assert_error(
            &regexes_impl(quote! { A, r"a", loud; B, r"b" }),
            "unknown regex flag",
        );
        assert_error(
            &regexes_impl(quote! { A, r"a", dialect = Klingon }),
            "unknown regex dialect",
        );
        assert_error(&regexes_impl(quote! { A r"a" }), "compile_error");
    }

    /// Two members whose patterns compile to the same DFA emit its tables once.
    ///
    /// The observable trace of that in the expansion is the batch module: it is
    /// generated only when something is actually shared, so its presence *is*
    /// the assertion that sharing happened, and its absence for two unrelated
    /// patterns is the assertion that it is not generated gratuitously.
    #[test]
    fn regexes_shares_identical_artifacts_between_members() {
        let duplicated = render(&regexes_impl(quote! {
            A, r"(?:a|aa){16,32}b";
            B, r"(?:a|aa){16,32}b";
        }));
        assert!(
            duplicated.contains("__regexity_shared_dfa_0"),
            "expected a shared table module: {duplicated}"
        );
        // Both members still exist, and both are re-exported to the caller.
        assert!(duplicated.contains("struct A") && duplicated.contains("struct B"));
    }
}
