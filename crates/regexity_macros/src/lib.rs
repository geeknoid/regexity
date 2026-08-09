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
use regexity_macros_impl::{CompileError, CompileErrorKind, RegexBuilder, RegexSetBuilder};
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
}

impl Parse for MacroInput {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let attrs = input.call(Attribute::parse_outer)?;
        let vis: Visibility = input.parse()?;
        let name: Ident = input.parse()?;
        input.parse::<Token![,]>()?;
        let pattern: LitStr = input.parse()?;
        let TrailingArgs { flags, dialect } = parse_trailing_args(input)?;
        Ok(Self {
            attrs,
            vis,
            name,
            pattern,
            flags,
            dialect,
        })
    }
}

/// The trailing arguments shared by `regex!` and `regex_set!`: bare flag
/// identifiers, plus at most one `dialect = Name`.
struct TrailingArgs {
    flags: Vec<Ident>,
    dialect: Option<Ident>,
}

/// Parse `, flag, ..., dialect = Name` after the pattern.
///
/// `dialect` is key-value rather than a bare identifier because it selects one
/// of several values instead of switching a single thing on, which also keeps
/// dialect names out of the flag namespace.
fn parse_trailing_args(input: ParseStream) -> syn::Result<TrailingArgs> {
    let mut flags = Vec::new();
    let mut dialect: Option<Ident> = None;
    while input.parse::<Token![,]>().is_ok() {
        if input.is_empty() {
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
        } else {
            flags.push(ident);
        }
    }
    Ok(TrailingArgs { flags, dialect })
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
/// assert_eq!(Doubled.find("bIgGest").unwrap().as_str(), "gG");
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
    let MacroInput {
        attrs,
        vis,
        name,
        pattern,
        flags,
        dialect,
    } = match syn::parse2::<MacroInput>(input) {
        Ok(parsed) => parsed,
        Err(e) => return e.to_compile_error(),
    };

    let mut builder = RegexBuilder::new(name.to_string(), pattern.value())
        .visibility(quote! { #vis })
        .attributes(quote! { #( #attrs )* });
    if let Some(ident) = &dialect {
        match resolve_dialect(ident) {
            Ok(d) => builder = builder.dialect(d),
            Err(e) => return e.to_compile_error(),
        }
    }
    for flag in &flags {
        builder = match apply_flag(builder, flag) {
            Ok(b) => b,
            Err(e) => return e.to_compile_error(),
        };
    }
    match builder.build() {
        Ok(ts) => ts,
        Err(e) => compile_error_at(
            blame(&e, pattern.span()),
            &format!("regex compile error: {e}"),
        ),
    }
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
        let TrailingArgs { flags, dialect } = parse_trailing_args(input)?;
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

    use super::{TokenStream2, regex_impl, regex_set_impl};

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
}
