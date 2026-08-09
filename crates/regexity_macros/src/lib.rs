//! `regexity_macros`: a thin proc-macro wrapper over [`regexity_macros_impl`].
//!
//! Implementation detail of the `regexity` crate; the `regex!` macro is
//! re-exported as `regexity::regex` and should be used from there:
//!
//! ```rust
//! use regexity::{regex, Regex};
//!
//! regex!(Email, r"[a-z0-9._%+-]+@[a-z0-9.-]+\.[a-z]{2,}", case_insensitive);
//!
//! assert!(Email.is_match("a@b.com"));
//! ```
//!
//! The macro shares the exact same codegen pipeline as the `build.rs` workflow.

#![forbid(unsafe_code)]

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
/// terminator is only available via
/// [`RegexBuilder::line_terminator`](regexity_macros_impl::RegexBuilder::line_terminator).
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

use proc_macro::TokenStream;

mod batch_input;
mod diagnostics;
mod expansion;
mod flags;
mod macro_input;
mod regex_set_input;
#[cfg(test)]
mod tests;
mod trailing_args;

use expansion::{regex_impl, regex_set_impl, regexes_impl};
