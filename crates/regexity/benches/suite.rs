// Shared "sherlock" benchmark suite: matchers generated at compile time via the
// `regex!` macro, plus a registry of `(name, pattern, expected-count, matcher)`.
//
// Included (via `include!`) by the criterion benchmark (`benches/sherlock.rs`), the
// count-verification test (`tests/sherlock_counts.rs`), and the comparison example
// (`examples/cmp.rs`). It is *not* a benchmark target itself (`autobenches = false`).
//
// The *patterns* come from rebar's "sherlock" suite. The *counts* do not, and used
// to claim they did: the column was pasted from rebar without being re-measured
// against the haystack committed here, which is a different (smaller) file than
// rebar's. 36 of the 39 numbers were wrong -- `the-lower` by a factor of three,
// `name-sherlock` by eight, and `everything-greedy` was not a match count at all
// but the haystack's byte length. Nothing noticed, because the column was carried
// in the struct, printed in failure messages and asserted by no test.
//
// It is now `recorded`: counts measured against *this* haystack and corroborated
// by the `regex` crate on every one of them, asserted by `tests/sherlock_counts.rs`
// together with a length-and-digest pin on the haystack itself. Regenerating them
// means changing the haystack, which fails that pin first.
//
// Generating the matchers with `regex!` keeps this a normal benchmark — no
// `build.rs` on the production crate (which would run for every downstream
// consumer).

use ::regexity::{Regex, regex};

/// The benchmark haystack (Project Gutenberg's "The Adventures of Sherlock Holmes"),
/// compiled in so matching is self-contained. Resolved from the manifest dir so the
/// path works regardless of which file includes this one.
pub const HAYSTACK: &str =
    include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/benches/sherlock.txt"));

/// One benchmark case: its rebar name, source pattern, recorded match count over
/// [`HAYSTACK`], and our generated matcher's count function.
pub struct Bench {
    pub name: &'static str,
    pub pattern: &'static str,
    pub case_insensitive: bool,
    /// Matches over [`HAYSTACK`], measured here and cross-checked against the
    /// `regex` crate. Not a rebar figure; see the note at the top of this file.
    pub recorded: usize,
    pub ours: fn(&str) -> usize,
}

/// Build the equivalent `regex` crate matcher for a case (Unicode on, to match our
/// always-Unicode semantics).
#[must_use]
pub fn regex_for(b: &Bench) -> regex::Regex {
    regex::RegexBuilder::new(b.pattern)
        .case_insensitive(b.case_insensitive)
        .unicode(true)
        .build()
        .expect("pattern should compile in the regex crate")
}

/// Declare one matcher, with or without case-insensitivity, via the `regex!` macro.
macro_rules! decl_matcher {
    ($ty:ident, $pat:literal, true) => { regex!($ty, $pat, case_insensitive); };
    ($ty:ident, $pat:literal, false) => { regex!($ty, $pat); };
}

/// Generate every matcher type and the `BENCHES` registry from one table.
macro_rules! sherlock_suite {
    ($($ty:ident, $name:literal, $pat:literal, $ci:tt, $recorded:literal;)*) => {
        $( decl_matcher!($ty, $pat, $ci); )*

        pub static BENCHES: &[Bench] = &[
            $( Bench {
                name: $name,
                pattern: $pat,
                case_insensitive: $ci,
                recorded: $recorded,
                ours: |s| $ty.count(s),
            } ),*
        ];
    };
}

sherlock_suite! {
    NameSherlock, "name-sherlock", "Sherlock", false, 97;
    NameHolmes, "name-holmes", "Holmes", false, 461;
    NameSherlockHolmes, "name-sherlock-holmes", "Sherlock Holmes", false, 91;
    NameSherlockCasei, "name-sherlock-casei", "Sherlock", true, 102;
    NameHolmesCasei, "name-holmes-casei", "Holmes", true, 467;
    NameSherlockHolmesCasei, "name-sherlock-holmes-casei", "Sherlock Holmes", true, 96;
    NameWhitespace, "name-whitespace", r"Sherlock\s+Holmes", false, 97;
    NameAlt1, "name-alt1", "Sherlock|Street", false, 158;
    NameAlt2, "name-alt2", "Sherlock|Holmes", false, 558;
    NameAlt3, "name-alt3", "Sherlock|Holmes|Watson|Irene|Adler|John|Baker", false, 740;
    NameAlt3Casei, "name-alt3-casei", "Sherlock|Holmes|Watson|Irene|Adler|John|Baker", true, 753;
    NameAlt4, "name-alt4", "Sher[a-z]+|Hol[a-z]+", false, 582;
    NameAlt4Casei, "name-alt4-casei", "Sher[a-z]+|Hol[a-z]+", true, 697;
    NameAlt5, "name-alt5", "Sherlock|Holmes|Watson", false, 639;
    NameAlt5Casei, "name-alt5-casei", "Sherlock|Holmes|Watson", true, 650;
    NoMatchUncommon, "no-match-uncommon", "zqj", false, 0;
    NoMatchCommon, "no-match-common", "aqj", false, 0;
    NoMatchReallyCommon, "no-match-really-common", "aei", false, 0;
    TheLower, "the-lower", "the", false, 7218;
    TheUpper, "the-upper", "The", false, 741;
    TheCasei, "the-casei", "the", true, 7987;
    EverythingGreedy, "everything-greedy", ".*", false, 13053;
    EverythingGreedyNl, "everything-greedy-nl", "(?s).*", false, 1;
    Letters, "letters", r"\pL", false, 447160;
    LettersUpper, "letters-upper", r"\p{Lu}", false, 14180;
    LettersLower, "letters-lower", r"\p{Ll}", false, 432980;
    Words, "words", r"\w+", false, 109214;
    BeforeHolmes, "before-holmes", r"\w+\s+Holmes", false, 319;
    BeforeAfterHolmes, "before-after-holmes", r"\w+\s+Holmes\s+\w+", false, 137;
    HolmesCocharWatson, "holmes-cochar-watson", "Holmes.{0,25}Watson|Watson.{0,25}Holmes", false, 7;
    // holmes-coword-watson is intentionally omitted: it is a catastrophic-backtracking
    // pattern (nested unbounded `.+` inside a bounded `{0,10}` repetition) that takes
    // >180s on this 595KB haystack with a backtracking engine. The `regex` crate
    // handles it only via its lazy DFA. Restore once a lazy-DFA backend exists.
    Quotes, "quotes", "[\"'][^\"']{0,30}[?!.][\"']", false, 769;
    LineBoundarySherlockHolmes, "line-boundary-sherlock-holmes", "(?m)^Sherlock Holmes|Sherlock Holmes$", false, 37;
    WordEndingN, "word-ending-n", r"\b\w+n\b", false, 8366;
    RepeatedClassNegation, "repeated-class-negation", "[a-q][^u-z]{13}x", false, 140;
    IngSuffix, "ing-suffix", "[a-zA-Z]+ing", false, 2824;
    IngSuffixLimitedSpace, "ing-suffix-limited-space", r"\s[a-zA-Z]{0,12}ing\s", false, 2079;
    QuotedSpan, "quoted-span", "\"[^\"]*\"", false, 2557;
    AngleSpan, "angle-span", "<[^>]*>", false, 0;
    Paren, "paren-span", r"\([^)]*\)", false, 25;
}
