//! Regex dialect selection.
//!
//! Every regex engine implements a slightly different language. They disagree
//! on which constructs *exist* (backreferences, lookbehind, atomic groups) and
//! on what a few shared constructs *mean* (`$`, `\w`). A pattern copied from
//! one engine's documentation into another engine will therefore sometimes fail
//! to compile, and — much worse — will sometimes compile and quietly match
//! something else.
//!
//! [`Dialect`] makes that choice explicit. Selecting a dialect picks a coherent
//! bundle of answers to every such question at once, resolved entirely at
//! compile time, so supporting several dialects costs nothing at run time.
//!
//! # The default is deliberately restrictive
//!
//! [`Dialect::Rust`] is the default, and it is a strict *subset*: it rejects
//! backreferences, lookaround, atomic groups, possessive quantifiers and
//! conditionals outright, because the `regex` crate has none of them. Those
//! constructs are exactly the ones that cost linear-time matching, so a pattern
//! that compiles under the default is guaranteed not to have smuggled
//! catastrophic backtracking in. Opting into a richer dialect is a single,
//! visible call.
//!
//! # Adding an axis
//!
//! Add a field to [`DialectProfile`], set it in [`Dialect::profile`] for every
//! dialect, and consult the profile from the parser or emitter. Do not match on
//! [`Dialect`] outside this module: the profile exists so that a new dialect is
//! a table entry rather than a search for every `match` in the codebase.

/// How a dialect treats a backreference to a group that has been opened but not
/// yet closed, such as `\1` inside group 1 in `(\1a)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpenGroupBackref {
    /// The reference matches the empty string, as in JavaScript.
    MatchEmpty,
    /// The reference fails, as in .NET and PCRE: a group that has not finished
    /// has not participated.
    Fail,
    /// The pattern is rejected at compile time, as in Python.
    Reject,
}

/// What `\w`, `\d`, `\s` and `\b` mean.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WordCharacters {
    /// The full Unicode definitions (UTS#18). The Rust `regex` crate, RE2 and
    /// PCRE with `PCRE2_UCP`.
    Unicode,
    /// Python's `re`, whose `\w` is `str.isalnum() or c == '_'` and whose `\s`
    /// adds the four ASCII information separators.
    ///
    /// Classifying every scalar value with `python3` shows `\w` is `L*`, `Nd`,
    /// `Nl`, `No` and `_`: unlike UTS#18 it excludes combining marks, connector
    /// punctuation other than `_`, and the join controls, and includes `No`.
    /// `\d` is `Nd` in both, so only `\w`, `\s` and `\b` differ.
    Python,
    /// .NET's `System.Text.RegularExpressions`, whose `\w` is documented as
    /// `[\p{L}\p{Mn}\p{Nd}\p{Pc}]`.
    ///
    /// Classifying every scalar value with `Regex.IsMatch(s, @"^\w$")` on .NET 8
    /// confirms that set exactly: unlike UTS#18 it excludes `Mc`, `Me`, `Nl` and
    /// the join controls, and unlike Python it includes `Mn` and all of `Pc` but
    /// excludes `Nl` and `No`. `\d` (`Nd`) and `\s` agree with UTS#18, so only
    /// `\w` and `\b` differ.
    ///
    /// The sweep also shows that no astral code point matches: a .NET `Regex`
    /// runs over UTF-16 code units, so a supplementary character is two lone
    /// surrogates and neither is a word character. `regexity` matches over
    /// scalar values and cannot express that, so it applies the same category
    /// test at every code point. Only patterns that hinge on `\w` matching an
    /// astral letter can tell the two apart.
    DotNet,
    /// ASCII only: `\w` is `[A-Za-z0-9_]`, as in JavaScript without the `u` flag
    /// and in Java without `UNICODE_CHARACTER_CLASS`.
    Ascii,
}

/// A regex dialect: which language a pattern is written in.
///
/// The default, [`Rust`](Dialect::Rust), is a strict subset of the others and
/// rejects every backtracking construct. See the [module documentation] for why.
///
/// [module documentation]: self
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Dialect {
    /// The Rust `regex` crate: no backreferences, lookaround, atomic groups,
    /// possessive quantifiers or conditionals, because they cannot be
    /// implemented in guaranteed linear time. Unicode-aware by default.
    ///
    /// This is the default precisely because it is the most restrictive: a
    /// pattern that compiles here compiles everywhere else too.
    ///
    /// # What the compatibility claim covers
    ///
    /// It is a claim about the *language*: which constructs exist, and what the
    /// shared ones mean. It is not a claim that every pattern divides a haystack
    /// at exactly the byte the `regex` crate would, because on at least one
    /// shape the `regex` crate does not agree with itself.
    ///
    /// On `"bbaa"`, `(?:[ab]??){1,10}a` matches `(0, 3)` there — as it does in
    /// `regexity`, Perl and Python — while `(?:[ab]??){1,}a` and `(?:[ab]??)+a`
    /// match `(0, 4)`. Four characters cannot reach a bound of ten, so those
    /// forms differ only in how they compile and not in what they mean.
    /// `regexity` answers `(0, 3)` for all of them, which is what Perl and
    /// Python do and is the only self-consistent reading available.
    ///
    /// The divergence needs an unbounded repeat whose body can match empty. Ten
    /// other empty-able shapes — `(?:a?)+b`, `(?:a*)+b`, `(?:|a)+b`,
    /// `(?:a??)*b` and the rest — were measured against all four engines and
    /// found in unanimous agreement.
    #[default]
    Rust,

    /// Go's `regexp` package, which is RE2. The same backtracking restrictions
    /// as [`Rust`](Dialect::Rust); it exists as a separate name both because
    /// intent is worth documenting at the call site and because the two do
    /// differ in the small: RE2 kept Perl's `\Q...\E` while the `regex` crate
    /// dropped it, and RE2 rejects the nested `a++` that `regex` accepts.
    Go,

    /// .NET's `System.Text.RegularExpressions`. The richest dialect: it has
    /// backreferences, variable-length lookbehind, atomic groups, conditionals
    /// and right-to-left matching. `$` matches before a trailing newline, and
    /// `\w` is `[\p{L}\p{Mn}\p{Nd}\p{Pc}]` rather than the UTS#18 set.
    DotNet,

    /// PCRE / Perl. Like .NET, but lookbehind must be fixed-width and there is
    /// no right-to-left mode.
    Pcre,

    /// ECMAScript (JavaScript). Backreferences and lookaround, but no atomic
    /// groups, possessive quantifiers or conditionals. `\w` is ASCII-only, `$`
    /// matches only at the very end, and a backreference to an unfinished group
    /// matches empty rather than failing.
    JavaScript,

    /// Python's `re` module. Backreferences, fixed-width lookbehind,
    /// conditionals, and — since 3.11 — atomic groups and possessive
    /// quantifiers. A backreference to an unfinished group is a compile-time
    /// error. Boundary semantics target Python 3.12: `\B` does not match an
    /// empty input (unlike Python 3.14).
    Python,

    /// Java's `java.util.regex`. Backreferences, variable-length lookbehind,
    /// atomic groups and possessive quantifiers, but no conditionals. `\w`,
    /// `\d`, `\s` and `\b` are ASCII-only, since `UNICODE_CHARACTER_CLASS`
    /// is off by default.
    Java,
}

/// Which character-class set operations a dialect understands.
///
/// The operator characters are ordinary class members in dialects that lack the
/// operators, so this axis cannot be "supported everywhere, rejected where
/// absent": choosing wrongly silently changes what a class matches. `[a-z-[b]]`
/// is `a-z` minus `b` in .NET but `a-z` plus a literal `-` in the Rust `regex`
/// crate, and both compile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClassSetOps {
    /// None: `&`, `-`, and `~` inside a class are literal members, and a `[`
    /// starts no nested class. PCRE, Perl, Python, JavaScript, and RE2 (Go).
    None,

    /// Nested classes plus intersection only (`[a-z&&[^bc]]`). Java.
    Intersection,

    /// Nested classes plus intersection (`&&`), difference (`--`) and symmetric
    /// difference (`~~`). The Rust `regex` crate.
    Full,

    /// .NET's `-[...]`: a single subtraction that must be the last element of
    /// the class. Not a general operator — `[a-[b]-[c]]` is an error.
    DotNetSubtraction,
}

/// Which `\p{...}` names a dialect understands beyond the shared UCD core.
///
/// The shared core is the general categories (two-letter codes, group initials
/// and the UCD long value aliases), the scripts and the boolean properties.
/// What differs is the *extra* name spaces each engine layers on top, and two of
/// them collide: `\p{Punct}` is the Unicode `P` category in the `regex` crate
/// and in Perl but only the ASCII punctuation characters in Java, and
/// `\p{Cntrl}` is `Cc` (which reaches U+009F) in the first two and
/// `[\x00-\x1F\x7F]` in Java. Picking the wrong reading compiles and matches
/// something else, so the name space has to come from the dialect.
///
/// Measured, not read off documentation: `perl -e 'qr/\p{Alnum}/'` and
/// `regex::Regex::new(r"\p{Punct}")` accept, `grep -P '\p{Alnum}'` reports
/// "unknown property after \P or \p", and `new RegExp("\\p{XDigit}", "u")`
/// reports "Invalid property name".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PropertyNames {
    /// The shared UCD core only, including an `Is` prefix on a script or
    /// boolean property (`\p{IsLatin}`, `\p{IsWhite_Space}`, both of which
    /// `regex::Regex::new` accepts). RE2, JavaScript and Python are here too;
    /// the POSIX-only spellings `\p{XDigit}`, `\p{Graph}`, `\p{Print}`,
    /// `\p{Blank}` and `\p{Word}` are rejected, exactly as `regex` and V8
    /// reject them.
    Ucd,

    /// The UCD core, but with `Is` reading as a **block** prefix rather than a
    /// script one. .NET, whose `\p{IsBasicLatin}` is a block and which has no
    /// script name space at all, so `\p{IsDeseret}` is an error there where it
    /// is the Deseret script elsewhere.
    DotNet,

    /// The UCD core plus Perl's POSIX-flavoured property names, which name the
    /// **Unicode** version of each POSIX set rather than the ASCII one:
    /// `\p{XDigit}` is `Hex_Digit`, `\p{Blank}` is a tab or a space separator,
    /// and `\p{Word}` is `\w`. PCRE/Perl.
    Perl,

    /// Java's own name space: the thirteen US-ASCII POSIX classes, which shadow
    /// the identically spelled UCD aliases, `\p{L1}` and `\p{all}`, `\p{In...}`
    /// for a block, and `\p{java...}` for the `Character` predicates. Java.
    Java,
}

impl PropertyNames {
    /// Whether an `Is` prefix may name a script or a boolean property.
    ///
    /// True everywhere but .NET, which spends the same prefix on blocks. A
    /// block still resolves first in every dialect, so `\p{IsGreek}` keeps the
    /// block meaning this crate has always given it.
    #[must_use]
    pub const fn is_prefix_names_property(self) -> bool {
        !matches!(self, Self::DotNet)
    }
}

/// What a backreference to a group that exists but did not participate in the
/// match does.
///
/// Verified live: `/^(?:(a)|b)\1c$/.test("bc")` is `true` in Node, while the
/// same pattern fails in Python's `re` and under `grep -P`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnsetBackref {
    /// The backreference fails, so the whole alternative fails. Everything
    /// except JavaScript.
    Fail,
    /// The backreference matches the empty string. JavaScript.
    MatchEmpty,
}

/// Which characters end a line, which decides what `.` excludes and where
/// multi-line `^` and `$` may match.
///
/// Verified against Node: `"a\u{2028}b".match(/./g)` yields `["a", "b"]` and
/// `/^/gm` matches at the two line starts, so the separators are terminators
/// for both purposes. `"a\r\nb"` shows JavaScript does *not* pair `\r\n`:
/// `^` matches after the `\r` and again after the `\n`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineTerminators {
    /// Only the configured line terminator, `\n` unless overridden. The `regex`
    /// crate, RE2, PCRE, Python and .NET.
    Configured,

    /// `\n`, `\r`, `\u{2028}` and `\u{2029}`, each on its own. JavaScript.
    JavaScript,

    /// JavaScript's set plus `\u{0085}`. Java, whose `Pattern` documents this
    /// set for `.`, `^`, `$` and `\Z` unless `UNIX_LINES` is set.
    Java,
}

impl LineTerminators {
    /// The characters in the set, or `None` when the dialect uses only the
    /// configured terminator and the existing single-byte paths apply.
    #[must_use]
    pub const fn chars(self) -> Option<&'static [char]> {
        match self {
            Self::Configured => None,
            Self::JavaScript => Some(&['\n', '\r', '\u{2028}', '\u{2029}']),
            Self::Java => Some(&['\n', '\r', '\u{0085}', '\u{2028}', '\u{2029}']),
        }
    }

    /// Whether `\r\n` is one line terminator rather than two.
    ///
    /// `java.util.regex` pairs it, so `"a\r\nb"` has line starts at offsets 0
    /// and 3 and line ends at 1 and 4 -- offset 2, between the two bytes, is
    /// neither. A JavaScript `RegExp` does not pair it and reports offset 2 as
    /// both. Confirmed against JDK 21 and Node, character by character, by
    /// `java_terminators_are_the_documented_set` and the `Java` corpus sweep.
    #[must_use]
    pub const fn pairs_crlf(self) -> bool {
        matches!(self, Self::Java)
    }
}

/// How much a lookbehind body's width may vary.
///
/// Engines implement lookbehind by trying candidate start positions, so they
/// each cap how much work that may take. The three regimes were confirmed
/// against live engines rather than assumed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum LookbehindWidth {
    /// One single width for the whole body. Python's `re` rejects even an
    /// alternation of differing widths, `(?<=ab|c)`.
    Fixed,
    /// Any finite maximum width: `(?<=ab|c)` and `(?<=a{1,3})` are accepted,
    /// but an unbounded `(?<=a*)` is not. PCRE/Perl and Java.
    Bounded,
    /// No constraint at all. .NET (which matches the body right-to-left) and
    /// JavaScript.
    Unbounded,
}

/// What `\Z` means, which is not the same everywhere.
///
/// Verified: Perl matches `/foo\Z/` against `"foo\n"`, Python does not, and
/// the `regex` crate rejects `\Z` as an unrecognised escape.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CapitalZAnchor {
    /// The dialect has no `\Z`. The `regex` crate and RE2 reject it; a
    /// JavaScript `RegExp` would silently read it as a literal `Z`.
    Unsupported,
    /// The very end of the text, exactly like `\z`. Python's `re`.
    EndOfText,
    /// The end of the text, or just before a line terminator there.
    /// Perl/PCRE, .NET and Java.
    BeforeFinalTerminator,
}

/// The resolved answers for one [`Dialect`].
///
/// Produced once by [`Dialect::profile`] and then consulted by the parser and
/// emitter, so that dialect-dependent behaviour is expressed as data rather
/// than as `match` arms scattered across the compiler.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "a profile is a flat table of independent yes/no capabilities; \
              grouping them into sub-structs would obscure the comparison"
)]
pub struct DialectProfile {
    /// The dialect this profile came from, for error messages.
    pub dialect: Dialect,

    /// `\1`, `\k<name>` and friends.
    pub backreferences: bool,
    /// Lookahead, `(?=...)` and `(?!...)`.
    pub lookahead: bool,
    /// Lookbehind, `(?<=...)` and `(?<!...)`.
    pub lookbehind: bool,
    /// How much the width of a lookbehind body may vary. Ignored when
    /// [`lookbehind`](Self::lookbehind) is false.
    pub lookbehind_width: LookbehindWidth,
    /// Atomic groups, `(?>...)`.
    pub atomic_groups: bool,
    /// Possessive quantifiers, `a*+`.
    pub possessive_quantifiers: bool,
    /// Whether a quantifier may be applied to an **already quantified**
    /// expression, so that `a++` is `(?:a+)+` rather than a possessive `a+`.
    ///
    /// This is the one place where two dialects give the same three characters
    /// two different meanings rather than one meaning and an error, so it is an
    /// axis of its own rather than a fallback for
    /// [`possessive_quantifiers`](Self::possessive_quantifiers).
    ///
    /// Measured against `regex` 1.13: `^a{2}+$` matches `"aaaa"` and `"aa"` but
    /// not `"aaa"`, and `^a?+$` matches `"aaa"` — both of which a possessive
    /// reading forbids and a nested one requires. RE2 (Go), .NET and JavaScript
    /// reject the shape outright ("invalid nested repetition operator",
    /// "Nested quantifier", "Nothing to repeat"), so they set neither axis.
    pub nested_quantifiers: bool,
    /// `\Q...\E` literal quoting, a Perl construct PCRE, Java and RE2 kept.
    pub literal_quoting: bool,
    /// Conditionals, `(?(1)yes|no)`.
    pub conditionals: bool,
    /// Whether a capture name may be declared twice, both declarations sharing
    /// one number. .NET does this; every other engine modelled here rejects the
    /// pattern, and PCRE only allows it behind `(?J)`, which is unimplemented.
    pub shared_duplicate_names: bool,
    /// Whether the dialect *offers* right-to-left matching, a .NET extension.
    ///
    /// This is a capability, not a mode: enabling it is still up to the
    /// `right_to_left` option.
    pub supports_right_to_left: bool,

    /// Whether `$` (without multi-line) also matches just before a trailing
    /// line terminator, as in .NET, PCRE and Python. JavaScript and the `regex`
    /// crate match only at the very end.
    pub dollar_before_final_terminator: bool,
    /// Whether `\w`, `\d`, `\s` and `\b` are Unicode-aware or ASCII-only.
    pub word_characters: WordCharacters,
    /// Whether `\B` matches an empty input. Python 3.12 excludes it in both
    /// Unicode and ASCII modes; Python 3.14 changed this behavior.
    pub non_boundary_matches_empty: bool,
    /// How a backreference to a still-open group behaves.
    pub open_group_backref: OpenGroupBackref,
    /// Whether the `\A` and `\z` text anchors exist. A JavaScript `RegExp`
    /// has neither, and reads both as literal characters.
    pub text_anchors: bool,
    /// What `\Z` means, if the dialect has it at all.
    pub capital_z: CapitalZAnchor,

    /// Which character-class set operations (`&&`, `--`, `~~`, `-[...]`) the
    /// dialect understands. See [`ClassSetOps`].
    pub class_set_ops: ClassSetOps,

    /// Which characters end a line. See [`LineTerminators`].
    pub line_terminators: LineTerminators,

    /// Whether a multiline `^` matches at the very end of the input.
    ///
    /// Every dialect here says yes except Java, whose `Pattern` javadoc spells
    /// the rule out: in multiline mode `^` matches "at the beginning of input
    /// and after any line terminator **except at the end of input**". So
    /// `"\n"` offers a multiline `^` at offset 0 only, and an empty input
    /// offers none at all -- while JavaScript, PCRE, .NET and Python all report
    /// the trailing position too. `$` is unaffected in every dialect, Java
    /// included.
    ///
    /// This is not the mirror of [`dollar_before_final_terminator`]: that one
    /// asks whether `$` matches *before* a final terminator, and both rules
    /// hold in Java at once.
    ///
    /// [`dollar_before_final_terminator`]: Self::dollar_before_final_terminator
    pub caret_at_end_of_input: bool,

    /// Whether `\b` treats a combining mark as part of the word it sits on,
    /// even when the mark itself is not in the dialect's `\w` set.
    ///
    /// Java alone says yes, and it is not a variation on `\w`: measured on JDK
    /// 21, `\b` on `"e\u{301}"` reports offsets 0 and 2, so the mark is inside
    /// the word, while `\w` on the same haystack matches only the `e`. The
    /// base-character test is full Unicode -- `"\u{e9}\u{301}"` reports 1 and 2,
    /// so `é` is a base even though it is not itself a word character under
    /// Java's ASCII `\w` -- and only `Mn` counts, not `Mc` or `Me`.
    ///
    /// See [`is_boundary_java`] for the exact rule and the measurements.
    ///
    /// [`is_boundary_java`]: https://docs.rs/regexity/latest/regexity/helpers/fn.is_boundary_java.html
    pub combining_marks_extend_words: bool,

    /// What a backreference to a non-participating group does. See
    /// [`UnsetBackref`].
    pub unset_backref: UnsetBackref,

    /// POSIX bracket classes, `[[:alpha:]]`.
    ///
    /// Like [`class_set_ops`](Self::class_set_ops) this cannot be "accept
    /// everywhere": a dialect without them reads `[[:alpha:]]` as the class
    /// `[[:alph]` followed by a literal `]`, which compiles and matches
    /// something else entirely. Verified with `grep -P` (accepts) against
    /// `python3 -c "import re"` and Node (both read it as a literal set).
    pub posix_classes: bool,

    /// Whether `\v` is the **vertical whitespace class** rather than the single
    /// character U+000B, and `\V` its negation.
    ///
    /// This is the one escape whose meaning differs between engines rather than
    /// merely existing or not, so reading it from the wrong side is a silent
    /// wrong answer in a construct that looks entirely ordinary. PCRE/Perl and
    /// Java (since 8) define it as `[\n\x0B\f\r\x85\u{2028}\u{2029}]`; .NET,
    /// JavaScript, Python and the `regex` crate all read it as U+000B.
    ///
    /// The PCRE set was confirmed live with `grep -P`, one code point at a time.
    /// Java's is the set spelled out in the `java.util.regex.Pattern` javadoc,
    /// which is identical.
    pub vertical_whitespace_class: bool,

    /// Whether the dialect has the `n` inline flag ("explicit capture" in .NET,
    /// "no auto capture" in PCRE), under which a bare `(…)` is a non-capturing
    /// group and only named groups capture.
    ///
    /// Verified live: `echo ab | grep -Po '(?n)(a)\1'` reports "reference to
    /// non-existent subpattern", while `(?n)(?<x>a)(b)` matches. Python raises
    /// "unknown extension ?n" and Node "Invalid group"; Java's inline flags are
    /// `idmsuxU` and do not include it.
    pub explicit_capture_flag: bool,

    /// Whether the dialect has the `a` inline flag, which narrows `\w`, `\d`,
    /// `\s` and `\b` to ASCII without disturbing `\p{...}`.
    ///
    /// Perl's `(?a)`/`(?a:…)` and Python's `re.A`, whose scoped spelling
    /// `(?a:…)` a live `python3` accepts and applies: `re.compile(r"(?a:\w)")`
    /// does not match `"é"` while a bare `\w` does. No other engine modelled
    /// here has the letter — Java spells the *opposite* switch `(?U)`, and the
    /// `regex` crate, RE2, .NET and JavaScript have no ASCII flag at all.
    pub ascii_flag: bool,

    /// Whether `\x{...}` names a code point by its hexadecimal value.
    ///
    /// The `regex` crate, RE2 and Java (since 7) have it; PCRE/Perl have it too
    /// (`grep -P '\x{41}'` matches `A`). .NET and Python read `\x` as *exactly*
    /// two hex digits and reject the brace, so the escape has to stay an error
    /// there rather than become a silently different class.
    pub braced_hex_escape: bool,

    /// Whether `\u{...}` names a code point by its hexadecimal value.
    ///
    /// The `regex` crate and JavaScript (where it is a `u`-flag form) have it.
    /// PCRE and Perl do not — `grep -P '\u{41}'` reports "PCRE2 does not
    /// support \F, \L, \l, \N{name}, \U, or \u" and `perl -e 'qr/\u{41}/'`
    /// reports "Unescaped left brace" — so a `\u{...}` copied out of a Ruby or
    /// Onigmo pattern stays an error under [`Dialect::Pcre`].
    pub braced_unicode_escape: bool,

    /// Whether the dialect's numeric escapes name **UTF-16 code units**, so a
    /// lone surrogate such as `\uD800` is a value a pattern can legitimately
    /// write.
    ///
    /// .NET, Java and JavaScript all match over UTF-16, and real patterns use
    /// surrogate classes to find malformed text. `regexity` matches over `str`,
    /// whose scalar values exclude U+D800..=U+DFFF entirely, so such an escape
    /// is accepted and denotes the empty set: the malformed input it is looking
    /// for cannot occur. Where the escape names a code point instead — the
    /// `regex` crate, RE2, PCRE and Python, all of which reject a surrogate
    /// (`grep -P '\x{D800}'` reports "disallowed Unicode code point") — it stays
    /// a compile error.
    pub utf16_escapes: bool,

    /// Whether `[]` is the empty class and `[^]` its complement, rather than a
    /// class whose first member is a literal `]`.
    ///
    /// JavaScript alone: `/[^]/.test("\n")` is `true` and `/[]/.test("a")` is
    /// `false` in Node, while `/[]]/` matches neither `]` nor anything else. In
    /// every other dialect a `]` in the first position is an ordinary member —
    /// `regex::Regex::new("[]]")` compiles, and `"[]"` does not.
    pub empty_classes: bool,

    /// Whether `\<` and `\>` are the directed word boundaries "start of word"
    /// and "end of word".
    ///
    /// The `regex` crate has had them since 1.10; every other dialect here
    /// reads `\<` as an escaped literal `<`, which is why this cannot be
    /// "accept everywhere". Verified against `regex` 1.13: `\<` first matches
    /// `" abc"` at offset 1 and `\>` first matches `"abc "` at offset 3.
    pub directed_word_boundaries: bool,

    /// Which `\p{...}` name space the dialect understands. See
    /// [`PropertyNames`].
    pub property_names: PropertyNames,

    /// Whether `\h` is the **horizontal whitespace class** and `\H` its
    /// negation.
    ///
    /// PCRE/Perl and Java (since 8) have it; every other dialect reads `\h` as
    /// an unknown escape, so it cannot be "accept everywhere" — a JavaScript
    /// `RegExp` without `u` silently reads it as the letter `h`.
    ///
    /// Confirmed one code point at a time with `grep -P` (PCRE2 10.46), whose
    /// answer is `[\t \xA0\u1680\u180E\u2000-\u200A\u202F\u205F\u3000]`, the
    /// set the `java.util.regex.Pattern` javadoc spells out. Live Perl 5.40
    /// omits U+180E, which Unicode 6.3 reclassified as a format character;
    /// PCRE2 kept it, and PCRE2 is what [`Dialect::Pcre`] is measured against.
    pub horizontal_whitespace_class: bool,

    /// Whether `\R` matches any Unicode newline **sequence**, with `\r\n`
    /// consumed as one atomic unit.
    ///
    /// PCRE/Perl and Java (since 8). Verified with `grep -P` and Perl 5.40:
    /// `"\r\n" =~ /^\R$/` succeeds while `/^\R\R$/` and `/^\R\n$/` both fail,
    /// so the pair is one item and the item does not give back the `\n`.
    pub newline_sequence: bool,

    /// Whether `\b` **inside a character class** is the backspace U+0008
    /// rather than an error.
    ///
    /// Documented and verified for PCRE/Perl (`pcre2pattern`), .NET, Python
    /// (`re` docs say so explicitly, "for compatibility with Python's string
    /// literals") and JavaScript (`ClassEscape :: b` is U+0008). The `regex`
    /// crate, RE2 and Java have no such reading, so `[\b]` stays the error it
    /// is there rather than silently becoming a control character.
    pub backspace_in_class: bool,

    /// Whether `(?|...)` is a **branch reset** group, in which every
    /// alternative numbers its capturing groups from the same starting point.
    ///
    /// PCRE/Perl only. Verified with `grep -P '(?|(a)|(b))'`, which matches
    /// `b` and reports it as group 1.
    pub branch_reset: bool,

    /// Whether `(?N)` calls capture group `N` as a subroutine, and `\g<N>` /
    /// `\g'N'` spell the same thing.
    ///
    /// PCRE/Perl only among the dialects modelled here. Verified with
    /// `grep -P '(a(.)c)(?1)'` against `abcaXc`, which matches the whole
    /// string and leaves group 2 as `b` — so the call runs the group and then
    /// restores the capture values it set.
    pub subroutine_calls: bool,

    /// Whether `\K` resets the **reported** start of the match to the point it
    /// appears at, without giving back what was consumed before it.
    ///
    /// PCRE/Perl only. Verified with `grep -Po 'L<(?:[^|>]+\|)?\K/'`.
    pub match_start_reset: bool,

    /// Whether `\g` introduces a backreference (`\g1`, `\g{1}`, `\g{-1}`,
    /// `\g{name}`) or a subroutine call (`\g<N>`, `\g'name'`).
    ///
    /// PCRE/Perl only; Perl 5.40 accepts every backreference spelling above
    /// and rejects the angle/quote ones, which are PCRE2's Oniguruma
    /// compatibility syntax and which `grep -P '(abc)\g<1>'` accepts.
    pub g_backreferences: bool,
}

// Octal escapes are deliberately *not* an axis here. Every engine modelled by
// [`Dialect`] has them, so they would not discriminate between dialects, and
// implying them from the dialect would be a trap: the `regex!` macro's flags
// can only turn options *on*, so a dialect-implied `octal` could never be
// switched back off from the macro front end. It stays an explicit opt-in flag,
// matching the `regex` crate.

impl DialectProfile {
    /// Whether zero-maximum repetitions discard their captures before registration.
    #[must_use]
    pub const fn elides_zero_repetitions(&self) -> bool {
        matches!(self.dialect, Dialect::Rust)
    }

    /// Whether every backtracking construct is absent, which is what guarantees
    /// linear-time matching.
    #[must_use]
    pub const fn is_linear_time(&self) -> bool {
        !self.backreferences
            && !self.lookahead
            && !self.lookbehind
            && !self.atomic_groups
            && !self.possessive_quantifiers
            && !self.conditionals
    }
}

impl core::fmt::Display for Dialect {
    /// Writes [`Dialect::name`], so `to_string()` and `name()` never disagree.
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(self.name())
    }
}

impl Dialect {
    /// The human-readable name used in diagnostics.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Rust => "Rust",
            Self::Go => "Go",
            Self::DotNet => "DotNet",
            Self::Pcre => "Pcre",
            Self::JavaScript => "JavaScript",
            Self::Python => "Python",
            Self::Java => "Java",
        }
    }

    /// Parse a dialect from its name, as written in the `regex!` macro's
    /// `dialect = ...` argument. Accepts the canonical spelling
    /// case-insensitively, plus the common aliases.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        // Compared lowercase so that `Pcre`, `PCRE` and `pcre` all work.
        let lowered = name.to_ascii_lowercase();
        Some(match lowered.as_str() {
            "rust" | "regex" | "re2" => Self::Rust,
            "go" | "golang" => Self::Go,
            "dotnet" | "net" | "csharp" => Self::DotNet,
            "pcre" | "perl" | "pcre2" => Self::Pcre,
            "javascript" | "ecmascript" | "js" => Self::JavaScript,
            "python" | "py" => Self::Python,
            "java" => Self::Java,
            _ => return None,
        })
    }

    /// Every dialect, for diagnostics and exhaustive tests.
    #[must_use]
    pub const fn all() -> &'static [Self] {
        &[
            Self::Rust,
            Self::Go,
            Self::DotNet,
            Self::Pcre,
            Self::JavaScript,
            Self::Python,
            Self::Java,
        ]
    }

    /// Resolve this dialect into the set of answers the compiler consults.
    #[must_use]
    pub const fn profile(self) -> DialectProfile {
        // Start from the most restrictive dialect and open things up, so that a
        // newly added axis defaults to "not supported" and has to be enabled
        // deliberately for each dialect.
        let linear = DialectProfile {
            dialect: self,
            backreferences: false,
            lookahead: false,
            lookbehind: false,
            lookbehind_width: LookbehindWidth::Fixed,
            atomic_groups: false,
            possessive_quantifiers: false,
            nested_quantifiers: false,
            literal_quoting: false,
            conditionals: false,
            shared_duplicate_names: false,
            supports_right_to_left: false,
            dollar_before_final_terminator: false,
            word_characters: WordCharacters::Unicode,
            non_boundary_matches_empty: true,
            open_group_backref: OpenGroupBackref::Reject,
            text_anchors: true,
            capital_z: CapitalZAnchor::Unsupported,
            class_set_ops: ClassSetOps::None,
            line_terminators: LineTerminators::Configured,
            caret_at_end_of_input: true,
            combining_marks_extend_words: false,
            unset_backref: UnsetBackref::Fail,
            posix_classes: false,
            vertical_whitespace_class: false,
            explicit_capture_flag: false,
            ascii_flag: false,
            braced_hex_escape: false,
            braced_unicode_escape: false,
            utf16_escapes: false,
            empty_classes: false,
            directed_word_boundaries: false,
            property_names: PropertyNames::Ucd,
            horizontal_whitespace_class: false,
            newline_sequence: false,
            backspace_in_class: false,
            branch_reset: false,
            subroutine_calls: false,
            match_start_reset: false,
            g_backreferences: false,
        };

        match self {
            // RE2 has no set operations at all, so `Go` keeps the base profile
            // while `Rust` opts in. It does keep Perl's `\Q...\E` and `\x{...}`,
            // both of which the `regex` crate dropped and kept respectively.
            Self::Go => DialectProfile {
                posix_classes: true,
                literal_quoting: true,
                braced_hex_escape: true,
                ..linear
            },

            Self::Rust => DialectProfile {
                class_set_ops: ClassSetOps::Full,
                posix_classes: true,
                nested_quantifiers: true,
                braced_hex_escape: true,
                braced_unicode_escape: true,
                directed_word_boundaries: true,
                ..linear
            },

            Self::DotNet => DialectProfile {
                backreferences: true,
                lookahead: true,
                lookbehind: true,
                // .NET matches the lookbehind body right-to-left, so its width
                // is unconstrained.
                lookbehind_width: LookbehindWidth::Unbounded,
                atomic_groups: true,
                conditionals: true,
                // .NET has atomic groups but no `a*+` shorthand for them.
                possessive_quantifiers: false,
                shared_duplicate_names: true,
                supports_right_to_left: true,
                dollar_before_final_terminator: true,
                open_group_backref: OpenGroupBackref::Fail,
                capital_z: CapitalZAnchor::BeforeFinalTerminator,
                class_set_ops: ClassSetOps::DotNetSubtraction,
                word_characters: WordCharacters::DotNet,
                explicit_capture_flag: true,
                // A .NET `Regex` runs over UTF-16, so `\uD800` names a code
                // unit that a scalar-value haystack can never hold.
                utf16_escapes: true,
                property_names: PropertyNames::DotNet,
                backspace_in_class: true,
                ..linear
            },

            Self::Pcre => DialectProfile {
                backreferences: true,
                lookahead: true,
                lookbehind: true,
                // Each alternative must have a *bounded* width: `(?<=ab|c)`
                // and `(?<=a{1,3})` are fine, but `(?<=a*)` is rejected
                // ("lookbehind longer than 255 not implemented").
                lookbehind_width: LookbehindWidth::Bounded,
                atomic_groups: true,
                possessive_quantifiers: true,
                literal_quoting: true,
                conditionals: true,
                dollar_before_final_terminator: true,
                open_group_backref: OpenGroupBackref::Fail,
                capital_z: CapitalZAnchor::BeforeFinalTerminator,
                posix_classes: true,
                vertical_whitespace_class: true,
                explicit_capture_flag: true,
                ascii_flag: true,
                braced_hex_escape: true,
                property_names: PropertyNames::Perl,
                horizontal_whitespace_class: true,
                newline_sequence: true,
                backspace_in_class: true,
                branch_reset: true,
                subroutine_calls: true,
                match_start_reset: true,
                g_backreferences: true,
                ..linear
            },

            Self::JavaScript => DialectProfile {
                backreferences: true,
                lookahead: true,
                lookbehind: true,
                // V8 implements fully general variable-length lookbehind.
                lookbehind_width: LookbehindWidth::Unbounded,
                // `$` without `m` matches only at the very end.
                dollar_before_final_terminator: false,
                // Without the `u` flag, `\w` and friends are ASCII.
                word_characters: WordCharacters::Ascii,
                open_group_backref: OpenGroupBackref::MatchEmpty,
                unset_backref: UnsetBackref::MatchEmpty,
                // A JavaScript `RegExp` has no `\A`, `\z` or `\Z`; it reads
                // each as a literal character.
                text_anchors: false,
                line_terminators: LineTerminators::JavaScript,
                // `\u{1F600}` is the `u`-flag spelling; `\x{...}` is not a
                // JavaScript escape at all.
                braced_unicode_escape: true,
                // A `RegExp` runs over UTF-16 code units.
                utf16_escapes: true,
                // `[^]` is "any character" and `[]` matches nothing.
                empty_classes: true,
                // `ClassEscape :: b` is the code unit 0x0008.
                backspace_in_class: true,
                ..linear
            },

            Self::Python => DialectProfile {
                backreferences: true,
                lookahead: true,
                lookbehind: true,
                // `re` requires a single fixed width: even an alternation of
                // differing widths, `(?<=ab|c)`, is rejected.
                lookbehind_width: LookbehindWidth::Fixed,
                conditionals: true,
                dollar_before_final_terminator: true,
                open_group_backref: OpenGroupBackref::Reject,
                // Python's `\Z` is the absolute end, i.e. Perl's `\z`.
                capital_z: CapitalZAnchor::EndOfText,
                word_characters: WordCharacters::Python,
                non_boundary_matches_empty: false,
                // Added in 3.11 and confirmed on a live `python3`:
                // `re.compile(r"(?>a)")` and `re.compile(r"a++")` both succeed.
                // They are *not* the third-party `regex` module's alone any more.
                atomic_groups: true,
                possessive_quantifiers: true,
                ascii_flag: true,
                backspace_in_class: true,
                ..linear
            },

            Self::Java => DialectProfile {
                backreferences: true,
                lookahead: true,
                lookbehind: true,
                // Like PCRE, Java accepts a bounded-width body but not `a*`.
                lookbehind_width: LookbehindWidth::Bounded,
                atomic_groups: true,
                possessive_quantifiers: true,
                literal_quoting: true,
                dollar_before_final_terminator: true,
                open_group_backref: OpenGroupBackref::Fail,
                capital_z: CapitalZAnchor::BeforeFinalTerminator,
                // Java has `&&` and nested classes, but neither `--` nor `~~`.
                class_set_ops: ClassSetOps::Intersection,
                line_terminators: LineTerminators::Java,
                caret_at_end_of_input: false,
                combining_marks_extend_words: true,
                // `java.util.regex` is ASCII-only for `\w`, `\d`, `\s` and `\b`
                // unless `UNICODE_CHARACTER_CLASS` (inline `(?U)`) is set.
                // Classifying every scalar value with JDK 21 confirms the
                // defaults are exactly `[0-9A-Za-z_]`, `[0-9]` and
                // `[ \t\n\x0B\f\r]`.
                word_characters: WordCharacters::Ascii,
                vertical_whitespace_class: true,
                braced_hex_escape: true,
                // A `java.util.regex.Matcher` runs over UTF-16 `CharSequence`s.
                utf16_escapes: true,
                property_names: PropertyNames::Java,
                horizontal_whitespace_class: true,
                newline_sequence: true,
                ..linear
            },
        }
    }
}
