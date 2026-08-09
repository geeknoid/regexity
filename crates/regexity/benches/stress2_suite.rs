// Rust-dialect patterns aimed at design mechanisms not isolated by the original
// stress suite.

use std::sync::OnceLock;

use regexity::{Regex, regex};

pub struct StressCase {
    pub name: &'static str,
    pub pattern: &'static str,
    pub about: &'static str,
    pub haystack: fn() -> &'static str,
    pub regexity: fn(&str) -> usize,
}

fn repeat_to(seed: &str, bytes: usize) -> String {
    let mut text = String::with_capacity(bytes + seed.len());
    while text.len() < bytes {
        text.push_str(seed);
    }
    text
}

fn greek_number_pairs() -> &'static str {
    static TEXT: OnceLock<String> = OnceLock::new();
    TEXT.get_or_init(|| repeat_to("Α1Β2Γ3Δ4Ε5Ζ6Η7Θ8Y ", 32 * 1024))
}

fn combining_sequences() -> &'static str {
    static TEXT: OnceLock<String> = OnceLock::new();
    TEXT.get_or_init(|| repeat_to("a\u{301}b\u{308}c\u{327}defghijkY ", 16 * 1024))
}

fn unicode_casefolds() -> &'static str {
    static TEXT: OnceLock<String> = OnceLock::new();
    TEXT.get_or_init(|| repeat_to("STRAẞESTRAẞESTRAẞESTRAẞESTRAẞESTRAẞESTRAẞESTRAẞEY ", 16 * 1024))
}

fn unicode_boundaries() -> &'static str {
    static TEXT: OnceLock<String> = OnceLock::new();
    TEXT.get_or_init(|| {
        repeat_to(
            "абвгде-жзийкл-мнопрс-тфхцчш-щъыьэю абвгдежз ",
            16 * 1024,
        )
    })
}

fn ambiguous_words() -> &'static str {
    static TEXT: OnceLock<String> = OnceLock::new();
    TEXT.get_or_init(|| "ababababababababababababababababababababababababY".to_owned())
}

fn colon_hex() -> &'static str {
    static TEXT: OnceLock<String> = OnceLock::new();
    TEXT.get_or_init(|| repeat_to("01:23:45:67:89:AB:CD:EF:01:23:45:67:89:AB:CD:EG ", 16 * 1024))
}

fn nested_domains() -> &'static str {
    static TEXT: OnceLock<String> = OnceLock::new();
    TEXT.get_or_init(|| {
        repeat_to(
            "https://alpha-beta.gamma-delta.example.invalid/pathY ",
            16 * 1024,
        )
    })
}

fn bounded_lazy_logs() -> &'static str {
    static TEXT: OnceLock<String> = OnceLock::new();
    TEXT.get_or_init(|| {
        repeat_to(
            "ordinary log text WARNING:1234567 ordinary ERROR:7654321 ",
            16 * 1024,
        )
    })
}

fn repeated_keyword_alternation() -> &'static str {
    static TEXT: OnceLock<String> = OnceLock::new();
    TEXT.get_or_init(|| repeat_to("foobarfoobazfooquxfoozapfoobarfoobazfooquxfoozapY ", 8 * 1024))
}

fn capture_heavy_failure() -> &'static str {
    static TEXT: OnceLock<String> = OnceLock::new();
    TEXT.get_or_init(|| repeat_to("abcaabdaabeaabfaabgaabhaabiaabjY ", 4 * 1024))
}

macro_rules! stress_cases {
    ($($ty:ident, $name:literal, $pattern:literal, $haystack:ident, $about:literal;)*) => {
        $(#[cfg(any(not(icount_isolate), icount_case = $name))]
        regex!($ty, $pattern);)*

        pub static CASES: &[StressCase] = &[
            $(#[cfg(any(not(icount_isolate), icount_case = $name))]
            StressCase {
                name: $name,
                pattern: $pattern,
                about: $about,
                haystack: $haystack,
                regexity: |text| $ty.count(text),
            }),*
        ];
    };
}

stress_cases! {
    GreekNumberPairs,
    "greek-number-pairs",
    r"(?:\p{Greek}\p{N}){8}X",
    greek_number_pairs,
    "fixed Unicode category pairs outside the specialized general-letter path";

    CombiningMarkRuns,
    "combining-mark-runs",
    r"(?:\p{L}\p{M}{0,2}){12}X",
    combining_sequences,
    "variable-width combining-mark runs nested inside a Unicode repetition";

    UnicodeCaseFoldRepeat,
    "unicode-casefold-repeat",
    r"(?i:straße){8}X",
    unicode_casefolds,
    "Unicode case-insensitive literals repeated without an ASCII prefilter";

    UnicodeWordBoundaries,
    "unicode-word-boundaries",
    r"\b(?:\w{6}\W){8}\w{6}\b",
    unicode_boundaries,
    "Unicode word classes and boundaries around a fixed repeated structure";

    AmbiguousWordRepeat,
    "ambiguous-word-repeat",
    r"(?:ab|aba|abab){12,20}Z",
    ambiguous_words,
    "overlapping multi-byte alternatives with many bounded decompositions";

    ColonHexStructure,
    "colon-hex-structure",
    r"(?:[A-F0-9]{2}:){15}[A-F0-9]{2}",
    colon_hex,
    "successful fixed ASCII structure with no multi-byte literal";

    NestedDomainLoops,
    "nested-domain-loops",
    r"(?:https?://)?(?:[a-z0-9-]+\.){4}[a-z]{2,8}/Z",
    nested_domains,
    "nested variable repetitions with a late failing literal";

    BoundedLazyLogPrefix,
    "bounded-lazy-log-prefix",
    r"(?s:.{0,256}?)(?:ERROR|WARNING):[0-9]{8}",
    bounded_lazy_logs,
    "bounded lazy wildcard before an alternation and near-matching numeric suffix";

    RepeatedKeywordAlternation,
    "repeated-keyword-alternation",
    r"(?:foobar|foobaz|fooqux|foozap){8}X",
    repeated_keyword_alternation,
    "a repeated shared-prefix literal alternation rather than a top-level literal set";

    CaptureHeavyFailure,
    "capture-heavy-failure",
    r"(ab(c|d|e|f|g|h|i|j)){16}Z",
    capture_heavy_failure,
    "many repeated capture writes before a late failure";
}
