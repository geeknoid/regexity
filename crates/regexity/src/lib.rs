//! `regexity` compiles **static** regular expressions into **dedicated Rust code**
//! at build time. Instead of parsing and interpreting a pattern at runtime, you give
//! the pattern at compile time — through the [`regex!`] macro or a `build.rs` — and
//! get a purpose-built matcher generated just for it. There is no general regex
//! engine in the hot path, only straight-line Rust the compiler can fully inline and
//! optimize.
//!
//! ```
//! use regexity::{regex, Regex};
//!
//! // Generates a dedicated `Email` matcher at compile time.
//! regex!(Email, r"[a-z0-9._%+-]+@[a-z0-9.-]+\.[a-z]{2,}", case_insensitive);
//!
//! assert!(Email.is_match("contact jane.doe@example.com"));
//! let m = Email.find("write to a@b.io please").unwrap();
//! assert_eq!(m.as_str(), "a@b.io");
//! assert_eq!((m.start(), m.end()), (9, 15)); // byte offsets
//! ```
//!
//! Each generated matcher is a zero-sized unit struct, so the matcher *value* is just
//! its name (`Email`). It implements the [`Regex`] trait, which carries the full
//! search / capture / replace / split API — bring it into scope with
//! `use regexity::Regex`.
//!
//! # Two ways to compile a pattern
//!
//! **The [`regex!`] macro** (default `macros` feature) generates a matcher inline:
//!
//! ```
//! use regexity::{regex, Regex};
//!
//! regex!(Greeting, r"hello|hi|hey", case_insensitive);
//! assert!(Greeting.is_match("Hey there"));
//! ```
//!
//! **A `build.rs`** (the `codegen` feature) compiles patterns to Rust source you
//! `include!`, which is handy for generating many matchers from data:
//!
//! ```
//! # #[cfg(feature = "codegen")]
//! # fn build_script() -> Result<(), regexity::CompileError> {
//! // build.rs
//! use regexity::RegexBuilder;
//!
//! let tokens = RegexBuilder::new("Ident", r"[A-Za-z_][A-Za-z0-9_]*")
//!     .case_insensitive(true)
//!     .build()?;
//!
//! // Write `tokens` (optionally formatted with `prettyplease`) to
//! // `$OUT_DIR/generated.rs`, then `include!` it from your crate.
//! # assert!(tokens.to_string().contains("struct Ident"));
//! # Ok(())
//! # }
//! ```
//!
//! `crates/regexity_codegen_tests` in the repository is that build script,
//! committed and compiled as a workspace member: it generates five matchers,
//! writes them to `$OUT_DIR`, `include!`s them and tests them.
//!
//! Both paths share the exact same compiler ([`RegexBuilder`]); the macro is just a
//! thin front-end over it.
//!
//! # The `Regex` API
//!
//! Every generated matcher implements [`Regex`], whose surface mirrors the
//! [`regex`](https://docs.rs/regex) crate's `Regex`.
//!
//! ## Testing and locating matches
//!
//! ```
//! use regexity::{regex, Regex};
//!
//! regex!(Num, r"\d+");
//!
//! assert!(Num.is_match("year 2024"));            // anywhere in the haystack
//! assert_eq!(Num.count("1 22 333"), 3);          // number of non-overlapping matches
//!
//! let m = Num.find("year 2024").unwrap();        // leftmost match
//! assert_eq!(m.as_str(), "2024");
//! assert_eq!(m.range(), 5..9);
//!
//! // `find_iter` is a lazy iterator over non-overlapping matches.
//! let nums: Vec<&str> = Num.find_iter("1 22 333").map(|m| m.as_str()).collect();
//! assert_eq!(nums, ["1", "22", "333"]);
//! ```
//!
//! ## Capture groups
//!
//! Groups can be numbered (`(...)`, group 0 is the whole match) or named
//! (`(?<name>...)`). [`Captures`] borrows the haystack, so group text is returned
//! without copying.
//!
//! ```
//! use regexity::{regex, Regex};
//!
//! regex!(Date, r"(?<y>\d{4})-(?<m>\d{2})-(?<d>\d{2})");
//!
//! let caps = Date.captures("2024-09-30").unwrap();
//! assert_eq!(caps.get(0).unwrap().as_str(), "2024-09-30"); // whole match
//! assert_eq!(&caps["y"], "2024");                          // by name (panics if absent)
//! assert_eq!(&caps[2], "09");                              // by number
//! assert_eq!(caps.name("d").unwrap().as_str(), "30");
//!
//! // `extract` destructures the explicit groups; `expand` fills a template.
//! let (whole, [y, m, d]) = caps.extract();
//! assert_eq!((whole, y, m, d), ("2024-09-30", "2024", "09", "30"));
//!
//! let mut out = String::new();
//! caps.expand("${d}/${m}/${y}", &mut out);
//! assert_eq!(out, "30/09/2024");
//! ```
//!
//! Iterate captures over a haystack with `captures_iter`, and enumerate group names
//! with `capture_names`:
//!
//! ```
//! use regexity::{regex, Regex};
//!
//! regex!(Kv, r"(?<key>\w+)=(?<val>\w+)");
//!
//! let pairs: Vec<(String, String)> = Kv
//!     .captures_iter("a=1 b=2")
//!     .map(|c| (c["key"].to_string(), c["val"].to_string()))
//!     .collect();
//! assert_eq!(pairs, [("a".into(), "1".into()), ("b".into(), "2".into())]);
//!
//! let names: Vec<_> = Kv.capture_names().collect();
//! assert_eq!(names, [None, Some("key"), Some("val")]);
//! ```
//!
//! For a hot loop, [`Regex::capture_locations`] provides a reusable buffer so each
//! search avoids allocating a fresh [`Captures`].
//!
//! ## Replace
//!
//! `replace` / `replace_all` / `replacen` take either a template string — with `$N`,
//! `$name`, `${name}`, `$0` (whole match) and `$$` (a literal `$`) — or a
//! `FnMut(&Captures) -> impl AsRef<str>` closure. They return a [`Cow`](alloc::borrow::Cow), borrowing
//! the haystack when nothing is replaced.
//!
//! ```
//! use regexity::{regex, Regex};
//!
//! regex!(Kv, r"(?<key>\w+)=(?<val>\w+)");
//!
//! // Template with named-group references.
//! assert_eq!(Kv.replace_all("a=1, b=2", "${val}:${key}"), "1:a, 2:b");
//!
//! // Closure replacer.
//! let shout = Kv.replace_all("a=1", |c: &regexity::Captures| c["key"].to_uppercase());
//! assert_eq!(shout, "A");
//! ```
//!
//! ## Split
//!
//! `split` / `splitn` are lazy iterators over the substrings between matches.
//!
//! ```
//! use regexity::{regex, Regex};
//!
//! regex!(Ws, r"\s+");
//! let fields: Vec<&str> = Ws.split("one  two\tthree").collect();
//! assert_eq!(fields, ["one", "two", "three"]);
//! ```
//!
//! # Regex sets
//!
//! A [`RegexSet`] reports, in a single call, **which** of several patterns match a
//! haystack — without scanning once per pattern where a shared literal prefilter
//! applies. Build one with the [`regex_set!`] macro (or [`RegexSetBuilder`]).
//!
//! ```
//! use regexity::{regex_set, RegexSet};
//!
//! regex_set!(Kinds, [r"^\d+$", r"^[a-z]+$", r"\bfoo\b"]);
//!
//! let m = Kinds.matches("foo");
//! assert!(m.matched(1));                 // all lowercase
//! assert!(m.matched(2));                 // contains `foo`
//! assert!(!m.matched(0));                // not all digits
//! assert_eq!(m.iter().collect::<Vec<_>>(), [1, 2]);
//!
//! assert!(Kinds.is_match("123"));        // any pattern matches?
//! ```
//!
//! # Flags and options
//!
//! Flags can be set three ways, with identical effect:
//!
//! * **As [`regex!`] / [`regex_set!`] flag identifiers:**
//!   `regex!(Name, "…", case_insensitive, multi_line)`.
//! * **As [`RegexBuilder`] / [`RegexSetBuilder`] methods:**
//!   `RegexBuilder::new("Name", "…").case_insensitive(true)`.
//! * **As inline flags inside the pattern:** `(?i)…`, `(?im)…`, `(?i:…)`, `(?-i:…)`.
//!
//! | Flag / method | Inline | Meaning |
//! |---|---|---|
//! | `case_insensitive` | `i` | ASCII/Unicode case-insensitive matching. |
//! | `multi_line` | `m` | `^` and `$` match at line boundaries, not just string ends. |
//! | `dot_matches_new_line` | `s` | `.` also matches the line terminator. |
//! | `ignore_whitespace` | `x` | Ignore unescaped whitespace; allow `#` line comments (verbose mode). |
//! | `swap_greed` | `U` | Swap greedy and lazy: `a+` becomes lazy, `a+?` greedy. |
//! | `crlf` | `R` | Treat `\r\n` as a line terminator for `^`/`$`/`.`. |
//! | `unicode` (default on) | `u` | Unicode `\w \d \s \b` and case-folding; `(?-u)` switches to ASCII. |
//! | — | `n` | Explicit capture: a bare `(…)` does not capture, so only named groups take a number. `DotNet` and `Pcre` only. |
//! | `octal` | — | Parse octal escapes such as `\141` (off by default). |
//! | `line_terminator(u8)` | — | Use a custom single byte as the line terminator (builder only). |
//! | `right_to_left` | — | Match from right to left (.NET semantics). |
//! | `bytes` | — | Search `&[u8]` haystacks that need not be valid UTF-8; see [`bytes`]. |
//! | `ecma_script` (deprecated) | — | ASCII `\w \d \s \b`. Use `dialect = JavaScript` instead; see below. |
//!
//! **Inline flags are scoped to the enclosing group.** A bare `(?i)` applies from
//! where it appears to the end of the group containing it, crossing `|` into that
//! group's later branches but stopping at its `)` — so `(a(?i)b)c` matches `aBc`
//! but not `aBC`, and `(a(?i)b|c)` matches `C`. Written outside any group, it
//! applies to the rest of the pattern. The `(?i:…)` form scopes to its own body,
//! as its parentheses suggest. This matches every dialect the crate models.
//!
//! `n` is the one inline flag that is not available everywhere: only the
//! `DotNet` and `Pcre` dialects have it, and in the other five it is a compile
//! error rather than a no-op, because ignoring it would shift every capture
//! number in the pattern. Under it `(?n)(a)(?<x>b)` has one capture group, `x`,
//! at index 1.
//!
//! `unicode` and `line_terminator` are not [`regex!`] flag identifiers: disable
//! Unicode with the inline `(?-u)` or the builder, and set a line terminator with the
//! builder's `line_terminator` method.
//!
//! `ecma_script` is **deprecated**: [`Dialect::JavaScript`] subsumes it and models
//! the rest of the dialect too. The two are not interchangeable, so migrating is
//! not purely mechanical — the dialect additionally rejects `\A`, `\z` and `\Z`,
//! which JavaScript does not have. A pattern that needs those anchors *and* ASCII
//! word semantics should use `Dialect::Rust` with `unicode(false)` instead.
//!
//! ```
//! use regexity::{regex, Regex};
//!
//! regex!(Word, r"(?i)\bhello\b");        // inline case-insensitive flag
//! assert!(Word.is_match("Oh, HELLO!"));
//!
//! regex!(Ascii, r"(?-u)\w+");            // ASCII \w (Unicode off for this group)
//! assert_eq!(Ascii.find("café").unwrap().as_str(), "caf");
//! ```
//!
//! # Supported syntax
//!
//! The dialect follows .NET / PCRE conventions (with the `regex` crate's Unicode
//! property names also accepted). Unlike the `regex` crate — a finite-automaton
//! engine — `regexity` is a *backtracking* matcher, so it additionally supports
//! backreferences, lookbehind, and conditionals.
//!
//! ## Characters and escapes
//!
//! | Syntax | Matches |
//! |---|---|
//! | `x` | the literal character `x` |
//! | `.` | any character except the line terminator (any character with `s`) |
//! | `\n` `\r` `\t` `\f` `\a` `\e` | newline, return, tab, form feed, bell, escape |
//! | `\v` | vertical tab (U+000B), or the vertical-whitespace class — see below |
//! | `\xFF` | the byte/code point `0xFF` |
//! | `\uFFFF` | a Unicode code point by four-digit hex value |
//! | `\x{1F600}` | a Unicode code point by hex value — `Rust`, `Go`, `Pcre`, `Java` |
//! | `\u{1F600}` | the same, spelled the `u`-flag way — `Rust`, `JavaScript` |
//! | `\cX` | a control character (`\cA` = `0x01`) |
//! | `\141` | an octal escape (requires the `octal` flag) |
//! | `\.` `\*` `\\` … | an escaped metacharacter, matched literally |
//! | `\Q…\E` | every character in the span is literal — `Pcre`, `Java` and `Go` |
//! | `\h` `\H` | horizontal whitespace and its negation — `Pcre` and `Java` |
//! | `\R` | any Unicode newline sequence, `\r\n` included — `Pcre` and `Java` |
//! | `[\b]` | the backspace U+0008, **inside a class only** — `Pcre`, `DotNet`, `Python`, `JavaScript` |
//!
//! The brace-delimited forms are dialect-specific because the engines disagree
//! about which of them exists: .NET and Python read `\x` as *exactly* two hex
//! digits, and neither PCRE2 nor Perl has `\u` at all. Where a dialect matches
//! over UTF-16 — `DotNet`, `Java` and `JavaScript` — an escape naming a lone
//! surrogate such as `\uD800` is accepted and matches nothing, because a Rust
//! `str` cannot hold one; `[\uD800-\uDBFF]` is therefore an empty class rather
//! than a compile error, which is the right answer for a pattern looking for
//! malformed UTF-16 in input that cannot be malformed.
//!
//! **An alphabetic escape that names nothing above is a compile error.** It is
//! never read as the bare letter, so `\h` does not mean `h`. A JavaScript
//! `RegExp` without `u` does read an unknown escape as the letter, but accepting
//! that would be the silent divergence choosing a dialect is meant to prevent —
//! the same reasoning that makes `\A` an error in the `JavaScript` dialect
//! rather than a literal `A`.
//!
//! ### Literal quoting
//!
//! `\Q…\E` makes every character between the two markers literal, including
//! metacharacters, backslashes, and — unlike the rest of the pattern — whitespace
//! and `#` under the `ignore_whitespace` flag. It is a `Pcre` and `Java`
//! construct that RE2 kept, so `Go` has it too; the other four dialects reject
//! it by name, since .NET spells the same idea `Regex.Escape` and Python
//! `re.escape`, and neither the `regex` crate nor JavaScript has it.
//!
//! ```
//! use regexity::{regex, Regex};
//!
//! regex!(Version, r"\Qv1.0.\E\d+", dialect = Pcre);
//! assert!(Version.is_match("v1.0.7"));
//! assert!(!Version.is_match("v1x0y7"));   // the quoted `.`s are literal
//! ```
//!
//! Three corners, each matching PCRE2:
//!
//! - A quantifier after `\E` binds to the **last quoted character only**, so
//!   `\Qab\E+` is `a` followed by `b+`.
//! - An unterminated `\Q` quotes to the end of the pattern.
//! - An `\E` that closes nothing is ignored.
//!
//! Inside a character class `\Q…\E` is a compile error rather than being
//! quoted — PCRE allows it there, `regexity` does not — so `[\Qa.b\E]` must be
//! written `[ab.]`.
//!
//! `\v` is the one escape whose *meaning* differs between engines rather than
//! merely existing or not, so it follows the dialect. Under `Pcre` and `Java` it
//! is the vertical-whitespace class `[\n\x0B\f\r\x85\u{2028}\u{2029}]` and `\V`
//! is its negation; under `Rust`, `Go`, `DotNet`, `JavaScript` and `Python` it is
//! the single character U+000B and `\V` does not exist.
//!
//! ### Whitespace and newline classes
//!
//! `\h` is horizontal whitespace,
//! `[\t \x{a0}\x{1680}\x{180e}\x{2000}-\x{200a}\x{202f}\x{205f}\x{3000}]`,
//! and `\H` its negation. `\R` is any Unicode newline *sequence*: `\r\n` taken
//! as one item, or any one of `\n \x0B \f \r \x{85} \u{2028} \u{2029}`. The
//! pair is **atomic** — `\R` never gives the `\n` back — so `\R\R` does not match
//! `"\r\n"` and neither does `\R\n`.
//!
//! ```
//! use regexity::{regex, Regex};
//!
//! regex!(Indented, r"^\h+\S", dialect = Pcre);
//! assert!(Indented.is_match("\u{3000}x"));   // an ideographic space is horizontal
//! assert!(!Indented.is_match("\nx"));        // a newline is not
//!
//! regex!(OneNewline, r"^\R$", dialect = Pcre);
//! assert!(OneNewline.is_match("\r\n"));      // one item, not two
//! ```
//!
//! `\R` is a sequence rather than a character, so it cannot be a member of a
//! character class; `[\R]` is a compile error, as it is in PCRE2. `\h` and `\H`
//! can (`[\v\h]` is all whitespace).
//!
//! Inside a character class `\b` is the backspace U+0008 rather than a word
//! boundary, which is what PCRE2, .NET, Python and JavaScript all read it as.
//! `Rust`, `Go` and `Java` have no such reading, so `[\b]` stays an error there.
//!
//! ## Character classes
//!
//! | Syntax | Matches |
//! |---|---|
//! | `[abc]` | any of `a`, `b`, `c` |
//! | `[a-z]` | any character in the range |
//! | `[^a-z]` | any character *not* in the class (negated) |
//! | `[a[bc]d]` | a nested class, unioned with the rest |
//! | `[[:alpha:]]` | a POSIX class inside a class |
//! | `[]`, `[^]` | the empty class and its complement — `JavaScript` only |
//! | `\d` `\w` `\s` | digit, word, whitespace (Unicode-aware unless `(?-u)`) |
//! | `\D` `\W` `\S` | the negations of the above |
//!
//! ### Class set operations
//!
//! Set operations inside a class are **dialect-specific**, because the operator
//! characters are ordinary members in dialects that lack them: `[a-z-[aeiou]]`
//! is `a-z` minus the vowels in .NET, but `a-z` plus a literal `-` in the Rust
//! `regex` crate — and both compile. Choosing the wrong reading silently changes
//! what a class matches, so each dialect gets exactly its own.
//!
//! | Syntax | Meaning | Dialects |
//! |---|---|---|
//! | `[a-z&&[^aeiou]]` | intersection | `Rust`, `Java` |
//! | `[a-z--[aeiou]]` | difference | `Rust` |
//! | `[a-g~~c-j]` | symmetric difference | `Rust` |
//! | `[a-z-[aeiou]]` | difference, and must be last in the class | `DotNet` |
//!
//! Nested classes (`[a[bc]d]`) come with the operators, so they too are limited
//! to `Rust` and `Java`. The operators have equal precedence and are
//! left-associative: `[a-e&&c-g--d]` is `((a-e && c-g) -- d)`.
//!
//! ## Unicode properties
//!
//! | Syntax | Matches |
//! |---|---|
//! | `\p{L}`, `\pL`, `\p{Lu}` | a general category (and `\P{…}` for its negation) |
//! | `\p{Uppercase_Letter}`, `\p{Punct}` | a general category by its UCD long or abbreviated alias |
//! | `\p{IsGreek}` | a named Unicode block |
//! | `\p{IsLatin}`, `\p{IsWhite_Space}` | a script or boolean property, `Is`-prefixed |
//! | `\p{Greek}`, `\p{Script=Latin}`, `\p{sc=Latn}` | a script |
//! | `\p{scx=Latin}` | a script extension |
//! | `\p{Emoji}`, `\p{Dash}`, `\p{Math}`, `\p{XID_Start}`, … | a boolean property |
//! | `\p{age=3.0}`, `\p{Age=V3_0}` | assigned in that Unicode version **or earlier** |
//!
//! Scripts, script extensions, boolean properties, and `age` are resolved to
//! code-point ranges at build time, each gated by its own feature (see
//! [crate features](#crate-features)).
//!
//! A `\p{key=value}` with a recognized key (`sc`, `scx`, `age`) but an unknown
//! value is a compile error rather than a pattern that silently never matches.
//!
//! Two dialects add a name space of their own, and it is consulted first because
//! the extra names *collide* with the UCD aliases above: `\p{Punct}` is the
//! Unicode `P` category under every dialect but `Java`, where it is the ASCII
//! punctuation set its `Pattern` javadoc spells out, and `\p{Cntrl}` is `Cc`
//! (which reaches U+009F) everywhere but `Java`, where it stops at U+007F.
//!
//! | Dialect | Extra names |
//! |---|---|
//! | `Pcre` | `\p{XDigit}`, `\p{Blank}`, `\p{Word}` — the **Unicode** POSIX sets, as in Perl |
//! | `Java` | the thirteen US-ASCII POSIX classes, `\p{L1}`, `\p{all}`, `\p{In<Block>}`, `\p{java<Predicate>}` |
//!
//! ## Anchors and boundaries
//!
//! | Syntax | Asserts |
//! |---|---|
//! | `^` | start of string (start of a line with `m`) |
//! | `$` | end of string or before a trailing line terminator (end of a line with `m`) |
//! | `\A` | start of string (always) |
//! | `\z` | end of string (always) |
//! | `\Z` | end of string or before a trailing line terminator |
//! | `\G` | the end of the previous match |
//! | `\b` `\B` | a word boundary / non-boundary (the backspace inside a class) |
//! | `\<` `\>` | the start / end of a word — `Rust` only, a literal `<`/`>` elsewhere |
//! | `\K` | reset the **reported** start of the match to here — `Pcre` only |
//!
//! ### `\K`
//!
//! `\K` keeps the text before it out of the reported match without giving it
//! back, which is how a variable-width "look behind" is written in PCRE and
//! Perl. Everything else is unchanged: the capture groups keep their real spans
//! even when those begin before the reported start, the end is where matching
//! actually stopped, and the next search resumes there.
//!
//! ```
//! use regexity::{regex, Regex};
//!
//! regex!(AfterLabel, r"L<(?:[^|>]+\|)?\K/", dialect = Pcre);
//! let m = AfterLabel.find("L<Foo|/bar").unwrap();
//! assert_eq!((m.start(), m.end()), (6, 7));
//! assert_eq!(m.as_str(), "/");
//! ```
//!
//! It is refused inside a lookaround or a conditional's condition, because an
//! assertion's body is matched on its own and then discarded, so a start
//! recorded in there could outlive the branch that set it. PCRE2 has refused it
//! in the same place since 10.38.
//!
//! ## Groups
//!
//! | Syntax | Meaning |
//! |---|---|
//! | `(…)` | a capturing group |
//! | `(?:…)` | a non-capturing group |
//! | `(?<name>…)`, `(?'name'…)`, `(?P<name>…)` | a named capturing group |
//! | `(?>…)` | an atomic group (no backtracking into it) |
//! | `(?i:…)`, `(?-i:…)` | a group with scoped inline flags |
//! | `(?#…)` | a comment (ignored) |
//! | `(?\|…\|…)` | a branch reset: every alternative numbers from the same base — `Pcre` |
//! | `(?2)`, `\g<2>`, `\g'2'` | call capture group 2 as a subroutine — `Pcre` |
//!
//! ### Branch reset
//!
//! Under `(?\|…)` each alternative numbers its capturing groups from the same
//! starting point, so the group that matched is the same group whichever branch
//! it came from, and the group count is the widest alternative's rather than the
//! number of opening parentheses.
//!
//! ```
//! use regexity::{regex, Regex};
//!
//! regex!(Duotone, r"(?|preset\|(\S+)|var\(--duotone--(\S+)\))", dialect = Pcre);
//! assert_eq!(Duotone.captures_len(), 2);   // two parens, one group
//! assert_eq!(Duotone.captures("preset|blue").unwrap().get(1).unwrap().as_str(), "blue");
//! assert_eq!(Duotone.captures("var(--duotone--blue)").unwrap().get(1).unwrap().as_str(), "blue");
//! ```
//!
//! ### Subroutine calls
//!
//! `(?N)` re-matches capture group `N`'s subexpression at the current position,
//! which is how a recursive pattern such as a balanced-bracket matcher is
//! written. Following PCRE2, a call is **atomic** — once it has matched it is
//! never re-entered — and every capture slot it wrote is restored when it
//! returns, so a call cannot change what the groups report.
//!
//! ```
//! use regexity::{regex, Regex};
//!
//! regex!(Balanced, r"^(\((?:[^()]++|(?1))*+\))$", dialect = Pcre);
//! assert!(Balanced.is_match("(a(b(c))d)"));
//! assert!(!Balanced.is_match("(a(b)"));
//! ```
//!
//! Two limits, both of which turn what would be a crash into a reported
//! non-match. A call that re-enters at a position it has already reached fails
//! rather than recursing for ever, which is what makes a nullable group such as
//! `(a?)` safe to call; and a chain of calls deeper than 128 fails rather than
//! exhausting the native stack, since the depth is chosen by the haystack. A
//! call is also refused inside a lookbehind, whose body is matched right to left
//! while the called group is compiled once and shared by every call site.
//!
//! **A capture name may be used only once — except under `DotNet`.** Declaring
//! it twice is a compile error in six of the seven dialects, as it is in PCRE
//! (without `(?J)`, which is unimplemented), Python and JavaScript. .NET gives
//! both declarations the *same number*, so `(?<a>x)(?<a>y)` has one capturing
//! group and the group reports whichever declaration participated last:
//!
//! ```
//! use regexity::{regex, Regex};
//!
//! regex!(Version, r"(?<v>\d+\.\d+)|(?<v>\d+)", dialect = DotNet);
//! assert_eq!(Version.captures_len(), 2);   // the whole match, plus one group
//! assert_eq!(Version.captures("1.5").unwrap().name("v").unwrap().as_str(), "1.5");
//! assert_eq!(Version.captures("7").unwrap().name("v").unwrap().as_str(), "7");
//! ```
//!
//! A backreference to a shared group reads its latest value, so
//! `(?<a>x)(?<a>y)\k<a>` matches `xyy` and not `xyx` — again as in .NET.
//!
//! ## Quantifiers
//!
//! Quantifiers apply to the preceding element. Append `?` for lazy (fewest
//! repetitions); `+` is possessive (no backtracking) in the dialects that have
//! possessive quantifiers, and a *second quantifier* under `Rust` — see below.
//!
//! | Syntax | Repetitions |
//! |---|---|
//! | `a*` | zero or more |
//! | `a+` | one or more |
//! | `a?` | zero or one |
//! | `a{3}` | exactly three |
//! | `a{2,}` | two or more |
//! | `a{2,5}` | between two and five |
//! | `a*?`, `a+?`, `a??` | the lazy forms |
//! | `a*+`, `a++`, `a?+` | the possessive forms — `Pcre`, `Java`, `Python` |
//!
//! **`a++` is not possessive under `Rust`.** The `regex` crate applies the
//! second quantifier to the loop the first produced, so `a++` there is `(?:a+)+`
//! and `^a{2}+$` matches `"aaaa"` — which a possessive reading forbids. `Go`,
//! `DotNet` and `JavaScript` reject the spelling outright, so the three readings
//! are kept apart by the dialect rather than guessed at.
//!
//! ## Lookaround, backreferences, conditionals
//!
//! These are **not available in the default dialect**; see [Dialects](#dialects)
//! below. Select a dialect that offers them, such as `dialect = Pcre`.
//!
//! | Syntax | Meaning |
//! |---|---|
//! | `(?=…)` / `(?!…)` | positive / negative lookahead |
//! | `(?<=…)` / `(?<!…)` | positive / negative lookbehind (variable length supported) |
//! | `\1`, `\k<name>`, `(?P=name)` | a backreference to a captured group |
//! | `(?(id)yes\|no)`, `(?(expr)yes\|no)` | a conditional on a group / lookaround |
//! | `(?>…)`, `a*+` | atomic group / possessive quantifier |
//!
//! ```
//! use regexity::{regex, Regex};
//!
//! regex!(Doubled, r"(\w)\1", dialect = Pcre);   // backreference: a repeated character
//! assert_eq!(Doubled.find("bookkeeper").unwrap().as_str(), "oo");
//!
//! regex!(Price, r"(?<=\$)\d+", dialect = Pcre); // lookbehind: digits after a `$`
//! assert_eq!(Price.find("it is $42").unwrap().as_str(), "42");
//! ```
//!
//! # Dialects
//!
//! Regex syntax is not one language, and a pattern copied from another engine's
//! documentation can be silently valid here but mean something subtly different.
//! To make that explicit, every pattern is compiled against a named [`Dialect`]:
//!
//! ```
//! use regexity::{regex, Regex};
//!
//! regex!(Ident, r"[A-Za-z_]\w*");                     // Dialect::Rust, the default
//! regex!(Word,  r"(?<=\s)\w+", dialect = DotNet);
//! ```
//!
//! On the `build.rs` side the same choice is a builder method:
//!
//! ```no_run
//! # #[cfg(feature = "codegen")]
//! # fn example() -> Result<(), regexity::CompileError> {
//! use regexity::{Dialect, RegexBuilder};
//!
//! let code = RegexBuilder::new("Word", r"(?<=\s)\w+")
//!     .dialect(Dialect::DotNet)
//!     .build()?;
//! # Ok(())
//! # }
//! ```
//!
//! | Dialect | Models | Notes |
//! |---|---|---|
//! | `Rust` (default) | the `regex` crate | Linear time. Rejects backreferences, lookaround, atomic groups, possessive quantifiers, and conditionals. Has class set operations (`&&`, `--`, `~~`), POSIX classes, the directed word boundaries `\<`/`\>`, and reads `a++` as a nested repeat. |
//! | `Go` | Go's `regexp` (RE2) | Linear time, same restrictions as `Rust`, but RE2 has no class set operations and rejects `a++` outright. Has POSIX classes and `\Q…\E` quoting. |
//! | `DotNet` | .NET `Regex` | Adds lookaround (any width), backreferences, conditionals, atomic groups, right-to-left matching, and duplicate capture names sharing one number. No POSIX classes. |
//! | `Pcre` | PCRE2 / Perl | Adds possessive quantifiers and `\Q…\E` quoting; a lookbehind must be bounded width. Has POSIX classes, branch resets `(?\|…)`, subroutine calls `(?N)`, `\K`, `\h`/`\H`, `\R` and the `\g` reference family. |
//! | `JavaScript` | ECMAScript `RegExp` | `\w`, `\d`, `\s` and `\b` are ASCII-only, matching a non-`u` `RegExp`. No `\A`/`\z`/`\Z` and no POSIX classes. `[]` and `[^]` are the empty class and its complement. Lines also end at `\r`, `\u{2028}` and `\u{2029}`. A backreference to a group that did not participate matches the empty string. |
//! | `Python` | Python `re` | Adds atomic groups and possessive quantifiers (both since 3.11). A lookbehind must be a single fixed width; `\Z` means the end of the text. No POSIX classes. `\w`, `\s` and `\b` use Python's own sets. |
//! | `Java` | `java.util.regex` | Adds possessive quantifiers, atomic groups, `\Q…\E` quoting, `\h`/`\H` and `\R`; a lookbehind must be bounded width. Has `&&` but not `--`/`~~`, and no POSIX bracket classes — though `\p{Alnum}` and its twelve siblings are its own ASCII property names. Lines also end at `\r`, `\u{0085}`, `\u{2028}` and `\u{2029}`. |
//!
//! The default is deliberately the *most restrictive* dialect: it is the subset
//! that can always be matched in guaranteed linear time, so the constructs that
//! can cause catastrophic backtracking have to be asked for by name. Every other
//! dialect adds some of those constructs back.
//!
//! The one exception to "more permissive as you move away from `Rust`" is
//! character-class set operations, which are not a capability axis but a
//! *spelling* one: the same text is valid in every dialect and simply means
//! something different, so each dialect gets its own reading (see
//! [Class set operations](#class-set-operations)).
//!
//! Adding backtracking syntax is not the only way dialects differ, though, and
//! the rest is not a simple hierarchy. Two caveats are worth knowing:
//!
//! - **A richer dialect can still be narrower elsewhere.** A JavaScript
//!   `RegExp` has no `\A`, `\z` or `\Z` — it reads each as a literal
//!   character — so `dialect = JavaScript` rejects them rather than silently
//!   meaning something else.
//! - **Some syntax changes meaning rather than availability.** `$` matches
//!   before a trailing line terminator in `DotNet`, `Pcre`, `Python` and
//!   `Java`, but only at the true end in `Rust`, `Go` and `JavaScript`. `\Z`
//!   is the end of the text in `Python` and the end-or-before-a-final-
//!   terminator everywhere it exists. Use `\z` when you mean the true end
//!   regardless of dialect.
//! - **What counts as a line differs.** Most dialects end a line only at the
//!   configured terminator (`\n` unless overridden), but a JavaScript `RegExp`
//!   also ends one at `\r`, `\u{2028}` and `\u{2029}`, and Java adds
//!   `\u{0085}` on top of those. That set decides both what `.` excludes and
//!   where multi-line `^` and `$` may match, so `.` matches `\r` in `Rust` and
//!   `Python` but not in `JavaScript`. Turning on the `crlf` option asks for
//!   `\r\n` pairing explicitly and overrides the dialect's set.
//! - **What counts as a word character differs.** `\w`, `\s` and `\b` follow
//!   UTS#18 in most dialects, are ASCII-only in `JavaScript` (matching a
//!   non-`u` `RegExp`), and in `Python` follow `re`'s own sets: `\w` excludes
//!   combining marks and includes `No`, and `\s` adds `\x1c`–`\x1f`. `\d` is
//!   `Nd` everywhere.
//! - **POSIX bracket classes are not universal.** `[[:alpha:]]` is a class in
//!   `Rust`, `Go` and `Pcre`; in `DotNet`, `JavaScript`, `Python` and `Java` it
//!   is the ordinary set `[:alph]` followed by a literal `]`. Rather than
//!   compile that silently, those dialects reject it.
//! - **A dialect names the language, not a byte-for-byte oracle.** Selecting a
//!   dialect fixes which constructs exist and what the shared ones mean; it
//!   does not promise that every pattern divides every haystack exactly where
//!   the modelled engine does, because a modelled engine is sometimes not
//!   self-consistent. The known instance is `Rust`: on `"bbaa"` the `regex`
//!   crate matches `(?:[ab]??){1,10}a` at `(0, 3)` but `(?:[ab]??)+a` at
//!   `(0, 4)`, though four characters cannot reach a bound of ten and the two
//!   forms therefore differ only in how they compile. `regexity` answers
//!   `(0, 3)` for both, agreeing with Perl and Python. It takes an unbounded
//!   repeat of an empty-able body to reach this; see [`Dialect::Rust`].
//!
//! A construct that the selected dialect does not offer is a compile error that
//! names the dialects which do:
//!
//! ```text
//! error: regex parse error at 5: the backreference `\1` is not part of the Rust
//! dialect (available in the DotNet, Pcre, JavaScript, Python, Java dialects;
//! select one with `dialect = DotNet` in the macro, or
//! `.dialect(Dialect::DotNet)` on the builder)
//! ```
//!
//! # Crate features
//!
//! | Feature | Default | Effect |
//! |---|:---:|---|
//! | `std` | ✅ | Use the standard library (runtime SIMD detection) and the [`io`] adapters. Without it the crate is `no_std` + `alloc`. |
//! | `macros` | ✅ | Re-export the [`regex!`] and [`regex_set!`] macros. |
//! | `codegen` | | Re-export the `build.rs` API ([`RegexBuilder`], [`RegexSetBuilder`], [`CompileError`]). |
//! | `unicode-bool` | | Resolve `\p{…}` boolean properties (`\p{Emoji}`, `\p{Dash}`, `\p{XID_Start}`) at build time via `icu_properties`. |
//! | `unicode-script` | | Resolve scripts and script extensions (`\p{Greek}`, `\p{Script=Latin}`, `\p{scx=Latin}`) at build time via `icu_properties`. |
//! | `unicode-age` | | Resolve `\p{age=3.0}` at build time via `regex-syntax`, which owns the Age table (`icu_properties` 2.x ships none), so turning this off drops a whole dependency. |
//! | `unicode-properties` | | Umbrella over the three above. |
//!
//! The Unicode data crates are used **only** during code generation — a matched
//! property is baked into plain code-point range checks — so these features cost
//! compile time rather than binary size, and none of them is linked into the
//! runtime. They are split by category so a build pays only for the tables it
//! uses. General categories (`\p{L}`, `\p{Lu}`), `Is<Block>` blocks, and the
//! common `std`-backed boolean properties are resolved by the runtime and need
//! none of them. A `\p{…}` whose category is switched off is a compile error
//! naming that category, never a silently empty match.
//!
//! **None of the four is on by default**, and that is a deliberate trade: they
//! are what a downstream build pays most for. On a one-pattern crate, a cold
//! build takes 11.6 s with them and 5.3 s without — 31 crates of the 43 in the
//! tree exist only to answer `\p{…}`. A pattern that needs one says so:
//!
//! ```toml
//! regexity = { version = "0.1", features = ["unicode-script"] }
//! ```
//!
//! and a pattern that does not gets an error naming the feature to add, so the
//! narrowing is never silent.
//!
//! For a `no_std` + `alloc` build, depend on `regexity` with
//! `default-features = false` and re-add `macros` if you use the macro.
//!
//! # Relationship to the `regex` crate
//!
//! `regexity` aims to match the `regex` crate's API and Unicode coverage while
//! adding backtracking-only constructs. Two differences are worth noting:
//!
//! * **No linear-time guarantee.** `regexity` backtracks, so a pathological *static*
//!   pattern can be exponential. Auto-atomicity reductions defuse most common cases
//!   (including `(a+)+b`-style blowups), but do not feed untrusted patterns to it
//!   expecting `DoS` resistance.
//! * **`$` semantics** are per-dialect. The default [`Dialect::Rust`] anchors `$` at
//!   the true end of the haystack, exactly like `regex`. The `DotNet`, `Pcre`,
//!   `Python` and `Java` dialects also match just before a trailing line terminator,
//!   as those engines do; use `\z` to anchor strictly to the end under any dialect.
//!
//! # Why this beats a runtime engine
//!
//! The cost of understanding the pattern is paid **once, at compile time**, and the
//! emitted code is specialized to that one pattern. There is no GC and no JIT warmup,
//! and the generated scans lower to tight loops the optimizer can vectorize. Matching
//! runs directly over the input's UTF-8 bytes with byte offsets — zero-copy, no
//! allocation, an ASCII fast path, and `memchr` SIMD for literal prefix scans.
//!
//! # How it works
//!
//! A pattern is parsed to an AST, run through reduction passes, and emitted as Rust:
//!
//! * **Reductions** — adjacent string/loop coalescing, single-char-loop
//!   specialization, alternation set-merging, and the **auto-atomicity** passes that
//!   turn greedy loops into non-backtracking scans whenever backtracking provably
//!   can't help (e.g. `\d+` followed by a non-digit).
//! * **Emitter** — a compile-time CPS transform: each node becomes a function that
//!   matches itself and tail-calls its statically known continuation, reproducing
//!   exact backtracking semantics with ordinary returns. Only the pattern-specific
//!   functions are generated; the shared orchestration (search loop, non-overlapping
//!   `count`, capture assembly) lives in this crate as generics that monomorphize and
//!   inline. Everything is `#![forbid(unsafe_code)]` except one isolated SIMD module,
//!   where `unsafe` is limited to three leaf load functions.
//!
//! # Optimizations
//!
//! * **Auto-atomicity** / ending-backtracking elimination defuses `(a+)+b`-style
//!   catastrophic backtracking for both single-char and general loops.
//! * **Start-of-match skipping** jumps ahead via a leading anchor, literal prefix, or
//!   first-character set instead of trying every position.
//! * **Char-class lowering** uses single-char / range / built-in fast paths and a
//!   branchless 128-bit ASCII bitmap for sets like `[A-Za-z0-9_]`.
//! * **Unicode `\p{…}` baking** resolves scripts, script-extensions, and boolean
//!   properties to code-point ranges at build time, so the runtime ships no tables.
//! * **SIMD** primitives (range scan, case-insensitive substring, case-insensitive
//!   Teddy) accelerate rare-class and case-insensitive literal/alternation scans.
//!
//! # Performance
//!
//! The performance report combines whole customer jobs — validating an address,
//! extracting fields from a log line, routing a request — with rebar's pinned
//! curated runtime corpus. Every row compares against the `regex` crate doing
//! identical work on identical input. See `docs/PERF.md`, regenerated by the
//! `scripts/perf_report.rs` cargo script.
//!
//! It wins hardest where per-match work dominates (`captures` over structured
//! text, `replace_all`, `split`, `find_iter` tokenising) and on long inputs that
//! a leading literal or class can be scanned with SIMD. It loses on short
//! anchored inputs, where the `regex` crate's cheaper rejection paths beat ours,
//! and on byte-mode patterns whose literal is not ASCII, where no prefilter is
//! emitted at all.
//!
//! Two cautions about any number here. Wall-clock benchmarks are only meaningful
//! from an idle machine, so a code change should be judged by
//! the same metabench target's Gungraun engine, whose retired-instruction counts
//! do not move under load. And a single corpus is not a general claim: a result over one
//! document and one workload says what that document and that workload cost, and
//! nothing more. Backtracking has no linear-time guarantee (see above).
//!
//! # Build time
//!
//! `regexity` moves regex compilation into your build, so it spends your build
//! time rather than your users' startup time. That trade is the point of the
//! crate, but it is worth knowing what it costs and how to keep it small.
//!
//! Measured on a corpus of realistic patterns (email, RFC 3339 timestamps, IPv4
//! dotted-quad, Apache log lines), a pattern generates on the order of **4 KB to
//! 40 KB of Rust** and costs roughly **0.3 s of release build**. A hundred such
//! patterns is about 32 s of release build. Regenerate these figures with
//! `cargo bench --bench compile_time --features codegen`.
//!
//! The cost is **not** our analysis, which is around 1% of the total — it is
//! rustc and LLVM compiling what we emit. Two consequences follow, and both are
//! actionable:
//!
//! * **Put your patterns in their own crate.** Cargo caches compilation per
//!   crate, so matchers in a small, rarely-edited crate are compiled once and
//!   reused by every later rebuild of everything that depends on them. This is
//!   the single most effective thing you can do, and it costs a directory. It
//!   works precisely *because* the expense is rustc's rather than ours: the
//!   cache that solves it already exists.
//! * **Prefer the `build.rs` path when you have many patterns.** The `codegen`
//!   feature is documented above as an alternative spelling of `regex!`, but at
//!   scale it is also measurably cheaper — 2.28 s against 5.34 s for a hundred
//!   patterns — because it does not pay to ship the generated code across the
//!   proc-macro token bridge.
//!
//! Since the cost tracks generated size, the construct to watch is the bounded
//! repeat — but not in the direction intuition suggests. A repeat is unrolled
//! only while its *optional* span `max - min` stays within the unrolling limit
//! (twelve today); past that it is emitted as a counter, whose size does not
//! grow with the bound at all. So size rises with the optional span up to the
//! limit and is flat beyond it, and raising a bound across the boundary makes
//! the output *smaller*: from the committed size baseline, `(?:abc){1,8}` is
//! 5675 bytes, `(?:abc){1,64}` is 2844 and `(?:abc){1,1000}` is 2856. If a
//! moderate bound is not load-bearing, an unbounded form is cheaper to build
//! than one just under the limit.
//!
//! Mandatory copies are unrolled too, and are the reason the emitter carries a
//! build-time budget: `(?:abc){1000}` would otherwise generate 272 KB, and
//! nesting multiplies. Once a pattern has emitted enough, the remaining copies
//! become a counter and its size stops growing — `(?:abc){100000}` and
//! `(?:(?:abc){1000}){1000}` cost the same as `(?:abc){1000}`. You pay for a
//! large mandatory count at match time, where you were always going to, rather
//! than in build time and generated code.
//!
//! These are the numbers `cargo bench --bench compile_time --features codegen`
//! prints; if they and the limit ever disagree, the baseline is right.
//!
//! # Validation
//!
//! The matchers pass the **AT&T POSIX** regression suite (568 cases) and are
//! **differentially tested** against the `regex` crate (`is_match`, `find`,
//! `find_iter`, `captures` must be byte-for-byte identical for shared features),
//! plus explicit tests for the backtracking-only constructs `regex` lacks.
//!
//! # Limitations
//!
//! * Regular patterns are routed away from continuation-passing backtracking
//!   whenever it has no proven work bound. Non-regular extensions
//!   (backreferences, lookaround, conditionals, subroutine calls, and `\K`)
//!   that Pike cannot lower instead use bounded execution attempts.
//! * Accepted non-regular continuation-passing matchers start with a budget of
//!   1,000,000 generated matcher steps. If an attempt exhausts that limit, its
//!   incomplete result is discarded and the search restarts from clean state
//!   with the limit doubled. Recursive PCRE subroutine calls are suspended onto
//!   a heap-backed frame stack instead of consuming the native stack.
//! * A general (non-single-char) loop with a finite upper bound above 64 is rejected
//!   at compile time; use an unbounded form or a single-char loop.
//! * `\p{age=…}` is not yet supported.
//!
//! # License
//!
//! MIT. Algorithm design ported from the MIT-licensed
//! [`dotnet/runtime`](https://github.com/dotnet/runtime).

// Disallow `unsafe` across the crate; the single exception is the
// `helpers::simd` module, gated with `#[allow(unsafe_code)]`.
#![deny(unsafe_code)]
#![warn(missing_docs)]
#![allow(
    clippy::items_after_statements,
    clippy::needless_continue,
    clippy::cast_possible_truncation,
    clippy::match_same_arms,
    clippy::match_wildcard_for_single_variants,
    clippy::iter_without_into_iter,
    clippy::panic,
    clippy::missing_panics_doc,
    redundant_imports,
    reason = "no_std/std-conditional imports plus dense matcher-runtime code; these pedantic/restriction lints are noise here and panics are documented invariants"
)]
#![cfg_attr(not(feature = "std"), no_std)]
#![deny(unsafe_op_in_unsafe_fn)]

extern crate alloc;

// Re-exported for generated code (`::regexity::String` / `::regexity::Vec`); not
// part of the public API surface.
#[doc(hidden)]
pub use alloc::boxed::Box;
#[doc(hidden)]
pub use alloc::string::String;
#[doc(hidden)]
pub use alloc::vec::Vec;

/// Generate a dedicated matcher type at compile time, e.g.
/// `regex!(Email, r"...@...", case_insensitive);`. Re-exported from `regexity_macros`
/// (enabled by the default `macros` feature).
#[cfg(feature = "macros")]
#[doc(inline)]
pub use regexity_macros::regex;

/// Generate a dedicated [`RegexSet`] matcher type at compile time, e.g.
/// `regex_set!(MySet, [r"\d+", r"[a-z]+"], case_insensitive);`. Re-exported from
/// `regexity_macros` (enabled by the default `macros` feature).
#[cfg(feature = "macros")]
#[doc(inline)]
pub use regexity_macros::regex_set;

/// Generate several dedicated matcher types at compile time as one batch, e.g.
/// `regexes! { Ident, r"\w+"; pub Digits, r"\d+", bytes; }`. Re-exported from
/// `regexity_macros` (enabled by the default `macros` feature).
#[cfg(feature = "macros")]
#[doc(inline)]
pub use regexity_macros::regexes;

/// Build-time code generation for the `build.rs` workflow (enabled by the
/// `codegen` feature).
///
/// # Examples
///
/// Compile static patterns into dedicated Rust source from a build script via
/// [`RegexBuilder`]. `regexity` re-exports [`proc_macro2`], so the build script
/// needs no dependency beyond `regexity` itself:
///
/// ```
/// # fn main() -> Result<(), regexity::CompileError> {
/// use regexity::RegexBuilder;
///
/// let tokens = RegexBuilder::new("Ident", r"[A-Za-z_][A-Za-z0-9_]*")
///     .case_insensitive(true)
///     .build()?;
///
/// // A `proc_macro2::TokenStream`, ready to write to `$OUT_DIR` and `include!`.
/// let source: String = tokens.to_string();
/// assert!(source.contains("struct Ident"));
/// # Ok(())
/// # }
/// ```
#[cfg(feature = "codegen")]
#[doc(inline)]
pub use regexity_macros_impl::dialect::{
    Dialect, DialectProfile, OpenGroupBackref, WordCharacters,
};
#[cfg(feature = "codegen")]
#[doc(inline)]
pub use regexity_macros_impl::{
    BatchCompileError, CompileError, CompileErrorKind, RegexBatchBuilder, RegexBuilder,
    RegexSetBuilder,
};

/// The `proc_macro2` crate, re-exported so a `build.rs` needs no second manifest
/// entry.
///
/// [`RegexBuilder`] takes and returns [`proc_macro2::TokenStream`] throughout.
/// Reaching it through this re-export guarantees it is the *same* type
/// `regexity` compiled against; adding `proc_macro2` to the consumer's own
/// `[build-dependencies]` risks resolving a different major version, whose
/// failure mode is a mismatch between two types that print identically.
#[cfg(feature = "codegen")]
pub use regexity_macros_impl::proc_macro2;

// Internal helpers invoked by generated code. Hidden from the public docs and
// re-exported at the crate root so generated `::regexity::<helper>` paths resolve.
#[doc(hidden)]
pub mod helpers;

#[doc(hidden)]
pub use helpers::{
    AhoLiteralSet, AlternationCandidates, AnchoredWhitespaceField, AsciiEdgePairAlternative,
    AsciiEdgePairTable, AsciiPairSet, BoundaryFixedClassBranch, BranchNeedle, Caps,
    CiFoldedLiteralSet, CiLiteralSet, CiSubstring, CiTeddy, CommonPrefixClassSuffix,
    DelimitedField, DelimitedSpanBranch, DeterministicDelimitedAtom, DeterministicDelimitedBranch,
    DeterministicPhraseBranch, DeterministicPhraseSet, DfaOutcome, DfaSpanOutcome, DfaTables,
    FixedAsciiFieldPiece, FixedByteSetMatches, FixedByteSetScanner, FixedFieldBranch,
    FixedFieldPiece, FoldedBoundaryLiteralSet, FoldedPrefilter, FoldedPrefixBranch,
    FoldedPrefixSearcher, FoldedPrefixSet, FoldedPrefixedAsciiTail, Frames, KeywordClassRecordSet,
    KeywordPhraseBranch, KeywordPhraseCandidateSet, KeywordPhrasePiece, LabeledNumericField,
    LazyDirTables, LazyOutcome, LazyTables, LiteralRunSearcher, LiteralSet, MarkupOpenerPiece,
    Memo, MergedLiteralSet, NumericTokenField, NumericTokenTail, ONEPASS_ABSENT, OnePassTables,
    PartitionedCandidateSet, PikeTables, PlaceholderBranch, PlaceholderScanner, PlaceholderTail,
    Prefilter, PrefixedClassTail, RangeScanner, ReverseLiteralRecord, Rollback, SetPrefilter,
    SharedSuffixPhraseSet, StableBoundaryLiteralSet, Substring, Trail, WorkBudget,
    ascii_case_folded_any, backref_backward, backref_backward_ci, backref_backward_ci_ascii,
    backref_forward, backref_forward_ci, backref_forward_ci_ascii, build_captures, case_folded_any,
    check_start, classify_unicode_letter, contains_boundary_class_run, contains_byte,
    contains_class_run, contains_folded_ascii_lead, count_alternate_prefix_class_runs,
    count_anchored_class_segments, count_anchored_fixed_numeric_sequence,
    count_anchored_folded_marker, count_anchored_greedy_path, count_anchored_identifier_assignment,
    count_anchored_identifier_list, count_anchored_list_marker, count_anchored_numeric_product,
    count_anchored_optional_assignment, count_anchored_prefixed_fixed_sequences,
    count_anchored_requirement, count_anchored_segmented_path, count_anchored_whitespace_record,
    count_any, count_ascii_boundary_word_runs, count_ascii_edge_pairs, count_boundary_class_runs,
    count_boundary_class_runs_scanned, count_boundary_fixed_class_branches,
    count_boundary_literals, count_bounded_ascii_letter_context, count_byte, count_byte_set,
    count_candidate_path_fields, count_capitalized_token_sequences,
    count_capitalized_token_sequences_with_whitespace, count_centered_fixed_numeric_sequences,
    count_class_runs, count_class_segments, count_command_context, count_command_token_grammar,
    count_common_prefix_class_suffixes, count_delimited, count_delimited_fields,
    count_delimited_spans, count_delimited_word_lists, count_delimiter_lines,
    count_deterministic_delimited, count_deterministic_phrases, count_disjoint_suffix_literals,
    count_edge_path_literal, count_end_wrapped_numeric, count_escaped_delimited_class,
    count_exact_labeled_numeric_identifiers, count_finite_keyword_phrases,
    count_fixed_ascii_field_sequences, count_fixed_byte_run_class, count_fixed_command_record,
    count_fixed_field_sequence, count_fixed_field_sequences, count_fixed_label_field,
    count_fixed_marker_record, count_fixed_numeric_field_sequences,
    count_fixed_opener_field_sequences, count_fixed_prefix_tails, count_fixed_routes,
    count_fixed_single_fields, count_fixed_single_fields_reverse, count_fixed_two_fields,
    count_fixed_whitespace_literal, count_fixed_word_record, count_folded_bare_suffix_literals,
    count_folded_boundary_class_tokens, count_folded_boundary_literals,
    count_folded_fixed_numeric_record, count_folded_keyword_delimited,
    count_folded_keyword_suffixes, count_folded_labeled_numeric_tokens,
    count_folded_opened_ascii_tails, count_folded_prefixed_ascii_tails,
    count_folded_punctuated_literals, count_folded_tag_attributes,
    count_greedy_negated_ascii_range_or_range, count_grouped_numeric_fields,
    count_keyword_class_records, count_keyword_phrase_sequences, count_labeled_numeric_identifiers,
    count_line_identifier_fields, count_line_prefix_digits, count_line_record,
    count_line_start_any, count_line_start_byte, count_markup_excluded_fields,
    count_markup_lazy_blocks, count_matches, count_matches_rtl, count_merged_fixed_field_sequences,
    count_nested_delimited, count_newline_bounded_class, count_nonempty_delimited,
    count_numeric_token_sequences, count_optional_numeric_field_sequences,
    count_paired_block_delimiters, count_paired_tags, count_parenthesized_identifier_fields,
    count_placeholders, count_placeholders_fixed, count_prefix_any_end_fields,
    count_prefixed_class_tails, count_prefixed_class_tails2, count_quoted_delimited,
    count_repeated_byte_runs, count_required_class_delimited, count_required_inner_fields,
    count_reverse_literal_records, count_shared_suffix_phrases, count_spans,
    count_stable_boundary_literals, count_stable_folded_boundary_literals,
    count_suffix_class_fields, count_suffix_decimal_fields, count_suffix_decimal_fields_simple,
    count_three_ascii_fields, count_token_alternation, count_two_ascii_fields,
    count_two_delimited_fields, count_two_excluded_fields, count_two_fixed_unicode_fields,
    count_unicode_word_runs, count_whitespace_delimited_suffix, count_whitespace_numeric_trailers,
    count_whitespace_separated_delimited_fields, decode_char, decode_classes, decode_flags,
    decode_u16s, decode_u32s, dfa_find_any_start, dfa_is_match, fill_locations,
    find_anchored_prefix_word, find_ascii_base64_32, find_ascii_boundary_word_run,
    find_ascii_word_end, find_boundary_class_run, find_bounded_delimited_punctuation,
    find_byte_set, find_class_run, find_class_run_suffix, find_class_segments,
    find_end_captured_word_record, find_end_description_record, find_end_prefixed_class_run,
    find_folded_prefix, find_greedy_any, find_letter_number_pairs, find_optional_path,
    find_span as dfa_find_span, find_start, find_template_placeholder, find_unicode_word_run,
    find_word_ending_literal, find_word_or_punctuation_run, find_word_runs,
    find_word_space_literal, find_word_space_literal_between, in_category_mask,
    in_unicode_category, is_bol, is_bol_any, is_bol_any_paired, is_bol_crlf, is_boundary,
    is_boundary_ascii, is_boundary_dotnet, is_boundary_java, is_boundary_python, is_digit,
    is_end_z, is_end_z_any, is_eol, is_eol_any, is_eol_any_paired, is_eol_crlf, is_space,
    is_space_python, is_word_char, is_word_char_dotnet, is_word_char_python, is_word_end,
    is_word_end_ascii, is_word_start, is_word_start_ascii, last_byte_from, lazydfa_decode_classes,
    lazydfa_decode_u32s, lazydfa_find_any_start, lazydfa_find_span, lazydfa_find_start,
    matches_anchored_segmented_word, onepass_decode_u32s, onepass_find, onepass_find_span,
    onepass_find_unanchored, onepass_is_match, onepass_is_match_unanchored, onepass_next_start,
    pike_find_span, pike_find_span_captures, pike_find_span_captures_static, pike_find_span_static,
    pike_find_start, prev_char_boundary, prev_pos, reset_match_start, run_backward_from,
    run_forward, run_forward_confirmed, run_forward_skip_run, scan_back_to, scan_to, shift_and_any,
    shift_and_any_utf8, shift_and_count, shift_and_count_lines, shift_and_find,
    shift_and_find_line, shift_and_find_prefiltered, shift_and_matches, shift_and_matches_utf8,
    shift_and_next_line, sum_capture_span_bytes, sum_span_bytes, too_short,
    try_find_span as dfa_try_find_span,
};

// A cell that yields its value at most once. Backed by the standard library when
// available, and by a lock-free `alloc`-only cell otherwise. Used by generated
// code; not part of the public API.
//
// The two are not equivalent: the `alloc` cell is lock-free precisely because it
// lets racing threads each run the initializer and keeps one result, whereas the
// `std` one runs it exactly once. Every initializer must be pure so the choice
// cannot be observed; see `once_lock::OnceLock::get_or_init`.
#[doc(hidden)]
#[cfg(not(feature = "std"))]
pub use self::once_lock::OnceLock;
#[doc(hidden)]
#[cfg(feature = "std")]
pub use std::sync::OnceLock;

// Compiled under `test` even when `std` is selected, so the shim's own weaker
// contract can be exercised with threads. `once_cell` is an unconditional
// dependency, so this costs nothing but the compile. Without it the file is only
// ever built by `regexity_nostd_tests`, which is single-threaded and compile-only
// -- `.cargo/mutants.toml` excludes its `get_or_init` mutant on exactly that
// ground.
#[cfg(any(not(feature = "std"), test))]
mod once_lock;

mod capture_locations;
mod capture_matches;
mod capture_names;
mod captures;
mod cursor;
mod groups;
mod haystack;
#[cfg(feature = "std")]
pub mod io;
#[macro_use]
mod impl_regex;
#[path = "match.rs"]
mod r#match;
mod matches;
mod push;
mod regex;
mod regex_set;
mod replacer;
mod set_matches;
mod sink;
mod split;
mod sub_capture_matches;
mod window;

#[cfg(all(test, feature = "macros"))]
extern crate self as regexity;
#[cfg(all(test, feature = "macros"))]
mod route_regressions;

pub mod bytes;

#[doc(inline)]
pub use self::capture_locations::CaptureLocations;
#[doc(inline)]
pub use self::capture_matches::CaptureMatches;
#[doc(inline)]
pub use self::capture_names::CaptureNames;
#[doc(hidden)]
pub use self::capture_names::capture_names_from_slice;

/// The name-to-index resolver for a matcher with no named capture groups.
///
/// Not part of the supported API: generated code names it through
/// [`impl_regex!`](crate::impl_regex) so that such a matcher emits no resolver of
/// its own.
#[doc(hidden)]
#[inline]
#[must_use]
pub fn no_named_groups(_name: &str) -> Option<usize> {
    None
}
#[doc(inline)]
pub use self::captures::Captures;
#[doc(inline)]
pub use self::haystack::Haystack;
#[doc(inline)]
pub use self::r#match::Match;
#[doc(inline)]
pub use self::matches::Matches;
#[doc(inline)]
pub use self::regex::Regex;
#[doc(inline)]
pub use self::regex_set::RegexSet;
#[doc(inline)]
pub use self::replacer::Replacer;
#[doc(inline)]
pub use self::set_matches::{SetMatches, SetMatchesIter};
#[doc(inline)]
pub use self::sink::{Fields, FromFn, Sink, from_fn};
#[doc(inline)]
pub use self::split::Split;

#[doc(inline)]
pub use self::push::{Push, PushMatch, Pushable};
#[doc(inline)]
pub use self::sub_capture_matches::SubCaptureMatches;
#[doc(inline)]
pub use self::window::Window;
