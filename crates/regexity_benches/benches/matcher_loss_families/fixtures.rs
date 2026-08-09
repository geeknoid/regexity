use regexity::{Regex, regex};
use regexity_macros_impl::PlanBackend;

#[path = "../expressions/haystacks.rs"]
mod original_inputs;

pub(crate) struct Fixture {
    pub(crate) name: &'static str,
    pub(crate) pattern: &'static str,
    pub(crate) forced: Option<PlanBackend>,
    pub(crate) count: fn(&str) -> usize,
}

macro_rules! fixture {
    ($name:ident, $ty:ident, $pattern:literal $(, $backend:ident)?) => {
        regex!(pub(crate) $ty, $pattern, dialect = Rust $(, force_backend = $backend)?);
        pub(crate) const $name: Fixture = Fixture {
            name: stringify!($name),
            pattern: $pattern,
            forced: fixture!(@backend $($backend)?),
            count: |text| $ty.count(text),
        };
    };
    (@backend) => { None };
    (@backend $backend:ident) => { Some(PlanBackend::$backend) };
}

fixture!(
    ERROR,
    ErrorDetector,
    r#"(?i)(\b(ERROR|ERR|FATAL|PANIC|EXCEPTION|TRACEBACK|FAIL|FAILED|FAILURE|WARN|WARNING)\b|[A-Za-z]+Error\b|[A-Za-z]+Exception\b|^\s+at\s|^\s+File "|\.go:\d+|:\d+:\d+:|^\s*--->|caused by|\bexit status [1-9])"#
);
fixture!(END, EndDigits, r"\b\d{4}\b$");
fixture!(
    ALTERNATION,
    NumericAlternation,
    "\\b\\d+(?:-\\d+)?(\\\\\\.\\d+)+(-\\w+)?\\b|\\b\\d+-\\d{6,8}(\\\\\\.\\d+)?\\b|\\b(19|20)\\d{2}\\d{2}\\d{2}(\\\\\\.\\d+)?\\b|\\b\\d{6,8}(\\\\\\.\\d+)?\\b"
);
fixture!(
    SEMVER,
    SemanticVersion,
    r"(?i:v?)\d+\.\d+\.\d+(?:-[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?(?:\+[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?"
);
fixture!(VERSION, NumericVersion, r"\b\d+(\.\d+)+(-\w+)?\b");
fixture!(
    INTEGER,
    Integer,
    r"[-+]?(?:0[bB][0-1_]+|0[oO][0-7_]+|0[xX][0-9a-fA-F_]+|[0-9][0-9_]*)"
);

pub(crate) const ORDINARY: &[&Fixture] = &[&ERROR, &END, &ALTERNATION, &SEMVER, &VERSION, &INTEGER];

#[expect(
    clippy::panic,
    reason = "a missing or invalid test witness must fail explicitly"
)]
pub(crate) fn input(fixture: &Fixture, regime: &str) -> String {
    match regime {
        "a-run-1024" => "a".repeat(1024),
        "unicode-miss-65536" => "a".repeat(65534) + "\u{e9}",
        "bounded-end-ascii-65536" => "a".repeat(65531) + " 1234",
        "bounded-end-unicode-65536" => "a".repeat(65519) + " \u{1d7d9}\u{1d7da}\u{1d7db}\u{1d7dc}",
        "unicode-short-end" => "x \u{0661}\u{0662}\u{0663}\u{0664}".to_owned(),
        "version-dense" => "1.2.3 ".repeat(512),
        "version-punctuation" | "semver-dots" => ".".repeat(8192),
        "version-digit-near" => ("1".repeat(4096) + ".x").repeat(2),
        "version-boundary-near" => "x123.456.789x ".repeat(256),
        "version-chain" => "1.".repeat(4096) + "1x",
        "version-unicode-prose" => {
            "café naïve ١٣ dogs. status=٢٠٠ path=/api/v١/users\n".repeat(256)
        }
        "semver-dense" => "v1.2.3-rc.1+build.2 ".repeat(256),
        "semver-incomplete" => ("1".repeat(4096) + ".2.x").repeat(2),
        "semver-chain" => "1.".repeat(4096) + "1",
        "semver-suffix" => format!("1.2.3-{}rc+{}b", "rc.".repeat(2048), "b.".repeat(2048)),
        "semver-suffix-near" => "1.2.3-..+..".repeat(512),
        "semver-suffix-unbroken" => format!("1.2.3-{}+{}", "r".repeat(8192), "b".repeat(8192)),
        "semver-unicode" => "café v١.٢.٣-rc.1+build 𝟙.𝟚.𝟛 ".repeat(256),
        "semver-unicode-prose" => "café naïve ١٣ dogs. status=٢٠٠ path=/api/v١/users\n".repeat(256),
        "error-mixed-letters" => "aAbBcCdDgGiIlLmMnNoOuUrRtTvVxX".repeat(256),
        "error-suffix-dense" => "TypeError OtherException ".repeat(256),
        "error-suffix-near" => ("x".repeat(4096) + "Errorx ").repeat(2),
        "error-prefix-long" => "x".repeat(65520) + "Error",
        "error-branches" => {
            " \tat FATAL WARN panic caused by x.go:١ :١:٢: exit status 1 ".repeat(128)
        }
        "error-unicode-folded" => "\u{212a}Error ſException cauſed by exit ſtatus 1 ".repeat(128),
        "error-unicode-prose" => "café naïve ١٣ dogs. status=٢٠٠ path=/api/v١/users\n".repeat(64),
        "error-unicode-hit" => "a".repeat(8192) + "é TypeError",
        "error-unicode-near" => ("a".repeat(4096) + "éErrorx ").repeat(2),
        "error-minimal-prefix" => "E".repeat(8192),
        "error-punctuation-hit" => "\0".repeat(16384) + "FATAL",
        "error-delayed-punctuation" => "a".repeat(16) + &"\0".repeat(16384) + "FATAL",
        "integer-dense" => " -0xabc 0B1010 +0o77 12_345 ".repeat(256),
        "integer-long-decimal" => "1".repeat(65536),
        "integer-long-hex" => "0x".to_owned() + &"a".repeat(65534),
        "integer-long-binary" => "0b".to_owned() + &"1".repeat(65534),
        "integer-invalid-prefix" => "0xg 0b2 0o8 -0X +0B 0o_ ".repeat(256),
        "integer-overlap" => "0x1_2a__99 0b10210 0o7789 0x_0o_ ++00 ".repeat(256),
        "integer-signs" => "+-".repeat(8192),
        "integer-unicode" => "١٢٣ 0xabcé १२३ -42\u{2003}0b10 𝟙 ".repeat(128),
        "integer-near" => "x".repeat(65500) + "-0x",
        "integer-minimal" => "1".to_owned(),
        "alternation-long-digits" => "2".repeat(65536),
        "alternation-date-prefix" => "20".to_owned() + &"1".repeat(65534),
        "alternation-escaped-long" => "2".repeat(8192) + "\\.123-rc",
        "alternation-dash-long" => ("2".repeat(4096) + "-123456\\.78 ").repeat(2),
        "alternation-dense-dates" => "20123456 19123456 123456 12345678 ".repeat(128),
        "alternation-widths" => (1..=16)
            .map(|width| "1".repeat(width))
            .collect::<Vec<_>>()
            .join(" "),
        "alternation-unicode" => "٢٠١٢٣٤٥٦ ١٢٣٤٥٦ ١٢\\.٣٤-rc ".repeat(64),
        "alternation-ordinary-dots" => "12.34 1.2.3 12\\.34 ".repeat(128),
        "alternation-boundary" => "x123456x _123456 123456x 123456_ 123456 ".repeat(128),
        "alternation-unicode-long" => "٢".repeat(2048),
        "valid" => {
            "FATAL TypeError caused by x.go:12 123456 1234 12\\.34 v1.2.3-rc.1+build 12.34-x -0xabc"
                .to_owned()
        }
        "unicode-valid" => "TypeError ١٢٣٤ ١٢.٣٤ ١.٢.٣ 123456 0b10101".to_owned(),
        "near-miss" => "x".repeat(256) + "Errorx 12. 12..3 v1.2 0x_ 12345",
        other => {
            original_inputs::haystacks(fixture.pattern)
                .into_iter()
                .find(|(name, _)| *name == other)
                .unwrap_or_else(|| panic!("unknown regime {other}"))
                .1
        }
    }
}
