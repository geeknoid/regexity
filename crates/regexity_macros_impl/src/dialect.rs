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

    /// Go's `regexp` package, which is RE2. The same restrictions as
    /// [`Rust`](Dialect::Rust); it exists as a separate name so that intent is
    /// documented at the call site.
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

    /// Python's `re` module. Backreferences, fixed-width lookbehind and
    /// conditionals, but no atomic groups or possessive quantifiers (those
    /// belong to the third-party `regex` module). A backreference to an
    /// unfinished group is a compile-time error.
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
    /// `\Q...\E` literal quoting, a Perl construct PCRE and Java kept.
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
}

// Octal escapes are deliberately *not* an axis here. Every engine modelled by
// [`Dialect`] has them, so they would not discriminate between dialects, and
// implying them from the dialect would be a trap: the `regex!` macro's flags
// can only turn options *on*, so a dialect-implied `octal` could never be
// switched back off from the macro front end. It stays an explicit opt-in flag,
// matching the `regex` crate.

impl DialectProfile {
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
            literal_quoting: false,
            conditionals: false,
            shared_duplicate_names: false,
            supports_right_to_left: false,
            dollar_before_final_terminator: false,
            word_characters: WordCharacters::Unicode,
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
        };

        match self {
            // RE2 has no set operations at all, so `Go` keeps the base profile
            // while `Rust` opts in.
            Self::Go => DialectProfile {
                posix_classes: true,
                ..linear
            },

            Self::Rust => DialectProfile {
                class_set_ops: ClassSetOps::Full,
                posix_classes: true,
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
                ..linear
            },
        }
    }
}
