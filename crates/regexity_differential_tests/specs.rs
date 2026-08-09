// Curated explicit-expectation specs. Each spec runs through both the
// `RegexBuilder` and `regex!` front-ends and, where `spec.oracle` and the
// `regex` crate can build it, its overall match is compared to the oracle.
// Capture-group spans (which follow .NET semantics for nested empty loops) are
// pinned explicitly via `Caps`.

/// One curated check on a single haystack.
pub enum Check {
    /// Expect no match.
    No(&'static str),
    /// Expect a match (overall), exact span unspecified.
    Yes(&'static str),
    /// Expect exactly these non-overlapping match spans (byte offsets).
    Iter(&'static str, &'static [(usize, usize)]),
    /// Expect the first match's capture spans (byte offsets; `None` = absent).
    Caps(&'static str, &'static [Option<(usize, usize)>]),
}

#[allow(
    dead_code,
    clippy::allow_attributes,
    reason = "this file is `include!`d into both the test lib and `build.rs`, and \
              each target uses a different subset of these helpers"
)]
impl Check {
    pub fn haystack(&self) -> &'static str {
        match self {
            No(h) | Yes(h) | Iter(h, _) | Caps(h, _) => h,
        }
    }
}

/// A pattern + options + curated checks.
pub struct Spec {
    pub pattern: &'static str,
    pub opts: Opts,
    /// Whether to also compare the overall match against the `regex`-crate oracle
    /// (disabled for cases whose .NET line-terminator/`$` semantics diverge).
    pub oracle: bool,
    pub checks: &'static [Check],
}

const fn spec(pattern: &'static str, checks: &'static [Check]) -> Spec {
    Spec {
        pattern,
        opts: Opts::DEFAULT,
        oracle: true,
        checks,
    }
}
const fn spec_o(pattern: &'static str, opts: Opts, checks: &'static [Check]) -> Spec {
    Spec {
        pattern,
        opts,
        oracle: true,
        checks,
    }
}
/// A spec with the oracle disabled (its .NET semantics diverge from `regex`).
const fn spec_no(pattern: &'static str, opts: Opts, checks: &'static [Check]) -> Spec {
    Spec {
        pattern,
        opts,
        oracle: false,
        checks,
    }
}

use Check::{Caps, Iter, No, Yes};

#[allow(
    dead_code,
    clippy::allow_attributes,
    reason = "shared build-script fixtures are read by build.rs and tests, not the library"
)]
#[rustfmt::skip]
const BUILD_SCRIPT_SPECS: &[Spec] = &[
    spec_o(r"[A-Za-z_][A-Za-z0-9_]*", Opts::DEFAULT.dialect("Rust"),
        &[Iter("  value1 = 2", &[(2, 8)]), No("1")]),
    spec_o(r"hello|hi|hey", Opts::DEFAULT.dialect("Rust").ci(),
        &[Yes("Hey there"), Yes("HELLO"), No("howdy")]),
    spec_o(r"-?\d+(?:\.\d+)?", Opts::DEFAULT.dialect("Rust"),
        &[Caps("pi is 3.14159 or so", &[Some((6, 13))]), Iter("1 -2 3.5", &[(0, 1), (2, 4), (5, 8)])]),
    spec_o(r"(?<=\s)\w+", Opts::DEFAULT.dialect("DotNet"),
        &[Iter("one two", &[(4, 7)]), No("word")]),
];

#[rustfmt::skip]
pub static SPECS: &[Spec] = &[
    // ---- literals, classes, anchors, quantifiers (oracle-checkable) ------
    spec(r"abc", &[Yes("xxabcyy"), No("ab c"), Iter("zzabc", &[(2, 5)])]),
    spec(r"\d+", &[Yes("abc123"), No("abc"), Iter("ab42cd", &[(2, 4)])]),
    spec(r"\w+", &[Iter("  hello_world!", &[(2, 13)])]),
    spec(r"[A-Za-z_][A-Za-z0-9_]*", &[Yes("_foo123"), Iter("  abc_9 ", &[(2, 7)]), Iter("9abc", &[(1, 4)])]),
    spec(r"^abc$", &[Yes("abc"), No("xabc"), No("abcx")]),
    spec(r"cat|dog|bird", &[Yes("I have a dog"), Yes("bird watching"), No("fish")]),
    spec(r"colou?r", &[Yes("color"), Yes("colour"), No("colr")]),
    spec(r"a.*b", &[Yes("axxxb"), Yes("ab"), No("a\nb")]),
    spec(r"x{2,4}y", &[Yes("xxy"), Yes("xxxxy"), No("xy"), Iter("xxxxxy", &[(1, 6)]), No("xxxxxxxz")]),
    spec(r"0x[0-9a-fA-F]+", &[Iter("val=0xDEADbeef;", &[(4, 14)]), No("0x")]),
    // The trailing `\b` lands at end-of-input (pos == len), exercising the
    // `pos < bytes.len()` guard in `is_boundary` at the boundary value.
    spec(r"\bcat\b", &[Yes("the cat sat"), Yes("cat"), Yes("a cat"), No("category"), No("scatter")]),
    spec(r"(ab)+c", &[Yes("ababc"), Yes("abc"), No("ac")]),
    spec(r"<.*?>", &[Iter("<a><b>", &[(0, 3), (3, 6)])]),
    spec_o(r"hello", Opts::DEFAULT.ci(), &[Yes("HELLO"), Yes("HeLLo"), No("help")]),
    spec_o(r"[a-z0-9._%+-]+@[a-z0-9.-]+\.[a-z]{2,}", Opts::DEFAULT.ci(),
        &[Yes("contact me at jane.doe@example.com please"), Iter("jane.doe@example.com", &[(0, 20)]), No("not-an-email")]),
    spec(r"(\w+)=(\w+)", &[Caps("x=42 y=7", &[Some((0, 4)), Some((0, 1)), Some((2, 4))])]),
    spec(r"(?<year>\d{4})-(?<month>\d{2})", &[Caps("2026-06", &[Some((0, 7)), Some((0, 4)), Some((5, 7))])]),

    // ---- multiline / dotall / swap-greed / crlf (option-driven) ----------
    spec_o(r"^\w+$", Opts::DEFAULT.ml(), &[Iter("foo\nbar\nbaz", &[(0, 3), (4, 7), (8, 11)]), Yes("\nword\n")]),
    spec_o(r"a.b", Opts::DEFAULT.dot_nl(), &[Yes("a\nb"), Yes("axb")]),
    spec_o(r"a+", Opts::DEFAULT.swap_greed(), &[Iter("aaa", &[(0, 1), (1, 2), (2, 3)])]),
    spec_o(r".", Opts::DEFAULT.crlf(), &[Iter("\rx", &[(1, 2)]), Iter("\nx", &[(1, 2)]), Iter("ab", &[(0, 1), (1, 2)])]),
    spec_o(r"^\w", Opts::DEFAULT.ml().crlf(), &[Iter("a\r\nb", &[(0, 1), (3, 4)]), Iter("a\rb", &[(0, 1), (2, 3)])]),

    // `$`/`\Z` .NET trailing-terminator semantics: oracle on; the harness skips
    // haystacks ending in `\n` (the only divergence).
    spec(r"foo$", &[Yes("foo"), Yes("foo\n"), No("foo\nbar")]),

    // ---- Unicode mode toggle ---------------------------------------------
    spec_o(r"\w+", Opts::DEFAULT.ascii(), &[Iter("café", &[(0, 3)])]),
    spec(r"\w+", &[Iter("café", &[(0, 5)])]),

    // ---- Unicode properties (oracle when regex supports the name) --------
    spec(r"\p{L}+", &[Iter("héllo", &[(0, 6)]), Yes("Ωμέγα"), No("123 456")]),
    spec(r"\p{Greek}+", &[Yes("αβγ"), No("abc"), Yes("Ωμέγα")]),
    spec(r"\p{Script=Latin}+", &[Yes("abcXYZ"), No("αβγ")]),
    spec(r"\p{Alphabetic}+", &[Iter("abc123", &[(0, 3)]), Yes("Ω")]),
    spec(r"\p{Uppercase}+", &[Iter("ABCdef", &[(0, 3)]), No("abc")]),
    spec(r"\p{White_Space}+", &[Iter("a \t b", &[(1, 4)])]),

    // ---- features the regex crate lacks: no oracle, pinned explicitly ----
    // look-around
    spec(r"foo(?=bar)", &[Yes("foobar"), No("foobaz"), Iter("foobar", &[(0, 3)])]),
    spec(r"foo(?!bar)", &[Yes("foobaz"), No("foobar")]),
    spec(r"(?<=\$)\d+", &[Iter("price $50 now", &[(7, 9)]), No("50 dollars")]),
    spec(r"(?<!\d)\d{3}", &[Iter("ab123", &[(2, 5)]), No("12a34")]),
    // back-references
    spec(r"(\w)\1", &[Yes("hello"), Yes("aabb"), No("abcd"), Iter("xooy", &[(1, 3)])]),
    spec(r"<(\w+)>.*?</\1>", &[Yes("<b>hi</b>"), No("<b>hi</i>")]),
    spec(r"(?P<w>\w+) (?P=w)", &[Yes("hi hi"), No("hi ho")]),
    // Case-insensitive back-reference uses Unicode simple case folding. Greek
    // lower sigma `σ` and final sigma `ς` are case-equivalent (both uppercase to
    // `Σ`) though they share neither lowercase nor identity. Pins the
    // case-fold disjunction in `eq_ignore_case` (a `&&` would reject `σ` vs `ς`).
    spec_no(r"(?i)(σ)\1", Opts::DEFAULT, &[Yes("σς"), Yes("σσ"), Yes("σΣ"), No("σx")]),
    // The mirror case that pins the *first* disjunct (`a == b || lower-eq || ...`):
    // small theta `θ` (U+03B8) and theta-symbol `ϴ` (U+03F4) share a lowercase
    // (`θ`) but uppercase differently (`Θ` vs `ϴ`), so they are case-equivalent
    // *only* via the lowercase comparison. Dropping that disjunct (an `&&` in
    // `eq_ignore_case`) would reject `θ` vs `ϴ`.
    spec_no(r"(?i)(θ)\1", Opts::DEFAULT, &[Yes("θϴ"), Yes("θθ"), No("θx")]),
    // Simple folding is complete, and full folding is deliberately absent. The
    // two cases usually mistaken for full folding are covered by simple folding
    // and must match: `σ` ≡ final sigma `ς`, and `ß` ≡ capital `ẞ`. The genuinely
    // full-folding case, `ß` ≡ `ss`, must *not* match in either direction: no
    // engine `regexity` models does it, verified live against Node, CPython,
    // JDK 21 and .NET 8. Full folding maps one character to a *sequence*, so it
    // cannot be a per-character class test at all.
    spec(r"(?i)σ", &[Yes("ς"), Yes("Σ"), Yes("σ"), No("x")]),
    spec(r"(?i)ß", &[Yes("ẞ"), Yes("ß"), No("ss"), No("SS")]),
    spec(r"(?i)ss", &[Yes("SS"), Yes("sS"), No("ß"), No("ẞ")]),
    spec(r"(?i)strasse", &[Yes("STRASSE"), No("straße")]),
    // Alternation is leftmost-**first**: the earliest alternative that can match
    // wins, even when a later one would match more. This is what every dialect
    // `regexity` models does, and it is why POSIX BRE/ERE are not among them —
    // POSIX is leftmost-**longest** and answers `(0, 2)` here, verified against
    // libc `regcomp`/`regexec` with `REG_EXTENDED`. The difference is a match
    // *strategy*, not syntax: a backtracker that returns on first success cannot
    // produce it.
    spec(r"a|ab", &[Iter("ab", &[(0, 1)])]),
    spec(r"ab|a", &[Iter("ab", &[(0, 2)])]),
    // conditionals
    spec(r"(a)?(?(1)b|c)", &[Yes("ab"), Yes("c"), No("a")]),
    // python-named groups
    spec(r"(?P<year>\d{4})-(?P<month>\d{2})", &[Caps("2024-12", &[Some((0, 7)), Some((0, 4)), Some((5, 7))])]),
    // inline flags
    spec(r"(?U)a+", &[Iter("aaa", &[(0, 1), (1, 2), (2, 3)])]),
    spec(r"(?-u)\w+", &[Iter("café", &[(0, 3)])]),

    // ---- right-to-left (no oracle) ---------------------------------------
    spec_o(r"\d+", Opts::DEFAULT.rtl(), &[Iter("a12b345", &[(1, 3), (4, 7)])]),
    spec_o(r"\d\d", Opts::DEFAULT.rtl(), &[Iter("12345", &[(1, 3), (3, 5)])]),

    // ---- octal escapes (no oracle: .NET octal/backref interplay) ---------
    spec_o(r"\101\102\103", Opts::DEFAULT.octal(), &[Yes("ABC"), Iter("xABCy", &[(1, 4)])]),
    spec_no(r"(a)\1\141", Opts::DEFAULT.octal(), &[Yes("aaa"), No("aba")]),

    // ---- baked Unicode properties / scripts (no regex-crate oracle) ------
    spec(r"\p{IsGreek}+", &[Yes("αβγ"), No("abc")]),
    spec(r"\p{Emoji}+", &[Yes("😀"), Iter("hi 🎉🎉 x", &[(3, 11)]), No("abc")]),
    spec(r"\p{Dash}", &[Yes("a-b"), Yes("a\u{2014}b"), No("abc")]),
    spec(r"\P{Dash}", &[Yes("a"), No("-")]),
    spec(r"[a\p{Diacritic}]+", &[Yes("a\u{0301}")]),
    spec(r"\p{Math}", &[Yes("∀"), Yes("+"), No("a")]),
    spec(r"\p{scx=Latin}", &[Yes("A"), Yes("\u{00B7}"), No("\u{3042}")]),
    spec(r"\p{Script=Latin}", &[Yes("A"), No("\u{00B7}")]),
    spec(r"\p{XID_Start}", &[Yes("A"), Yes("\u{3a9}"), No("1"), No("_")]),
    spec(r"\p{Bidi_Mirrored}", &[Yes("("), No("a")]),

    // ---- custom line terminator (builder-only; no macro, no oracle) ------
    spec_no(r"foo$", Opts::DEFAULT.line_term(0), &[Yes("foo"), Yes("foo\0"), No("foo\n"), No("fooX")]),
    spec_no(r"^\w+", Opts::DEFAULT.ml().line_term(0), &[Iter("a\0bc", &[(0, 1), (2, 4)])]),
    spec_no(r"a.b", Opts::DEFAULT.line_term(0), &[Yes("axb"), Yes("a\nb"), No("a\0b")]),

    // ---- nullable / empty-capable loops (overall oracle ok) --------------
    spec(r"(a?)*b", &[Yes("aaab"), Yes("b"), No("aaa")]),
    spec(r"(a*)*b", &[Yes("aaab"), Yes("b")]),
    spec(r"(a|b|)*c", &[Yes("ababc"), Yes("c"), No("abab")]),

    // ======================================================================
    // Codegen stress: exercise every loop/alternation/class emission branch
    // with boundary-probing inputs. Oracle-on patterns use Yes/No (the oracle
    // validates exact spans); no-oracle patterns pin spans explicitly.
    // ======================================================================

    // ---- single-char greedy loops: unbounded ----------------------------
    spec(r"a*", &[Yes("aaa"), Yes("")]),
    spec(r"a+", &[Iter("baaa", &[(1, 4)]), No("bbb")]),
    spec(r"[a-z]+", &[Iter("Hello", &[(1, 5)]), No("123")]),
    spec(r"\d+", &[Iter("ab123cd", &[(2, 5)]), No("abc")]),

    // ---- single-char greedy loops: bounded (exact-bound probes) ---------
    spec(r"a{2,4}", &[No("a"), Yes("aa"), Iter("aaaaa", &[(0, 4)])]),
    spec(r"a{3}", &[No("aa"), Yes("aaa")]),
    spec(r"a{2,}", &[No("a"), Yes("aa"), Iter("aaaa", &[(0, 4)])]),
    spec(r"[a-z]{1,3}", &[No("123"), Yes("a")]),

    // ---- leading class runs: the `ClassRun` start scan, and the fused entry
    // loop that trusts what it confirmed. A minimum of four is the threshold at
    // which the scan is used at all, so every one of these takes the fused path
    // where the plain `{1,3}` above does not. The haystacks probe what the
    // fusion must not break: a run exactly as long as the minimum, one longer
    // (so the loop still has work after the confirmed prefix), a run that ends
    // at the end of the haystack, a first run too short to qualify, and a
    // confirmed run that the rest of the pattern then rejects.
    spec(r"[a-z]{4}", &[No("abc"), Iter("abcd", &[(0, 4)]),
                        Iter("abcdefghi", &[(0, 4), (4, 8)]),
                        Iter("ab cdefg", &[(3, 7)])]),
    spec(r"[a-z]{4,6}", &[Iter("abcdefgh", &[(0, 6)]), No("abc")]),
    spec(r"[a-z]{4,6}?", &[Iter("abcdefgh", &[(0, 4), (4, 8)])]),
    spec(r"[a-z]{4,}", &[Iter("abcdefgh", &[(0, 8)]), No("abc")]),
    spec(r"[a-z]{4}9", &[No("abcdefg"), Iter("abcd9", &[(0, 5)]),
                         Iter("abcdefg9", &[(3, 8)])]),
    spec(r"([a-z]{4})", &[Caps("abcde", &[Some((0, 4)), Some((0, 4))])]),
    // A run whose class takes every non-ASCII character too: confirmed *bytes*
    // are not confirmed *characters* there, so this one must not be fused.
    spec(r"[^0-9]{4}", &[Yes("abcd"), Yes("\u{e9}\u{e9}\u{e9}\u{e9}"), No("ab1cd")]),

    // ---- single-char lazy loops -----------------------------------------
    spec(r"a*?b", &[Iter("aaab", &[(0, 4)]), No("aaa")]),
    spec(r"a+?b", &[Iter("aaab", &[(0, 4)]), No("b")]),
    // Lazy bounded, anchored both ends: the upper bound must stop expansion
    // (catches a dropped max-stop in the lazy single-loop body).
    spec(r"^a{1,3}?$", &[Yes("a"), Yes("aaa"), No("aaaa")]),
    spec(r"a{2,4}?", &[No("a"), Yes("aa")]),

    // ---- single-char atomic / possessive loops (no regex-crate oracle) --
    // The possessive `*+`/`++`/`{n,m}+` shorthand is PCRE/Java syntax; the
    // corpus default dialect (.NET) spells the same thing `(?>...)`.
    spec_no(r"a*+", Opts::DEFAULT.dialect("Pcre"), &[Iter("aaa", &[(0, 3)]), Yes("")]),
    spec_no(r"a++", Opts::DEFAULT.dialect("Pcre"), &[Iter("baaa", &[(1, 4)]), No("b")]),
    // Possessive consumes greedily and never gives back, so `a++a` cannot match.
    spec_no(r"a++a", Opts::DEFAULT.dialect("Pcre"), &[No("aaa"), No("a")]),
    spec_no(r"a{2,4}+", Opts::DEFAULT.dialect("Pcre"), &[No("a"), Yes("aa"), Iter("aaaaa", &[(0, 4)])]),
    spec_no(r"(?>a{2,4})", Opts::DEFAULT, &[No("a"), Yes("aa"), Iter("aaaaa", &[(0, 4)])]),
    // Possessive **general** (multi-char body) bounded loop -> the atomic general
    // loop emitter. The minimum (2) must be forced, and the finite maximum (3)
    // must cap the loop: "ab" (1 rep) fails the minimum; "abababab" (4 reps) is
    // capped to 3 -> span (0,6). Pins the forced-minimum and finite-max-cap paths.
    spec_no(r"(?:ab){2,3}+", Opts::DEFAULT.dialect("Pcre"),
        &[No("a"), No("ab"), Yes("abab"), Iter("abababab", &[(0, 6)])]),
    spec_no(r"(?>(?:ab){2,3})", Opts::DEFAULT,
        &[No("ab"), Yes("abab"), Iter("abababab", &[(0, 6)])]),

    // ---- vectorized loops: any / negated, min 0 / 1 ---------------------
    spec(r".*x", &[Iter("aaxbx", &[(0, 5)]), No("aa")]),
    spec(r".+x", &[Iter("aax", &[(0, 3)]), No("x")]),
    spec(r"[^,]+", &[Iter("ab,cd", &[(0, 2), (3, 5)])]),
    spec(r"[^,]*,", &[Iter("ab,cd,", &[(0, 3), (3, 6)])]),
    // Any/negated loop with min >= 2 must enforce the minimum even though the
    // unit is SIMD-scannable (catches mis-routing a min>=2 loop to the
    // vectorized fast path, which does not enforce a minimum).
    spec(r".{2,4}", &[No("a"), Yes("ab")]),
    spec(r"[^z]{2,3}", &[No("a"), Yes("ab")]),
    spec(r".{3,}", &[No("ab"), Yes("abc")]),

    // ---- general (multi-char body) loops --------------------------------
    spec(r"(?:ab)*", &[Yes("abab"), Yes("")]),
    spec(r"(?:ab)+", &[Iter("xababy", &[(1, 5)]), No("a")]),
    spec(r"(?:ab){2,3}", &[No("ab"), Yes("abab"), Iter("ababab ab", &[(0, 6)])]),
    spec(r"(?:ab){2}", &[No("ab"), Yes("abab")]),
    spec(r"(?:abc){2,}", &[No("abc"), Yes("abcabc")]),
    spec(r"(?:ab|cd)*e", &[Yes("abcde"), Yes("e"), No("abc")]),
    spec(r"(?:ab)*?c", &[Iter("ababc", &[(0, 5)]), No("abab")]),
    spec(r"(?:ab){1,3}?c", &[Iter("ababc", &[(0, 5)]), No("c")]),
    spec_no(r"(?>(?:ab)+)", Opts::DEFAULT, &[Iter("ababx", &[(0, 4)]), No("a")]),
    spec_no(r"(?>(?:ab)+)c", Opts::DEFAULT, &[Yes("ababc"), No("abab")]),

    // ---- alternations / literal switches --------------------------------
    spec(r"cat|dog|bird|fish|wolf", &[Yes("a dog here"), Yes("wolfpack"), No("snake")]),
    spec(r"a|b|c|d|e", &[Iter("xcz", &[(1, 2)]), No("fgh")]),
    spec(r"(?:foo|bar|baz|qux)+", &[Iter("foobarbaz", &[(0, 9)]), No("zzz")]),
    spec(r"(?:ab|abc|a)", &[Iter("abc", &[(0, 2)])]),
    spec(r"(?:abc|ab|a)", &[Iter("abc", &[(0, 3)])]),
    // A first-byte switch is only valid for ASCII leading chars: an alternation
    // whose branch leads with a non-ASCII char must fall back to a sequential
    // scan (catches truncating a non-ASCII first char to a single byte).
    spec(r"ω|δ|ax", &[Yes("ax"), Yes("δy"), Yes("ω"), No("zz")]),
    spec(r"été|ete|x", &[Yes("été"), Yes("ete"), Yes("x")]),
    // A two-branch alternation is the threshold for the switch; both branches must
    // still dispatch correctly.
    spec(r"foo|bar", &[Yes("foo"), Yes("bar"), No("baz")]),
    // RTL alternation with distinct ASCII leading chars: the first-byte switch is
    // forward-only, so a backward alternation must NOT use it.
    spec_no(r"cat|dog|bird", Opts::DEFAULT.rtl(), &[Yes("I love a dog"), Yes("a cat"), No("snake")]),
    spec_no(r"a|b|c", Opts::DEFAULT.rtl(), &[Iter("xbx", &[(1, 2)]), No("z")]),

    // ---- backward (right-to-left) loop variants (no oracle) -------------
    spec_no(r"[a-z]{2,4}", Opts::DEFAULT.rtl(), &[No("a"), Yes("ab"), Iter("abcdef", &[(0, 2), (2, 6)])]),
    spec_no(r"a+", Opts::DEFAULT.rtl(), &[Iter("aaab", &[(0, 3)])]),
    spec_no(r"(?:ab)+", Opts::DEFAULT.rtl(), &[Iter("xabab", &[(1, 5)])]),
    spec_no(r"a*?b", Opts::DEFAULT.rtl(), &[Yes("aaab")]),

    // ======================================================================
    // Parser stress: inline options, ASCII shorthands, capture numbering,
    // group forms, escapes, conditionals.
    // ======================================================================

    // ---- inline options (scoped and trailing) ---------------------------
    spec(r"(?i)abc", &[Yes("ABC"), Yes("AbC"), No("abd")]),
    spec(r"(?s)a.c", &[Yes("a\nc"), Yes("axc")]),
    spec_o(r"(?m)^x", Opts::DEFAULT, &[Iter("a\nx", &[(2, 3)])]),
    spec(r"(?x)a b c  # cmt", &[Yes("abc"), No("a b c")]),
    spec(r"(?i:ab)c", &[Yes("ABc"), No("ABC")]),
    spec(r"(?i)a(?-i)bc", &[Yes("Abc"), No("ABC")]),
    spec(r"(?U)a+", &[Iter("aaa", &[(0, 1), (1, 2), (2, 3)])]),
    spec(r"(?u)abc", &[Yes("abc"), No("xyz")]),
    spec(r"(?i-s)Ab", &[Yes("ab"), Yes("AB")]),

    // ---- ASCII (Unicode-disabled) shorthands ----------------------------
    spec(r"(?-u)\d+", &[Iter("12a", &[(0, 2)]), No("ab")]),
    spec(r"(?-u)\w+", &[Iter("ab_9!", &[(0, 4)])]),
    spec(r"(?-u)\s+", &[Iter("a  b", &[(1, 3)])]),
    spec(r"(?-u)\D+", &[Iter("ab12", &[(0, 2)])]),
    spec(r"(?-u)\W+", &[Iter("ab..", &[(2, 4)])]),
    spec(r"(?-u)\S+", &[Iter("a b", &[(0, 1), (2, 3)])]),

    // ---- capture numbering (prescan + group parsers) --------------------
    spec(r"(a)(b)(c)", &[Caps("abc", &[Some((0, 3)), Some((0, 1)), Some((1, 2)), Some((2, 3))])]),
    spec(r"(?:xy)(a)", &[Caps("xya", &[Some((0, 3)), Some((2, 3))])]),
    spec(r"(a(b)(c))", &[Caps("abc", &[Some((0, 3)), Some((0, 3)), Some((1, 2)), Some((2, 3))])]),
    spec(r"(?P<d>\d+)", &[Caps("42", &[Some((0, 2)), Some((0, 2))])]),
    spec(r"(?<yr>\d+)-(?<mo>\d+)", &[Caps("12-34", &[Some((0, 5)), Some((0, 2)), Some((3, 5))])]),
    // A non-participating optional group is None, later groups keep their numbers.
    spec(r"(a)?(b)", &[Caps("b", &[Some((0, 1)), None, Some((0, 1))])]),
    // Eight capture groups -> nine slots (group 0 + 8), exceeding the inline
    // capture buffer (`INLINE_GROUPS == 8`) so `Groups` allocates on the heap. The
    // rest of the capture specs stay within the inline cap, so this is the only
    // case exercising the heap-backed `Groups` path end to end.
    spec(r"(a)(b)(c)(d)(e)(f)(g)(h)", &[Caps("abcdefgh",
        &[Some((0, 8)), Some((0, 1)), Some((1, 2)), Some((2, 3)), Some((3, 4)),
          Some((4, 5)), Some((5, 6)), Some((6, 7)), Some((7, 8))])]),

    // ---- .NET-only group / reference forms (no oracle) ------------------
    spec_no(r"(?'n'\d+)", Opts::DEFAULT, &[Caps("42", &[Some((0, 2)), Some((0, 2))])]),
    spec_no(r"(?'a'\w)(?'b'\w)", Opts::DEFAULT, &[Caps("xy", &[Some((0, 2)), Some((0, 1)), Some((1, 2))])]),
    // Named conditional: `(?(name)yes|no)` selects on whether the group matched.
    spec_no(r"(?<x>a)?(?(x)b|c)", Opts::DEFAULT, &[Yes("ab"), Yes("c"), No("a")]),
    // Numeric conditional.
    spec_no(r"(a)?(?(1)b|c)", Opts::DEFAULT, &[Yes("ab"), Yes("c"), No("a")]),

    // ---- escapes & anchors ----------------------------------------------
    spec(r"\x41\x42", &[Yes("AB"), No("ab")]),
    spec(r"\u0041bc", &[Yes("Abc"), No("abc")]),
    spec(r"\cA", &[Yes("\u{1}"), No("A")]),
    spec(r"\Aabc\z", &[Yes("abc"), No("xabc"), No("abcx")]),
    spec(r"\bcat\b", &[Yes("a cat sat"), No("category")]),
    spec(r"\Bin\B", &[Yes("finer"), No("in")]),
    // `\G` (anchor to start) is .NET-only (no oracle).
    spec_no(r"\Gabc", Opts::DEFAULT, &[Yes("abc"), No("xabc")]),

    // ======================================================================
    // Mutation-core enrichment: target the codegen *prefilter/start-opt*
    // selection, the reverse inner-literal scanner, memchr loop scans, multibyte
    // decode / char boundaries, and char-class lowering — paths the bulk
    // parity/AT&T corpus covers but that pure feature-coverage specs miss. Match
    // offsets are deliberately NONZERO so a broken leading prefilter (one that
    // only probes position 0, or scans the wrong byte) drops the match and fails
    // the `Yes` check; the oracle pins exact spans where it can build the pattern.
    // ======================================================================

    // ---- leading-literal prefilter (memmem) at a nonzero offset ----------
    spec(r"needle", &[Yes("a haystack needle here"), No("a needl"), Iter("xxneedle", &[(2, 8)])]),
    spec(r"foobar", &[Yes("zzzfoobar"), No("fooba")]),

    // ---- leading-literal SET (Aho-Corasick prefilter over alternation) ---
    spec(r"apple|banana|cherry", &[Yes("i ate a banana today"), Yes("cherry pie"), No("a grape")]),
    // Case-folded leading set (ASCII case pair -> case-insensitive prefilter):
    // exercises set_as_case_pair / extract_lit folding and the `ci` literal path.
    spec(r"[Hh]ello", &[Yes("oh Hello there"), Yes("say hello"), No("a yellow")]),
    spec(r"[Ww]orld\b", &[Yes("the World today"), Yes("hello world"), No("worldwide")]),

    // ---- leading small ASCII set / bitmap (first_set_bytes, ascii_bitmap) -
    // A 3-byte leading set -> single memchr over {a,c,e}; match starts midway.
    spec(r"[ace]\d\d", &[Yes("xx c12 yy"), Yes("zza99"), No("b12")]),
    // Range-only ASCII class -> 128-bit bitmap membership (>=2 members, with gap).
    spec(r"[0-46-9]+", &[Iter("x123y", &[(1, 4)]), No("5"), Yes("789")]),
    // Mixed single + range class -> range_match_arms lo==hi vs lo..=hi arms.
    spec(r"[a-cx]+", &[Yes("zzabcx"), No("d")]),

    // ---- reverse inner-literal prefilter (broad leading set, rare inner) --
    // Prefix is a broad loop (never starts with a literal); the required inner
    // literal drives a backward scan. Matches sit at nonzero offsets so a
    // disabled/misdirected scanner drops them.
    spec(r"\w+zq", &[Yes("the abczq end"), No("abc"), Iter("xx_abczq", &[(0, 8)])]),
    spec(r".+END", &[Yes("blah blah END"), No("END")]),
    spec(r"[a-z]+ZZ", &[Yes("  abcZZ"), No("ZZ"), Yes("xZZ")]),

    // ---- negated-set memchr loop scans (loop_scan Stops, range <= 2) ------
    spec(r"[^,;]+", &[Iter("a,b;c", &[(0, 1), (2, 3), (4, 5)])]),
    spec(r"[^0-2]+", &[Iter("ab12cd", &[(0, 2), (4, 6)])]),

    // ---- multiple-match counting / iteration (search.rs count/find_all) --
    spec(r"\d+", &[Iter("a1b22c333d", &[(1, 2), (3, 5), (6, 9)])]),
    spec(r"\w+", &[Iter("one two three", &[(0, 3), (4, 7), (8, 13)])]),

    // ---- multibyte UTF-8 decode and char boundaries (unicode.rs) ---------
    // `.` must decode a 2-byte char as one unit.
    spec(r"a.c", &[Yes("aéc"), No("ac")]),
    // Word boundary around a multibyte word (is_boundary over non-ASCII).
    spec(r"\bfée\b", &[Yes("la fée ici"), No("féerie")]),
    // Backward decode + prev_char_boundary: variable-width lookbehind across a
    // multibyte char (no regex-crate oracle).
    spec_no(r"(?<=é)x", Opts::DEFAULT, &[Iter("éx ax", &[(2, 3)])]),

    // ---- builtin classes inside sets (char_class.rs builtin_contains) -----
    spec(r"[\d\s]+", &[Iter("ab 12 34 cd", &[(2, 9)]), No("xy")]),
    spec(r"[^\d]+", &[Iter("ab12", &[(0, 2)]), No("123")]),

    // ---- first-byte switch boundary (try_emit_switch) --------------------
    // Branches sharing a leading byte (cat/car) cannot use the byte switch; the
    // emitter must fall back to a sequential scan and still match every branch.
    spec(r"cat|car|dog", &[Yes("a car here"), Yes("the cat"), Yes("a dog"), No("a cow")]),

    // ---- start anchoring (anchored_to_start): only position 0 is viable ---
    spec(r"^foo", &[Yes("foobar"), No("xfoo")]),

    // ======================================================================
    // Mutation-core enrichment (round 2): kill codegen survivors where an
    // over-eager optimization would silently narrow candidate starts, scan the
    // wrong bytes, over-run a loop bound, or collide loop-bookkeeping slots.
    // ======================================================================

    // ---- set_as_case_pair must reject non-case-pair leading sets ----------
    // `[a-zA-Z]` is an ASCII *range* pair, not a single-char case pair. If the
    // case-pair detector's `lo == hi && is_ascii_alphabetic` guard is loosened
    // (to `true`, `||`, or `!=`), it would fold `[a-zA-Z]` to the case-insensitive
    // literal `a` and build an `a/A`-only prefilter — dropping matches that begin
    // with any other letter. Matches at nonzero offsets on non-`a/A` letters pin it.
    spec(r"[a-zA-Z]foo", &[Yes("bfoo"), Yes("zfoo"), Iter("  xfoo", &[(2, 6)]), No("1foo"), No("_foo")]),
    // A negated set is never a case pair. If the `cc.negated || ...` guard's first
    // `||` becomes `&&`, `[^Aa]` is mis-folded to the ci literal `a`, whose prefilter
    // scans only `a/A` and drops the real (non-`a/A`) starts.
    spec(r"[^Aa]foo", &[Yes("xfoo"), Iter("  zfoo", &[(2, 6)]), No("afoo"), No("Afoo")]),

    // ---- loop_scan must not truncate a non-ASCII unit into a memchr stop ---
    // `[^é]` is `Notone('é')`; `é` is non-ASCII, so no SIMD `memchr` scan applies.
    // Forcing the `c.is_ascii()` guard to `true` would scan for byte `é as u8`
    // (0xE9), which never appears in the UTF-8 of `é` (C3 A9) — so the negated loop
    // would run straight past `é` and over-match. Exact spans catch the over-run.
    spec(r"[^é]+", &[Iter("aébc", &[(0, 1), (3, 5)]), Iter("xé", &[(0, 1)])]),
    // A narrow non-ASCII negated *range* `[^α-γ]` (α..γ = U+03B1..U+03B3): loosening
    // the range guard scans for the truncated low bytes B1..B3, which are the UTF-8
    // trailing bytes of α/β/γ — mis-detecting stop positions mid-character.
    spec(r"[^α-γ]+", &[Iter("xλδα", &[(0, 5)]), Iter("αx", &[(2, 3)])]),

    // ---- a 64-copy fixed repetition compiles and matches ------------------
    // `(?:ab){64}` has `min == max`, so the unroll budget -- which bounds the
    // *optional* layers, `max - min` -- sees `0` and the whole repetition lowers
    // to a 64-copy chain. What this case pins is that a chain that long compiles
    // and matches exactly 64 repetitions, no more and no fewer.
    //
    // It pins nothing about the `MAX_UNROLL` boundary, despite an earlier
    // comment here claiming it did: `MAX_UNROLL` is 12, not 64, and turning the
    // `max - min > MAX_UNROLL` reject into `>=` leaves the compared value at `0`
    // either way, so that mutant survives this case untouched. The boundary is
    // guarded symbolically instead, by
    // `emit::tests::emitter::bounded_general_loop_unrolls_to_the_limit_then_counts`,
    // which asserts on the emitted code -- the only place the two shapes differ.
    spec(r"(?:ab){64}",
        &[Yes("abababababababababababababababababababababababababababababababababababababababababababababababababababababababababababababababababab"),
          No("abab"), No("")]),

    // ---- atomic general loop over an empty-capable body -------------------
    // `(?>(?:a?b?)*)`: the child `(?:a?b?)` matches empty, so the loop's progress
    // guard `np > p` must stop it. Relaxing to `np >= p` treats an empty iteration
    // as progress and spins forever (caught as a timeout). No regex-crate oracle
    // for atomic groups.
    spec_no(r"(?>(?:a?b?)*)", Opts::DEFAULT, &[Yes("ab"), Yes(""), Yes("xyz")]),

    // ---- nested general loops each get distinct bookkeeping slots ---------
    // Two nested empty-capable general loops (captures keep them from collapsing
    // to single-char loops) exercise `alloc_slot`'s per-loop `Caps` slot
    // allocation and the nested empty-iteration termination logic.
    spec(r"((a?)*)*b", &[Yes("aaab"), Yes("b"), No("aaa")]),
    spec(r"(?:(?:a?b?)*)*c", &[Yes("ababc"), Yes("c"), No("abab")]),

    // ---- migrated reduce/emit sweep (was `coverage_tests::pipeline::reductions`)
    // These patterns were chosen to drive the reduce passes -- set merging, prefix
    // extraction, literal coalescing, nested-loop flattening, auto-atomicity -- but
    // the sweep only asserted that `build()` returned `Ok`, so a reduce pass that
    // produced a *wrong* program still passed. They live here now, where each one
    // carries haystack expectations and the `regex`-crate oracle sees the ones it
    // can build.
    spec(r"cat|car|cab", &[Yes("cat"), Yes("abcabc"), No("cot"), No("a")]),
    spec(r"(?:ab)(?:cd)", &[Yes("abcd"), Yes("abcdef"), No("abc"), No("abcz")]),
    spec(r"a+b+c+", &[Yes("abc"), Yes("abcdef"), No("ab"), No("aab")]),
    spec(r"(a+)+b", &[Yes("ab"), Yes("abcdef"), No("a\nb"), No("a b")]),
    spec(r"(a|b)*c", &[Yes("abc"), Yes("cdef"), No("ab"), No("aab")]),
    spec(r"\d+\D", &[Yes("9a"), Yes("0z"), No("a"), No("9")]),
    spec(r"[abc]|[def]", &[Yes("ab"), Yes("ef"), No(""), No("z")]),
    spec(r"(?:foo|foobar)baz", &[Yes("foobaz"), Yes("foobarbaz"), No("foobar"), No("foo")]),
    spec(r"a{2}a{3}", &[Yes("aaaaa"), Yes("aaaaaaaaaaaa"), No("aaaa"), No("aaa")]),
    spec(r"x?x?x?", &[Yes("ab"), Yes("xy")]),
    spec(r"(?:){3}", &[Yes("ab"), Yes("xy")]),
    spec(r"(?:\b)*", &[Yes("ab"), Yes("xy")]),
    spec(r"(?:\b){2}", &[Yes("ab"), Yes("xy"), No(""), No(" ")]),
    spec(r"(a{2}){3}", &[Yes("aaaaaa"), Yes("aaaaaaaaaaaa"), No("aaaaa"), No("aaaa")]),
    spec(r"(a{2,3}){2,4}", &[Yes("aaaa"), Yes("aaaaaaaaaaaa"), No("aaa"), No("aaab")]),
    spec(r"(a*){2}", &[Yes("ab"), Yes("xy")]),
    spec(r"[^a]", &[Yes("ab"), Yes("xy"), No("a"), No("aa")]),
    spec(r"[\d]", &[Yes("42"), Yes("9a"), No(""), No("a")]),
    spec(r"[\D]", &[Yes("ab"), Yes("xy"), No(""), No("0")]),
    spec(r"[\w]", &[Yes("ab"), Yes("xy"), No(""), No(" ")]),
    spec(r"[\W]", &[Yes("a:"), Yes("9 "), No("a"), No("ab")]),
    spec(r"[\s]", &[Yes("9 "), Yes("0\t"), No("9"), No("9a")]),
    spec(r"[\S]", &[Yes("ab"), Yes("xy"), No(""), No(" ")]),
    spec(r"[\p{L}]", &[Yes("ab"), Yes("xy"), No(""), No("0")]),
    spec(r"[\P{L}]", &[Yes("42"), Yes("9a"), No(""), No("a")]),
    spec(r"[\p{Lu}\d]", &[Yes("42"), Yes("AZ"), No(""), No("a")]),
    spec(r"(?>(a))", &[Yes("ab"), Yes("all that jazz"), No("b"), No("")]),
    spec(r"(?=(a))b", &[No(""), No("a")]),
    spec(r"(?<=(a))b", &[Yes("ab"), Yes("abcdef"), No("a\nb"), No("a b")]),
    spec(r"(?:ab+)+", &[Yes("ab"), Yes("abcdef"), No("a\nb"), No("a b")]),
    spec(r"(?:(?:xy)+)+", &[Yes("xy"), Yes("xyxy"), No("x"), No("y")]),
    spec(r"(?:a|bc)*", &[Yes("ab"), Yes("xy")]),
    spec(r"[abc]d", &[Yes("abcd"), Yes("cdef"), No("abc"), No("abcz")]),
    spec(r"a+b", &[Yes("ab"), Yes("abcdef"), No("a\nb"), No("a b")]),
    spec(r"(ab)c", &[Yes("abc"), Yes("abcdef"), No("ab"), No("aab")]),
    spec(r"(?>ab)c", &[Yes("abc"), Yes("abcdef"), No("ab"), No("aab")]),
    spec(r"\d{2,4}x", &[Yes("12x"), No("1x"), No("x")]),
    spec(r"(?:\b)+", &[Yes("ab"), Yes("xy"), No(""), No(" ")]),
    spec(r"(?:^)+", &[Yes("ab"), Yes("xy")]),
    spec(r"[abc]+", &[Yes("ab"), Yes("cot"), No(""), No("d")]),
    spec(r"(?:[a-z]+)+", &[Yes("ab"), Yes("xy"), No(""), No("0")]),
    spec(r"(?>(a))b", &[Yes("ab"), Yes("abcdef"), No("a\nb"), No("a b")]),
    spec(r"((a))+", &[Yes("ab"), Yes("all that jazz"), No("b"), No("")]),
    spec(r"\d+[a-z]", &[Yes("9a"), Yes("0z"), No("a"), No("9")]),
    spec(r"[0-9]+\s", &[Yes("9 "), Yes("0\t"), No("9"), No(" ")]),
    spec(r"\w+:", &[Yes("a:"), Yes("key:"), No("a"), No(":")]),
    spec(r"[a-z]+\d", &[Yes("a9"), Yes("ab1"), No("a"), No("9")]),
    spec(r"[^x]+x", &[Yes("1x"), Yes("fooqux"), No("x"), No("1")]),
    spec(r"[-\w]", &[Yes("ab"), Yes("xy"), No(""), No(" ")]),
    spec(r"(?<a>x)(?<b>y)\k<a>\k<b>", &[Yes("xyxy"), No("xy"), No("xx")]),
    spec(r"a{0,}", &[Yes("ab"), Yes("xy")]),
    spec(r"a{1,}", &[Yes("ab"), Yes("all that jazz"), No("b"), No("")]),
    spec(r"a{10,20}", &[Yes("aaaaaaaaaaaa"), No("aaaaaaa"), No("aaaaaa")]),
    spec(r"(?:){0,5}", &[Yes("ab"), Yes("xy")]),
    spec(r"(?-i-s:abc)", &[Yes("abc"), Yes("abcdef"), No("ab"), No("aab")]),
    spec(r"\cI", &[Yes("0\t"), Yes("\t"), No("0"), No("0z")]),
    spec(r"\e", &[Yes("\u{1b}"), No(""), No("a")]),
    spec(r"[\x41-\x5a]", &[Yes("AZ"), Yes("aXb"), No(""), No("a")]),
    spec(r"(?>(?>a+))", &[Yes("ab"), Yes("all that jazz"), No("b"), No("")]),
    spec(r"(?=(?=a))b", &[No(""), No("a")]),
    spec(r"x|y|z|w|v|u|t", &[Yes("xy"), Yes("Zz"), No(""), No("a")]),
    spec(r"foobar|foobaz|fooqux", &[Yes("foobar"), Yes("fooqux"), No("foo"), No("
bar")]),
    spec(r"\b(?:\w+)\b", &[Yes("ab"), Yes("xy"), No(""), No(" ")]),
    spec(r"a{1,2}b", &[Yes("ab"), Yes("abcdef"), No("a\nb"), No("a b")]),
    spec(r"ab{1,1}", &[Yes("ab"), Yes("abcdef"), No("a\nb"), No("a b")]),
    spec(r"(?:ab){1,1}", &[Yes("ab"), Yes("abcdef"), No("a\nb"), No("a b")]),
    spec(r"(?:ab){0,0}", &[Yes("ab"), Yes("xy")]),
    spec(r"(?:ab){1,}", &[Yes("ab"), Yes("abcdef"), No("a\nb"), No("a b")]),
    spec(r"(?i)a", &[Yes("ab"), Yes("AZ"), No("b"), No("")]),
    spec(r"(?i)é", &[Yes("é"), Yes("É"), No(""), No("a")]),
    spec(r"(?i)[é]", &[Yes("é"), Yes("É"), No(""), No("a")]),
    spec(r"[A-Z]foo", &[Yes("Xfoo"), Yes("Afoo"), No("foo"), No("xfoo")]),
    spec(r"[\u0080-\u0090]bar", &[Yes("\u{85}bar"), Yes("A\u{80}bar"), No("Abar"), No("ba")]),
    spec(r"[A-Z\u0080]bar", &[Yes("\u{80}bar"), Yes("Abar"), No("\u{85}bar"), No("ba")]),
    spec(r"(?:ab|cd)ef", &[Yes("cdef"), Yes("abef"), No("ef"), No("abcdeZ")]),
    spec(r"(?:a|[^b])c", &[Yes("a#c"), Yes("a c"), No("abc"), No("abcd")]),
    spec(r"[a-z]{2,4}Z", &[Yes("abZ"), Yes("zzZ"), No("ab"), No("aZ")]),
    spec(r"[A-Z]{2,4}z", &[Yes("ABz"), Yes("ABCz"), No("AB"), No("z")]),
    spec(r"\S+end", &[Yes("xend"), Yes("theend"), No("end"), No("d")]),
    spec(r".*?z", &[Yes("Zz"), Yes("all that jazz"), No("Z"), No("AZ")]),
    spec(r"(?s).*z", &[Yes("Zz"), Yes("all that jazz"), No("Z"), No("AZ")]),
    spec(r"(?s).+z", &[Yes("Zz"), Yes("all that jazz"), No("z"), No("Z")]),
    spec(r"[^ab]*z", &[Yes("Zz"), Yes("all that jazz"), No("Z"), No("AZ")]),
    spec(r"[^a-c]*z", &[Yes("Zz"), Yes("all that jazz"), No("Z"), No("AZ")]),
    spec(r"(?:ab)+z", &[Yes("abz"), Yes("abz9"), No("abcz"), No("ab")]),
    spec(r"(?:ab)*?z", &[Yes("Zz"), Yes("all that jazz"), No("Z"), No("AZ")]),
    spec(r"(?:ab)??z", &[Yes("Zz"), Yes("all that jazz"), No("Z"), No("AZ")]),
    spec(r"[^x][qz]", &[Yes("Zz"), Yes("qq"), No("z"), No("Z")]),
    spec(r"[ab][qz]", &[Yes("aq"), Yes("all that jazz"), No("a"), No("q")]),
    spec(r"\w+jazz", &[Yes("_jazz"), Yes("thatjazz"), No("jazz"), No("jazzy")]),

    // Patterns whose meaning is dialect-specific. The sweep ran all of these under
    // PCRE, where neither `-[...]` subtraction nor `&&` intersection exists -- so
    // the comments describing them as subtraction/intersection documented behaviour
    // the test never actually exercised. Each is now pinned to the dialect that
    // gives it the documented meaning.

    // .NET class subtraction. `[a-z-[a-z]]` is empty, so the concatenation around
    // it can never match. The `regex` crate reads `-[` literally, so no oracle.
    spec_no(r"a[a-z-[a-z]]b", Opts::DEFAULT, &[No("ab"), No("axb"), No("azb"), No("az]b")]),
    // Subtraction under case-insensitivity: `A-Z` minus `B`, folded.
    spec_no(r"(?i)[A-Z-[B]]", Opts::DEFAULT, &[Yes("a"), Yes("Z"), No("b"), No("B")]),
    // Rust-dialect class intersection.
    spec_o(r"[a-z&&[^aeiou]]", Opts::DEFAULT.dialect("Rust"), &[Yes("b"), Yes("z"), No("a"), No("e")]),
    spec_o(r"[a-z&&b]", Opts::DEFAULT.dialect("Rust"), &[Yes("b"), No("a"), No("&")]),

    // A dash adjacent to a class built-in is a literal member, not a range
    // endpoint -- the set is `{a, -, digits}` and `{digits, -, z}` respectively.
    spec_no(r"[a-\d]", Opts::DEFAULT, &[Yes("a"), Yes("-"), Yes("5"), No("b")]),
    spec_no(r"[\d-z]", Opts::DEFAULT, &[Yes("5"), Yes("-"), Yes("z"), No("y")]),

    // Conditionals. No `regex`-crate oracle for any of these.
    // Lookahead condition: the `y` branch is taken only where `x` follows, which
    // is exactly where `y` cannot match -- so only the `z` branch is reachable.
    spec_no(r"(?(?=(x))y|z)", Opts::DEFAULT, &[Yes("z"), Yes("xz"), No("xy"), No("y")]),
    spec_no(r"(?(?=(a))(b)|(c))", Opts::DEFAULT, &[Yes("c"), Yes("ac"), No("ab"), No("b")]),
    // Group 1 is always set by the time the conditional is reached.
    spec_no(r"(a)(?(1)(x)|y)", Opts::DEFAULT, &[Yes("ax"), No("ay"), No("a")]),
    // The named group the condition tests is defined *after* it, so it is never
    // set when the condition runs: the `0` branch is the only reachable one.
    spec_no(r"(?(<a>)1|0)(?<a>z)?", Opts::DEFAULT, &[Yes("0"), Yes("0z"), No("1"), No("z")]),
    // Both branches are optional, so this matches empty everywhere.
    spec_no(r"(?(1)(x)|(y))?", Opts::DEFAULT, &[Yes(""), Yes("q")]),

    // Inline comments are erased; the pattern is just `z`.
    spec_no(r"(?#x)(?#y)z", Opts::DEFAULT, &[Yes("z"), No("y"), No("")]),
    // Extended mode: the spaces are skipped and `# c` is a comment, so this is
    // the case-insensitive pattern `a` -- not a literal containing `#`.
    spec(r"(?i)(?s)(?m)(?x) a # c", &[Yes("a"), Yes("A"), No("b"), No("#")]),
    // `{b}` is not a quantifier, so it stays literal text.
    spec(r"a{b}", &[Yes("a{b}"), No("ab"), No("a")]),

    // Variable-length negative lookbehind (.NET only).
    spec_no(r"(?<![ab]+)c", Opts::DEFAULT, &[Yes("c"), Yes("xc"), No("ac"), No("bbc")]),

];
