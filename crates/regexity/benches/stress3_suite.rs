// Rust-dialect patterns aimed at mechanisms not isolated by the first two
// adversarial suites.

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

fn folded_headers() -> &'static str {
    static TEXT: OnceLock<String> = OnceLock::new();
    TEXT.get_or_init(|| {
        repeat_to(
            "Content-Type: content-type: CONTENT-TYPE: CoNtEnT-TyPe: content-type: CONTENT-TYPE:Y ",
            16 * 1024,
        )
    })
}

fn nullable_ambiguity() -> &'static str {
    static TEXT: OnceLock<String> = OnceLock::new();
    TEXT.get_or_init(|| repeat_to("aaaaaaaaaaaaaaaaaaaaaaaaY ", 8 * 1024))
}

fn long_fixed_ascii() -> &'static str {
    static TEXT: OnceLock<String> = OnceLock::new();
    TEXT.get_or_init(|| {
        repeat_to(
            "0123ABCD-4567EF89-89ABCDEF-CDEF0123-0123ABCD-4567EF89-89ABCDEF-CDEF0123-0123ABCD-4567EF89 ",
            16 * 1024,
        )
    })
}

fn escaped_fields() -> &'static str {
    static TEXT: OnceLock<String> = OnceLock::new();
    TEXT.get_or_init(|| {
        repeat_to(
            r#""alpha\nbeta\\gamma\"delta-alpha-beta-gamma-delta-alpha-beta-gamma"Y "#,
            16 * 1024,
        )
    })
}

fn multiline_records() -> &'static str {
    static TEXT: OnceLock<String> = OnceLock::new();
    TEXT.get_or_init(|| {
        repeat_to(
            "ABC1234,DEF5678,GHI9012,JKL3456,MNO7890,PQR1234,STU5678,VWX901Y\n",
            16 * 1024,
        )
    })
}

fn negated_unicode() -> &'static str {
    static TEXT: OnceLock<String> = OnceLock::new();
    TEXT.get_or_init(|| {
        repeat_to(
            "αβγδ абвг 漢字語文 éèêë øåæœ αβγδ абвг 漢字語文 éèêY ",
            16 * 1024,
        )
    })
}

fn numeric_addresses() -> &'static str {
    static TEXT: OnceLock<String> = OnceLock::new();
    TEXT.get_or_init(|| {
        repeat_to(
            "255.254.253.252:65534 192.168.001.100:65534 127.000.000.001:65534Y ",
            16 * 1024,
        )
    })
}

fn shared_prefix_words() -> &'static str {
    static TEXT: OnceLock<String> = OnceLock::new();
    TEXT.get_or_init(|| {
        repeat_to(
            "transactional transformations transmitted transportations transistor ",
            16 * 1024,
        )
    })
}

fn optional_separators() -> &'static str {
    static TEXT: OnceLock<String> = OnceLock::new();
    TEXT.get_or_init(|| {
        repeat_to(
            "2024-08/220102030405060708Y 202408220102030405060708Y ",
            16 * 1024,
        )
    })
}

fn captured_assignments() -> &'static str {
    static TEXT: OnceLock<String> = OnceLock::new();
    TEXT.get_or_init(|| {
        repeat_to(
            "name=1234;kind=5678;mode=9012;path=3456;size=7890;time=1234;type=5678;user=9012;END ",
            16 * 1024,
        )
    })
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
    FoldedHeaderLoop,
    "folded-header-loop",
    r"(?i:content-type:\x20){6}X",
    folded_headers,
    "repeated ASCII case-insensitive literals with a late failing byte";

    NullableAmbiguity,
    "nullable-ambiguity",
    r"(?:a?|aa?){24}Z",
    nullable_ambiguity,
    "a bounded repetition with exponentially many nullable decompositions";

    LongFixedAscii,
    "long-fixed-ascii",
    r"(?:[A-F0-9]{8}-){9}[A-F0-9]{8}",
    long_fixed_ascii,
    "a successful fixed ASCII structure wider than the 64-state Shift-And backend";

    EscapedField,
    "escaped-field",
    r#""(?:[^"\\\r\n]|\\.){32,128}"X"#,
    escaped_fields,
    "an escaped quoted field with a bounded variable body and late literal";

    MultilineRecord,
    "multiline-record",
    r"(?m)^(?:[A-Z]{3}\d{4},){7}[A-Z]{3}\d{4}$",
    multiline_records,
    "line-anchored fixed records with a near miss at the final field";

    NegatedUnicodeRuns,
    "negated-unicode-runs",
    r"(?:[^\x00-\x7F\s]{4}\s){8}[^\x00-\x7F\s]{4}Z",
    negated_unicode,
    "negated Unicode classes in a repeated fixed structure";

    NumericAddress,
    "numeric-address",
    r"(?:25[0-5]|2[0-4]\d|[01]?\d?\d)(?:\.(?:25[0-5]|2[0-4]\d|[01]?\d?\d)){3}:65535X",
    numeric_addresses,
    "mixed-width numeric alternations nested inside a delimited address";

    SharedPrefixBoundaries,
    "shared-prefix-boundaries",
    r"\b(?:transformation|transaction|transmission|transportation)\b",
    shared_prefix_words,
    "long shared-prefix alternatives whose near misses fail at word boundaries";

    OptionalSeparators,
    "optional-separators",
    r"\d{4}(?:[-/]?\d{2}){8}X",
    optional_separators,
    "optional delimiters nested in a counted numeric repetition";

    CapturedAssignments,
    "captured-assignments",
    r"(?:(\w{4})=(\d{4});){8}END",
    captured_assignments,
    "successful repeated captures where count only needs whole-match spans";
}
