#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::panic,
    clippy::unwrap_used,
    reason = "benchmark harness"
)]

use std::env;
use std::hint;

use regexity::{Regex, regex};
use regexity_macros_impl::dialect::Dialect;
use regexity_macros_impl::{
    BackendDecline, CountKernel, PlanBackend, RegexBuilder, RegexOperation, WorkEquation,
};

macro_rules! pair {
    ($selected:ident, $forced:ident, $pattern:literal, $forcing:ident) => {
        regex!($selected, $pattern);
        regex!($forced, $pattern, force_operation = $forcing);
    };
}

macro_rules! byte_pair {
    ($selected:ident, $forced:ident, $pattern:literal, $forcing:ident) => {
        regex!($selected, $pattern, bytes);
        regex!($forced, $pattern, bytes, force_operation = $forcing);
    };
}

macro_rules! pcre_pair {
    ($selected:ident, $forced:ident, $pattern:literal, $forcing:ident) => {
        regex!($selected, $pattern, dialect = Pcre);
        regex!(
            $forced,
            $pattern,
            dialect = Pcre,
            force_operation = $forcing
        );
    };
}

macro_rules! primary_pair {
    ($selected:ident, $forced:ident, $pattern:literal) => {
        regex!($selected, $pattern);
        regex!($forced, $pattern, force_backend = Cps);
    };
}

macro_rules! byte_primary_pair {
    ($selected:ident, $forced:ident, $pattern:literal) => {
        regex!($selected, $pattern, bytes);
        regex!($forced, $pattern, bytes, force_backend = Cps);
    };
}

pair!(
    CountExactSelected,
    CountExactForced,
    "needle",
    CountExactLiteral
);
pair!(
    CountLiteralSetSelected,
    CountLiteralSetForced,
    r"(?:alpha|bravo|charlie)",
    CountLiteralSet
);
pair!(
    CountCommonSelected,
    CountCommonForced,
    r"node_modules[/\\]webpack|node_modules[/\\]css-loader",
    CountCommonPrefixClassSuffix
);
pair!(
    CountDisjointSelected,
    CountDisjointForced,
    r"ln -s|<\(",
    CountDisjointSuffixLiterals
);
pair!(
    CountOptionalSelected,
    CountOptionalForced,
    r"(?i)(?:git\+)?(?:https?|ftps?|ssh|git|s3|gs)://",
    CountOptionalPrefixLiterals
);
pair!(
    CountAnchoredSelected,
    CountAnchoredForced,
    r"^[-+]+$",
    CountAnchored
);
pair!(
    CountEndSelected,
    CountEndForced,
    r" \((\d+)\)$",
    CountEndAnchored
);
pair!(
    CountReverseSelected,
    CountReverseForced,
    r"(?:^|\s)\$?\d+[.,]\d{2}-?\s*$",
    CountReverse
);
pair!(
    CountReverseAutomatonSelected,
    CountReverseAutomatonForced,
    r"(?:[a-z]*|[0-9]*)*\z",
    CountReverseAutomaton
);
pair!(
    CountLiteralSelected,
    CountLiteralForced,
    r#"(?x)((?:\r\n|\r|\n)|[^\r\n'"]+|"(?:[^"\\]|\\.)*"|'(?:[^'\\]|\\.)*')"#,
    CountLiteral
);
pair!(
    CountLazySelected,
    CountLazyForced,
    r"(?s:.*?)needle",
    CountLazySuffix
);
pair!(
    CountWordsSelected,
    CountWordsForced,
    r"\b(?:\w{3}\W){2}\w{3}\b",
    CountUnicodeWordRuns
);
pair!(
    CountPairsSelected,
    CountPairsForced,
    r"(?:\p{L}\p{N}){3}!",
    CountUnicodePairRuns
);
pair!(
    CountShiftSelected,
    CountShiftForced,
    r"(?m)^[ab][cd][ef][gh][ij][kl][mn][op][qr][st][uv][wx][yz][AB][CD][EF]$",
    CountShiftAnd
);
pair!(
    CountClassSelected,
    CountClassForced,
    r"[A-Za-z0-9+/=_-]{32,}",
    CountClassRun
);
pair!(
    CountRecordSelected,
    CountRecordForced,
    r"prefix([A-Za-z]+)suffix",
    CountRecord
);
pair!(
    CountDeterministicSelected,
    CountDeterministicForced,
    r"(.*a.*b)",
    CountDeterministic
);
byte_pair!(
    CountSpanSelected,
    CountSpanForced,
    r"(?:foo)?bar[0-9]+",
    CountSpan
);
byte_pair!(
    CountDfaSelected,
    CountDfaForced,
    r"; {0,2}(?:Ideos |IDEOS )([^;/]{1,50}\s{0,5}|\s{0,5})Build",
    CountDfa
);
pcre_pair!(CountCpsSelected, CountCpsForced, r"(\w)\1", CountCps);
byte_pair!(
    CountNotGeneratedSelected,
    CountNotGeneratedForced,
    r"(?:foo|bar)[a-z]+",
    CountNotGenerated
);
pair!(
    CountNumericSelected,
    CountNumericForced,
    r"(?:0[xX][0-9A-Za-z_]+|0[bB][0-9A-Za-z_]+|0[oO][0-9A-Za-z_]+|[0-9]+(?:\.[0-9]+)?(?::[0-9]+(?:\.[0-9]+)?)+|[0-9]+(?:\.[0-9]+)?(?:/[0-9]+(?:\.[0-9]+)?)+|(?:[0-9]+(?:\.[0-9]+)?|\.[0-9]+)[eE][+-]?[0-9]+)",
    CountNumericToken
);
pair!(
    CountCapturedSelected,
    CountCapturedForced,
    r"\b(go (test|build|vet|run|mod|get|install|generate|work|clean)|brew (install|upgrade|uninstall|reinstall|tap)|golangci-lint|gofmt|pytest|python3? -m|uv (run|pip)|pip install|ruff|mypy|npm|npx|pnpm|yarn|bun |cargo |make\b|cmake|ctest|ninja|meson|bazel|buck2|gh (pr|run|release|issue|workflow|api)|git [a-z-]+|docker|kubectl|helm|terraform|psql|mysql|latexmk|mvn|gradle|dotnet|swift (build|test)|bundle exec|rails|rake|rspec|phpunit|composer (install|update|require)|tox|nox|jest|vitest|playwright|cypress|deno|tsc|sbt|stack (build|test|run|exec)|cabal|ghc|dune|zig|nix|rustc|clang\+\+|clang|g\+\+|gcc|pdm run|poetry run|deja )",
    CountCapturedLiteralSet
);

primary_pair!(PrimaryBoundedSelected, PrimaryBoundedCps, r"[a-z]{16,32}xq");
primary_pair!(
    PrimaryNumericSelected,
    PrimaryNumericCps,
    r"(?:0[xX][0-9A-Za-z_]+|0[bB][0-9A-Za-z_]+|0[oO][0-9A-Za-z_]+|[0-9]+(?:\.[0-9]+)?(?::[0-9]+(?:\.[0-9]+)?)+|[0-9]+(?:\.[0-9]+)?(?:/[0-9]+(?:\.[0-9]+)?)+|(?:[0-9]+(?:\.[0-9]+)?|\.[0-9]+)[eE][+-]?[0-9]+)"
);
primary_pair!(
    PrimaryCapturedSelected,
    PrimaryCapturedCps,
    r"\b(go (test|build|vet|run|mod|get|install|generate|work|clean)|brew (install|upgrade|uninstall|reinstall|tap)|golangci-lint|gofmt|pytest|python3? -m|uv (run|pip)|pip install|ruff|mypy|npm|npx|pnpm|yarn|bun |cargo |make\b|cmake|ctest|ninja|meson|bazel|buck2|gh (pr|run|release|issue|workflow|api)|git [a-z-]+|docker|kubectl|helm|terraform|psql|mysql|latexmk|mvn|gradle|dotnet|swift (build|test)|bundle exec|rails|rake|rspec|phpunit|composer (install|update|require)|tox|nox|jest|vitest|playwright|cypress|deno|tsc|sbt|stack (build|test|run|exec)|cabal|ghc|dune|zig|nix|rustc|clang\+\+|clang|g\+\+|gcc|pdm run|poetry run|deja )"
);
primary_pair!(PrimaryLazySelected, PrimaryLazyCps, r"(?s:.*?)needle");
primary_pair!(
    PrimaryWordsSelected,
    PrimaryWordsCps,
    r"\b(?:\w{3}\W){2}\w{3}\b"
);
primary_pair!(PrimaryPairsSelected, PrimaryPairsCps, r"(?:\p{L}\p{N}){3}!");
primary_pair!(PrimaryExactSelected, PrimaryExactCps, "needle");
primary_pair!(LiteralMissFoobarSelected, LiteralMissFoobarCps, "foobar");
primary_pair!(LiteralMissQwertySelected, LiteralMissQwertyCps, "qwerty");
primary_pair!(
    LiteralMissRepeatedSelected,
    LiteralMissRepeatedCps,
    "aaaaaa"
);
primary_pair!(LiteralMissShortSelected, LiteralMissShortCps, "ab");
byte_primary_pair!(LiteralMissBytesSelected, LiteralMissBytesCps, "qwerty");
primary_pair!(LiteralMissLongSelected, LiteralMissLongCps, "needles");
primary_pair!(
    LiteralMissUnicodeSelected,
    LiteralMissUnicodeCps,
    "\u{e9}\u{e9}\u{e9}"
);
primary_pair!(PrimaryFoldedSelected, PrimaryFoldedCps, r"(?i)QZX");
primary_pair!(PrimaryGreedyAnySelected, PrimaryGreedyAnyCps, r".*");
primary_pair!(
    PrimaryEmailSelected,
    PrimaryEmailCps,
    r"^[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}$"
);
primary_pair!(
    PrimaryWhitespaceDelimSelected,
    PrimaryWhitespaceDelimCps,
    r"\s*:\s*"
);
primary_pair!(
    PrimarySetSelected,
    PrimarySetCps,
    r"(?:alpha|bravo|charlie)"
);
// Case-sensitive literal alternatives select `LiteralRun` before `LiteralSet`.
// Case folding excludes `LiteralRun`, so this fixture measures `LiteralSet` itself.
primary_pair!(
    PrimaryLiteralSetCiSelected,
    PrimaryLiteralSetCiCps,
    r"(?i)Sherlock|Holmes|Watson"
);
// Four case-sensitive branches, rather than `primary-literal-set`'s three,
// deliberately bypasses `literal_run`'s 2-3-branch cap so this fixture
// isolates `PrimaryBody::LiteralSet`'s own case-SENSITIVE code path
// (confirmed via probe: `facts.backends.chosen` is `PlanBackend::Literal`
// with this arm's own `work_equation` fields, not `LiteralRun`'s). The
// generated code is the cheap, no-case-variant-expansion
// `LiteralSet::new(&[...], false)` build (`ci = false`), unlike
// `primary-literal-set-ci`'s expensive `expand_case_variants` path.
primary_pair!(
    PrimaryLiteralSetCs4Selected,
    PrimaryLiteralSetCs4Cps,
    r"alpha|bravo|charlie|delta"
);
primary_pair!(
    PrimaryShiftLineSelected,
    PrimaryShiftLineCps,
    r"(?m)^[ab][cd][ef][gh][ij][kl][mn][op][qr][st][uv][wx][yz][AB][CD][EF]$"
);
primary_pair!(
    PrimaryShiftSelected,
    PrimaryShiftCps,
    r"[ab][cd][ef][gh][ij][kl][mn][op][qr][st][uv][wx][yz][AB][CD][EF]"
);
byte_primary_pair!(
    PrimaryDfaSelected,
    PrimaryDfaCps,
    r"; {0,2}(?:Ideos |IDEOS )([^;/]{1,50}\s{0,5}|\s{0,5})Build"
);
byte_primary_pair!(
    PrimaryUcdSelected,
    PrimaryUcdCps,
    r"^([A-Z0-9]+);([^;]+);([^;]+);([0-9]+);([^;]+);([^;]*);([0-9]*);([0-9]*);([-0-9/]*);([YN]);([^;]*);([^;]*);([^;]*);([^;]*);([^;]*)$"
);
byte_primary_pair!(
    PrimaryRuffNoqaSelected,
    PrimaryRuffNoqaCps,
    r"(?:# [Nn][Oo][Qq][Aa])(?::\s?(([A-Z]+[0-9]+(?:[,\s]+)?)+))?"
);
byte_primary_pair!(PrimaryCiExactSelected, PrimaryCiExactCps, r"(?i)needle");
primary_pair!(
    PrimaryCapturedTriplesSelected,
    PrimaryCapturedTriplesCps,
    r"(ab(c|d|e|f|g|h|i|j)){16}Z"
);
primary_pair!(
    PrimaryCapturedAssignmentsSelected,
    PrimaryCapturedAssignmentsCps,
    r"(?:(\w{4})=(\d{4});){8}END"
);
primary_pair!(
    PrimaryAsciiAlternationSelected,
    PrimaryAsciiAlternationCps,
    r"Q[A-Z]|JK[A-Z]"
);
primary_pair!(
    PrimaryGreedyAnyLiteralLineSelected,
    PrimaryGreedyAnyLiteralLineCps,
    r".*Q.*"
);
primary_pair!(PrimaryReverseSelected, PrimaryReverseCps, r"[a-z]+_END\z");
primary_pair!(PrimaryOnePassSelected, PrimaryOnePassCps, r"\A(a)(b)(c)(d)");
primary_pair!(PrimaryNfaSelected, PrimaryNfaCps, r"a+?b");
primary_pair!(PrimaryEndProbeSelected, PrimaryEndProbeCps, r".*[Q][a-z]\z");
primary_pair!(PrimaryGeneralSelected, PrimaryGeneralCps, r".*a.*b");
primary_pair!(
    PrimaryFixedAsciiSelected,
    PrimaryFixedAsciiCps,
    r"(?:[A-F0-9]{8}-){9}[A-F0-9]{8}"
);
primary_pair!(PrimaryClassRunSelected, PrimaryClassRunCps, r"[A-Z][a-z]*");
primary_pair!(
    PrimaryWordPunctuationSelected,
    PrimaryWordPunctuationCps,
    r"\w+|[^\w\s]+"
);
primary_pair!(
    PrimaryWordSpaceLiteralSelected,
    PrimaryWordSpaceLiteralCps,
    r"\w+\s+::"
);
primary_pair!(
    PrimaryTemplatePlaceholderSelected,
    PrimaryTemplatePlaceholderCps,
    r"\{\{\s*(\w+)\s*\}\}"
);
primary_pair!(
    PrimaryClassRunSuffixSelected,
    PrimaryClassRunSuffixCps,
    r"[a-z]+ab"
);
primary_pair!(
    PrimaryDelimitedPunctuationSelected,
    PrimaryDelimitedPunctuationCps,
    r#"["'][^"']{0,30}[?!.]["']"#
);
primary_pair!(
    PrimaryWordEndingLiteralSelected,
    PrimaryWordEndingLiteralCps,
    r"\b\w+9\b"
);
primary_pair!(
    PrimaryBoundaryClassRunSelected,
    PrimaryBoundaryClassRunCps,
    r"\b\w+\b"
);
primary_pair!(
    PrimaryEndPrefixedCapturedClassRunSelected,
    PrimaryEndPrefixedCapturedClassRunCps,
    r"ID-([a-z]+)[.!]?$"
);
primary_pair!(
    PrimaryEndCapturedWordRecordSelected,
    PrimaryEndCapturedWordRecordCps,
    r"(\w+)Controller(?:::(?:\w+)Action)?$"
);
primary_pair!(
    PrimaryEndDescriptionRecordSelected,
    PrimaryEndDescriptionRecordCps,
    r"(?s)(\s*)(?<name>\w+)(\s+)(?<desc>.*)$"
);
primary_pair!(
    PrimaryOptionalPathSelected,
    PrimaryOptionalPathCps,
    r"(?i)(~|\b[a-z]:|[\w.*-]+)?[/\\][/\\\w.*-]*"
);
primary_pair!(
    PrimaryAnchoredPrefixWordSelected,
    PrimaryAnchoredPrefixWordCps,
    r"^(?:const |in |out )*(\w+)"
);
primary_pair!(
    PrimaryClassSegmentsSelected,
    PrimaryClassSegmentsCps,
    r"[\p{L}\p{N}]+(?:['’\-][\p{L}\p{N}]+)*"
);
primary_pair!(
    PrimaryAnchoredClassSegmentsSelected,
    PrimaryAnchoredClassSegmentsCps,
    r"\A[a-zA-Z_]\w*[!?=]?\z"
);
primary_pair!(
    PrimaryAnchoredSegmentedWordSelected,
    PrimaryAnchoredSegmentedWordCps,
    r"\A[a-z]\w*(?:::[a-z]\w*)*\z"
);
pair!(
    CoreIsMatchDfa,
    CoreIsMatchOnePass,
    r"\A(a)(b)(c)(d)(e)(f)(g)(h)",
    IsMatchOnePass
);
pair!(
    CoreFindOnePass,
    CoreFindDfa,
    r"\A(a)(b)(c)(d)(e)(f)(g)(h)",
    FindDfa
);
pair!(
    CoreCapturesOnePass,
    CoreCapturesDfa,
    r"\A(a)(b)(c)(d)(e)(f)(g)(h)",
    CapturesSpan
);

#[derive(Clone, Copy)]
enum Kind {
    Count(PlanBackend),
    Primary,
    Operation(RegexOperation, PlanBackend),
}

struct Case {
    name: &'static str,
    pattern: &'static str,
    sample: &'static str,
    kind: Kind,
    dialect: Dialect,
    bytes: bool,
    selected: fn(&str) -> usize,
    forced: fn(&str) -> usize,
}

macro_rules! count_case {
    ($name:literal, $pattern:expr, $sample:literal, $backend:expr, $selected:ident, $forced:ident) => {
        Case {
            name: $name,
            pattern: $pattern,
            sample: $sample,
            kind: Kind::Count($backend),
            dialect: Dialect::Rust,
            bytes: false,
            selected: |text| $selected.count(text),
            forced: |text| $forced.count(text),
        }
    };
}

macro_rules! primary_case {
    ($name:literal, $pattern:expr, $sample:literal, $selected:ident, $forced:ident) => {
        Case {
            name: $name,
            pattern: $pattern,
            sample: $sample,
            kind: Kind::Primary,
            dialect: Dialect::Rust,
            bytes: false,
            selected: |text| $selected.find(text).map_or(0, |m| m.end() + 1),
            forced: |text| $forced.find(text).map_or(0, |m| m.end() + 1),
        }
    };
}

const NUMERIC: &str = r"(?:0[xX][0-9A-Za-z_]+|0[bB][0-9A-Za-z_]+|0[oO][0-9A-Za-z_]+|[0-9]+(?:\.[0-9]+)?(?::[0-9]+(?:\.[0-9]+)?)+|[0-9]+(?:\.[0-9]+)?(?:/[0-9]+(?:\.[0-9]+)?)+|(?:[0-9]+(?:\.[0-9]+)?|\.[0-9]+)[eE][+-]?[0-9]+)";
const CAPTURED: &str = r"\b(go (test|build|vet|run|mod|get|install|generate|work|clean)|brew (install|upgrade|uninstall|reinstall|tap)|golangci-lint|gofmt|pytest|python3? -m|uv (run|pip)|pip install|ruff|mypy|npm|npx|pnpm|yarn|bun |cargo |make\b|cmake|ctest|ninja|meson|bazel|buck2|gh (pr|run|release|issue|workflow|api)|git [a-z-]+|docker|kubectl|helm|terraform|psql|mysql|latexmk|mvn|gradle|dotnet|swift (build|test)|bundle exec|rails|rake|rspec|phpunit|composer (install|update|require)|tox|nox|jest|vitest|playwright|cypress|deno|tsc|sbt|stack (build|test|run|exec)|cabal|ghc|dune|zig|nix|rustc|clang\+\+|clang|g\+\+|gcc|pdm run|poetry run|deja )";

static CASES: &[Case] = &[
    count_case!(
        "count-exact-literal",
        "needle",
        "needle",
        PlanBackend::CountKernel(CountKernel::ExactLiteral),
        CountExactSelected,
        CountExactForced
    ),
    count_case!(
        "count-literal-set",
        r"(?:alpha|bravo|charlie)",
        "alpha",
        PlanBackend::CountKernel(CountKernel::LiteralSet),
        CountLiteralSetSelected,
        CountLiteralSetForced
    ),
    count_case!(
        "count-common-prefix",
        r"node_modules[/\\]webpack|node_modules[/\\]css-loader",
        "node_modules/webpack",
        PlanBackend::CountKernel(CountKernel::CommonPrefixClassSuffix),
        CountCommonSelected,
        CountCommonForced
    ),
    count_case!(
        "count-disjoint-suffix",
        r"ln -s|<\(",
        "ln -s",
        PlanBackend::CountKernel(CountKernel::DisjointSuffixLiterals),
        CountDisjointSelected,
        CountDisjointForced
    ),
    count_case!(
        "count-optional-prefix",
        r"(?i)(?:git\+)?(?:https?|ftps?|ssh|git|s3|gs)://",
        "https://",
        PlanBackend::CountKernel(CountKernel::OptionalPrefixLiterals),
        CountOptionalSelected,
        CountOptionalForced
    ),
    count_case!(
        "count-anchored",
        r"^[-+]+$",
        "++++",
        PlanBackend::CountKernel(CountKernel::Anchored),
        CountAnchoredSelected,
        CountAnchoredForced
    ),
    count_case!(
        "count-end-anchored",
        r" \((\d+)\)$",
        " (123)",
        PlanBackend::CountKernel(CountKernel::EndAnchored),
        CountEndSelected,
        CountEndForced
    ),
    count_case!(
        "count-reverse",
        r"(?:^|\s)\$?\d+[.,]\d{2}-?\s*$",
        "$12.34",
        PlanBackend::CountKernel(CountKernel::Reverse),
        CountReverseSelected,
        CountReverseForced
    ),
    count_case!(
        "count-reverse-automaton",
        r"(?:[a-z]*|[0-9]*)*\z",
        "aaaa",
        PlanBackend::CountKernel(CountKernel::ReverseAutomaton),
        CountReverseAutomatonSelected,
        CountReverseAutomatonForced
    ),
    count_case!(
        "count-literal",
        r#"(?x)((?:\r\n|\r|\n)|[^\r\n'"]+|"(?:[^"\\]|\\.)*"|'(?:[^'\\]|\\.)*')"#,
        "token",
        PlanBackend::CountKernel(CountKernel::Literal),
        CountLiteralSelected,
        CountLiteralForced
    ),
    count_case!(
        "count-lazy-suffix-span-decline",
        r"(?s:.*?)needle",
        "needle",
        PlanBackend::Span,
        CountLazySelected,
        CountLazyForced
    ),
    count_case!(
        "count-unicode-word-runs",
        r"\b(?:\w{3}\W){2}\w{3}\b",
        "abc-def-ghi",
        PlanBackend::CountKernel(CountKernel::UnicodeWordRuns),
        CountWordsSelected,
        CountWordsForced
    ),
    count_case!(
        "count-unicode-pair-runs",
        r"(?:\p{L}\p{N}){3}!",
        "A1B2C3!",
        PlanBackend::CountKernel(CountKernel::UnicodePairRuns),
        CountPairsSelected,
        CountPairsForced
    ),
    count_case!(
        "count-shift-and",
        r"(?m)^[ab][cd][ef][gh][ij][kl][mn][op][qr][st][uv][wx][yz][AB][CD][EF]$",
        "acegikmoqsuwyACE",
        PlanBackend::CountKernel(CountKernel::ShiftAnd),
        CountShiftSelected,
        CountShiftForced
    ),
    count_case!(
        "count-class-run",
        r"[A-Za-z0-9+/=_-]{32,}",
        "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA",
        PlanBackend::CountKernel(CountKernel::ClassRun),
        CountClassSelected,
        CountClassForced
    ),
    count_case!(
        "count-record",
        r"prefix([A-Za-z]+)suffix",
        "prefixHellosuffix",
        PlanBackend::CountKernel(CountKernel::Record),
        CountRecordSelected,
        CountRecordForced
    ),
    count_case!(
        "count-deterministic",
        r"(.*a.*b)",
        "xxaayyb",
        PlanBackend::CountKernel(CountKernel::Deterministic),
        CountDeterministicSelected,
        CountDeterministicForced
    ),
    Case {
        name: "count-span",
        pattern: r"(?:foo)?bar[0-9]+",
        sample: "foobar123",
        kind: Kind::Count(PlanBackend::Span),
        dialect: Dialect::Rust,
        bytes: true,
        selected: |text| CountSpanSelected.count(text.as_bytes()),
        forced: |text| CountSpanForced.count(text.as_bytes()),
    },
    Case {
        name: "count-dfa",
        pattern: r"; {0,2}(?:Ideos |IDEOS )([^;/]{1,50}\s{0,5}|\s{0,5})Build",
        sample: "; Ideos ExampleBuild",
        kind: Kind::Count(PlanBackend::Dfa),
        dialect: Dialect::Rust,
        bytes: true,
        selected: |text| CountDfaSelected.count(text.as_bytes()),
        forced: |text| CountDfaForced.count(text.as_bytes()),
    },
    Case {
        name: "count-cps",
        pattern: r"(\w)\1",
        sample: "aa",
        kind: Kind::Count(PlanBackend::Cps),
        dialect: Dialect::Pcre,
        bytes: false,
        selected: |text| CountCpsSelected.count(text),
        forced: |text| CountCpsForced.count(text),
    },
    Case {
        name: "count-not-generated",
        pattern: r"(?:foo|bar)[a-z]+",
        sample: "foobaz",
        kind: Kind::Count(PlanBackend::NotGenerated),
        dialect: Dialect::Rust,
        bytes: true,
        selected: |text| CountNotGeneratedSelected.count(text.as_bytes()),
        forced: |text| CountNotGeneratedForced.count(text.as_bytes()),
    },
    count_case!(
        "count-numeric-token",
        NUMERIC,
        "12.3e+4",
        PlanBackend::CountKernel(CountKernel::NumericToken),
        CountNumericSelected,
        CountNumericForced
    ),
    count_case!(
        "count-captured-literal-set",
        CAPTURED,
        "cargo test",
        PlanBackend::CountKernel(CountKernel::CapturedLiteralSet),
        CountCapturedSelected,
        CountCapturedForced
    ),
    primary_case!(
        "primary-bounded-class",
        r"[a-z]{16,32}xq",
        "abcdefghijklmnopxq",
        PrimaryBoundedSelected,
        PrimaryBoundedCps
    ),
    primary_case!(
        "primary-numeric-token",
        NUMERIC,
        "12.3e+4",
        PrimaryNumericSelected,
        PrimaryNumericCps
    ),
    primary_case!(
        "primary-captured-literal-set",
        CAPTURED,
        "cargo test",
        PrimaryCapturedSelected,
        PrimaryCapturedCps
    ),
    primary_case!(
        "primary-lazy-suffix",
        r"(?s:.*?)needle",
        "needle",
        PrimaryLazySelected,
        PrimaryLazyCps
    ),
    primary_case!(
        "primary-unicode-word-runs",
        r"\b(?:\w{3}\W){2}\w{3}\b",
        "abc-def-ghi",
        PrimaryWordsSelected,
        PrimaryWordsCps
    ),
    primary_case!(
        "primary-unicode-pair-runs",
        r"(?:\p{L}\p{N}){3}!",
        "A1B2C3!",
        PrimaryPairsSelected,
        PrimaryPairsCps
    ),
    primary_case!(
        "primary-exact-literal",
        "needle",
        "needle",
        PrimaryExactSelected,
        PrimaryExactCps
    ),
    primary_case!(
        "primary-literal-set",
        r"(?:alpha|bravo|charlie)",
        "alpha",
        PrimarySetSelected,
        PrimarySetCps
    ),
    primary_case!(
        "primary-literal-set-ci",
        r"(?i)Sherlock|Holmes|Watson",
        "Holmes",
        PrimaryLiteralSetCiSelected,
        PrimaryLiteralSetCiCps
    ),
    primary_case!(
        "primary-literal-set-cs4",
        r"alpha|bravo|charlie|delta",
        "alpha",
        PrimaryLiteralSetCs4Selected,
        PrimaryLiteralSetCs4Cps
    ),
    primary_case!(
        "primary-folded-prefix",
        r"(?i)QZX",
        "QZX",
        PrimaryFoldedSelected,
        PrimaryFoldedCps
    ),
    primary_case!(
        "primary-greedy-any",
        r".*",
        "x",
        PrimaryGreedyAnySelected,
        PrimaryGreedyAnyCps
    ),
    primary_case!(
        "primary-email-validator",
        r"^[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}$",
        "user@example.com",
        PrimaryEmailSelected,
        PrimaryEmailCps
    ),
    primary_case!(
        "primary-whitespace-delimiter",
        r"\s*:\s*",
        " : ",
        PrimaryWhitespaceDelimSelected,
        PrimaryWhitespaceDelimCps
    ),
    primary_case!(
        "primary-fixed-ascii-segments",
        r"(?:[A-F0-9]{8}-){9}[A-F0-9]{8}",
        "01234567-89ABCDEF-01234567-89ABCDEF-01234567-89ABCDEF-01234567-89ABCDEF-01234567-89ABCDEF",
        PrimaryFixedAsciiSelected,
        PrimaryFixedAsciiCps
    ),
    primary_case!(
        "primary-class-run",
        r"[A-Z][a-z]*",
        "Qa",
        PrimaryClassRunSelected,
        PrimaryClassRunCps
    ),
    primary_case!(
        "primary-word-punctuation",
        r"\w+|[^\w\s]+",
        "ab!!",
        PrimaryWordPunctuationSelected,
        PrimaryWordPunctuationCps
    ),
    primary_case!(
        "primary-word-space-literal",
        r"\w+\s+::",
        "ab :: ",
        PrimaryWordSpaceLiteralSelected,
        PrimaryWordSpaceLiteralCps
    ),
    primary_case!(
        "primary-template-placeholder",
        r"\{\{\s*(\w+)\s*\}\}",
        "{{x}}",
        PrimaryTemplatePlaceholderSelected,
        PrimaryTemplatePlaceholderCps
    ),
    primary_case!(
        "primary-class-run-suffix",
        r"[a-z]+ab",
        "cab",
        PrimaryClassRunSuffixSelected,
        PrimaryClassRunSuffixCps
    ),
    primary_case!(
        "primary-delimited-punctuation",
        r#"["'][^"']{0,30}[?!.]["']"#,
        "\"ab?\"",
        PrimaryDelimitedPunctuationSelected,
        PrimaryDelimitedPunctuationCps
    ),
    primary_case!(
        "primary-word-ending-literal",
        r"\b\w+9\b",
        "ab9",
        PrimaryWordEndingLiteralSelected,
        PrimaryWordEndingLiteralCps
    ),
    primary_case!(
        "primary-boundary-class-run",
        r"\b\w+\b",
        "ab",
        PrimaryBoundaryClassRunSelected,
        PrimaryBoundaryClassRunCps
    ),
    primary_case!(
        "primary-end-prefixed-captured-class-run",
        r"ID-([a-z]+)[.!]?$",
        "ID-ab!",
        PrimaryEndPrefixedCapturedClassRunSelected,
        PrimaryEndPrefixedCapturedClassRunCps
    ),
    primary_case!(
        "primary-end-captured-word-record",
        r"(\w+)Controller(?:::(?:\w+)Action)?$",
        "FooController::BarAction",
        PrimaryEndCapturedWordRecordSelected,
        PrimaryEndCapturedWordRecordCps
    ),
    primary_case!(
        "primary-end-description-record",
        r"(?s)(\s*)(?<name>\w+)(\s+)(?<desc>.*)$",
        "  foo   bar baz",
        PrimaryEndDescriptionRecordSelected,
        PrimaryEndDescriptionRecordCps
    ),
    primary_case!(
        "primary-optional-path",
        r"(?i)(~|\b[a-z]:|[\w.*-]+)?[/\\][/\\\w.*-]*",
        "C:/foo/bar.txt",
        PrimaryOptionalPathSelected,
        PrimaryOptionalPathCps
    ),
    primary_case!(
        "primary-anchored-prefix-word",
        r"^(?:const |in |out )*(\w+)",
        "const in out foo",
        PrimaryAnchoredPrefixWordSelected,
        PrimaryAnchoredPrefixWordCps
    ),
    primary_case!(
        "primary-class-segments",
        r"[\p{L}\p{N}]+(?:['’\-][\p{L}\p{N}]+)*",
        "foo-bar's",
        PrimaryClassSegmentsSelected,
        PrimaryClassSegmentsCps
    ),
    primary_case!(
        "primary-anchored-class-segments",
        r"\A[a-zA-Z_]\w*[!?=]?\z",
        "foo_bar!",
        PrimaryAnchoredClassSegmentsSelected,
        PrimaryAnchoredClassSegmentsCps
    ),
    primary_case!(
        "primary-anchored-segmented-word",
        r"\A[a-z]\w*(?:::[a-z]\w*)*\z",
        "foo::bar::baz",
        PrimaryAnchoredSegmentedWordSelected,
        PrimaryAnchoredSegmentedWordCps
    ),
    Case {
        name: "primary-ucd-line",
        pattern: r"^([A-Z0-9]+);([^;]+);([^;]+);([0-9]+);([^;]+);([^;]*);([0-9]*);([0-9]*);([-0-9/]*);([YN]);([^;]*);([^;]*);([^;]*);([^;]*);([^;]*)$",
        sample: "AB01;name;cat;1;val;opt;2;3;1-2/3;Y;a;b;c;d;e",
        kind: Kind::Primary,
        dialect: Dialect::Rust,
        bytes: true,
        selected: |text| {
            PrimaryUcdSelected
                .find(text.as_bytes())
                .map_or(0, |m| m.end() + 1)
        },
        forced: |text| {
            PrimaryUcdCps
                .find(text.as_bytes())
                .map_or(0, |m| m.end() + 1)
        },
    },
    primary_case!(
        "primary-captured-repeated-triples",
        r"(ab(c|d|e|f|g|h|i|j)){16}Z",
        "abcabdabeabfabgabhabiabjabcabdabeabfabgabhabiabjZ",
        PrimaryCapturedTriplesSelected,
        PrimaryCapturedTriplesCps
    ),
    primary_case!(
        "primary-captured-assignments",
        r"(?:(\w{4})=(\d{4});){8}END",
        "ABC0=1000;ABC1=1001;ABC2=1002;ABC3=1003;ABC4=1004;ABC5=1005;ABC6=1006;ABC7=1007;END",
        PrimaryCapturedAssignmentsSelected,
        PrimaryCapturedAssignmentsCps
    ),
    primary_case!(
        "primary-ascii-alternation",
        r"Q[A-Z]|JK[A-Z]",
        "QA",
        PrimaryAsciiAlternationSelected,
        PrimaryAsciiAlternationCps
    ),
    primary_case!(
        "primary-greedy-any-literal-line",
        r".*Q.*",
        "AQB",
        PrimaryGreedyAnyLiteralLineSelected,
        PrimaryGreedyAnyLiteralLineCps
    ),
    Case {
        name: "primary-ruff-noqa",
        pattern: r"(?:# [Nn][Oo][Qq][Aa])(?::\s?(([A-Z]+[0-9]+(?:[,\s]+)?)+))?",
        sample: "# noqa: E501,F401",
        kind: Kind::Primary,
        dialect: Dialect::Rust,
        bytes: true,
        selected: |text| {
            PrimaryRuffNoqaSelected
                .find(text.as_bytes())
                .map_or(0, |m| m.end() + 1)
        },
        forced: |text| {
            PrimaryRuffNoqaCps
                .find(text.as_bytes())
                .map_or(0, |m| m.end() + 1)
        },
    },
    Case {
        name: "primary-ci-exact-literal",
        pattern: r"(?i)needle",
        sample: "NeEdLe",
        kind: Kind::Primary,
        dialect: Dialect::Rust,
        bytes: true,
        selected: |text| {
            PrimaryCiExactSelected
                .find(text.as_bytes())
                .map_or(0, |m| m.end() + 1)
        },
        forced: |text| {
            PrimaryCiExactCps
                .find(text.as_bytes())
                .map_or(0, |m| m.end() + 1)
        },
    },
    primary_case!(
        "primary-shift-and-line",
        r"(?m)^[ab][cd][ef][gh][ij][kl][mn][op][qr][st][uv][wx][yz][AB][CD][EF]$",
        "acegikmoqsuwyACE",
        PrimaryShiftLineSelected,
        PrimaryShiftLineCps
    ),
    primary_case!(
        "primary-shift-and",
        r"[ab][cd][ef][gh][ij][kl][mn][op][qr][st][uv][wx][yz][AB][CD][EF]",
        "acegikmoqsuwyACE",
        PrimaryShiftSelected,
        PrimaryShiftCps
    ),
    Case {
        name: "primary-eager-dfa",
        pattern: r"; {0,2}(?:Ideos |IDEOS )([^;/]{1,50}\s{0,5}|\s{0,5})Build",
        sample: "; Ideos ExampleBuild",
        kind: Kind::Primary,
        dialect: Dialect::Rust,
        bytes: true,
        selected: |text| {
            PrimaryDfaSelected
                .find(text.as_bytes())
                .map_or(0, |m| m.end() + 1)
        },
        forced: |text| {
            PrimaryDfaCps
                .find(text.as_bytes())
                .map_or(0, |m| m.end() + 1)
        },
    },
    primary_case!(
        "primary-reverse",
        r"[a-z]+_END\z",
        "aaaa_END",
        PrimaryReverseSelected,
        PrimaryReverseCps
    ),
    primary_case!(
        "primary-one-pass",
        r"\A(a)(b)(c)(d)",
        "abcd",
        PrimaryOnePassSelected,
        PrimaryOnePassCps
    ),
    primary_case!(
        "primary-nfa",
        r"a+?b",
        "aaaab",
        PrimaryNfaSelected,
        PrimaryNfaCps
    ),
    primary_case!(
        "primary-end-class-probe",
        r".*[Q][a-z]\z",
        "xxxQz",
        PrimaryEndProbeSelected,
        PrimaryEndProbeCps
    ),
    primary_case!(
        "primary-general-cps",
        r".*a.*b",
        "xxaayyb",
        PrimaryGeneralSelected,
        PrimaryGeneralCps
    ),
    Case {
        name: "core-is-match-dfa-one-pass",
        pattern: r"\A(a)(b)(c)(d)(e)(f)(g)(h)",
        sample: "abcdefgh",
        kind: Kind::Operation(RegexOperation::IsMatch, PlanBackend::OnePass),
        dialect: Dialect::Rust,
        bytes: false,
        selected: |text| usize::from(CoreIsMatchDfa.is_match(text)),
        forced: |text| usize::from(CoreIsMatchOnePass.is_match(text)),
    },
    Case {
        name: "core-find-one-pass-dfa",
        pattern: r"\A(a)(b)(c)(d)(e)(f)(g)(h)",
        sample: "abcdefgh",
        kind: Kind::Operation(RegexOperation::Find, PlanBackend::Dfa),
        dialect: Dialect::Rust,
        bytes: false,
        selected: |text| CoreFindOnePass.find(text).map_or(0, |m| m.end() + 1),
        forced: |text| CoreFindDfa.find(text).map_or(0, |m| m.end() + 1),
    },
    Case {
        name: "core-captures-one-pass-replay",
        pattern: r"\A(a)(b)(c)(d)(e)(f)(g)(h)",
        sample: "abcdefgh",
        kind: Kind::Operation(RegexOperation::Captures, PlanBackend::Span),
        dialect: Dialect::Rust,
        bytes: false,
        selected: |text| CoreCapturesOnePass.captures(text).map_or(0, |c| c.len()),
        forced: |text| CoreCapturesDfa.captures(text).map_or(0, |c| c.len()),
    },
];

static LITERAL_MISS_HOLDOUTS: &[Case] = &[
    Case {
        name: "literal-miss-bytes",
        pattern: "qwerty",
        sample: "qwerty",
        kind: Kind::Primary,
        dialect: Dialect::Rust,
        bytes: true,
        selected: |text| {
            LiteralMissBytesSelected
                .find(text.as_bytes())
                .map_or(0, |m| m.end() + 1)
        },
        forced: |text| {
            LiteralMissBytesCps
                .find(text.as_bytes())
                .map_or(0, |m| m.end() + 1)
        },
    },
    primary_case!(
        "literal-miss-foobar",
        "foobar",
        "foobar",
        LiteralMissFoobarSelected,
        LiteralMissFoobarCps
    ),
    primary_case!(
        "literal-miss-qwerty",
        "qwerty",
        "qwerty",
        LiteralMissQwertySelected,
        LiteralMissQwertyCps
    ),
    primary_case!(
        "literal-miss-repeated",
        "aaaaaa",
        "aaaaaa",
        LiteralMissRepeatedSelected,
        LiteralMissRepeatedCps
    ),
    primary_case!(
        "literal-miss-short",
        "ab",
        "ab",
        LiteralMissShortSelected,
        LiteralMissShortCps
    ),
    primary_case!(
        "literal-miss-long",
        "needles",
        "needles",
        LiteralMissLongSelected,
        LiteralMissLongCps
    ),
    primary_case!(
        "literal-miss-unicode",
        "\u{e9}\u{e9}\u{e9}",
        "\u{e9}\u{e9}\u{e9}",
        LiteralMissUnicodeSelected,
        LiteralMissUnicodeCps
    ),
];

const LENGTHS: &[(usize, &str)] = &[
    (256, "calibration"),
    (257, "held-out"),
    (4_096, "calibration"),
    (4_097, "held-out"),
];

fn case(name: &str) -> &'static Case {
    CASES
        .iter()
        .chain(LITERAL_MISS_HOLDOUTS)
        .find(|case| case.name == name)
        .unwrap_or_else(|| panic!("unknown case `{name}`"))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum InputRegime {
    Sparse,
    Dense,
    Miss,
}

impl InputRegime {
    fn parse(value: Option<&str>) -> Self {
        match value {
            Some("sparse") => Self::Sparse,
            Some("dense") => Self::Dense,
            Some("miss") => Self::Miss,
            other => panic!("unknown input regime {other:?}"),
        }
    }
}

fn materialize(case: &Case, len: usize, regime: InputRegime) -> String {
    if regime == InputRegime::Dense {
        let mut text = String::with_capacity(len);
        while text.len() + case.sample.len() < len {
            text.push_str(case.sample);
            text.push('~');
        }
        text
    } else {
        let mut text = "~".repeat(len);
        if regime == InputRegime::Sparse && case.sample.len() <= len {
            let at = (len - case.sample.len()) / 2;
            text.replace_range(at..at + case.sample.len(), case.sample);
        }
        text
    }
}

fn builder(case: &Case, forced: bool) -> RegexBuilder {
    let builder = RegexBuilder::new("P12Plan", case.pattern)
        .dialect(case.dialect)
        .bytes(case.bytes)
        .unicode(!case.bytes);
    if !forced {
        return builder;
    }
    match case.kind {
        // Match CountLazyForced's unsupported request, not the Span fallback target.
        Kind::Count(_) if case.name == "count-lazy-suffix-span-decline" => builder
            .force_operation_backend(
                RegexOperation::Count,
                PlanBackend::CountKernel(CountKernel::LazySuffix),
            ),
        Kind::Count(backend) => builder.force_operation_backend(RegexOperation::Count, backend),
        Kind::Primary => builder.force_backend(PlanBackend::Cps),
        Kind::Operation(operation, backend) => builder.force_operation_backend(operation, backend),
    }
}

fn operation(case: &Case) -> RegexOperation {
    match case.kind {
        Kind::Count(_) => RegexOperation::Count,
        Kind::Primary => RegexOperation::Find,
        Kind::Operation(operation, _) => operation,
    }
}

fn predicted_terms(
    work: WorkEquation,
    length: u64,
    regime: InputRegime,
) -> [(&'static str, u64); 10] {
    let scale = u64::from(work.density_scale.max(1));
    let scaled = |rate: u32| {
        length
            .saturating_mul(u64::from(rate))
            .saturating_add(scale - 1)
            / scale
    };
    let (candidate_rate, match_rate) = match regime {
        InputRegime::Sparse => (work.expected_candidates, work.expected_matches),
        InputRegime::Dense => (work.adversarial_candidates, work.adversarial_matches),
        InputRegime::Miss => (0, 0),
    };
    let candidates = scaled(candidate_rate);
    let matches = scaled(match_rate);
    let (setup, scan) = if regime == InputRegime::Miss {
        (
            work.sparse_setup_cost.unwrap_or(work.setup_cost),
            work.sparse_scan_work.unwrap_or(work.scan_work),
        )
    } else {
        (work.setup_cost, work.scan_work)
    };
    [
        ("comparison_bias", work.comparison_bias),
        ("setup", u64::from(setup)),
        (
            "per_byte",
            length.saturating_mul(u64::from(work.expected_per_byte)),
        ),
        ("scan", scaled(scan)),
        (
            "candidate_density",
            candidates.saturating_mul(u64::from(
                work.verifier_work
                    .saturating_add(work.automaton_width)
                    .saturating_add(work.restart_work),
            )),
        ),
        (
            "publication",
            matches.saturating_mul(u64::from(
                work.match_publication_cost
                    .saturating_add(work.capture_publication_cost),
            )),
        ),
        ("capture_setup", u64::from(work.capture_cost)),
        ("operation_work", scaled(work.operation_work)),
        (
            "early_termination",
            u64::from(work.early_termination_credit),
        ),
        ("limit_credit", u64::from(work.limit_credit)),
    ]
}

fn predicted_total(work: WorkEquation, length: u64, regime: InputRegime) -> u64 {
    match regime {
        InputRegime::Sparse => work.expected_total(length),
        InputRegime::Dense => work.adversarial_total(length),
        InputRegime::Miss => work.sparse_total(length),
    }
}

#[expect(
    clippy::too_many_lines,
    reason = "the benchmark selector keeps its complete workload matrix together"
)]
fn profile_main() {
    let args = env::args().skip(1).collect::<Vec<_>>();
    if args
        .first()
        .is_some_and(|arg| arg == "--literal-miss-cases")
    {
        println!("calibration\tprimary-exact-literal");
        for case in LITERAL_MISS_HOLDOUTS {
            println!("held-out\t{}", case.name);
        }
        return;
    }
    if args.first().is_some_and(|arg| arg == "--cases") {
        for case in CASES {
            println!("{}", case.name);
        }
        return;
    }
    if args.first().is_some_and(|arg| arg == "--cells") {
        for case in CASES {
            for &(length, partition) in LENGTHS {
                for density in ["sparse", "dense"] {
                    println!("{partition}\t{}\t{length}\t{density}", case.name);
                }
            }
        }
        return;
    }
    if args.first().is_some_and(|arg| arg == "--inventory") {
        for case in CASES {
            if matches!(case.kind, Kind::Count(_)) {
                println!("{}\tmeasured-or-sole\tfixture", case.name);
            }
        }
        println!(
            "count-folded-literal-probe\tstructural-alias\t\
             normalized-to-CountKernel(LiteralSet)"
        );
        return;
    }
    if args.first().is_some_and(|arg| arg == "--dispatch") {
        println!("family\toperation\tdecision\tbanded\tdensity_probe\tthresholds\tarms");
        for case in CASES {
            let (_, facts) = builder(case, false)
                .build_reporting()
                .expect("selected fixture compiles");
            let operation = operation(case);
            let dispatch = facts.operations.get(operation).dispatch;
            println!(
                "{}\t{:?}\t{:?}\t{}\t{:?}\t{}\t{}",
                case.name,
                operation,
                dispatch.decision,
                dispatch.banded,
                dispatch.density_probe,
                dispatch
                    .thresholds()
                    .map(|threshold| threshold.to_string())
                    .collect::<Vec<_>>()
                    .join(","),
                dispatch
                    .iter()
                    .map(|arm| format!(
                        "{:?}@{:?}:{:?}/{:?}",
                        arm.band, arm.max_len, arm.backend, arm.alternate_backend
                    ))
                    .collect::<Vec<_>>()
                    .join(","),
            );
        }
        return;
    }
    if args.first().is_some_and(|arg| arg == "--plans") {
        println!(
            "family\tkind\ttarget\tselected\tforced\tcalibration\tcomplexity\teligible\t\
             source_selected\tsource_forced\temitted_functions\tgenerated_units\t\
             descriptor_bytes\tsetup\tscan\texpected_candidates\tadversarial_candidates\t\
             verify\trestart_work\twidth\texpected_matches\tadversarial_matches\tpublish\t\
             capture_publish\toperation_work\tdensity_scale\trestart_factor\t\
             sparse_scan_work\tsparse_setup_cost"
        );
        for case in CASES {
            let (selected_tokens, selected) = builder(case, false)
                .build_reporting()
                .expect("selected fixture compiles");
            let (forced_tokens, forced) = builder(case, true)
                .build_reporting()
                .expect("forced fixture compiles");
            let operation = operation(case);
            let selected_operation = selected.operations.get(operation);
            let forced_operation = forced.operations.get(operation);
            if case.name == "count-lazy-suffix-span-decline" {
                // Public impl_regex!(@ltr) counts run_from via count_matches,
                // not the private suffix companion's specialized Count helper.
                for facts in [selected_operation, forced_operation] {
                    assert_eq!(facts.backends.chosen, PlanBackend::Span);
                    assert_eq!(facts.plan.backend, PlanBackend::Span);
                    assert_eq!(
                        facts.plan.lowering,
                        regexity_macros_impl::LoweringMode::SharedGenerated
                    );
                }
                assert!(forced_operation.backends.iter().any(|attempt| {
                    attempt.backend == PlanBackend::CountKernel(CountKernel::LazySuffix)
                        && attempt.outcome
                            == Err(BackendDecline::Other(
                                "no count family for this pattern lowers through this backend",
                            ))
                }));
            }
            let target = match case.kind {
                Kind::Count(backend) | Kind::Operation(_, backend) => format!("{backend:?}"),
                Kind::Primary => "Cps".to_owned(),
            };
            let (
                selected_backend,
                forced_backend,
                mut calibration,
                complexity,
                mut eligible,
                work,
                size,
            ) = if matches!(case.kind, Kind::Primary) {
                (
                    selected.backends.chosen,
                    forced.backends.chosen,
                    selected.work.calibration,
                    selected
                        .backends
                        .iter()
                        .find(|attempt| attempt.backend == selected.backends.chosen)
                        .map_or(
                            regexity_macros_impl::ComplexityBound::Unspecified,
                            |attempt| attempt.complexity,
                        ),
                    selected
                        .backends
                        .iter()
                        .filter(|attempt| {
                            matches!(attempt.outcome, Ok(_) | Err(BackendDecline::NotCompetitive))
                        })
                        .count(),
                    selected.work,
                    selected.plans.find.size_estimate(),
                )
            } else {
                (
                    selected_operation.backends.chosen,
                    forced_operation.backends.chosen,
                    selected_operation.work.calibration,
                    selected_operation
                        .backends
                        .iter()
                        .find(|attempt| attempt.backend == selected_operation.backends.chosen)
                        .map_or(
                            regexity_macros_impl::ComplexityBound::Unspecified,
                            |attempt| attempt.complexity,
                        ),
                    selected_operation
                        .backends
                        .iter()
                        .filter(|attempt| {
                            matches!(attempt.outcome, Ok(_) | Err(BackendDecline::NotCompetitive))
                        })
                        .count(),
                    selected_operation.work,
                    selected_operation.plan.size_estimate(),
                )
            };
            if matches!(case.kind, Kind::Primary)
                && selected_tokens.to_string() == forced_tokens.to_string()
                && matches!(
                    complexity,
                    regexity_macros_impl::ComplexityBound::PolynomialBytes { degree: 2 | 3 }
                )
            {
                eligible = 2;
                calibration = regexity_macros_impl::WorkCalibration::MeasuredHeldOut;
            } else if matches!(case.kind, Kind::Primary)
                && (matches!(
                    complexity,
                    regexity_macros_impl::ComplexityBound::LinearBytesTimesStates { .. }
                ) || work.expected_matches >= 1_024
                    || work.verifier_work >= 6)
            {
                eligible = 1;
                calibration = regexity_macros_impl::WorkCalibration::SoleEligible;
            } else if matches!(case.kind, Kind::Primary) {
                calibration = if eligible == 1 {
                    regexity_macros_impl::WorkCalibration::SoleEligible
                } else {
                    regexity_macros_impl::WorkCalibration::MeasuredHeldOut
                };
            } else if matches!(case.kind, Kind::Count(_)) && selected_backend == forced_backend {
                calibration = regexity_macros_impl::WorkCalibration::SoleEligible;
                eligible = 1;
            }
            assert!(
                format!("{forced_backend:?}") == target,
                "{}: scoped forcing selected {:?}, expected {}; attempts={:?}",
                case.name,
                forced_backend,
                target,
                if matches!(case.kind, Kind::Primary) {
                    forced.backends
                } else {
                    forced_operation.backends
                }
            );
            println!(
                "{}\t{:?}\t{}\t{:?}\t{:?}\t{:?}\t{:?}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                case.name,
                match case.kind {
                    Kind::Count(_) => "count",
                    Kind::Primary => "primary",
                    Kind::Operation(_, _) => "operation",
                },
                target,
                selected_backend,
                forced_backend,
                calibration,
                complexity,
                eligible,
                selected_tokens.to_string().len(),
                forced_tokens.to_string().len(),
                size.emitted_functions,
                size.generated_units,
                size.descriptor_bytes,
                work.setup_cost,
                work.scan_work,
                work.expected_candidates,
                work.adversarial_candidates,
                work.verifier_work,
                work.restart_work,
                work.automaton_width,
                work.expected_matches,
                work.adversarial_matches,
                work.match_publication_cost,
                work.capture_publication_cost,
                work.operation_work,
                work.density_scale,
                work.restart_factor,
                work.sparse_scan_work
                    .map_or(String::new(), |value| value.to_string()),
                work.sparse_setup_cost
                    .map_or(String::new(), |value| value.to_string()),
            );
        }
        return;
    }
    if args.first().is_some_and(|arg| arg == "--codegen-empty") {
        let _ = RegexBuilder::new("Warm", "warm").build().unwrap();
        println!("0");
        return;
    }
    if args.first().is_some_and(|arg| arg == "--codegen") {
        let case = case(args.get(1).expect("missing family"));
        let forced = args.get(2).is_some_and(|variant| variant == "forced");
        let _ = RegexBuilder::new("Warm", "warm").build().unwrap();
        println!(
            "{}",
            builder(case, forced).build().unwrap().to_string().len()
        );
        return;
    }
    if args.first().is_some_and(|arg| arg == "--work") {
        let case = case(args.get(1).expect("missing family"));
        println!("variant\tbackend\tcomplexity\twork");
        for (variant, forced) in [("selected", false), ("forced", true)] {
            let (_, facts) = builder(case, forced).build_reporting().unwrap();
            let (portfolio, work) = if matches!(case.kind, Kind::Primary) {
                (facts.backends, facts.work)
            } else {
                let operation = facts.operations.get(operation(case));
                (operation.backends, operation.work)
            };
            let chosen = portfolio
                .iter()
                .find(|attempt| attempt.backend == portfolio.chosen)
                .expect("chosen backend has a portfolio record");
            println!(
                "{variant}\t{:?}\t{:?}\t{work:?}",
                chosen.backend, chosen.complexity,
            );
            if args.get(2).is_some_and(|arg| arg == "--operations") {
                for operation in facts.operations.iter() {
                    let complexity = operation
                        .backends
                        .iter()
                        .find(|attempt| attempt.backend == operation.backends.chosen)
                        .expect("chosen operation backend has a portfolio record")
                        .complexity;
                    println!(
                        "{variant}/{:?}\t{:?}\t{complexity:?}\t{:?}",
                        operation.operation, operation.backends.chosen, operation.work,
                    );
                }
            }
        }
        return;
    }
    if args.first().is_some_and(|arg| arg == "--predict") {
        let case = case(args.get(1).expect("missing family"));
        let length = args.get(2).expect("missing length").parse::<u64>().unwrap();
        let regime = InputRegime::parse(args.get(3).map(String::as_str));
        let (_, selected) = builder(case, false).build_reporting().unwrap();
        let (_, forced) = builder(case, true).build_reporting().unwrap();
        let (selected_work, forced_work) = if matches!(case.kind, Kind::Primary) {
            (selected.work, forced.work)
        } else {
            (
                selected.operations.get(operation(case)).work,
                forced.operations.get(operation(case)).work,
            )
        };
        let responsible = predicted_terms(selected_work, length, regime)
            .into_iter()
            .zip(predicted_terms(forced_work, length, regime))
            .max_by_key(|((_, selected), (_, forced))| selected.abs_diff(*forced))
            .map_or("unknown", |((name, _), _)| name);
        println!(
            "{}\t{}\t{}",
            predicted_total(selected_work, length, regime),
            predicted_total(forced_work, length, regime),
            responsible
        );
        return;
    }
    let case = case(args.first().expect("missing family"));
    let length = args
        .get(1)
        .expect("missing length")
        .parse::<usize>()
        .unwrap();
    let regime = InputRegime::parse(args.get(2).map(String::as_str));
    let variant = args.get(3).expect("missing variant");
    let text = materialize(case, length, regime);
    if args.get(4).is_some_and(|arg| arg == "--empty") {
        println!("{}", text.len());
        return;
    }
    let got = match variant.as_str() {
        "selected" => (case.selected)(hint::black_box(&text)),
        "forced" => (case.forced)(hint::black_box(&text)),
        other => panic!("unknown variant `{other}`"),
    };
    if regime == InputRegime::Miss {
        assert_eq!(got, 0, "{} matches the miss background", case.name);
    }
    if args.get(4).is_some_and(|arg| arg == "--check") {
        let selected = (case.selected)(hint::black_box(&text));
        let forced = (case.forced)(hint::black_box(&text));
        assert_eq!(
            selected, forced,
            "{} differs at {length}/{regime:?}",
            case.name
        );
    }
    let density = match regime {
        InputRegime::Sparse => "false",
        InputRegime::Dense => "true",
        InputRegime::Miss => "miss",
    };
    println!("{}\t{length}\t{density}\t{variant}\t{got}", case.name);
}

#[cfg(test)]
mod tests {
    #[test]
    fn lazy_suffix_span_and_declined_force_preserve_count_parity() {
        let fixture = super::case("count-lazy-suffix-span-decline");
        for (text, expected) in [
            ("", 0),
            ("needl", 0),
            ("needle", 1),
            ("needle~needle", 2),
            ("before\nneedle~after\nneedle~", 2),
            ("\u{e9}needle\u{e9}needle", 2),
        ] {
            assert_eq!((fixture.selected)(text), expected, "{text:?}");
            assert_eq!((fixture.forced)(text), expected, "{text:?}");
        }
    }

    #[test]
    fn sparse_inserts_a_sample_but_miss_does_not() {
        use super::{InputRegime, case, materialize};

        let fixture = case("primary-nfa");
        assert_eq!(materialize(fixture, 11, InputRegime::Sparse), "~~~aaaab~~~");
        assert_eq!(materialize(fixture, 11, InputRegime::Dense), "aaaab~");
        assert_eq!(materialize(fixture, 11, InputRegime::Miss), "~~~~~~~~~~~");
        assert_eq!(materialize(fixture, 0, InputRegime::Miss), "");
        assert_eq!(materialize(fixture, 3, InputRegime::Sparse), "~~~");
    }

    #[test]
    fn miss_predictions_use_the_zero_candidate_curve() {
        use super::{InputRegime, builder, case, predicted_terms, predicted_total};

        let (_, facts) = builder(case("primary-nfa"), false)
            .build_reporting()
            .unwrap();
        let work = facts.work;
        assert_ne!(work.sparse_total(256), work.expected_total(256));
        for n in [0, 256, 8_192] {
            assert_eq!(
                predicted_total(work, n, InputRegime::Miss),
                work.sparse_total(n)
            );
            assert_eq!(
                predicted_total(work, n, InputRegime::Sparse),
                work.expected_total(n)
            );
            assert_eq!(
                predicted_total(work, n, InputRegime::Dense),
                work.adversarial_total(n)
            );
            let terms = predicted_terms(work, n, InputRegime::Miss);
            assert_eq!(terms[4], ("candidate_density", 0));
            assert_eq!(terms[5], ("publication", 0));
        }
    }

    #[test]
    fn miss_term_attribution_uses_the_optional_scan_and_setup() {
        use super::{InputRegime, builder, case, predicted_terms, predicted_total};

        let (_, facts) = builder(case("primary-nfa"), false)
            .build_reporting()
            .unwrap();
        let mut work = facts.work;
        work.density_scale = 16;
        let baseline = work;
        work.sparse_setup_cost = Some(1_984);
        work.sparse_scan_work = Some(5);
        for n in [0, 1, 256, 8_192] {
            let terms = predicted_terms(work, n, InputRegime::Miss);
            let scan = (n * 5).div_ceil(16);
            assert_eq!(terms[1], ("setup", 1_984));
            assert_eq!(terms[3], ("scan", scan));
            assert_eq!(predicted_total(work, n, InputRegime::Miss), 1_984 + scan);
            for regime in [InputRegime::Sparse, InputRegime::Dense] {
                assert_eq!(
                    predicted_terms(work, n, regime),
                    predicted_terms(baseline, n, regime)
                );
                assert_eq!(
                    predicted_total(work, n, regime),
                    predicted_total(baseline, n, regime)
                );
            }
        }
    }
}

include!("support/attribution_benchmark.rs");

enum AttributionReference {
    Text(regex::Regex),
    Bytes(regex::bytes::Regex),
}
struct AttributionInput {
    case: &'static Case,
    run: fn(&str) -> usize,
    reference: Option<AttributionReference>,
    text: String,
}
fn prepare_attribution(
    holdout: bool,
    index: usize,
    length: usize,
    regime: &str,
    forced: bool,
) -> AttributionInput {
    let case = if holdout {
        &LITERAL_MISS_HOLDOUTS[index]
    } else {
        &CASES[index]
    };
    let run = if forced { case.forced } else { case.selected };
    let regime = match regime {
        "sparse" => InputRegime::Sparse,
        "dense" => InputRegime::Dense,
        "miss" => InputRegime::Miss,
        other => panic!("unknown P12 regime {other}"),
    };
    let reference = if case.dialect != Dialect::Rust {
        None
    } else if case.bytes {
        Some(AttributionReference::Bytes(
            regex::bytes::RegexBuilder::new(case.pattern)
                .unicode(false)
                .build()
                .expect("competitive P12 byte pattern compiles"),
        ))
    } else {
        Some(AttributionReference::Text(
            regex::Regex::new(case.pattern).expect("competitive P12 pattern compiles"),
        ))
    };
    let input = AttributionInput {
        case,
        run,
        reference,
        text: materialize(case, length, regime),
    };
    if input.reference.is_some() {
        assert_eq!(
            run_attribution(&input),
            run_attribution_competitive(&input),
            "{}: competitive P12 operation disagrees",
            case.name
        );
    }
    input
}
fn run_attribution(input: &AttributionInput) -> usize {
    (input.run)(hint::black_box(&input.text))
}
fn run_attribution_competitive(input: &AttributionInput) -> usize {
    let text = hint::black_box(&input.text);
    match input
        .reference
        .as_ref()
        .expect("Rust P12 case has a competitive matcher")
    {
        AttributionReference::Text(reference) => match operation(input.case) {
            RegexOperation::Count => reference.find_iter(text).count(),
            RegexOperation::Find => reference.find(text).map_or(0, |matched| matched.end() + 1),
            RegexOperation::IsMatch => usize::from(reference.is_match(text)),
            RegexOperation::Captures => reference
                .captures(text)
                .map_or(0, |captures| captures.len()),
            other => panic!("unregistered competitive P12 operation {other:?}"),
        },
        AttributionReference::Bytes(reference) => match operation(input.case) {
            RegexOperation::Count => reference.find_iter(text.as_bytes()).count(),
            RegexOperation::Find => reference
                .find(text.as_bytes())
                .map_or(0, |matched| matched.end() + 1),
            RegexOperation::IsMatch => usize::from(reference.is_match(text.as_bytes())),
            RegexOperation::Captures => reference
                .captures(text.as_bytes())
                .map_or(0, |captures| captures.len()),
            other => panic!("unregistered competitive P12 byte operation {other:?}"),
        },
    }
}

paired_attribution_benchmarks!("p12_family_attribution", "operation", AttributionInput, prepare_attribution, run_attribution, run_attribution_competitive;
    count_exact_literal_selected_sparse_256, count_exact_literal_selected_sparse_256_competitive => (0; false, 0usize, 256usize, "sparse", false);
    count_exact_literal_forced_sparse_256, count_exact_literal_forced_sparse_256_competitive => (1; false, 0usize, 256usize, "sparse", true);
    count_exact_literal_selected_dense_256, count_exact_literal_selected_dense_256_competitive => (2; false, 0usize, 256usize, "dense", false);
    count_exact_literal_forced_dense_256, count_exact_literal_forced_dense_256_competitive => (3; false, 0usize, 256usize, "dense", true);
    count_exact_literal_selected_sparse_257, count_exact_literal_selected_sparse_257_competitive => (4; false, 0usize, 257usize, "sparse", false);
    count_exact_literal_forced_sparse_257, count_exact_literal_forced_sparse_257_competitive => (5; false, 0usize, 257usize, "sparse", true);
    count_exact_literal_selected_dense_257, count_exact_literal_selected_dense_257_competitive => (6; false, 0usize, 257usize, "dense", false);
    count_exact_literal_forced_dense_257, count_exact_literal_forced_dense_257_competitive => (7; false, 0usize, 257usize, "dense", true);
    count_exact_literal_selected_sparse_4096, count_exact_literal_selected_sparse_4096_competitive => (8; false, 0usize, 4096usize, "sparse", false);
    count_exact_literal_forced_sparse_4096, count_exact_literal_forced_sparse_4096_competitive => (9; false, 0usize, 4096usize, "sparse", true);
    count_exact_literal_selected_dense_4096, count_exact_literal_selected_dense_4096_competitive => (10; false, 0usize, 4096usize, "dense", false);
    count_exact_literal_forced_dense_4096, count_exact_literal_forced_dense_4096_competitive => (11; false, 0usize, 4096usize, "dense", true);
    count_exact_literal_selected_sparse_4097, count_exact_literal_selected_sparse_4097_competitive => (12; false, 0usize, 4097usize, "sparse", false);
    count_exact_literal_forced_sparse_4097, count_exact_literal_forced_sparse_4097_competitive => (13; false, 0usize, 4097usize, "sparse", true);
    count_exact_literal_selected_dense_4097, count_exact_literal_selected_dense_4097_competitive => (14; false, 0usize, 4097usize, "dense", false);
    count_exact_literal_forced_dense_4097, count_exact_literal_forced_dense_4097_competitive => (15; false, 0usize, 4097usize, "dense", true);
    count_literal_set_selected_sparse_256, count_literal_set_selected_sparse_256_competitive => (16; false, 1usize, 256usize, "sparse", false);
    count_literal_set_forced_sparse_256, count_literal_set_forced_sparse_256_competitive => (17; false, 1usize, 256usize, "sparse", true);
    count_literal_set_selected_dense_256, count_literal_set_selected_dense_256_competitive => (18; false, 1usize, 256usize, "dense", false);
    count_literal_set_forced_dense_256, count_literal_set_forced_dense_256_competitive => (19; false, 1usize, 256usize, "dense", true);
    count_literal_set_selected_sparse_257, count_literal_set_selected_sparse_257_competitive => (20; false, 1usize, 257usize, "sparse", false);
    count_literal_set_forced_sparse_257, count_literal_set_forced_sparse_257_competitive => (21; false, 1usize, 257usize, "sparse", true);
    count_literal_set_selected_dense_257, count_literal_set_selected_dense_257_competitive => (22; false, 1usize, 257usize, "dense", false);
    count_literal_set_forced_dense_257, count_literal_set_forced_dense_257_competitive => (23; false, 1usize, 257usize, "dense", true);
    count_literal_set_selected_sparse_4096, count_literal_set_selected_sparse_4096_competitive => (24; false, 1usize, 4096usize, "sparse", false);
    count_literal_set_forced_sparse_4096, count_literal_set_forced_sparse_4096_competitive => (25; false, 1usize, 4096usize, "sparse", true);
    count_literal_set_selected_dense_4096, count_literal_set_selected_dense_4096_competitive => (26; false, 1usize, 4096usize, "dense", false);
    count_literal_set_forced_dense_4096, count_literal_set_forced_dense_4096_competitive => (27; false, 1usize, 4096usize, "dense", true);
    count_literal_set_selected_sparse_4097, count_literal_set_selected_sparse_4097_competitive => (28; false, 1usize, 4097usize, "sparse", false);
    count_literal_set_forced_sparse_4097, count_literal_set_forced_sparse_4097_competitive => (29; false, 1usize, 4097usize, "sparse", true);
    count_literal_set_selected_dense_4097, count_literal_set_selected_dense_4097_competitive => (30; false, 1usize, 4097usize, "dense", false);
    count_literal_set_forced_dense_4097, count_literal_set_forced_dense_4097_competitive => (31; false, 1usize, 4097usize, "dense", true);
    count_common_prefix_selected_sparse_256, count_common_prefix_selected_sparse_256_competitive => (32; false, 2usize, 256usize, "sparse", false);
    count_common_prefix_forced_sparse_256, count_common_prefix_forced_sparse_256_competitive => (33; false, 2usize, 256usize, "sparse", true);
    count_common_prefix_selected_dense_256, count_common_prefix_selected_dense_256_competitive => (34; false, 2usize, 256usize, "dense", false);
    count_common_prefix_forced_dense_256, count_common_prefix_forced_dense_256_competitive => (35; false, 2usize, 256usize, "dense", true);
    count_common_prefix_selected_sparse_257, count_common_prefix_selected_sparse_257_competitive => (36; false, 2usize, 257usize, "sparse", false);
    count_common_prefix_forced_sparse_257, count_common_prefix_forced_sparse_257_competitive => (37; false, 2usize, 257usize, "sparse", true);
    count_common_prefix_selected_dense_257, count_common_prefix_selected_dense_257_competitive => (38; false, 2usize, 257usize, "dense", false);
    count_common_prefix_forced_dense_257, count_common_prefix_forced_dense_257_competitive => (39; false, 2usize, 257usize, "dense", true);
    count_common_prefix_selected_sparse_4096, count_common_prefix_selected_sparse_4096_competitive => (40; false, 2usize, 4096usize, "sparse", false);
    count_common_prefix_forced_sparse_4096, count_common_prefix_forced_sparse_4096_competitive => (41; false, 2usize, 4096usize, "sparse", true);
    count_common_prefix_selected_dense_4096, count_common_prefix_selected_dense_4096_competitive => (42; false, 2usize, 4096usize, "dense", false);
    count_common_prefix_forced_dense_4096, count_common_prefix_forced_dense_4096_competitive => (43; false, 2usize, 4096usize, "dense", true);
    count_common_prefix_selected_sparse_4097, count_common_prefix_selected_sparse_4097_competitive => (44; false, 2usize, 4097usize, "sparse", false);
    count_common_prefix_forced_sparse_4097, count_common_prefix_forced_sparse_4097_competitive => (45; false, 2usize, 4097usize, "sparse", true);
    count_common_prefix_selected_dense_4097, count_common_prefix_selected_dense_4097_competitive => (46; false, 2usize, 4097usize, "dense", false);
    count_common_prefix_forced_dense_4097, count_common_prefix_forced_dense_4097_competitive => (47; false, 2usize, 4097usize, "dense", true);
    count_disjoint_suffix_selected_sparse_256, count_disjoint_suffix_selected_sparse_256_competitive => (48; false, 3usize, 256usize, "sparse", false);
    count_disjoint_suffix_forced_sparse_256, count_disjoint_suffix_forced_sparse_256_competitive => (49; false, 3usize, 256usize, "sparse", true);
    count_disjoint_suffix_selected_dense_256, count_disjoint_suffix_selected_dense_256_competitive => (50; false, 3usize, 256usize, "dense", false);
    count_disjoint_suffix_forced_dense_256, count_disjoint_suffix_forced_dense_256_competitive => (51; false, 3usize, 256usize, "dense", true);
    count_disjoint_suffix_selected_sparse_257, count_disjoint_suffix_selected_sparse_257_competitive => (52; false, 3usize, 257usize, "sparse", false);
    count_disjoint_suffix_forced_sparse_257, count_disjoint_suffix_forced_sparse_257_competitive => (53; false, 3usize, 257usize, "sparse", true);
    count_disjoint_suffix_selected_dense_257, count_disjoint_suffix_selected_dense_257_competitive => (54; false, 3usize, 257usize, "dense", false);
    count_disjoint_suffix_forced_dense_257, count_disjoint_suffix_forced_dense_257_competitive => (55; false, 3usize, 257usize, "dense", true);
    count_disjoint_suffix_selected_sparse_4096, count_disjoint_suffix_selected_sparse_4096_competitive => (56; false, 3usize, 4096usize, "sparse", false);
    count_disjoint_suffix_forced_sparse_4096, count_disjoint_suffix_forced_sparse_4096_competitive => (57; false, 3usize, 4096usize, "sparse", true);
    count_disjoint_suffix_selected_dense_4096, count_disjoint_suffix_selected_dense_4096_competitive => (58; false, 3usize, 4096usize, "dense", false);
    count_disjoint_suffix_forced_dense_4096, count_disjoint_suffix_forced_dense_4096_competitive => (59; false, 3usize, 4096usize, "dense", true);
    count_disjoint_suffix_selected_sparse_4097, count_disjoint_suffix_selected_sparse_4097_competitive => (60; false, 3usize, 4097usize, "sparse", false);
    count_disjoint_suffix_forced_sparse_4097, count_disjoint_suffix_forced_sparse_4097_competitive => (61; false, 3usize, 4097usize, "sparse", true);
    count_disjoint_suffix_selected_dense_4097, count_disjoint_suffix_selected_dense_4097_competitive => (62; false, 3usize, 4097usize, "dense", false);
    count_disjoint_suffix_forced_dense_4097, count_disjoint_suffix_forced_dense_4097_competitive => (63; false, 3usize, 4097usize, "dense", true);
    count_optional_prefix_selected_sparse_256, count_optional_prefix_selected_sparse_256_competitive => (64; false, 4usize, 256usize, "sparse", false);
    count_optional_prefix_forced_sparse_256, count_optional_prefix_forced_sparse_256_competitive => (65; false, 4usize, 256usize, "sparse", true);
    count_optional_prefix_selected_dense_256, count_optional_prefix_selected_dense_256_competitive => (66; false, 4usize, 256usize, "dense", false);
    count_optional_prefix_forced_dense_256, count_optional_prefix_forced_dense_256_competitive => (67; false, 4usize, 256usize, "dense", true);
    count_optional_prefix_selected_sparse_257, count_optional_prefix_selected_sparse_257_competitive => (68; false, 4usize, 257usize, "sparse", false);
    count_optional_prefix_forced_sparse_257, count_optional_prefix_forced_sparse_257_competitive => (69; false, 4usize, 257usize, "sparse", true);
    count_optional_prefix_selected_dense_257, count_optional_prefix_selected_dense_257_competitive => (70; false, 4usize, 257usize, "dense", false);
    count_optional_prefix_forced_dense_257, count_optional_prefix_forced_dense_257_competitive => (71; false, 4usize, 257usize, "dense", true);
    count_optional_prefix_selected_sparse_4096, count_optional_prefix_selected_sparse_4096_competitive => (72; false, 4usize, 4096usize, "sparse", false);
    count_optional_prefix_forced_sparse_4096, count_optional_prefix_forced_sparse_4096_competitive => (73; false, 4usize, 4096usize, "sparse", true);
    count_optional_prefix_selected_dense_4096, count_optional_prefix_selected_dense_4096_competitive => (74; false, 4usize, 4096usize, "dense", false);
    count_optional_prefix_forced_dense_4096, count_optional_prefix_forced_dense_4096_competitive => (75; false, 4usize, 4096usize, "dense", true);
    count_optional_prefix_selected_sparse_4097, count_optional_prefix_selected_sparse_4097_competitive => (76; false, 4usize, 4097usize, "sparse", false);
    count_optional_prefix_forced_sparse_4097, count_optional_prefix_forced_sparse_4097_competitive => (77; false, 4usize, 4097usize, "sparse", true);
    count_optional_prefix_selected_dense_4097, count_optional_prefix_selected_dense_4097_competitive => (78; false, 4usize, 4097usize, "dense", false);
    count_optional_prefix_forced_dense_4097, count_optional_prefix_forced_dense_4097_competitive => (79; false, 4usize, 4097usize, "dense", true);
    count_anchored_selected_sparse_256, count_anchored_selected_sparse_256_competitive => (80; false, 5usize, 256usize, "sparse", false);
    count_anchored_forced_sparse_256, count_anchored_forced_sparse_256_competitive => (81; false, 5usize, 256usize, "sparse", true);
    count_anchored_selected_dense_256, count_anchored_selected_dense_256_competitive => (82; false, 5usize, 256usize, "dense", false);
    count_anchored_forced_dense_256, count_anchored_forced_dense_256_competitive => (83; false, 5usize, 256usize, "dense", true);
    count_anchored_selected_sparse_257, count_anchored_selected_sparse_257_competitive => (84; false, 5usize, 257usize, "sparse", false);
    count_anchored_forced_sparse_257, count_anchored_forced_sparse_257_competitive => (85; false, 5usize, 257usize, "sparse", true);
    count_anchored_selected_dense_257, count_anchored_selected_dense_257_competitive => (86; false, 5usize, 257usize, "dense", false);
    count_anchored_forced_dense_257, count_anchored_forced_dense_257_competitive => (87; false, 5usize, 257usize, "dense", true);
    count_anchored_selected_sparse_4096, count_anchored_selected_sparse_4096_competitive => (88; false, 5usize, 4096usize, "sparse", false);
    count_anchored_forced_sparse_4096, count_anchored_forced_sparse_4096_competitive => (89; false, 5usize, 4096usize, "sparse", true);
    count_anchored_selected_dense_4096, count_anchored_selected_dense_4096_competitive => (90; false, 5usize, 4096usize, "dense", false);
    count_anchored_forced_dense_4096, count_anchored_forced_dense_4096_competitive => (91; false, 5usize, 4096usize, "dense", true);
    count_anchored_selected_sparse_4097, count_anchored_selected_sparse_4097_competitive => (92; false, 5usize, 4097usize, "sparse", false);
    count_anchored_forced_sparse_4097, count_anchored_forced_sparse_4097_competitive => (93; false, 5usize, 4097usize, "sparse", true);
    count_anchored_selected_dense_4097, count_anchored_selected_dense_4097_competitive => (94; false, 5usize, 4097usize, "dense", false);
    count_anchored_forced_dense_4097, count_anchored_forced_dense_4097_competitive => (95; false, 5usize, 4097usize, "dense", true);
    count_end_anchored_selected_sparse_256, count_end_anchored_selected_sparse_256_competitive => (96; false, 6usize, 256usize, "sparse", false);
    count_end_anchored_forced_sparse_256, count_end_anchored_forced_sparse_256_competitive => (97; false, 6usize, 256usize, "sparse", true);
    count_end_anchored_selected_dense_256, count_end_anchored_selected_dense_256_competitive => (98; false, 6usize, 256usize, "dense", false);
    count_end_anchored_forced_dense_256, count_end_anchored_forced_dense_256_competitive => (99; false, 6usize, 256usize, "dense", true);
    count_end_anchored_selected_sparse_257, count_end_anchored_selected_sparse_257_competitive => (100; false, 6usize, 257usize, "sparse", false);
    count_end_anchored_forced_sparse_257, count_end_anchored_forced_sparse_257_competitive => (101; false, 6usize, 257usize, "sparse", true);
    count_end_anchored_selected_dense_257, count_end_anchored_selected_dense_257_competitive => (102; false, 6usize, 257usize, "dense", false);
    count_end_anchored_forced_dense_257, count_end_anchored_forced_dense_257_competitive => (103; false, 6usize, 257usize, "dense", true);
    count_end_anchored_selected_sparse_4096, count_end_anchored_selected_sparse_4096_competitive => (104; false, 6usize, 4096usize, "sparse", false);
    count_end_anchored_forced_sparse_4096, count_end_anchored_forced_sparse_4096_competitive => (105; false, 6usize, 4096usize, "sparse", true);
    count_end_anchored_selected_dense_4096, count_end_anchored_selected_dense_4096_competitive => (106; false, 6usize, 4096usize, "dense", false);
    count_end_anchored_forced_dense_4096, count_end_anchored_forced_dense_4096_competitive => (107; false, 6usize, 4096usize, "dense", true);
    count_end_anchored_selected_sparse_4097, count_end_anchored_selected_sparse_4097_competitive => (108; false, 6usize, 4097usize, "sparse", false);
    count_end_anchored_forced_sparse_4097, count_end_anchored_forced_sparse_4097_competitive => (109; false, 6usize, 4097usize, "sparse", true);
    count_end_anchored_selected_dense_4097, count_end_anchored_selected_dense_4097_competitive => (110; false, 6usize, 4097usize, "dense", false);
    count_end_anchored_forced_dense_4097, count_end_anchored_forced_dense_4097_competitive => (111; false, 6usize, 4097usize, "dense", true);
    count_reverse_selected_sparse_256, count_reverse_selected_sparse_256_competitive => (112; false, 7usize, 256usize, "sparse", false);
    count_reverse_forced_sparse_256, count_reverse_forced_sparse_256_competitive => (113; false, 7usize, 256usize, "sparse", true);
    count_reverse_selected_dense_256, count_reverse_selected_dense_256_competitive => (114; false, 7usize, 256usize, "dense", false);
    count_reverse_forced_dense_256, count_reverse_forced_dense_256_competitive => (115; false, 7usize, 256usize, "dense", true);
    count_reverse_selected_sparse_257, count_reverse_selected_sparse_257_competitive => (116; false, 7usize, 257usize, "sparse", false);
    count_reverse_forced_sparse_257, count_reverse_forced_sparse_257_competitive => (117; false, 7usize, 257usize, "sparse", true);
    count_reverse_selected_dense_257, count_reverse_selected_dense_257_competitive => (118; false, 7usize, 257usize, "dense", false);
    count_reverse_forced_dense_257, count_reverse_forced_dense_257_competitive => (119; false, 7usize, 257usize, "dense", true);
    count_reverse_selected_sparse_4096, count_reverse_selected_sparse_4096_competitive => (120; false, 7usize, 4096usize, "sparse", false);
    count_reverse_forced_sparse_4096, count_reverse_forced_sparse_4096_competitive => (121; false, 7usize, 4096usize, "sparse", true);
    count_reverse_selected_dense_4096, count_reverse_selected_dense_4096_competitive => (122; false, 7usize, 4096usize, "dense", false);
    count_reverse_forced_dense_4096, count_reverse_forced_dense_4096_competitive => (123; false, 7usize, 4096usize, "dense", true);
    count_reverse_selected_sparse_4097, count_reverse_selected_sparse_4097_competitive => (124; false, 7usize, 4097usize, "sparse", false);
    count_reverse_forced_sparse_4097, count_reverse_forced_sparse_4097_competitive => (125; false, 7usize, 4097usize, "sparse", true);
    count_reverse_selected_dense_4097, count_reverse_selected_dense_4097_competitive => (126; false, 7usize, 4097usize, "dense", false);
    count_reverse_forced_dense_4097, count_reverse_forced_dense_4097_competitive => (127; false, 7usize, 4097usize, "dense", true);
    count_reverse_automaton_selected_sparse_256, count_reverse_automaton_selected_sparse_256_competitive => (128; false, 8usize, 256usize, "sparse", false);
    count_reverse_automaton_forced_sparse_256, count_reverse_automaton_forced_sparse_256_competitive => (129; false, 8usize, 256usize, "sparse", true);
    count_reverse_automaton_selected_dense_256, count_reverse_automaton_selected_dense_256_competitive => (130; false, 8usize, 256usize, "dense", false);
    count_reverse_automaton_forced_dense_256, count_reverse_automaton_forced_dense_256_competitive => (131; false, 8usize, 256usize, "dense", true);
    count_reverse_automaton_selected_sparse_257, count_reverse_automaton_selected_sparse_257_competitive => (132; false, 8usize, 257usize, "sparse", false);
    count_reverse_automaton_forced_sparse_257, count_reverse_automaton_forced_sparse_257_competitive => (133; false, 8usize, 257usize, "sparse", true);
    count_reverse_automaton_selected_dense_257, count_reverse_automaton_selected_dense_257_competitive => (134; false, 8usize, 257usize, "dense", false);
    count_reverse_automaton_forced_dense_257, count_reverse_automaton_forced_dense_257_competitive => (135; false, 8usize, 257usize, "dense", true);
    count_reverse_automaton_selected_sparse_4096, count_reverse_automaton_selected_sparse_4096_competitive => (136; false, 8usize, 4096usize, "sparse", false);
    count_reverse_automaton_forced_sparse_4096, count_reverse_automaton_forced_sparse_4096_competitive => (137; false, 8usize, 4096usize, "sparse", true);
    count_reverse_automaton_selected_dense_4096, count_reverse_automaton_selected_dense_4096_competitive => (138; false, 8usize, 4096usize, "dense", false);
    count_reverse_automaton_forced_dense_4096, count_reverse_automaton_forced_dense_4096_competitive => (139; false, 8usize, 4096usize, "dense", true);
    count_reverse_automaton_selected_sparse_4097, count_reverse_automaton_selected_sparse_4097_competitive => (140; false, 8usize, 4097usize, "sparse", false);
    count_reverse_automaton_forced_sparse_4097, count_reverse_automaton_forced_sparse_4097_competitive => (141; false, 8usize, 4097usize, "sparse", true);
    count_reverse_automaton_selected_dense_4097, count_reverse_automaton_selected_dense_4097_competitive => (142; false, 8usize, 4097usize, "dense", false);
    count_reverse_automaton_forced_dense_4097, count_reverse_automaton_forced_dense_4097_competitive => (143; false, 8usize, 4097usize, "dense", true);
    count_literal_selected_sparse_256, count_literal_selected_sparse_256_competitive => (144; false, 9usize, 256usize, "sparse", false);
    count_literal_forced_sparse_256, count_literal_forced_sparse_256_competitive => (145; false, 9usize, 256usize, "sparse", true);
    count_literal_selected_dense_256, count_literal_selected_dense_256_competitive => (146; false, 9usize, 256usize, "dense", false);
    count_literal_forced_dense_256, count_literal_forced_dense_256_competitive => (147; false, 9usize, 256usize, "dense", true);
    count_literal_selected_sparse_257, count_literal_selected_sparse_257_competitive => (148; false, 9usize, 257usize, "sparse", false);
    count_literal_forced_sparse_257, count_literal_forced_sparse_257_competitive => (149; false, 9usize, 257usize, "sparse", true);
    count_literal_selected_dense_257, count_literal_selected_dense_257_competitive => (150; false, 9usize, 257usize, "dense", false);
    count_literal_forced_dense_257, count_literal_forced_dense_257_competitive => (151; false, 9usize, 257usize, "dense", true);
    count_literal_selected_sparse_4096, count_literal_selected_sparse_4096_competitive => (152; false, 9usize, 4096usize, "sparse", false);
    count_literal_forced_sparse_4096, count_literal_forced_sparse_4096_competitive => (153; false, 9usize, 4096usize, "sparse", true);
    count_literal_selected_dense_4096, count_literal_selected_dense_4096_competitive => (154; false, 9usize, 4096usize, "dense", false);
    count_literal_forced_dense_4096, count_literal_forced_dense_4096_competitive => (155; false, 9usize, 4096usize, "dense", true);
    count_literal_selected_sparse_4097, count_literal_selected_sparse_4097_competitive => (156; false, 9usize, 4097usize, "sparse", false);
    count_literal_forced_sparse_4097, count_literal_forced_sparse_4097_competitive => (157; false, 9usize, 4097usize, "sparse", true);
    count_literal_selected_dense_4097, count_literal_selected_dense_4097_competitive => (158; false, 9usize, 4097usize, "dense", false);
    count_literal_forced_dense_4097, count_literal_forced_dense_4097_competitive => (159; false, 9usize, 4097usize, "dense", true);
    count_lazy_suffix_span_decline_selected_sparse_256, count_lazy_suffix_span_decline_selected_sparse_256_competitive => (160; false, 10usize, 256usize, "sparse", false);
    count_lazy_suffix_span_decline_forced_sparse_256, count_lazy_suffix_span_decline_forced_sparse_256_competitive => (161; false, 10usize, 256usize, "sparse", true);
    count_lazy_suffix_span_decline_selected_dense_256, count_lazy_suffix_span_decline_selected_dense_256_competitive => (162; false, 10usize, 256usize, "dense", false);
    count_lazy_suffix_span_decline_forced_dense_256, count_lazy_suffix_span_decline_forced_dense_256_competitive => (163; false, 10usize, 256usize, "dense", true);
    count_lazy_suffix_span_decline_selected_sparse_257, count_lazy_suffix_span_decline_selected_sparse_257_competitive => (164; false, 10usize, 257usize, "sparse", false);
    count_lazy_suffix_span_decline_forced_sparse_257, count_lazy_suffix_span_decline_forced_sparse_257_competitive => (165; false, 10usize, 257usize, "sparse", true);
    count_lazy_suffix_span_decline_selected_dense_257, count_lazy_suffix_span_decline_selected_dense_257_competitive => (166; false, 10usize, 257usize, "dense", false);
    count_lazy_suffix_span_decline_forced_dense_257, count_lazy_suffix_span_decline_forced_dense_257_competitive => (167; false, 10usize, 257usize, "dense", true);
    count_lazy_suffix_span_decline_selected_sparse_4096, count_lazy_suffix_span_decline_selected_sparse_4096_competitive => (168; false, 10usize, 4096usize, "sparse", false);
    count_lazy_suffix_span_decline_forced_sparse_4096, count_lazy_suffix_span_decline_forced_sparse_4096_competitive => (169; false, 10usize, 4096usize, "sparse", true);
    count_lazy_suffix_span_decline_selected_dense_4096, count_lazy_suffix_span_decline_selected_dense_4096_competitive => (170; false, 10usize, 4096usize, "dense", false);
    count_lazy_suffix_span_decline_forced_dense_4096, count_lazy_suffix_span_decline_forced_dense_4096_competitive => (171; false, 10usize, 4096usize, "dense", true);
    count_lazy_suffix_span_decline_selected_sparse_4097, count_lazy_suffix_span_decline_selected_sparse_4097_competitive => (172; false, 10usize, 4097usize, "sparse", false);
    count_lazy_suffix_span_decline_forced_sparse_4097, count_lazy_suffix_span_decline_forced_sparse_4097_competitive => (173; false, 10usize, 4097usize, "sparse", true);
    count_lazy_suffix_span_decline_selected_dense_4097, count_lazy_suffix_span_decline_selected_dense_4097_competitive => (174; false, 10usize, 4097usize, "dense", false);
    count_lazy_suffix_span_decline_forced_dense_4097, count_lazy_suffix_span_decline_forced_dense_4097_competitive => (175; false, 10usize, 4097usize, "dense", true);
    count_unicode_word_runs_selected_sparse_256, count_unicode_word_runs_selected_sparse_256_competitive => (176; false, 11usize, 256usize, "sparse", false);
    count_unicode_word_runs_forced_sparse_256, count_unicode_word_runs_forced_sparse_256_competitive => (177; false, 11usize, 256usize, "sparse", true);
    count_unicode_word_runs_selected_dense_256, count_unicode_word_runs_selected_dense_256_competitive => (178; false, 11usize, 256usize, "dense", false);
    count_unicode_word_runs_forced_dense_256, count_unicode_word_runs_forced_dense_256_competitive => (179; false, 11usize, 256usize, "dense", true);
    count_unicode_word_runs_selected_sparse_257, count_unicode_word_runs_selected_sparse_257_competitive => (180; false, 11usize, 257usize, "sparse", false);
    count_unicode_word_runs_forced_sparse_257, count_unicode_word_runs_forced_sparse_257_competitive => (181; false, 11usize, 257usize, "sparse", true);
    count_unicode_word_runs_selected_dense_257, count_unicode_word_runs_selected_dense_257_competitive => (182; false, 11usize, 257usize, "dense", false);
    count_unicode_word_runs_forced_dense_257, count_unicode_word_runs_forced_dense_257_competitive => (183; false, 11usize, 257usize, "dense", true);
    count_unicode_word_runs_selected_sparse_4096, count_unicode_word_runs_selected_sparse_4096_competitive => (184; false, 11usize, 4096usize, "sparse", false);
    count_unicode_word_runs_forced_sparse_4096, count_unicode_word_runs_forced_sparse_4096_competitive => (185; false, 11usize, 4096usize, "sparse", true);
    count_unicode_word_runs_selected_dense_4096, count_unicode_word_runs_selected_dense_4096_competitive => (186; false, 11usize, 4096usize, "dense", false);
    count_unicode_word_runs_forced_dense_4096, count_unicode_word_runs_forced_dense_4096_competitive => (187; false, 11usize, 4096usize, "dense", true);
    count_unicode_word_runs_selected_sparse_4097, count_unicode_word_runs_selected_sparse_4097_competitive => (188; false, 11usize, 4097usize, "sparse", false);
    count_unicode_word_runs_forced_sparse_4097, count_unicode_word_runs_forced_sparse_4097_competitive => (189; false, 11usize, 4097usize, "sparse", true);
    count_unicode_word_runs_selected_dense_4097, count_unicode_word_runs_selected_dense_4097_competitive => (190; false, 11usize, 4097usize, "dense", false);
    count_unicode_word_runs_forced_dense_4097, count_unicode_word_runs_forced_dense_4097_competitive => (191; false, 11usize, 4097usize, "dense", true);
    count_unicode_pair_runs_selected_sparse_256, count_unicode_pair_runs_selected_sparse_256_competitive => (192; false, 12usize, 256usize, "sparse", false);
    count_unicode_pair_runs_forced_sparse_256, count_unicode_pair_runs_forced_sparse_256_competitive => (193; false, 12usize, 256usize, "sparse", true);
    count_unicode_pair_runs_selected_dense_256, count_unicode_pair_runs_selected_dense_256_competitive => (194; false, 12usize, 256usize, "dense", false);
    count_unicode_pair_runs_forced_dense_256, count_unicode_pair_runs_forced_dense_256_competitive => (195; false, 12usize, 256usize, "dense", true);
    count_unicode_pair_runs_selected_sparse_257, count_unicode_pair_runs_selected_sparse_257_competitive => (196; false, 12usize, 257usize, "sparse", false);
    count_unicode_pair_runs_forced_sparse_257, count_unicode_pair_runs_forced_sparse_257_competitive => (197; false, 12usize, 257usize, "sparse", true);
    count_unicode_pair_runs_selected_dense_257, count_unicode_pair_runs_selected_dense_257_competitive => (198; false, 12usize, 257usize, "dense", false);
    count_unicode_pair_runs_forced_dense_257, count_unicode_pair_runs_forced_dense_257_competitive => (199; false, 12usize, 257usize, "dense", true);
    count_unicode_pair_runs_selected_sparse_4096, count_unicode_pair_runs_selected_sparse_4096_competitive => (200; false, 12usize, 4096usize, "sparse", false);
    count_unicode_pair_runs_forced_sparse_4096, count_unicode_pair_runs_forced_sparse_4096_competitive => (201; false, 12usize, 4096usize, "sparse", true);
    count_unicode_pair_runs_selected_dense_4096, count_unicode_pair_runs_selected_dense_4096_competitive => (202; false, 12usize, 4096usize, "dense", false);
    count_unicode_pair_runs_forced_dense_4096, count_unicode_pair_runs_forced_dense_4096_competitive => (203; false, 12usize, 4096usize, "dense", true);
    count_unicode_pair_runs_selected_sparse_4097, count_unicode_pair_runs_selected_sparse_4097_competitive => (204; false, 12usize, 4097usize, "sparse", false);
    count_unicode_pair_runs_forced_sparse_4097, count_unicode_pair_runs_forced_sparse_4097_competitive => (205; false, 12usize, 4097usize, "sparse", true);
    count_unicode_pair_runs_selected_dense_4097, count_unicode_pair_runs_selected_dense_4097_competitive => (206; false, 12usize, 4097usize, "dense", false);
    count_unicode_pair_runs_forced_dense_4097, count_unicode_pair_runs_forced_dense_4097_competitive => (207; false, 12usize, 4097usize, "dense", true);
    count_shift_and_selected_sparse_256, count_shift_and_selected_sparse_256_competitive => (208; false, 13usize, 256usize, "sparse", false);
    count_shift_and_forced_sparse_256, count_shift_and_forced_sparse_256_competitive => (209; false, 13usize, 256usize, "sparse", true);
    count_shift_and_selected_dense_256, count_shift_and_selected_dense_256_competitive => (210; false, 13usize, 256usize, "dense", false);
    count_shift_and_forced_dense_256, count_shift_and_forced_dense_256_competitive => (211; false, 13usize, 256usize, "dense", true);
    count_shift_and_selected_sparse_257, count_shift_and_selected_sparse_257_competitive => (212; false, 13usize, 257usize, "sparse", false);
    count_shift_and_forced_sparse_257, count_shift_and_forced_sparse_257_competitive => (213; false, 13usize, 257usize, "sparse", true);
    count_shift_and_selected_dense_257, count_shift_and_selected_dense_257_competitive => (214; false, 13usize, 257usize, "dense", false);
    count_shift_and_forced_dense_257, count_shift_and_forced_dense_257_competitive => (215; false, 13usize, 257usize, "dense", true);
    count_shift_and_selected_sparse_4096, count_shift_and_selected_sparse_4096_competitive => (216; false, 13usize, 4096usize, "sparse", false);
    count_shift_and_forced_sparse_4096, count_shift_and_forced_sparse_4096_competitive => (217; false, 13usize, 4096usize, "sparse", true);
    count_shift_and_selected_dense_4096, count_shift_and_selected_dense_4096_competitive => (218; false, 13usize, 4096usize, "dense", false);
    count_shift_and_forced_dense_4096, count_shift_and_forced_dense_4096_competitive => (219; false, 13usize, 4096usize, "dense", true);
    count_shift_and_selected_sparse_4097, count_shift_and_selected_sparse_4097_competitive => (220; false, 13usize, 4097usize, "sparse", false);
    count_shift_and_forced_sparse_4097, count_shift_and_forced_sparse_4097_competitive => (221; false, 13usize, 4097usize, "sparse", true);
    count_shift_and_selected_dense_4097, count_shift_and_selected_dense_4097_competitive => (222; false, 13usize, 4097usize, "dense", false);
    count_shift_and_forced_dense_4097, count_shift_and_forced_dense_4097_competitive => (223; false, 13usize, 4097usize, "dense", true);
    count_class_run_selected_sparse_256, count_class_run_selected_sparse_256_competitive => (224; false, 14usize, 256usize, "sparse", false);
    count_class_run_forced_sparse_256, count_class_run_forced_sparse_256_competitive => (225; false, 14usize, 256usize, "sparse", true);
    count_class_run_selected_dense_256, count_class_run_selected_dense_256_competitive => (226; false, 14usize, 256usize, "dense", false);
    count_class_run_forced_dense_256, count_class_run_forced_dense_256_competitive => (227; false, 14usize, 256usize, "dense", true);
    count_class_run_selected_sparse_257, count_class_run_selected_sparse_257_competitive => (228; false, 14usize, 257usize, "sparse", false);
    count_class_run_forced_sparse_257, count_class_run_forced_sparse_257_competitive => (229; false, 14usize, 257usize, "sparse", true);
    count_class_run_selected_dense_257, count_class_run_selected_dense_257_competitive => (230; false, 14usize, 257usize, "dense", false);
    count_class_run_forced_dense_257, count_class_run_forced_dense_257_competitive => (231; false, 14usize, 257usize, "dense", true);
    count_class_run_selected_sparse_4096, count_class_run_selected_sparse_4096_competitive => (232; false, 14usize, 4096usize, "sparse", false);
    count_class_run_forced_sparse_4096, count_class_run_forced_sparse_4096_competitive => (233; false, 14usize, 4096usize, "sparse", true);
    count_class_run_selected_dense_4096, count_class_run_selected_dense_4096_competitive => (234; false, 14usize, 4096usize, "dense", false);
    count_class_run_forced_dense_4096, count_class_run_forced_dense_4096_competitive => (235; false, 14usize, 4096usize, "dense", true);
    count_class_run_selected_sparse_4097, count_class_run_selected_sparse_4097_competitive => (236; false, 14usize, 4097usize, "sparse", false);
    count_class_run_forced_sparse_4097, count_class_run_forced_sparse_4097_competitive => (237; false, 14usize, 4097usize, "sparse", true);
    count_class_run_selected_dense_4097, count_class_run_selected_dense_4097_competitive => (238; false, 14usize, 4097usize, "dense", false);
    count_class_run_forced_dense_4097, count_class_run_forced_dense_4097_competitive => (239; false, 14usize, 4097usize, "dense", true);
    count_record_selected_sparse_256, count_record_selected_sparse_256_competitive => (240; false, 15usize, 256usize, "sparse", false);
    count_record_forced_sparse_256, count_record_forced_sparse_256_competitive => (241; false, 15usize, 256usize, "sparse", true);
    count_record_selected_dense_256, count_record_selected_dense_256_competitive => (242; false, 15usize, 256usize, "dense", false);
    count_record_forced_dense_256, count_record_forced_dense_256_competitive => (243; false, 15usize, 256usize, "dense", true);
    count_record_selected_sparse_257, count_record_selected_sparse_257_competitive => (244; false, 15usize, 257usize, "sparse", false);
    count_record_forced_sparse_257, count_record_forced_sparse_257_competitive => (245; false, 15usize, 257usize, "sparse", true);
    count_record_selected_dense_257, count_record_selected_dense_257_competitive => (246; false, 15usize, 257usize, "dense", false);
    count_record_forced_dense_257, count_record_forced_dense_257_competitive => (247; false, 15usize, 257usize, "dense", true);
    count_record_selected_sparse_4096, count_record_selected_sparse_4096_competitive => (248; false, 15usize, 4096usize, "sparse", false);
    count_record_forced_sparse_4096, count_record_forced_sparse_4096_competitive => (249; false, 15usize, 4096usize, "sparse", true);
    count_record_selected_dense_4096, count_record_selected_dense_4096_competitive => (250; false, 15usize, 4096usize, "dense", false);
    count_record_forced_dense_4096, count_record_forced_dense_4096_competitive => (251; false, 15usize, 4096usize, "dense", true);
    count_record_selected_sparse_4097, count_record_selected_sparse_4097_competitive => (252; false, 15usize, 4097usize, "sparse", false);
    count_record_forced_sparse_4097, count_record_forced_sparse_4097_competitive => (253; false, 15usize, 4097usize, "sparse", true);
    count_record_selected_dense_4097, count_record_selected_dense_4097_competitive => (254; false, 15usize, 4097usize, "dense", false);
    count_record_forced_dense_4097, count_record_forced_dense_4097_competitive => (255; false, 15usize, 4097usize, "dense", true);
    count_deterministic_selected_sparse_256, count_deterministic_selected_sparse_256_competitive => (256; false, 16usize, 256usize, "sparse", false);
    count_deterministic_forced_sparse_256, count_deterministic_forced_sparse_256_competitive => (257; false, 16usize, 256usize, "sparse", true);
    count_deterministic_selected_dense_256, count_deterministic_selected_dense_256_competitive => (258; false, 16usize, 256usize, "dense", false);
    count_deterministic_forced_dense_256, count_deterministic_forced_dense_256_competitive => (259; false, 16usize, 256usize, "dense", true);
    count_deterministic_selected_sparse_257, count_deterministic_selected_sparse_257_competitive => (260; false, 16usize, 257usize, "sparse", false);
    count_deterministic_forced_sparse_257, count_deterministic_forced_sparse_257_competitive => (261; false, 16usize, 257usize, "sparse", true);
    count_deterministic_selected_dense_257, count_deterministic_selected_dense_257_competitive => (262; false, 16usize, 257usize, "dense", false);
    count_deterministic_forced_dense_257, count_deterministic_forced_dense_257_competitive => (263; false, 16usize, 257usize, "dense", true);
    count_deterministic_selected_sparse_4096, count_deterministic_selected_sparse_4096_competitive => (264; false, 16usize, 4096usize, "sparse", false);
    count_deterministic_forced_sparse_4096, count_deterministic_forced_sparse_4096_competitive => (265; false, 16usize, 4096usize, "sparse", true);
    count_deterministic_selected_dense_4096, count_deterministic_selected_dense_4096_competitive => (266; false, 16usize, 4096usize, "dense", false);
    count_deterministic_forced_dense_4096, count_deterministic_forced_dense_4096_competitive => (267; false, 16usize, 4096usize, "dense", true);
    count_deterministic_selected_sparse_4097, count_deterministic_selected_sparse_4097_competitive => (268; false, 16usize, 4097usize, "sparse", false);
    count_deterministic_forced_sparse_4097, count_deterministic_forced_sparse_4097_competitive => (269; false, 16usize, 4097usize, "sparse", true);
    count_deterministic_selected_dense_4097, count_deterministic_selected_dense_4097_competitive => (270; false, 16usize, 4097usize, "dense", false);
    count_deterministic_forced_dense_4097, count_deterministic_forced_dense_4097_competitive => (271; false, 16usize, 4097usize, "dense", true);
    count_span_selected_sparse_256, count_span_selected_sparse_256_competitive => (272; false, 17usize, 256usize, "sparse", false);
    count_span_forced_sparse_256, count_span_forced_sparse_256_competitive => (273; false, 17usize, 256usize, "sparse", true);
    count_span_selected_dense_256, count_span_selected_dense_256_competitive => (274; false, 17usize, 256usize, "dense", false);
    count_span_forced_dense_256, count_span_forced_dense_256_competitive => (275; false, 17usize, 256usize, "dense", true);
    count_span_selected_sparse_257, count_span_selected_sparse_257_competitive => (276; false, 17usize, 257usize, "sparse", false);
    count_span_forced_sparse_257, count_span_forced_sparse_257_competitive => (277; false, 17usize, 257usize, "sparse", true);
    count_span_selected_dense_257, count_span_selected_dense_257_competitive => (278; false, 17usize, 257usize, "dense", false);
    count_span_forced_dense_257, count_span_forced_dense_257_competitive => (279; false, 17usize, 257usize, "dense", true);
    count_span_selected_sparse_4096, count_span_selected_sparse_4096_competitive => (280; false, 17usize, 4096usize, "sparse", false);
    count_span_forced_sparse_4096, count_span_forced_sparse_4096_competitive => (281; false, 17usize, 4096usize, "sparse", true);
    count_span_selected_dense_4096, count_span_selected_dense_4096_competitive => (282; false, 17usize, 4096usize, "dense", false);
    count_span_forced_dense_4096, count_span_forced_dense_4096_competitive => (283; false, 17usize, 4096usize, "dense", true);
    count_span_selected_sparse_4097, count_span_selected_sparse_4097_competitive => (284; false, 17usize, 4097usize, "sparse", false);
    count_span_forced_sparse_4097, count_span_forced_sparse_4097_competitive => (285; false, 17usize, 4097usize, "sparse", true);
    count_span_selected_dense_4097, count_span_selected_dense_4097_competitive => (286; false, 17usize, 4097usize, "dense", false);
    count_span_forced_dense_4097, count_span_forced_dense_4097_competitive => (287; false, 17usize, 4097usize, "dense", true);
    count_dfa_selected_sparse_256, count_dfa_selected_sparse_256_competitive => (288; false, 18usize, 256usize, "sparse", false);
    count_dfa_forced_sparse_256, count_dfa_forced_sparse_256_competitive => (289; false, 18usize, 256usize, "sparse", true);
    count_dfa_selected_dense_256, count_dfa_selected_dense_256_competitive => (290; false, 18usize, 256usize, "dense", false);
    count_dfa_forced_dense_256, count_dfa_forced_dense_256_competitive => (291; false, 18usize, 256usize, "dense", true);
    count_dfa_selected_sparse_257, count_dfa_selected_sparse_257_competitive => (292; false, 18usize, 257usize, "sparse", false);
    count_dfa_forced_sparse_257, count_dfa_forced_sparse_257_competitive => (293; false, 18usize, 257usize, "sparse", true);
    count_dfa_selected_dense_257, count_dfa_selected_dense_257_competitive => (294; false, 18usize, 257usize, "dense", false);
    count_dfa_forced_dense_257, count_dfa_forced_dense_257_competitive => (295; false, 18usize, 257usize, "dense", true);
    count_dfa_selected_sparse_4096, count_dfa_selected_sparse_4096_competitive => (296; false, 18usize, 4096usize, "sparse", false);
    count_dfa_forced_sparse_4096, count_dfa_forced_sparse_4096_competitive => (297; false, 18usize, 4096usize, "sparse", true);
    count_dfa_selected_dense_4096, count_dfa_selected_dense_4096_competitive => (298; false, 18usize, 4096usize, "dense", false);
    count_dfa_forced_dense_4096, count_dfa_forced_dense_4096_competitive => (299; false, 18usize, 4096usize, "dense", true);
    count_dfa_selected_sparse_4097, count_dfa_selected_sparse_4097_competitive => (300; false, 18usize, 4097usize, "sparse", false);
    count_dfa_forced_sparse_4097, count_dfa_forced_sparse_4097_competitive => (301; false, 18usize, 4097usize, "sparse", true);
    count_dfa_selected_dense_4097, count_dfa_selected_dense_4097_competitive => (302; false, 18usize, 4097usize, "dense", false);
    count_dfa_forced_dense_4097, count_dfa_forced_dense_4097_competitive => (303; false, 18usize, 4097usize, "dense", true);
    count_cps_selected_sparse_256 => (304; false, 19usize, 256usize, "sparse", false);
    count_cps_forced_sparse_256 => (305; false, 19usize, 256usize, "sparse", true);
    count_cps_selected_dense_256 => (306; false, 19usize, 256usize, "dense", false);
    count_cps_forced_dense_256 => (307; false, 19usize, 256usize, "dense", true);
    count_cps_selected_sparse_257 => (308; false, 19usize, 257usize, "sparse", false);
    count_cps_forced_sparse_257 => (309; false, 19usize, 257usize, "sparse", true);
    count_cps_selected_dense_257 => (310; false, 19usize, 257usize, "dense", false);
    count_cps_forced_dense_257 => (311; false, 19usize, 257usize, "dense", true);
    count_cps_selected_sparse_4096 => (312; false, 19usize, 4096usize, "sparse", false);
    count_cps_forced_sparse_4096 => (313; false, 19usize, 4096usize, "sparse", true);
    count_cps_selected_dense_4096 => (314; false, 19usize, 4096usize, "dense", false);
    count_cps_forced_dense_4096 => (315; false, 19usize, 4096usize, "dense", true);
    count_cps_selected_sparse_4097 => (316; false, 19usize, 4097usize, "sparse", false);
    count_cps_forced_sparse_4097 => (317; false, 19usize, 4097usize, "sparse", true);
    count_cps_selected_dense_4097 => (318; false, 19usize, 4097usize, "dense", false);
    count_cps_forced_dense_4097 => (319; false, 19usize, 4097usize, "dense", true);
    count_not_generated_selected_sparse_256, count_not_generated_selected_sparse_256_competitive => (320; false, 20usize, 256usize, "sparse", false);
    count_not_generated_forced_sparse_256, count_not_generated_forced_sparse_256_competitive => (321; false, 20usize, 256usize, "sparse", true);
    count_not_generated_selected_dense_256, count_not_generated_selected_dense_256_competitive => (322; false, 20usize, 256usize, "dense", false);
    count_not_generated_forced_dense_256, count_not_generated_forced_dense_256_competitive => (323; false, 20usize, 256usize, "dense", true);
    count_not_generated_selected_sparse_257, count_not_generated_selected_sparse_257_competitive => (324; false, 20usize, 257usize, "sparse", false);
    count_not_generated_forced_sparse_257, count_not_generated_forced_sparse_257_competitive => (325; false, 20usize, 257usize, "sparse", true);
    count_not_generated_selected_dense_257, count_not_generated_selected_dense_257_competitive => (326; false, 20usize, 257usize, "dense", false);
    count_not_generated_forced_dense_257, count_not_generated_forced_dense_257_competitive => (327; false, 20usize, 257usize, "dense", true);
    count_not_generated_selected_sparse_4096, count_not_generated_selected_sparse_4096_competitive => (328; false, 20usize, 4096usize, "sparse", false);
    count_not_generated_forced_sparse_4096, count_not_generated_forced_sparse_4096_competitive => (329; false, 20usize, 4096usize, "sparse", true);
    count_not_generated_selected_dense_4096, count_not_generated_selected_dense_4096_competitive => (330; false, 20usize, 4096usize, "dense", false);
    count_not_generated_forced_dense_4096, count_not_generated_forced_dense_4096_competitive => (331; false, 20usize, 4096usize, "dense", true);
    count_not_generated_selected_sparse_4097, count_not_generated_selected_sparse_4097_competitive => (332; false, 20usize, 4097usize, "sparse", false);
    count_not_generated_forced_sparse_4097, count_not_generated_forced_sparse_4097_competitive => (333; false, 20usize, 4097usize, "sparse", true);
    count_not_generated_selected_dense_4097, count_not_generated_selected_dense_4097_competitive => (334; false, 20usize, 4097usize, "dense", false);
    count_not_generated_forced_dense_4097, count_not_generated_forced_dense_4097_competitive => (335; false, 20usize, 4097usize, "dense", true);
    count_numeric_token_selected_sparse_256, count_numeric_token_selected_sparse_256_competitive => (336; false, 21usize, 256usize, "sparse", false);
    count_numeric_token_forced_sparse_256, count_numeric_token_forced_sparse_256_competitive => (337; false, 21usize, 256usize, "sparse", true);
    count_numeric_token_selected_dense_256, count_numeric_token_selected_dense_256_competitive => (338; false, 21usize, 256usize, "dense", false);
    count_numeric_token_forced_dense_256, count_numeric_token_forced_dense_256_competitive => (339; false, 21usize, 256usize, "dense", true);
    count_numeric_token_selected_sparse_257, count_numeric_token_selected_sparse_257_competitive => (340; false, 21usize, 257usize, "sparse", false);
    count_numeric_token_forced_sparse_257, count_numeric_token_forced_sparse_257_competitive => (341; false, 21usize, 257usize, "sparse", true);
    count_numeric_token_selected_dense_257, count_numeric_token_selected_dense_257_competitive => (342; false, 21usize, 257usize, "dense", false);
    count_numeric_token_forced_dense_257, count_numeric_token_forced_dense_257_competitive => (343; false, 21usize, 257usize, "dense", true);
    count_numeric_token_selected_sparse_4096, count_numeric_token_selected_sparse_4096_competitive => (344; false, 21usize, 4096usize, "sparse", false);
    count_numeric_token_forced_sparse_4096, count_numeric_token_forced_sparse_4096_competitive => (345; false, 21usize, 4096usize, "sparse", true);
    count_numeric_token_selected_dense_4096, count_numeric_token_selected_dense_4096_competitive => (346; false, 21usize, 4096usize, "dense", false);
    count_numeric_token_forced_dense_4096, count_numeric_token_forced_dense_4096_competitive => (347; false, 21usize, 4096usize, "dense", true);
    count_numeric_token_selected_sparse_4097, count_numeric_token_selected_sparse_4097_competitive => (348; false, 21usize, 4097usize, "sparse", false);
    count_numeric_token_forced_sparse_4097, count_numeric_token_forced_sparse_4097_competitive => (349; false, 21usize, 4097usize, "sparse", true);
    count_numeric_token_selected_dense_4097, count_numeric_token_selected_dense_4097_competitive => (350; false, 21usize, 4097usize, "dense", false);
    count_numeric_token_forced_dense_4097, count_numeric_token_forced_dense_4097_competitive => (351; false, 21usize, 4097usize, "dense", true);
    count_captured_literal_set_selected_sparse_256, count_captured_literal_set_selected_sparse_256_competitive => (352; false, 22usize, 256usize, "sparse", false);
    count_captured_literal_set_forced_sparse_256, count_captured_literal_set_forced_sparse_256_competitive => (353; false, 22usize, 256usize, "sparse", true);
    count_captured_literal_set_selected_dense_256, count_captured_literal_set_selected_dense_256_competitive => (354; false, 22usize, 256usize, "dense", false);
    count_captured_literal_set_forced_dense_256, count_captured_literal_set_forced_dense_256_competitive => (355; false, 22usize, 256usize, "dense", true);
    count_captured_literal_set_selected_sparse_257, count_captured_literal_set_selected_sparse_257_competitive => (356; false, 22usize, 257usize, "sparse", false);
    count_captured_literal_set_forced_sparse_257, count_captured_literal_set_forced_sparse_257_competitive => (357; false, 22usize, 257usize, "sparse", true);
    count_captured_literal_set_selected_dense_257, count_captured_literal_set_selected_dense_257_competitive => (358; false, 22usize, 257usize, "dense", false);
    count_captured_literal_set_forced_dense_257, count_captured_literal_set_forced_dense_257_competitive => (359; false, 22usize, 257usize, "dense", true);
    count_captured_literal_set_selected_sparse_4096, count_captured_literal_set_selected_sparse_4096_competitive => (360; false, 22usize, 4096usize, "sparse", false);
    count_captured_literal_set_forced_sparse_4096, count_captured_literal_set_forced_sparse_4096_competitive => (361; false, 22usize, 4096usize, "sparse", true);
    count_captured_literal_set_selected_dense_4096, count_captured_literal_set_selected_dense_4096_competitive => (362; false, 22usize, 4096usize, "dense", false);
    count_captured_literal_set_forced_dense_4096, count_captured_literal_set_forced_dense_4096_competitive => (363; false, 22usize, 4096usize, "dense", true);
    count_captured_literal_set_selected_sparse_4097, count_captured_literal_set_selected_sparse_4097_competitive => (364; false, 22usize, 4097usize, "sparse", false);
    count_captured_literal_set_forced_sparse_4097, count_captured_literal_set_forced_sparse_4097_competitive => (365; false, 22usize, 4097usize, "sparse", true);
    count_captured_literal_set_selected_dense_4097, count_captured_literal_set_selected_dense_4097_competitive => (366; false, 22usize, 4097usize, "dense", false);
    count_captured_literal_set_forced_dense_4097, count_captured_literal_set_forced_dense_4097_competitive => (367; false, 22usize, 4097usize, "dense", true);
    primary_bounded_class_selected_sparse_256, primary_bounded_class_selected_sparse_256_competitive => (368; false, 23usize, 256usize, "sparse", false);
    primary_bounded_class_forced_sparse_256, primary_bounded_class_forced_sparse_256_competitive => (369; false, 23usize, 256usize, "sparse", true);
    primary_bounded_class_selected_dense_256, primary_bounded_class_selected_dense_256_competitive => (370; false, 23usize, 256usize, "dense", false);
    primary_bounded_class_forced_dense_256, primary_bounded_class_forced_dense_256_competitive => (371; false, 23usize, 256usize, "dense", true);
    primary_bounded_class_selected_sparse_257, primary_bounded_class_selected_sparse_257_competitive => (372; false, 23usize, 257usize, "sparse", false);
    primary_bounded_class_forced_sparse_257, primary_bounded_class_forced_sparse_257_competitive => (373; false, 23usize, 257usize, "sparse", true);
    primary_bounded_class_selected_dense_257, primary_bounded_class_selected_dense_257_competitive => (374; false, 23usize, 257usize, "dense", false);
    primary_bounded_class_forced_dense_257, primary_bounded_class_forced_dense_257_competitive => (375; false, 23usize, 257usize, "dense", true);
    primary_bounded_class_selected_sparse_4096, primary_bounded_class_selected_sparse_4096_competitive => (376; false, 23usize, 4096usize, "sparse", false);
    primary_bounded_class_forced_sparse_4096, primary_bounded_class_forced_sparse_4096_competitive => (377; false, 23usize, 4096usize, "sparse", true);
    primary_bounded_class_selected_dense_4096, primary_bounded_class_selected_dense_4096_competitive => (378; false, 23usize, 4096usize, "dense", false);
    primary_bounded_class_forced_dense_4096, primary_bounded_class_forced_dense_4096_competitive => (379; false, 23usize, 4096usize, "dense", true);
    primary_bounded_class_selected_sparse_4097, primary_bounded_class_selected_sparse_4097_competitive => (380; false, 23usize, 4097usize, "sparse", false);
    primary_bounded_class_forced_sparse_4097, primary_bounded_class_forced_sparse_4097_competitive => (381; false, 23usize, 4097usize, "sparse", true);
    primary_bounded_class_selected_dense_4097, primary_bounded_class_selected_dense_4097_competitive => (382; false, 23usize, 4097usize, "dense", false);
    primary_bounded_class_forced_dense_4097, primary_bounded_class_forced_dense_4097_competitive => (383; false, 23usize, 4097usize, "dense", true);
    primary_numeric_token_selected_sparse_256, primary_numeric_token_selected_sparse_256_competitive => (384; false, 24usize, 256usize, "sparse", false);
    primary_numeric_token_forced_sparse_256, primary_numeric_token_forced_sparse_256_competitive => (385; false, 24usize, 256usize, "sparse", true);
    primary_numeric_token_selected_dense_256, primary_numeric_token_selected_dense_256_competitive => (386; false, 24usize, 256usize, "dense", false);
    primary_numeric_token_forced_dense_256, primary_numeric_token_forced_dense_256_competitive => (387; false, 24usize, 256usize, "dense", true);
    primary_numeric_token_selected_sparse_257, primary_numeric_token_selected_sparse_257_competitive => (388; false, 24usize, 257usize, "sparse", false);
    primary_numeric_token_forced_sparse_257, primary_numeric_token_forced_sparse_257_competitive => (389; false, 24usize, 257usize, "sparse", true);
    primary_numeric_token_selected_dense_257, primary_numeric_token_selected_dense_257_competitive => (390; false, 24usize, 257usize, "dense", false);
    primary_numeric_token_forced_dense_257, primary_numeric_token_forced_dense_257_competitive => (391; false, 24usize, 257usize, "dense", true);
    primary_numeric_token_selected_sparse_4096, primary_numeric_token_selected_sparse_4096_competitive => (392; false, 24usize, 4096usize, "sparse", false);
    primary_numeric_token_forced_sparse_4096, primary_numeric_token_forced_sparse_4096_competitive => (393; false, 24usize, 4096usize, "sparse", true);
    primary_numeric_token_selected_dense_4096, primary_numeric_token_selected_dense_4096_competitive => (394; false, 24usize, 4096usize, "dense", false);
    primary_numeric_token_forced_dense_4096, primary_numeric_token_forced_dense_4096_competitive => (395; false, 24usize, 4096usize, "dense", true);
    primary_numeric_token_selected_sparse_4097, primary_numeric_token_selected_sparse_4097_competitive => (396; false, 24usize, 4097usize, "sparse", false);
    primary_numeric_token_forced_sparse_4097, primary_numeric_token_forced_sparse_4097_competitive => (397; false, 24usize, 4097usize, "sparse", true);
    primary_numeric_token_selected_dense_4097, primary_numeric_token_selected_dense_4097_competitive => (398; false, 24usize, 4097usize, "dense", false);
    primary_numeric_token_forced_dense_4097, primary_numeric_token_forced_dense_4097_competitive => (399; false, 24usize, 4097usize, "dense", true);
    primary_captured_literal_set_selected_sparse_256, primary_captured_literal_set_selected_sparse_256_competitive => (400; false, 25usize, 256usize, "sparse", false);
    primary_captured_literal_set_forced_sparse_256, primary_captured_literal_set_forced_sparse_256_competitive => (401; false, 25usize, 256usize, "sparse", true);
    primary_captured_literal_set_selected_dense_256, primary_captured_literal_set_selected_dense_256_competitive => (402; false, 25usize, 256usize, "dense", false);
    primary_captured_literal_set_forced_dense_256, primary_captured_literal_set_forced_dense_256_competitive => (403; false, 25usize, 256usize, "dense", true);
    primary_captured_literal_set_selected_sparse_257, primary_captured_literal_set_selected_sparse_257_competitive => (404; false, 25usize, 257usize, "sparse", false);
    primary_captured_literal_set_forced_sparse_257, primary_captured_literal_set_forced_sparse_257_competitive => (405; false, 25usize, 257usize, "sparse", true);
    primary_captured_literal_set_selected_dense_257, primary_captured_literal_set_selected_dense_257_competitive => (406; false, 25usize, 257usize, "dense", false);
    primary_captured_literal_set_forced_dense_257, primary_captured_literal_set_forced_dense_257_competitive => (407; false, 25usize, 257usize, "dense", true);
    primary_captured_literal_set_selected_sparse_4096, primary_captured_literal_set_selected_sparse_4096_competitive => (408; false, 25usize, 4096usize, "sparse", false);
    primary_captured_literal_set_forced_sparse_4096, primary_captured_literal_set_forced_sparse_4096_competitive => (409; false, 25usize, 4096usize, "sparse", true);
    primary_captured_literal_set_selected_dense_4096, primary_captured_literal_set_selected_dense_4096_competitive => (410; false, 25usize, 4096usize, "dense", false);
    primary_captured_literal_set_forced_dense_4096, primary_captured_literal_set_forced_dense_4096_competitive => (411; false, 25usize, 4096usize, "dense", true);
    primary_captured_literal_set_selected_sparse_4097, primary_captured_literal_set_selected_sparse_4097_competitive => (412; false, 25usize, 4097usize, "sparse", false);
    primary_captured_literal_set_forced_sparse_4097, primary_captured_literal_set_forced_sparse_4097_competitive => (413; false, 25usize, 4097usize, "sparse", true);
    primary_captured_literal_set_selected_dense_4097, primary_captured_literal_set_selected_dense_4097_competitive => (414; false, 25usize, 4097usize, "dense", false);
    primary_captured_literal_set_forced_dense_4097, primary_captured_literal_set_forced_dense_4097_competitive => (415; false, 25usize, 4097usize, "dense", true);
    primary_lazy_suffix_selected_sparse_256, primary_lazy_suffix_selected_sparse_256_competitive => (416; false, 26usize, 256usize, "sparse", false);
    primary_lazy_suffix_forced_sparse_256, primary_lazy_suffix_forced_sparse_256_competitive => (417; false, 26usize, 256usize, "sparse", true);
    primary_lazy_suffix_selected_dense_256, primary_lazy_suffix_selected_dense_256_competitive => (418; false, 26usize, 256usize, "dense", false);
    primary_lazy_suffix_forced_dense_256, primary_lazy_suffix_forced_dense_256_competitive => (419; false, 26usize, 256usize, "dense", true);
    primary_lazy_suffix_selected_sparse_257, primary_lazy_suffix_selected_sparse_257_competitive => (420; false, 26usize, 257usize, "sparse", false);
    primary_lazy_suffix_forced_sparse_257, primary_lazy_suffix_forced_sparse_257_competitive => (421; false, 26usize, 257usize, "sparse", true);
    primary_lazy_suffix_selected_dense_257, primary_lazy_suffix_selected_dense_257_competitive => (422; false, 26usize, 257usize, "dense", false);
    primary_lazy_suffix_forced_dense_257, primary_lazy_suffix_forced_dense_257_competitive => (423; false, 26usize, 257usize, "dense", true);
    primary_lazy_suffix_selected_sparse_4096, primary_lazy_suffix_selected_sparse_4096_competitive => (424; false, 26usize, 4096usize, "sparse", false);
    primary_lazy_suffix_forced_sparse_4096, primary_lazy_suffix_forced_sparse_4096_competitive => (425; false, 26usize, 4096usize, "sparse", true);
    primary_lazy_suffix_selected_dense_4096, primary_lazy_suffix_selected_dense_4096_competitive => (426; false, 26usize, 4096usize, "dense", false);
    primary_lazy_suffix_forced_dense_4096, primary_lazy_suffix_forced_dense_4096_competitive => (427; false, 26usize, 4096usize, "dense", true);
    primary_lazy_suffix_selected_sparse_4097, primary_lazy_suffix_selected_sparse_4097_competitive => (428; false, 26usize, 4097usize, "sparse", false);
    primary_lazy_suffix_forced_sparse_4097, primary_lazy_suffix_forced_sparse_4097_competitive => (429; false, 26usize, 4097usize, "sparse", true);
    primary_lazy_suffix_selected_dense_4097, primary_lazy_suffix_selected_dense_4097_competitive => (430; false, 26usize, 4097usize, "dense", false);
    primary_lazy_suffix_forced_dense_4097, primary_lazy_suffix_forced_dense_4097_competitive => (431; false, 26usize, 4097usize, "dense", true);
    primary_unicode_word_runs_selected_sparse_256, primary_unicode_word_runs_selected_sparse_256_competitive => (432; false, 27usize, 256usize, "sparse", false);
    primary_unicode_word_runs_forced_sparse_256, primary_unicode_word_runs_forced_sparse_256_competitive => (433; false, 27usize, 256usize, "sparse", true);
    primary_unicode_word_runs_selected_dense_256, primary_unicode_word_runs_selected_dense_256_competitive => (434; false, 27usize, 256usize, "dense", false);
    primary_unicode_word_runs_forced_dense_256, primary_unicode_word_runs_forced_dense_256_competitive => (435; false, 27usize, 256usize, "dense", true);
    primary_unicode_word_runs_selected_sparse_257, primary_unicode_word_runs_selected_sparse_257_competitive => (436; false, 27usize, 257usize, "sparse", false);
    primary_unicode_word_runs_forced_sparse_257, primary_unicode_word_runs_forced_sparse_257_competitive => (437; false, 27usize, 257usize, "sparse", true);
    primary_unicode_word_runs_selected_dense_257, primary_unicode_word_runs_selected_dense_257_competitive => (438; false, 27usize, 257usize, "dense", false);
    primary_unicode_word_runs_forced_dense_257, primary_unicode_word_runs_forced_dense_257_competitive => (439; false, 27usize, 257usize, "dense", true);
    primary_unicode_word_runs_selected_sparse_4096, primary_unicode_word_runs_selected_sparse_4096_competitive => (440; false, 27usize, 4096usize, "sparse", false);
    primary_unicode_word_runs_forced_sparse_4096, primary_unicode_word_runs_forced_sparse_4096_competitive => (441; false, 27usize, 4096usize, "sparse", true);
    primary_unicode_word_runs_selected_dense_4096, primary_unicode_word_runs_selected_dense_4096_competitive => (442; false, 27usize, 4096usize, "dense", false);
    primary_unicode_word_runs_forced_dense_4096, primary_unicode_word_runs_forced_dense_4096_competitive => (443; false, 27usize, 4096usize, "dense", true);
    primary_unicode_word_runs_selected_sparse_4097, primary_unicode_word_runs_selected_sparse_4097_competitive => (444; false, 27usize, 4097usize, "sparse", false);
    primary_unicode_word_runs_forced_sparse_4097, primary_unicode_word_runs_forced_sparse_4097_competitive => (445; false, 27usize, 4097usize, "sparse", true);
    primary_unicode_word_runs_selected_dense_4097, primary_unicode_word_runs_selected_dense_4097_competitive => (446; false, 27usize, 4097usize, "dense", false);
    primary_unicode_word_runs_forced_dense_4097, primary_unicode_word_runs_forced_dense_4097_competitive => (447; false, 27usize, 4097usize, "dense", true);
    primary_unicode_pair_runs_selected_sparse_256, primary_unicode_pair_runs_selected_sparse_256_competitive => (448; false, 28usize, 256usize, "sparse", false);
    primary_unicode_pair_runs_forced_sparse_256, primary_unicode_pair_runs_forced_sparse_256_competitive => (449; false, 28usize, 256usize, "sparse", true);
    primary_unicode_pair_runs_selected_dense_256, primary_unicode_pair_runs_selected_dense_256_competitive => (450; false, 28usize, 256usize, "dense", false);
    primary_unicode_pair_runs_forced_dense_256, primary_unicode_pair_runs_forced_dense_256_competitive => (451; false, 28usize, 256usize, "dense", true);
    primary_unicode_pair_runs_selected_sparse_257, primary_unicode_pair_runs_selected_sparse_257_competitive => (452; false, 28usize, 257usize, "sparse", false);
    primary_unicode_pair_runs_forced_sparse_257, primary_unicode_pair_runs_forced_sparse_257_competitive => (453; false, 28usize, 257usize, "sparse", true);
    primary_unicode_pair_runs_selected_dense_257, primary_unicode_pair_runs_selected_dense_257_competitive => (454; false, 28usize, 257usize, "dense", false);
    primary_unicode_pair_runs_forced_dense_257, primary_unicode_pair_runs_forced_dense_257_competitive => (455; false, 28usize, 257usize, "dense", true);
    primary_unicode_pair_runs_selected_sparse_4096, primary_unicode_pair_runs_selected_sparse_4096_competitive => (456; false, 28usize, 4096usize, "sparse", false);
    primary_unicode_pair_runs_forced_sparse_4096, primary_unicode_pair_runs_forced_sparse_4096_competitive => (457; false, 28usize, 4096usize, "sparse", true);
    primary_unicode_pair_runs_selected_dense_4096, primary_unicode_pair_runs_selected_dense_4096_competitive => (458; false, 28usize, 4096usize, "dense", false);
    primary_unicode_pair_runs_forced_dense_4096, primary_unicode_pair_runs_forced_dense_4096_competitive => (459; false, 28usize, 4096usize, "dense", true);
    primary_unicode_pair_runs_selected_sparse_4097, primary_unicode_pair_runs_selected_sparse_4097_competitive => (460; false, 28usize, 4097usize, "sparse", false);
    primary_unicode_pair_runs_forced_sparse_4097, primary_unicode_pair_runs_forced_sparse_4097_competitive => (461; false, 28usize, 4097usize, "sparse", true);
    primary_unicode_pair_runs_selected_dense_4097, primary_unicode_pair_runs_selected_dense_4097_competitive => (462; false, 28usize, 4097usize, "dense", false);
    primary_unicode_pair_runs_forced_dense_4097, primary_unicode_pair_runs_forced_dense_4097_competitive => (463; false, 28usize, 4097usize, "dense", true);
    primary_exact_literal_selected_sparse_256, primary_exact_literal_selected_sparse_256_competitive => (464; false, 29usize, 256usize, "sparse", false);
    primary_exact_literal_forced_sparse_256, primary_exact_literal_forced_sparse_256_competitive => (465; false, 29usize, 256usize, "sparse", true);
    primary_exact_literal_selected_dense_256, primary_exact_literal_selected_dense_256_competitive => (466; false, 29usize, 256usize, "dense", false);
    primary_exact_literal_forced_dense_256, primary_exact_literal_forced_dense_256_competitive => (467; false, 29usize, 256usize, "dense", true);
    primary_exact_literal_selected_sparse_257, primary_exact_literal_selected_sparse_257_competitive => (468; false, 29usize, 257usize, "sparse", false);
    primary_exact_literal_forced_sparse_257, primary_exact_literal_forced_sparse_257_competitive => (469; false, 29usize, 257usize, "sparse", true);
    primary_exact_literal_selected_dense_257, primary_exact_literal_selected_dense_257_competitive => (470; false, 29usize, 257usize, "dense", false);
    primary_exact_literal_forced_dense_257, primary_exact_literal_forced_dense_257_competitive => (471; false, 29usize, 257usize, "dense", true);
    primary_exact_literal_selected_sparse_4096, primary_exact_literal_selected_sparse_4096_competitive => (472; false, 29usize, 4096usize, "sparse", false);
    primary_exact_literal_forced_sparse_4096, primary_exact_literal_forced_sparse_4096_competitive => (473; false, 29usize, 4096usize, "sparse", true);
    primary_exact_literal_selected_dense_4096, primary_exact_literal_selected_dense_4096_competitive => (474; false, 29usize, 4096usize, "dense", false);
    primary_exact_literal_forced_dense_4096, primary_exact_literal_forced_dense_4096_competitive => (475; false, 29usize, 4096usize, "dense", true);
    primary_exact_literal_selected_sparse_4097, primary_exact_literal_selected_sparse_4097_competitive => (476; false, 29usize, 4097usize, "sparse", false);
    primary_exact_literal_forced_sparse_4097, primary_exact_literal_forced_sparse_4097_competitive => (477; false, 29usize, 4097usize, "sparse", true);
    primary_exact_literal_selected_dense_4097, primary_exact_literal_selected_dense_4097_competitive => (478; false, 29usize, 4097usize, "dense", false);
    primary_exact_literal_forced_dense_4097, primary_exact_literal_forced_dense_4097_competitive => (479; false, 29usize, 4097usize, "dense", true);
    primary_literal_set_selected_sparse_256, primary_literal_set_selected_sparse_256_competitive => (480; false, 30usize, 256usize, "sparse", false);
    primary_literal_set_forced_sparse_256, primary_literal_set_forced_sparse_256_competitive => (481; false, 30usize, 256usize, "sparse", true);
    primary_literal_set_selected_dense_256, primary_literal_set_selected_dense_256_competitive => (482; false, 30usize, 256usize, "dense", false);
    primary_literal_set_forced_dense_256, primary_literal_set_forced_dense_256_competitive => (483; false, 30usize, 256usize, "dense", true);
    primary_literal_set_selected_sparse_257, primary_literal_set_selected_sparse_257_competitive => (484; false, 30usize, 257usize, "sparse", false);
    primary_literal_set_forced_sparse_257, primary_literal_set_forced_sparse_257_competitive => (485; false, 30usize, 257usize, "sparse", true);
    primary_literal_set_selected_dense_257, primary_literal_set_selected_dense_257_competitive => (486; false, 30usize, 257usize, "dense", false);
    primary_literal_set_forced_dense_257, primary_literal_set_forced_dense_257_competitive => (487; false, 30usize, 257usize, "dense", true);
    primary_literal_set_selected_sparse_4096, primary_literal_set_selected_sparse_4096_competitive => (488; false, 30usize, 4096usize, "sparse", false);
    primary_literal_set_forced_sparse_4096, primary_literal_set_forced_sparse_4096_competitive => (489; false, 30usize, 4096usize, "sparse", true);
    primary_literal_set_selected_dense_4096, primary_literal_set_selected_dense_4096_competitive => (490; false, 30usize, 4096usize, "dense", false);
    primary_literal_set_forced_dense_4096, primary_literal_set_forced_dense_4096_competitive => (491; false, 30usize, 4096usize, "dense", true);
    primary_literal_set_selected_sparse_4097, primary_literal_set_selected_sparse_4097_competitive => (492; false, 30usize, 4097usize, "sparse", false);
    primary_literal_set_forced_sparse_4097, primary_literal_set_forced_sparse_4097_competitive => (493; false, 30usize, 4097usize, "sparse", true);
    primary_literal_set_selected_dense_4097, primary_literal_set_selected_dense_4097_competitive => (494; false, 30usize, 4097usize, "dense", false);
    primary_literal_set_forced_dense_4097, primary_literal_set_forced_dense_4097_competitive => (495; false, 30usize, 4097usize, "dense", true);
    primary_literal_set_ci_selected_sparse_256, primary_literal_set_ci_selected_sparse_256_competitive => (496; false, 31usize, 256usize, "sparse", false);
    primary_literal_set_ci_forced_sparse_256, primary_literal_set_ci_forced_sparse_256_competitive => (497; false, 31usize, 256usize, "sparse", true);
    primary_literal_set_ci_selected_dense_256, primary_literal_set_ci_selected_dense_256_competitive => (498; false, 31usize, 256usize, "dense", false);
    primary_literal_set_ci_forced_dense_256, primary_literal_set_ci_forced_dense_256_competitive => (499; false, 31usize, 256usize, "dense", true);
    primary_literal_set_ci_selected_sparse_257, primary_literal_set_ci_selected_sparse_257_competitive => (500; false, 31usize, 257usize, "sparse", false);
    primary_literal_set_ci_forced_sparse_257, primary_literal_set_ci_forced_sparse_257_competitive => (501; false, 31usize, 257usize, "sparse", true);
    primary_literal_set_ci_selected_dense_257, primary_literal_set_ci_selected_dense_257_competitive => (502; false, 31usize, 257usize, "dense", false);
    primary_literal_set_ci_forced_dense_257, primary_literal_set_ci_forced_dense_257_competitive => (503; false, 31usize, 257usize, "dense", true);
    primary_literal_set_ci_selected_sparse_4096, primary_literal_set_ci_selected_sparse_4096_competitive => (504; false, 31usize, 4096usize, "sparse", false);
    primary_literal_set_ci_forced_sparse_4096, primary_literal_set_ci_forced_sparse_4096_competitive => (505; false, 31usize, 4096usize, "sparse", true);
    primary_literal_set_ci_selected_dense_4096, primary_literal_set_ci_selected_dense_4096_competitive => (506; false, 31usize, 4096usize, "dense", false);
    primary_literal_set_ci_forced_dense_4096, primary_literal_set_ci_forced_dense_4096_competitive => (507; false, 31usize, 4096usize, "dense", true);
    primary_literal_set_ci_selected_sparse_4097, primary_literal_set_ci_selected_sparse_4097_competitive => (508; false, 31usize, 4097usize, "sparse", false);
    primary_literal_set_ci_forced_sparse_4097, primary_literal_set_ci_forced_sparse_4097_competitive => (509; false, 31usize, 4097usize, "sparse", true);
    primary_literal_set_ci_selected_dense_4097, primary_literal_set_ci_selected_dense_4097_competitive => (510; false, 31usize, 4097usize, "dense", false);
    primary_literal_set_ci_forced_dense_4097, primary_literal_set_ci_forced_dense_4097_competitive => (511; false, 31usize, 4097usize, "dense", true);
    primary_literal_set_cs4_selected_sparse_256, primary_literal_set_cs4_selected_sparse_256_competitive => (512; false, 32usize, 256usize, "sparse", false);
    primary_literal_set_cs4_forced_sparse_256, primary_literal_set_cs4_forced_sparse_256_competitive => (513; false, 32usize, 256usize, "sparse", true);
    primary_literal_set_cs4_selected_dense_256, primary_literal_set_cs4_selected_dense_256_competitive => (514; false, 32usize, 256usize, "dense", false);
    primary_literal_set_cs4_forced_dense_256, primary_literal_set_cs4_forced_dense_256_competitive => (515; false, 32usize, 256usize, "dense", true);
    primary_literal_set_cs4_selected_sparse_257, primary_literal_set_cs4_selected_sparse_257_competitive => (516; false, 32usize, 257usize, "sparse", false);
    primary_literal_set_cs4_forced_sparse_257, primary_literal_set_cs4_forced_sparse_257_competitive => (517; false, 32usize, 257usize, "sparse", true);
    primary_literal_set_cs4_selected_dense_257, primary_literal_set_cs4_selected_dense_257_competitive => (518; false, 32usize, 257usize, "dense", false);
    primary_literal_set_cs4_forced_dense_257, primary_literal_set_cs4_forced_dense_257_competitive => (519; false, 32usize, 257usize, "dense", true);
    primary_literal_set_cs4_selected_sparse_4096, primary_literal_set_cs4_selected_sparse_4096_competitive => (520; false, 32usize, 4096usize, "sparse", false);
    primary_literal_set_cs4_forced_sparse_4096, primary_literal_set_cs4_forced_sparse_4096_competitive => (521; false, 32usize, 4096usize, "sparse", true);
    primary_literal_set_cs4_selected_dense_4096, primary_literal_set_cs4_selected_dense_4096_competitive => (522; false, 32usize, 4096usize, "dense", false);
    primary_literal_set_cs4_forced_dense_4096, primary_literal_set_cs4_forced_dense_4096_competitive => (523; false, 32usize, 4096usize, "dense", true);
    primary_literal_set_cs4_selected_sparse_4097, primary_literal_set_cs4_selected_sparse_4097_competitive => (524; false, 32usize, 4097usize, "sparse", false);
    primary_literal_set_cs4_forced_sparse_4097, primary_literal_set_cs4_forced_sparse_4097_competitive => (525; false, 32usize, 4097usize, "sparse", true);
    primary_literal_set_cs4_selected_dense_4097, primary_literal_set_cs4_selected_dense_4097_competitive => (526; false, 32usize, 4097usize, "dense", false);
    primary_literal_set_cs4_forced_dense_4097, primary_literal_set_cs4_forced_dense_4097_competitive => (527; false, 32usize, 4097usize, "dense", true);
    primary_folded_prefix_selected_sparse_256, primary_folded_prefix_selected_sparse_256_competitive => (528; false, 33usize, 256usize, "sparse", false);
    primary_folded_prefix_forced_sparse_256, primary_folded_prefix_forced_sparse_256_competitive => (529; false, 33usize, 256usize, "sparse", true);
    primary_folded_prefix_selected_dense_256, primary_folded_prefix_selected_dense_256_competitive => (530; false, 33usize, 256usize, "dense", false);
    primary_folded_prefix_forced_dense_256, primary_folded_prefix_forced_dense_256_competitive => (531; false, 33usize, 256usize, "dense", true);
    primary_folded_prefix_selected_sparse_257, primary_folded_prefix_selected_sparse_257_competitive => (532; false, 33usize, 257usize, "sparse", false);
    primary_folded_prefix_forced_sparse_257, primary_folded_prefix_forced_sparse_257_competitive => (533; false, 33usize, 257usize, "sparse", true);
    primary_folded_prefix_selected_dense_257, primary_folded_prefix_selected_dense_257_competitive => (534; false, 33usize, 257usize, "dense", false);
    primary_folded_prefix_forced_dense_257, primary_folded_prefix_forced_dense_257_competitive => (535; false, 33usize, 257usize, "dense", true);
    primary_folded_prefix_selected_sparse_4096, primary_folded_prefix_selected_sparse_4096_competitive => (536; false, 33usize, 4096usize, "sparse", false);
    primary_folded_prefix_forced_sparse_4096, primary_folded_prefix_forced_sparse_4096_competitive => (537; false, 33usize, 4096usize, "sparse", true);
    primary_folded_prefix_selected_dense_4096, primary_folded_prefix_selected_dense_4096_competitive => (538; false, 33usize, 4096usize, "dense", false);
    primary_folded_prefix_forced_dense_4096, primary_folded_prefix_forced_dense_4096_competitive => (539; false, 33usize, 4096usize, "dense", true);
    primary_folded_prefix_selected_sparse_4097, primary_folded_prefix_selected_sparse_4097_competitive => (540; false, 33usize, 4097usize, "sparse", false);
    primary_folded_prefix_forced_sparse_4097, primary_folded_prefix_forced_sparse_4097_competitive => (541; false, 33usize, 4097usize, "sparse", true);
    primary_folded_prefix_selected_dense_4097, primary_folded_prefix_selected_dense_4097_competitive => (542; false, 33usize, 4097usize, "dense", false);
    primary_folded_prefix_forced_dense_4097, primary_folded_prefix_forced_dense_4097_competitive => (543; false, 33usize, 4097usize, "dense", true);
    primary_greedy_any_selected_sparse_256, primary_greedy_any_selected_sparse_256_competitive => (544; false, 34usize, 256usize, "sparse", false);
    primary_greedy_any_forced_sparse_256, primary_greedy_any_forced_sparse_256_competitive => (545; false, 34usize, 256usize, "sparse", true);
    primary_greedy_any_selected_dense_256, primary_greedy_any_selected_dense_256_competitive => (546; false, 34usize, 256usize, "dense", false);
    primary_greedy_any_forced_dense_256, primary_greedy_any_forced_dense_256_competitive => (547; false, 34usize, 256usize, "dense", true);
    primary_greedy_any_selected_sparse_257, primary_greedy_any_selected_sparse_257_competitive => (548; false, 34usize, 257usize, "sparse", false);
    primary_greedy_any_forced_sparse_257, primary_greedy_any_forced_sparse_257_competitive => (549; false, 34usize, 257usize, "sparse", true);
    primary_greedy_any_selected_dense_257, primary_greedy_any_selected_dense_257_competitive => (550; false, 34usize, 257usize, "dense", false);
    primary_greedy_any_forced_dense_257, primary_greedy_any_forced_dense_257_competitive => (551; false, 34usize, 257usize, "dense", true);
    primary_greedy_any_selected_sparse_4096, primary_greedy_any_selected_sparse_4096_competitive => (552; false, 34usize, 4096usize, "sparse", false);
    primary_greedy_any_forced_sparse_4096, primary_greedy_any_forced_sparse_4096_competitive => (553; false, 34usize, 4096usize, "sparse", true);
    primary_greedy_any_selected_dense_4096, primary_greedy_any_selected_dense_4096_competitive => (554; false, 34usize, 4096usize, "dense", false);
    primary_greedy_any_forced_dense_4096, primary_greedy_any_forced_dense_4096_competitive => (555; false, 34usize, 4096usize, "dense", true);
    primary_greedy_any_selected_sparse_4097, primary_greedy_any_selected_sparse_4097_competitive => (556; false, 34usize, 4097usize, "sparse", false);
    primary_greedy_any_forced_sparse_4097, primary_greedy_any_forced_sparse_4097_competitive => (557; false, 34usize, 4097usize, "sparse", true);
    primary_greedy_any_selected_dense_4097, primary_greedy_any_selected_dense_4097_competitive => (558; false, 34usize, 4097usize, "dense", false);
    primary_greedy_any_forced_dense_4097, primary_greedy_any_forced_dense_4097_competitive => (559; false, 34usize, 4097usize, "dense", true);
    primary_email_validator_selected_sparse_256, primary_email_validator_selected_sparse_256_competitive => (560; false, 35usize, 256usize, "sparse", false);
    primary_email_validator_forced_sparse_256, primary_email_validator_forced_sparse_256_competitive => (561; false, 35usize, 256usize, "sparse", true);
    primary_email_validator_selected_dense_256, primary_email_validator_selected_dense_256_competitive => (562; false, 35usize, 256usize, "dense", false);
    primary_email_validator_forced_dense_256, primary_email_validator_forced_dense_256_competitive => (563; false, 35usize, 256usize, "dense", true);
    primary_email_validator_selected_sparse_257, primary_email_validator_selected_sparse_257_competitive => (564; false, 35usize, 257usize, "sparse", false);
    primary_email_validator_forced_sparse_257, primary_email_validator_forced_sparse_257_competitive => (565; false, 35usize, 257usize, "sparse", true);
    primary_email_validator_selected_dense_257, primary_email_validator_selected_dense_257_competitive => (566; false, 35usize, 257usize, "dense", false);
    primary_email_validator_forced_dense_257, primary_email_validator_forced_dense_257_competitive => (567; false, 35usize, 257usize, "dense", true);
    primary_email_validator_selected_sparse_4096, primary_email_validator_selected_sparse_4096_competitive => (568; false, 35usize, 4096usize, "sparse", false);
    primary_email_validator_forced_sparse_4096, primary_email_validator_forced_sparse_4096_competitive => (569; false, 35usize, 4096usize, "sparse", true);
    primary_email_validator_selected_dense_4096, primary_email_validator_selected_dense_4096_competitive => (570; false, 35usize, 4096usize, "dense", false);
    primary_email_validator_forced_dense_4096, primary_email_validator_forced_dense_4096_competitive => (571; false, 35usize, 4096usize, "dense", true);
    primary_email_validator_selected_sparse_4097, primary_email_validator_selected_sparse_4097_competitive => (572; false, 35usize, 4097usize, "sparse", false);
    primary_email_validator_forced_sparse_4097, primary_email_validator_forced_sparse_4097_competitive => (573; false, 35usize, 4097usize, "sparse", true);
    primary_email_validator_selected_dense_4097, primary_email_validator_selected_dense_4097_competitive => (574; false, 35usize, 4097usize, "dense", false);
    primary_email_validator_forced_dense_4097, primary_email_validator_forced_dense_4097_competitive => (575; false, 35usize, 4097usize, "dense", true);
    primary_whitespace_delimiter_selected_sparse_256, primary_whitespace_delimiter_selected_sparse_256_competitive => (576; false, 36usize, 256usize, "sparse", false);
    primary_whitespace_delimiter_forced_sparse_256, primary_whitespace_delimiter_forced_sparse_256_competitive => (577; false, 36usize, 256usize, "sparse", true);
    primary_whitespace_delimiter_selected_dense_256, primary_whitespace_delimiter_selected_dense_256_competitive => (578; false, 36usize, 256usize, "dense", false);
    primary_whitespace_delimiter_forced_dense_256, primary_whitespace_delimiter_forced_dense_256_competitive => (579; false, 36usize, 256usize, "dense", true);
    primary_whitespace_delimiter_selected_sparse_257, primary_whitespace_delimiter_selected_sparse_257_competitive => (580; false, 36usize, 257usize, "sparse", false);
    primary_whitespace_delimiter_forced_sparse_257, primary_whitespace_delimiter_forced_sparse_257_competitive => (581; false, 36usize, 257usize, "sparse", true);
    primary_whitespace_delimiter_selected_dense_257, primary_whitespace_delimiter_selected_dense_257_competitive => (582; false, 36usize, 257usize, "dense", false);
    primary_whitespace_delimiter_forced_dense_257, primary_whitespace_delimiter_forced_dense_257_competitive => (583; false, 36usize, 257usize, "dense", true);
    primary_whitespace_delimiter_selected_sparse_4096, primary_whitespace_delimiter_selected_sparse_4096_competitive => (584; false, 36usize, 4096usize, "sparse", false);
    primary_whitespace_delimiter_forced_sparse_4096, primary_whitespace_delimiter_forced_sparse_4096_competitive => (585; false, 36usize, 4096usize, "sparse", true);
    primary_whitespace_delimiter_selected_dense_4096, primary_whitespace_delimiter_selected_dense_4096_competitive => (586; false, 36usize, 4096usize, "dense", false);
    primary_whitespace_delimiter_forced_dense_4096, primary_whitespace_delimiter_forced_dense_4096_competitive => (587; false, 36usize, 4096usize, "dense", true);
    primary_whitespace_delimiter_selected_sparse_4097, primary_whitespace_delimiter_selected_sparse_4097_competitive => (588; false, 36usize, 4097usize, "sparse", false);
    primary_whitespace_delimiter_forced_sparse_4097, primary_whitespace_delimiter_forced_sparse_4097_competitive => (589; false, 36usize, 4097usize, "sparse", true);
    primary_whitespace_delimiter_selected_dense_4097, primary_whitespace_delimiter_selected_dense_4097_competitive => (590; false, 36usize, 4097usize, "dense", false);
    primary_whitespace_delimiter_forced_dense_4097, primary_whitespace_delimiter_forced_dense_4097_competitive => (591; false, 36usize, 4097usize, "dense", true);
    primary_fixed_ascii_segments_selected_sparse_256, primary_fixed_ascii_segments_selected_sparse_256_competitive => (592; false, 37usize, 256usize, "sparse", false);
    primary_fixed_ascii_segments_forced_sparse_256, primary_fixed_ascii_segments_forced_sparse_256_competitive => (593; false, 37usize, 256usize, "sparse", true);
    primary_fixed_ascii_segments_selected_dense_256, primary_fixed_ascii_segments_selected_dense_256_competitive => (594; false, 37usize, 256usize, "dense", false);
    primary_fixed_ascii_segments_forced_dense_256, primary_fixed_ascii_segments_forced_dense_256_competitive => (595; false, 37usize, 256usize, "dense", true);
    primary_fixed_ascii_segments_selected_sparse_257, primary_fixed_ascii_segments_selected_sparse_257_competitive => (596; false, 37usize, 257usize, "sparse", false);
    primary_fixed_ascii_segments_forced_sparse_257, primary_fixed_ascii_segments_forced_sparse_257_competitive => (597; false, 37usize, 257usize, "sparse", true);
    primary_fixed_ascii_segments_selected_dense_257, primary_fixed_ascii_segments_selected_dense_257_competitive => (598; false, 37usize, 257usize, "dense", false);
    primary_fixed_ascii_segments_forced_dense_257, primary_fixed_ascii_segments_forced_dense_257_competitive => (599; false, 37usize, 257usize, "dense", true);
    primary_fixed_ascii_segments_selected_sparse_4096, primary_fixed_ascii_segments_selected_sparse_4096_competitive => (600; false, 37usize, 4096usize, "sparse", false);
    primary_fixed_ascii_segments_forced_sparse_4096, primary_fixed_ascii_segments_forced_sparse_4096_competitive => (601; false, 37usize, 4096usize, "sparse", true);
    primary_fixed_ascii_segments_selected_dense_4096, primary_fixed_ascii_segments_selected_dense_4096_competitive => (602; false, 37usize, 4096usize, "dense", false);
    primary_fixed_ascii_segments_forced_dense_4096, primary_fixed_ascii_segments_forced_dense_4096_competitive => (603; false, 37usize, 4096usize, "dense", true);
    primary_fixed_ascii_segments_selected_sparse_4097, primary_fixed_ascii_segments_selected_sparse_4097_competitive => (604; false, 37usize, 4097usize, "sparse", false);
    primary_fixed_ascii_segments_forced_sparse_4097, primary_fixed_ascii_segments_forced_sparse_4097_competitive => (605; false, 37usize, 4097usize, "sparse", true);
    primary_fixed_ascii_segments_selected_dense_4097, primary_fixed_ascii_segments_selected_dense_4097_competitive => (606; false, 37usize, 4097usize, "dense", false);
    primary_fixed_ascii_segments_forced_dense_4097, primary_fixed_ascii_segments_forced_dense_4097_competitive => (607; false, 37usize, 4097usize, "dense", true);
    primary_class_run_selected_sparse_256, primary_class_run_selected_sparse_256_competitive => (608; false, 38usize, 256usize, "sparse", false);
    primary_class_run_forced_sparse_256, primary_class_run_forced_sparse_256_competitive => (609; false, 38usize, 256usize, "sparse", true);
    primary_class_run_selected_dense_256, primary_class_run_selected_dense_256_competitive => (610; false, 38usize, 256usize, "dense", false);
    primary_class_run_forced_dense_256, primary_class_run_forced_dense_256_competitive => (611; false, 38usize, 256usize, "dense", true);
    primary_class_run_selected_sparse_257, primary_class_run_selected_sparse_257_competitive => (612; false, 38usize, 257usize, "sparse", false);
    primary_class_run_forced_sparse_257, primary_class_run_forced_sparse_257_competitive => (613; false, 38usize, 257usize, "sparse", true);
    primary_class_run_selected_dense_257, primary_class_run_selected_dense_257_competitive => (614; false, 38usize, 257usize, "dense", false);
    primary_class_run_forced_dense_257, primary_class_run_forced_dense_257_competitive => (615; false, 38usize, 257usize, "dense", true);
    primary_class_run_selected_sparse_4096, primary_class_run_selected_sparse_4096_competitive => (616; false, 38usize, 4096usize, "sparse", false);
    primary_class_run_forced_sparse_4096, primary_class_run_forced_sparse_4096_competitive => (617; false, 38usize, 4096usize, "sparse", true);
    primary_class_run_selected_dense_4096, primary_class_run_selected_dense_4096_competitive => (618; false, 38usize, 4096usize, "dense", false);
    primary_class_run_forced_dense_4096, primary_class_run_forced_dense_4096_competitive => (619; false, 38usize, 4096usize, "dense", true);
    primary_class_run_selected_sparse_4097, primary_class_run_selected_sparse_4097_competitive => (620; false, 38usize, 4097usize, "sparse", false);
    primary_class_run_forced_sparse_4097, primary_class_run_forced_sparse_4097_competitive => (621; false, 38usize, 4097usize, "sparse", true);
    primary_class_run_selected_dense_4097, primary_class_run_selected_dense_4097_competitive => (622; false, 38usize, 4097usize, "dense", false);
    primary_class_run_forced_dense_4097, primary_class_run_forced_dense_4097_competitive => (623; false, 38usize, 4097usize, "dense", true);
    primary_word_punctuation_selected_sparse_256, primary_word_punctuation_selected_sparse_256_competitive => (624; false, 39usize, 256usize, "sparse", false);
    primary_word_punctuation_forced_sparse_256, primary_word_punctuation_forced_sparse_256_competitive => (625; false, 39usize, 256usize, "sparse", true);
    primary_word_punctuation_selected_dense_256, primary_word_punctuation_selected_dense_256_competitive => (626; false, 39usize, 256usize, "dense", false);
    primary_word_punctuation_forced_dense_256, primary_word_punctuation_forced_dense_256_competitive => (627; false, 39usize, 256usize, "dense", true);
    primary_word_punctuation_selected_sparse_257, primary_word_punctuation_selected_sparse_257_competitive => (628; false, 39usize, 257usize, "sparse", false);
    primary_word_punctuation_forced_sparse_257, primary_word_punctuation_forced_sparse_257_competitive => (629; false, 39usize, 257usize, "sparse", true);
    primary_word_punctuation_selected_dense_257, primary_word_punctuation_selected_dense_257_competitive => (630; false, 39usize, 257usize, "dense", false);
    primary_word_punctuation_forced_dense_257, primary_word_punctuation_forced_dense_257_competitive => (631; false, 39usize, 257usize, "dense", true);
    primary_word_punctuation_selected_sparse_4096, primary_word_punctuation_selected_sparse_4096_competitive => (632; false, 39usize, 4096usize, "sparse", false);
    primary_word_punctuation_forced_sparse_4096, primary_word_punctuation_forced_sparse_4096_competitive => (633; false, 39usize, 4096usize, "sparse", true);
    primary_word_punctuation_selected_dense_4096, primary_word_punctuation_selected_dense_4096_competitive => (634; false, 39usize, 4096usize, "dense", false);
    primary_word_punctuation_forced_dense_4096, primary_word_punctuation_forced_dense_4096_competitive => (635; false, 39usize, 4096usize, "dense", true);
    primary_word_punctuation_selected_sparse_4097, primary_word_punctuation_selected_sparse_4097_competitive => (636; false, 39usize, 4097usize, "sparse", false);
    primary_word_punctuation_forced_sparse_4097, primary_word_punctuation_forced_sparse_4097_competitive => (637; false, 39usize, 4097usize, "sparse", true);
    primary_word_punctuation_selected_dense_4097, primary_word_punctuation_selected_dense_4097_competitive => (638; false, 39usize, 4097usize, "dense", false);
    primary_word_punctuation_forced_dense_4097, primary_word_punctuation_forced_dense_4097_competitive => (639; false, 39usize, 4097usize, "dense", true);
    primary_word_space_literal_selected_sparse_256, primary_word_space_literal_selected_sparse_256_competitive => (640; false, 40usize, 256usize, "sparse", false);
    primary_word_space_literal_forced_sparse_256, primary_word_space_literal_forced_sparse_256_competitive => (641; false, 40usize, 256usize, "sparse", true);
    primary_word_space_literal_selected_dense_256, primary_word_space_literal_selected_dense_256_competitive => (642; false, 40usize, 256usize, "dense", false);
    primary_word_space_literal_forced_dense_256, primary_word_space_literal_forced_dense_256_competitive => (643; false, 40usize, 256usize, "dense", true);
    primary_word_space_literal_selected_sparse_257, primary_word_space_literal_selected_sparse_257_competitive => (644; false, 40usize, 257usize, "sparse", false);
    primary_word_space_literal_forced_sparse_257, primary_word_space_literal_forced_sparse_257_competitive => (645; false, 40usize, 257usize, "sparse", true);
    primary_word_space_literal_selected_dense_257, primary_word_space_literal_selected_dense_257_competitive => (646; false, 40usize, 257usize, "dense", false);
    primary_word_space_literal_forced_dense_257, primary_word_space_literal_forced_dense_257_competitive => (647; false, 40usize, 257usize, "dense", true);
    primary_word_space_literal_selected_sparse_4096, primary_word_space_literal_selected_sparse_4096_competitive => (648; false, 40usize, 4096usize, "sparse", false);
    primary_word_space_literal_forced_sparse_4096, primary_word_space_literal_forced_sparse_4096_competitive => (649; false, 40usize, 4096usize, "sparse", true);
    primary_word_space_literal_selected_dense_4096, primary_word_space_literal_selected_dense_4096_competitive => (650; false, 40usize, 4096usize, "dense", false);
    primary_word_space_literal_forced_dense_4096, primary_word_space_literal_forced_dense_4096_competitive => (651; false, 40usize, 4096usize, "dense", true);
    primary_word_space_literal_selected_sparse_4097, primary_word_space_literal_selected_sparse_4097_competitive => (652; false, 40usize, 4097usize, "sparse", false);
    primary_word_space_literal_forced_sparse_4097, primary_word_space_literal_forced_sparse_4097_competitive => (653; false, 40usize, 4097usize, "sparse", true);
    primary_word_space_literal_selected_dense_4097, primary_word_space_literal_selected_dense_4097_competitive => (654; false, 40usize, 4097usize, "dense", false);
    primary_word_space_literal_forced_dense_4097, primary_word_space_literal_forced_dense_4097_competitive => (655; false, 40usize, 4097usize, "dense", true);
    primary_template_placeholder_selected_sparse_256, primary_template_placeholder_selected_sparse_256_competitive => (656; false, 41usize, 256usize, "sparse", false);
    primary_template_placeholder_forced_sparse_256, primary_template_placeholder_forced_sparse_256_competitive => (657; false, 41usize, 256usize, "sparse", true);
    primary_template_placeholder_selected_dense_256, primary_template_placeholder_selected_dense_256_competitive => (658; false, 41usize, 256usize, "dense", false);
    primary_template_placeholder_forced_dense_256, primary_template_placeholder_forced_dense_256_competitive => (659; false, 41usize, 256usize, "dense", true);
    primary_template_placeholder_selected_sparse_257, primary_template_placeholder_selected_sparse_257_competitive => (660; false, 41usize, 257usize, "sparse", false);
    primary_template_placeholder_forced_sparse_257, primary_template_placeholder_forced_sparse_257_competitive => (661; false, 41usize, 257usize, "sparse", true);
    primary_template_placeholder_selected_dense_257, primary_template_placeholder_selected_dense_257_competitive => (662; false, 41usize, 257usize, "dense", false);
    primary_template_placeholder_forced_dense_257, primary_template_placeholder_forced_dense_257_competitive => (663; false, 41usize, 257usize, "dense", true);
    primary_template_placeholder_selected_sparse_4096, primary_template_placeholder_selected_sparse_4096_competitive => (664; false, 41usize, 4096usize, "sparse", false);
    primary_template_placeholder_forced_sparse_4096, primary_template_placeholder_forced_sparse_4096_competitive => (665; false, 41usize, 4096usize, "sparse", true);
    primary_template_placeholder_selected_dense_4096, primary_template_placeholder_selected_dense_4096_competitive => (666; false, 41usize, 4096usize, "dense", false);
    primary_template_placeholder_forced_dense_4096, primary_template_placeholder_forced_dense_4096_competitive => (667; false, 41usize, 4096usize, "dense", true);
    primary_template_placeholder_selected_sparse_4097, primary_template_placeholder_selected_sparse_4097_competitive => (668; false, 41usize, 4097usize, "sparse", false);
    primary_template_placeholder_forced_sparse_4097, primary_template_placeholder_forced_sparse_4097_competitive => (669; false, 41usize, 4097usize, "sparse", true);
    primary_template_placeholder_selected_dense_4097, primary_template_placeholder_selected_dense_4097_competitive => (670; false, 41usize, 4097usize, "dense", false);
    primary_template_placeholder_forced_dense_4097, primary_template_placeholder_forced_dense_4097_competitive => (671; false, 41usize, 4097usize, "dense", true);
    primary_class_run_suffix_selected_sparse_256, primary_class_run_suffix_selected_sparse_256_competitive => (672; false, 42usize, 256usize, "sparse", false);
    primary_class_run_suffix_forced_sparse_256, primary_class_run_suffix_forced_sparse_256_competitive => (673; false, 42usize, 256usize, "sparse", true);
    primary_class_run_suffix_selected_dense_256, primary_class_run_suffix_selected_dense_256_competitive => (674; false, 42usize, 256usize, "dense", false);
    primary_class_run_suffix_forced_dense_256, primary_class_run_suffix_forced_dense_256_competitive => (675; false, 42usize, 256usize, "dense", true);
    primary_class_run_suffix_selected_sparse_257, primary_class_run_suffix_selected_sparse_257_competitive => (676; false, 42usize, 257usize, "sparse", false);
    primary_class_run_suffix_forced_sparse_257, primary_class_run_suffix_forced_sparse_257_competitive => (677; false, 42usize, 257usize, "sparse", true);
    primary_class_run_suffix_selected_dense_257, primary_class_run_suffix_selected_dense_257_competitive => (678; false, 42usize, 257usize, "dense", false);
    primary_class_run_suffix_forced_dense_257, primary_class_run_suffix_forced_dense_257_competitive => (679; false, 42usize, 257usize, "dense", true);
    primary_class_run_suffix_selected_sparse_4096, primary_class_run_suffix_selected_sparse_4096_competitive => (680; false, 42usize, 4096usize, "sparse", false);
    primary_class_run_suffix_forced_sparse_4096, primary_class_run_suffix_forced_sparse_4096_competitive => (681; false, 42usize, 4096usize, "sparse", true);
    primary_class_run_suffix_selected_dense_4096, primary_class_run_suffix_selected_dense_4096_competitive => (682; false, 42usize, 4096usize, "dense", false);
    primary_class_run_suffix_forced_dense_4096, primary_class_run_suffix_forced_dense_4096_competitive => (683; false, 42usize, 4096usize, "dense", true);
    primary_class_run_suffix_selected_sparse_4097, primary_class_run_suffix_selected_sparse_4097_competitive => (684; false, 42usize, 4097usize, "sparse", false);
    primary_class_run_suffix_forced_sparse_4097, primary_class_run_suffix_forced_sparse_4097_competitive => (685; false, 42usize, 4097usize, "sparse", true);
    primary_class_run_suffix_selected_dense_4097, primary_class_run_suffix_selected_dense_4097_competitive => (686; false, 42usize, 4097usize, "dense", false);
    primary_class_run_suffix_forced_dense_4097, primary_class_run_suffix_forced_dense_4097_competitive => (687; false, 42usize, 4097usize, "dense", true);
    primary_delimited_punctuation_selected_sparse_256, primary_delimited_punctuation_selected_sparse_256_competitive => (688; false, 43usize, 256usize, "sparse", false);
    primary_delimited_punctuation_forced_sparse_256, primary_delimited_punctuation_forced_sparse_256_competitive => (689; false, 43usize, 256usize, "sparse", true);
    primary_delimited_punctuation_selected_dense_256, primary_delimited_punctuation_selected_dense_256_competitive => (690; false, 43usize, 256usize, "dense", false);
    primary_delimited_punctuation_forced_dense_256, primary_delimited_punctuation_forced_dense_256_competitive => (691; false, 43usize, 256usize, "dense", true);
    primary_delimited_punctuation_selected_sparse_257, primary_delimited_punctuation_selected_sparse_257_competitive => (692; false, 43usize, 257usize, "sparse", false);
    primary_delimited_punctuation_forced_sparse_257, primary_delimited_punctuation_forced_sparse_257_competitive => (693; false, 43usize, 257usize, "sparse", true);
    primary_delimited_punctuation_selected_dense_257, primary_delimited_punctuation_selected_dense_257_competitive => (694; false, 43usize, 257usize, "dense", false);
    primary_delimited_punctuation_forced_dense_257, primary_delimited_punctuation_forced_dense_257_competitive => (695; false, 43usize, 257usize, "dense", true);
    primary_delimited_punctuation_selected_sparse_4096, primary_delimited_punctuation_selected_sparse_4096_competitive => (696; false, 43usize, 4096usize, "sparse", false);
    primary_delimited_punctuation_forced_sparse_4096, primary_delimited_punctuation_forced_sparse_4096_competitive => (697; false, 43usize, 4096usize, "sparse", true);
    primary_delimited_punctuation_selected_dense_4096, primary_delimited_punctuation_selected_dense_4096_competitive => (698; false, 43usize, 4096usize, "dense", false);
    primary_delimited_punctuation_forced_dense_4096, primary_delimited_punctuation_forced_dense_4096_competitive => (699; false, 43usize, 4096usize, "dense", true);
    primary_delimited_punctuation_selected_sparse_4097, primary_delimited_punctuation_selected_sparse_4097_competitive => (700; false, 43usize, 4097usize, "sparse", false);
    primary_delimited_punctuation_forced_sparse_4097, primary_delimited_punctuation_forced_sparse_4097_competitive => (701; false, 43usize, 4097usize, "sparse", true);
    primary_delimited_punctuation_selected_dense_4097, primary_delimited_punctuation_selected_dense_4097_competitive => (702; false, 43usize, 4097usize, "dense", false);
    primary_delimited_punctuation_forced_dense_4097, primary_delimited_punctuation_forced_dense_4097_competitive => (703; false, 43usize, 4097usize, "dense", true);
    primary_word_ending_literal_selected_sparse_256, primary_word_ending_literal_selected_sparse_256_competitive => (704; false, 44usize, 256usize, "sparse", false);
    primary_word_ending_literal_forced_sparse_256, primary_word_ending_literal_forced_sparse_256_competitive => (705; false, 44usize, 256usize, "sparse", true);
    primary_word_ending_literal_selected_dense_256, primary_word_ending_literal_selected_dense_256_competitive => (706; false, 44usize, 256usize, "dense", false);
    primary_word_ending_literal_forced_dense_256, primary_word_ending_literal_forced_dense_256_competitive => (707; false, 44usize, 256usize, "dense", true);
    primary_word_ending_literal_selected_sparse_257, primary_word_ending_literal_selected_sparse_257_competitive => (708; false, 44usize, 257usize, "sparse", false);
    primary_word_ending_literal_forced_sparse_257, primary_word_ending_literal_forced_sparse_257_competitive => (709; false, 44usize, 257usize, "sparse", true);
    primary_word_ending_literal_selected_dense_257, primary_word_ending_literal_selected_dense_257_competitive => (710; false, 44usize, 257usize, "dense", false);
    primary_word_ending_literal_forced_dense_257, primary_word_ending_literal_forced_dense_257_competitive => (711; false, 44usize, 257usize, "dense", true);
    primary_word_ending_literal_selected_sparse_4096, primary_word_ending_literal_selected_sparse_4096_competitive => (712; false, 44usize, 4096usize, "sparse", false);
    primary_word_ending_literal_forced_sparse_4096, primary_word_ending_literal_forced_sparse_4096_competitive => (713; false, 44usize, 4096usize, "sparse", true);
    primary_word_ending_literal_selected_dense_4096, primary_word_ending_literal_selected_dense_4096_competitive => (714; false, 44usize, 4096usize, "dense", false);
    primary_word_ending_literal_forced_dense_4096, primary_word_ending_literal_forced_dense_4096_competitive => (715; false, 44usize, 4096usize, "dense", true);
    primary_word_ending_literal_selected_sparse_4097, primary_word_ending_literal_selected_sparse_4097_competitive => (716; false, 44usize, 4097usize, "sparse", false);
    primary_word_ending_literal_forced_sparse_4097, primary_word_ending_literal_forced_sparse_4097_competitive => (717; false, 44usize, 4097usize, "sparse", true);
    primary_word_ending_literal_selected_dense_4097, primary_word_ending_literal_selected_dense_4097_competitive => (718; false, 44usize, 4097usize, "dense", false);
    primary_word_ending_literal_forced_dense_4097, primary_word_ending_literal_forced_dense_4097_competitive => (719; false, 44usize, 4097usize, "dense", true);
    primary_boundary_class_run_selected_sparse_256, primary_boundary_class_run_selected_sparse_256_competitive => (720; false, 45usize, 256usize, "sparse", false);
    primary_boundary_class_run_forced_sparse_256, primary_boundary_class_run_forced_sparse_256_competitive => (721; false, 45usize, 256usize, "sparse", true);
    primary_boundary_class_run_selected_dense_256, primary_boundary_class_run_selected_dense_256_competitive => (722; false, 45usize, 256usize, "dense", false);
    primary_boundary_class_run_forced_dense_256, primary_boundary_class_run_forced_dense_256_competitive => (723; false, 45usize, 256usize, "dense", true);
    primary_boundary_class_run_selected_sparse_257, primary_boundary_class_run_selected_sparse_257_competitive => (724; false, 45usize, 257usize, "sparse", false);
    primary_boundary_class_run_forced_sparse_257, primary_boundary_class_run_forced_sparse_257_competitive => (725; false, 45usize, 257usize, "sparse", true);
    primary_boundary_class_run_selected_dense_257, primary_boundary_class_run_selected_dense_257_competitive => (726; false, 45usize, 257usize, "dense", false);
    primary_boundary_class_run_forced_dense_257, primary_boundary_class_run_forced_dense_257_competitive => (727; false, 45usize, 257usize, "dense", true);
    primary_boundary_class_run_selected_sparse_4096, primary_boundary_class_run_selected_sparse_4096_competitive => (728; false, 45usize, 4096usize, "sparse", false);
    primary_boundary_class_run_forced_sparse_4096, primary_boundary_class_run_forced_sparse_4096_competitive => (729; false, 45usize, 4096usize, "sparse", true);
    primary_boundary_class_run_selected_dense_4096, primary_boundary_class_run_selected_dense_4096_competitive => (730; false, 45usize, 4096usize, "dense", false);
    primary_boundary_class_run_forced_dense_4096, primary_boundary_class_run_forced_dense_4096_competitive => (731; false, 45usize, 4096usize, "dense", true);
    primary_boundary_class_run_selected_sparse_4097, primary_boundary_class_run_selected_sparse_4097_competitive => (732; false, 45usize, 4097usize, "sparse", false);
    primary_boundary_class_run_forced_sparse_4097, primary_boundary_class_run_forced_sparse_4097_competitive => (733; false, 45usize, 4097usize, "sparse", true);
    primary_boundary_class_run_selected_dense_4097, primary_boundary_class_run_selected_dense_4097_competitive => (734; false, 45usize, 4097usize, "dense", false);
    primary_boundary_class_run_forced_dense_4097, primary_boundary_class_run_forced_dense_4097_competitive => (735; false, 45usize, 4097usize, "dense", true);
    primary_end_prefixed_captured_class_run_selected_sparse_256, primary_end_prefixed_captured_class_run_selected_sparse_256_competitive => (736; false, 46usize, 256usize, "sparse", false);
    primary_end_prefixed_captured_class_run_forced_sparse_256, primary_end_prefixed_captured_class_run_forced_sparse_256_competitive => (737; false, 46usize, 256usize, "sparse", true);
    primary_end_prefixed_captured_class_run_selected_dense_256, primary_end_prefixed_captured_class_run_selected_dense_256_competitive => (738; false, 46usize, 256usize, "dense", false);
    primary_end_prefixed_captured_class_run_forced_dense_256, primary_end_prefixed_captured_class_run_forced_dense_256_competitive => (739; false, 46usize, 256usize, "dense", true);
    primary_end_prefixed_captured_class_run_selected_sparse_257, primary_end_prefixed_captured_class_run_selected_sparse_257_competitive => (740; false, 46usize, 257usize, "sparse", false);
    primary_end_prefixed_captured_class_run_forced_sparse_257, primary_end_prefixed_captured_class_run_forced_sparse_257_competitive => (741; false, 46usize, 257usize, "sparse", true);
    primary_end_prefixed_captured_class_run_selected_dense_257, primary_end_prefixed_captured_class_run_selected_dense_257_competitive => (742; false, 46usize, 257usize, "dense", false);
    primary_end_prefixed_captured_class_run_forced_dense_257, primary_end_prefixed_captured_class_run_forced_dense_257_competitive => (743; false, 46usize, 257usize, "dense", true);
    primary_end_prefixed_captured_class_run_selected_sparse_4096, primary_end_prefixed_captured_class_run_selected_sparse_4096_competitive => (744; false, 46usize, 4096usize, "sparse", false);
    primary_end_prefixed_captured_class_run_forced_sparse_4096, primary_end_prefixed_captured_class_run_forced_sparse_4096_competitive => (745; false, 46usize, 4096usize, "sparse", true);
    primary_end_prefixed_captured_class_run_selected_dense_4096, primary_end_prefixed_captured_class_run_selected_dense_4096_competitive => (746; false, 46usize, 4096usize, "dense", false);
    primary_end_prefixed_captured_class_run_forced_dense_4096, primary_end_prefixed_captured_class_run_forced_dense_4096_competitive => (747; false, 46usize, 4096usize, "dense", true);
    primary_end_prefixed_captured_class_run_selected_sparse_4097, primary_end_prefixed_captured_class_run_selected_sparse_4097_competitive => (748; false, 46usize, 4097usize, "sparse", false);
    primary_end_prefixed_captured_class_run_forced_sparse_4097, primary_end_prefixed_captured_class_run_forced_sparse_4097_competitive => (749; false, 46usize, 4097usize, "sparse", true);
    primary_end_prefixed_captured_class_run_selected_dense_4097, primary_end_prefixed_captured_class_run_selected_dense_4097_competitive => (750; false, 46usize, 4097usize, "dense", false);
    primary_end_prefixed_captured_class_run_forced_dense_4097, primary_end_prefixed_captured_class_run_forced_dense_4097_competitive => (751; false, 46usize, 4097usize, "dense", true);
    primary_end_captured_word_record_selected_sparse_256, primary_end_captured_word_record_selected_sparse_256_competitive => (752; false, 47usize, 256usize, "sparse", false);
    primary_end_captured_word_record_forced_sparse_256, primary_end_captured_word_record_forced_sparse_256_competitive => (753; false, 47usize, 256usize, "sparse", true);
    primary_end_captured_word_record_selected_dense_256, primary_end_captured_word_record_selected_dense_256_competitive => (754; false, 47usize, 256usize, "dense", false);
    primary_end_captured_word_record_forced_dense_256, primary_end_captured_word_record_forced_dense_256_competitive => (755; false, 47usize, 256usize, "dense", true);
    primary_end_captured_word_record_selected_sparse_257, primary_end_captured_word_record_selected_sparse_257_competitive => (756; false, 47usize, 257usize, "sparse", false);
    primary_end_captured_word_record_forced_sparse_257, primary_end_captured_word_record_forced_sparse_257_competitive => (757; false, 47usize, 257usize, "sparse", true);
    primary_end_captured_word_record_selected_dense_257, primary_end_captured_word_record_selected_dense_257_competitive => (758; false, 47usize, 257usize, "dense", false);
    primary_end_captured_word_record_forced_dense_257, primary_end_captured_word_record_forced_dense_257_competitive => (759; false, 47usize, 257usize, "dense", true);
    primary_end_captured_word_record_selected_sparse_4096, primary_end_captured_word_record_selected_sparse_4096_competitive => (760; false, 47usize, 4096usize, "sparse", false);
    primary_end_captured_word_record_forced_sparse_4096, primary_end_captured_word_record_forced_sparse_4096_competitive => (761; false, 47usize, 4096usize, "sparse", true);
    primary_end_captured_word_record_selected_dense_4096, primary_end_captured_word_record_selected_dense_4096_competitive => (762; false, 47usize, 4096usize, "dense", false);
    primary_end_captured_word_record_forced_dense_4096, primary_end_captured_word_record_forced_dense_4096_competitive => (763; false, 47usize, 4096usize, "dense", true);
    primary_end_captured_word_record_selected_sparse_4097, primary_end_captured_word_record_selected_sparse_4097_competitive => (764; false, 47usize, 4097usize, "sparse", false);
    primary_end_captured_word_record_forced_sparse_4097, primary_end_captured_word_record_forced_sparse_4097_competitive => (765; false, 47usize, 4097usize, "sparse", true);
    primary_end_captured_word_record_selected_dense_4097, primary_end_captured_word_record_selected_dense_4097_competitive => (766; false, 47usize, 4097usize, "dense", false);
    primary_end_captured_word_record_forced_dense_4097, primary_end_captured_word_record_forced_dense_4097_competitive => (767; false, 47usize, 4097usize, "dense", true);
    primary_end_description_record_selected_sparse_256, primary_end_description_record_selected_sparse_256_competitive => (768; false, 48usize, 256usize, "sparse", false);
    primary_end_description_record_forced_sparse_256, primary_end_description_record_forced_sparse_256_competitive => (769; false, 48usize, 256usize, "sparse", true);
    primary_end_description_record_selected_dense_256, primary_end_description_record_selected_dense_256_competitive => (770; false, 48usize, 256usize, "dense", false);
    primary_end_description_record_forced_dense_256, primary_end_description_record_forced_dense_256_competitive => (771; false, 48usize, 256usize, "dense", true);
    primary_end_description_record_selected_sparse_257, primary_end_description_record_selected_sparse_257_competitive => (772; false, 48usize, 257usize, "sparse", false);
    primary_end_description_record_forced_sparse_257, primary_end_description_record_forced_sparse_257_competitive => (773; false, 48usize, 257usize, "sparse", true);
    primary_end_description_record_selected_dense_257, primary_end_description_record_selected_dense_257_competitive => (774; false, 48usize, 257usize, "dense", false);
    primary_end_description_record_forced_dense_257, primary_end_description_record_forced_dense_257_competitive => (775; false, 48usize, 257usize, "dense", true);
    primary_end_description_record_selected_sparse_4096, primary_end_description_record_selected_sparse_4096_competitive => (776; false, 48usize, 4096usize, "sparse", false);
    primary_end_description_record_forced_sparse_4096, primary_end_description_record_forced_sparse_4096_competitive => (777; false, 48usize, 4096usize, "sparse", true);
    primary_end_description_record_selected_dense_4096, primary_end_description_record_selected_dense_4096_competitive => (778; false, 48usize, 4096usize, "dense", false);
    primary_end_description_record_forced_dense_4096, primary_end_description_record_forced_dense_4096_competitive => (779; false, 48usize, 4096usize, "dense", true);
    primary_end_description_record_selected_sparse_4097, primary_end_description_record_selected_sparse_4097_competitive => (780; false, 48usize, 4097usize, "sparse", false);
    primary_end_description_record_forced_sparse_4097, primary_end_description_record_forced_sparse_4097_competitive => (781; false, 48usize, 4097usize, "sparse", true);
    primary_end_description_record_selected_dense_4097, primary_end_description_record_selected_dense_4097_competitive => (782; false, 48usize, 4097usize, "dense", false);
    primary_end_description_record_forced_dense_4097, primary_end_description_record_forced_dense_4097_competitive => (783; false, 48usize, 4097usize, "dense", true);
    primary_optional_path_selected_sparse_256, primary_optional_path_selected_sparse_256_competitive => (784; false, 49usize, 256usize, "sparse", false);
    primary_optional_path_forced_sparse_256, primary_optional_path_forced_sparse_256_competitive => (785; false, 49usize, 256usize, "sparse", true);
    primary_optional_path_selected_dense_256, primary_optional_path_selected_dense_256_competitive => (786; false, 49usize, 256usize, "dense", false);
    primary_optional_path_forced_dense_256, primary_optional_path_forced_dense_256_competitive => (787; false, 49usize, 256usize, "dense", true);
    primary_optional_path_selected_sparse_257, primary_optional_path_selected_sparse_257_competitive => (788; false, 49usize, 257usize, "sparse", false);
    primary_optional_path_forced_sparse_257, primary_optional_path_forced_sparse_257_competitive => (789; false, 49usize, 257usize, "sparse", true);
    primary_optional_path_selected_dense_257, primary_optional_path_selected_dense_257_competitive => (790; false, 49usize, 257usize, "dense", false);
    primary_optional_path_forced_dense_257, primary_optional_path_forced_dense_257_competitive => (791; false, 49usize, 257usize, "dense", true);
    primary_optional_path_selected_sparse_4096, primary_optional_path_selected_sparse_4096_competitive => (792; false, 49usize, 4096usize, "sparse", false);
    primary_optional_path_forced_sparse_4096, primary_optional_path_forced_sparse_4096_competitive => (793; false, 49usize, 4096usize, "sparse", true);
    primary_optional_path_selected_dense_4096, primary_optional_path_selected_dense_4096_competitive => (794; false, 49usize, 4096usize, "dense", false);
    primary_optional_path_forced_dense_4096, primary_optional_path_forced_dense_4096_competitive => (795; false, 49usize, 4096usize, "dense", true);
    primary_optional_path_selected_sparse_4097, primary_optional_path_selected_sparse_4097_competitive => (796; false, 49usize, 4097usize, "sparse", false);
    primary_optional_path_forced_sparse_4097, primary_optional_path_forced_sparse_4097_competitive => (797; false, 49usize, 4097usize, "sparse", true);
    primary_optional_path_selected_dense_4097, primary_optional_path_selected_dense_4097_competitive => (798; false, 49usize, 4097usize, "dense", false);
    primary_optional_path_forced_dense_4097, primary_optional_path_forced_dense_4097_competitive => (799; false, 49usize, 4097usize, "dense", true);
    primary_anchored_prefix_word_selected_sparse_256, primary_anchored_prefix_word_selected_sparse_256_competitive => (800; false, 50usize, 256usize, "sparse", false);
    primary_anchored_prefix_word_forced_sparse_256, primary_anchored_prefix_word_forced_sparse_256_competitive => (801; false, 50usize, 256usize, "sparse", true);
    primary_anchored_prefix_word_selected_dense_256, primary_anchored_prefix_word_selected_dense_256_competitive => (802; false, 50usize, 256usize, "dense", false);
    primary_anchored_prefix_word_forced_dense_256, primary_anchored_prefix_word_forced_dense_256_competitive => (803; false, 50usize, 256usize, "dense", true);
    primary_anchored_prefix_word_selected_sparse_257, primary_anchored_prefix_word_selected_sparse_257_competitive => (804; false, 50usize, 257usize, "sparse", false);
    primary_anchored_prefix_word_forced_sparse_257, primary_anchored_prefix_word_forced_sparse_257_competitive => (805; false, 50usize, 257usize, "sparse", true);
    primary_anchored_prefix_word_selected_dense_257, primary_anchored_prefix_word_selected_dense_257_competitive => (806; false, 50usize, 257usize, "dense", false);
    primary_anchored_prefix_word_forced_dense_257, primary_anchored_prefix_word_forced_dense_257_competitive => (807; false, 50usize, 257usize, "dense", true);
    primary_anchored_prefix_word_selected_sparse_4096, primary_anchored_prefix_word_selected_sparse_4096_competitive => (808; false, 50usize, 4096usize, "sparse", false);
    primary_anchored_prefix_word_forced_sparse_4096, primary_anchored_prefix_word_forced_sparse_4096_competitive => (809; false, 50usize, 4096usize, "sparse", true);
    primary_anchored_prefix_word_selected_dense_4096, primary_anchored_prefix_word_selected_dense_4096_competitive => (810; false, 50usize, 4096usize, "dense", false);
    primary_anchored_prefix_word_forced_dense_4096, primary_anchored_prefix_word_forced_dense_4096_competitive => (811; false, 50usize, 4096usize, "dense", true);
    primary_anchored_prefix_word_selected_sparse_4097, primary_anchored_prefix_word_selected_sparse_4097_competitive => (812; false, 50usize, 4097usize, "sparse", false);
    primary_anchored_prefix_word_forced_sparse_4097, primary_anchored_prefix_word_forced_sparse_4097_competitive => (813; false, 50usize, 4097usize, "sparse", true);
    primary_anchored_prefix_word_selected_dense_4097, primary_anchored_prefix_word_selected_dense_4097_competitive => (814; false, 50usize, 4097usize, "dense", false);
    primary_anchored_prefix_word_forced_dense_4097, primary_anchored_prefix_word_forced_dense_4097_competitive => (815; false, 50usize, 4097usize, "dense", true);
    primary_class_segments_selected_sparse_256, primary_class_segments_selected_sparse_256_competitive => (816; false, 51usize, 256usize, "sparse", false);
    primary_class_segments_forced_sparse_256, primary_class_segments_forced_sparse_256_competitive => (817; false, 51usize, 256usize, "sparse", true);
    primary_class_segments_selected_dense_256, primary_class_segments_selected_dense_256_competitive => (818; false, 51usize, 256usize, "dense", false);
    primary_class_segments_forced_dense_256, primary_class_segments_forced_dense_256_competitive => (819; false, 51usize, 256usize, "dense", true);
    primary_class_segments_selected_sparse_257, primary_class_segments_selected_sparse_257_competitive => (820; false, 51usize, 257usize, "sparse", false);
    primary_class_segments_forced_sparse_257, primary_class_segments_forced_sparse_257_competitive => (821; false, 51usize, 257usize, "sparse", true);
    primary_class_segments_selected_dense_257, primary_class_segments_selected_dense_257_competitive => (822; false, 51usize, 257usize, "dense", false);
    primary_class_segments_forced_dense_257, primary_class_segments_forced_dense_257_competitive => (823; false, 51usize, 257usize, "dense", true);
    primary_class_segments_selected_sparse_4096, primary_class_segments_selected_sparse_4096_competitive => (824; false, 51usize, 4096usize, "sparse", false);
    primary_class_segments_forced_sparse_4096, primary_class_segments_forced_sparse_4096_competitive => (825; false, 51usize, 4096usize, "sparse", true);
    primary_class_segments_selected_dense_4096, primary_class_segments_selected_dense_4096_competitive => (826; false, 51usize, 4096usize, "dense", false);
    primary_class_segments_forced_dense_4096, primary_class_segments_forced_dense_4096_competitive => (827; false, 51usize, 4096usize, "dense", true);
    primary_class_segments_selected_sparse_4097, primary_class_segments_selected_sparse_4097_competitive => (828; false, 51usize, 4097usize, "sparse", false);
    primary_class_segments_forced_sparse_4097, primary_class_segments_forced_sparse_4097_competitive => (829; false, 51usize, 4097usize, "sparse", true);
    primary_class_segments_selected_dense_4097, primary_class_segments_selected_dense_4097_competitive => (830; false, 51usize, 4097usize, "dense", false);
    primary_class_segments_forced_dense_4097, primary_class_segments_forced_dense_4097_competitive => (831; false, 51usize, 4097usize, "dense", true);
    primary_anchored_class_segments_selected_sparse_256, primary_anchored_class_segments_selected_sparse_256_competitive => (832; false, 52usize, 256usize, "sparse", false);
    primary_anchored_class_segments_forced_sparse_256, primary_anchored_class_segments_forced_sparse_256_competitive => (833; false, 52usize, 256usize, "sparse", true);
    primary_anchored_class_segments_selected_dense_256, primary_anchored_class_segments_selected_dense_256_competitive => (834; false, 52usize, 256usize, "dense", false);
    primary_anchored_class_segments_forced_dense_256, primary_anchored_class_segments_forced_dense_256_competitive => (835; false, 52usize, 256usize, "dense", true);
    primary_anchored_class_segments_selected_sparse_257, primary_anchored_class_segments_selected_sparse_257_competitive => (836; false, 52usize, 257usize, "sparse", false);
    primary_anchored_class_segments_forced_sparse_257, primary_anchored_class_segments_forced_sparse_257_competitive => (837; false, 52usize, 257usize, "sparse", true);
    primary_anchored_class_segments_selected_dense_257, primary_anchored_class_segments_selected_dense_257_competitive => (838; false, 52usize, 257usize, "dense", false);
    primary_anchored_class_segments_forced_dense_257, primary_anchored_class_segments_forced_dense_257_competitive => (839; false, 52usize, 257usize, "dense", true);
    primary_anchored_class_segments_selected_sparse_4096, primary_anchored_class_segments_selected_sparse_4096_competitive => (840; false, 52usize, 4096usize, "sparse", false);
    primary_anchored_class_segments_forced_sparse_4096, primary_anchored_class_segments_forced_sparse_4096_competitive => (841; false, 52usize, 4096usize, "sparse", true);
    primary_anchored_class_segments_selected_dense_4096, primary_anchored_class_segments_selected_dense_4096_competitive => (842; false, 52usize, 4096usize, "dense", false);
    primary_anchored_class_segments_forced_dense_4096, primary_anchored_class_segments_forced_dense_4096_competitive => (843; false, 52usize, 4096usize, "dense", true);
    primary_anchored_class_segments_selected_sparse_4097, primary_anchored_class_segments_selected_sparse_4097_competitive => (844; false, 52usize, 4097usize, "sparse", false);
    primary_anchored_class_segments_forced_sparse_4097, primary_anchored_class_segments_forced_sparse_4097_competitive => (845; false, 52usize, 4097usize, "sparse", true);
    primary_anchored_class_segments_selected_dense_4097, primary_anchored_class_segments_selected_dense_4097_competitive => (846; false, 52usize, 4097usize, "dense", false);
    primary_anchored_class_segments_forced_dense_4097, primary_anchored_class_segments_forced_dense_4097_competitive => (847; false, 52usize, 4097usize, "dense", true);
    primary_anchored_segmented_word_selected_sparse_256, primary_anchored_segmented_word_selected_sparse_256_competitive => (848; false, 53usize, 256usize, "sparse", false);
    primary_anchored_segmented_word_forced_sparse_256, primary_anchored_segmented_word_forced_sparse_256_competitive => (849; false, 53usize, 256usize, "sparse", true);
    primary_anchored_segmented_word_selected_dense_256, primary_anchored_segmented_word_selected_dense_256_competitive => (850; false, 53usize, 256usize, "dense", false);
    primary_anchored_segmented_word_forced_dense_256, primary_anchored_segmented_word_forced_dense_256_competitive => (851; false, 53usize, 256usize, "dense", true);
    primary_anchored_segmented_word_selected_sparse_257, primary_anchored_segmented_word_selected_sparse_257_competitive => (852; false, 53usize, 257usize, "sparse", false);
    primary_anchored_segmented_word_forced_sparse_257, primary_anchored_segmented_word_forced_sparse_257_competitive => (853; false, 53usize, 257usize, "sparse", true);
    primary_anchored_segmented_word_selected_dense_257, primary_anchored_segmented_word_selected_dense_257_competitive => (854; false, 53usize, 257usize, "dense", false);
    primary_anchored_segmented_word_forced_dense_257, primary_anchored_segmented_word_forced_dense_257_competitive => (855; false, 53usize, 257usize, "dense", true);
    primary_anchored_segmented_word_selected_sparse_4096, primary_anchored_segmented_word_selected_sparse_4096_competitive => (856; false, 53usize, 4096usize, "sparse", false);
    primary_anchored_segmented_word_forced_sparse_4096, primary_anchored_segmented_word_forced_sparse_4096_competitive => (857; false, 53usize, 4096usize, "sparse", true);
    primary_anchored_segmented_word_selected_dense_4096, primary_anchored_segmented_word_selected_dense_4096_competitive => (858; false, 53usize, 4096usize, "dense", false);
    primary_anchored_segmented_word_forced_dense_4096, primary_anchored_segmented_word_forced_dense_4096_competitive => (859; false, 53usize, 4096usize, "dense", true);
    primary_anchored_segmented_word_selected_sparse_4097, primary_anchored_segmented_word_selected_sparse_4097_competitive => (860; false, 53usize, 4097usize, "sparse", false);
    primary_anchored_segmented_word_forced_sparse_4097, primary_anchored_segmented_word_forced_sparse_4097_competitive => (861; false, 53usize, 4097usize, "sparse", true);
    primary_anchored_segmented_word_selected_dense_4097, primary_anchored_segmented_word_selected_dense_4097_competitive => (862; false, 53usize, 4097usize, "dense", false);
    primary_anchored_segmented_word_forced_dense_4097, primary_anchored_segmented_word_forced_dense_4097_competitive => (863; false, 53usize, 4097usize, "dense", true);
    primary_ucd_line_selected_sparse_256, primary_ucd_line_selected_sparse_256_competitive => (864; false, 54usize, 256usize, "sparse", false);
    primary_ucd_line_forced_sparse_256, primary_ucd_line_forced_sparse_256_competitive => (865; false, 54usize, 256usize, "sparse", true);
    primary_ucd_line_selected_dense_256, primary_ucd_line_selected_dense_256_competitive => (866; false, 54usize, 256usize, "dense", false);
    primary_ucd_line_forced_dense_256, primary_ucd_line_forced_dense_256_competitive => (867; false, 54usize, 256usize, "dense", true);
    primary_ucd_line_selected_sparse_257, primary_ucd_line_selected_sparse_257_competitive => (868; false, 54usize, 257usize, "sparse", false);
    primary_ucd_line_forced_sparse_257, primary_ucd_line_forced_sparse_257_competitive => (869; false, 54usize, 257usize, "sparse", true);
    primary_ucd_line_selected_dense_257, primary_ucd_line_selected_dense_257_competitive => (870; false, 54usize, 257usize, "dense", false);
    primary_ucd_line_forced_dense_257, primary_ucd_line_forced_dense_257_competitive => (871; false, 54usize, 257usize, "dense", true);
    primary_ucd_line_selected_sparse_4096, primary_ucd_line_selected_sparse_4096_competitive => (872; false, 54usize, 4096usize, "sparse", false);
    primary_ucd_line_forced_sparse_4096, primary_ucd_line_forced_sparse_4096_competitive => (873; false, 54usize, 4096usize, "sparse", true);
    primary_ucd_line_selected_dense_4096, primary_ucd_line_selected_dense_4096_competitive => (874; false, 54usize, 4096usize, "dense", false);
    primary_ucd_line_forced_dense_4096, primary_ucd_line_forced_dense_4096_competitive => (875; false, 54usize, 4096usize, "dense", true);
    primary_ucd_line_selected_sparse_4097, primary_ucd_line_selected_sparse_4097_competitive => (876; false, 54usize, 4097usize, "sparse", false);
    primary_ucd_line_forced_sparse_4097, primary_ucd_line_forced_sparse_4097_competitive => (877; false, 54usize, 4097usize, "sparse", true);
    primary_ucd_line_selected_dense_4097, primary_ucd_line_selected_dense_4097_competitive => (878; false, 54usize, 4097usize, "dense", false);
    primary_ucd_line_forced_dense_4097, primary_ucd_line_forced_dense_4097_competitive => (879; false, 54usize, 4097usize, "dense", true);
    primary_captured_repeated_triples_selected_sparse_256, primary_captured_repeated_triples_selected_sparse_256_competitive => (880; false, 55usize, 256usize, "sparse", false);
    primary_captured_repeated_triples_forced_sparse_256, primary_captured_repeated_triples_forced_sparse_256_competitive => (881; false, 55usize, 256usize, "sparse", true);
    primary_captured_repeated_triples_selected_dense_256, primary_captured_repeated_triples_selected_dense_256_competitive => (882; false, 55usize, 256usize, "dense", false);
    primary_captured_repeated_triples_forced_dense_256, primary_captured_repeated_triples_forced_dense_256_competitive => (883; false, 55usize, 256usize, "dense", true);
    primary_captured_repeated_triples_selected_sparse_257, primary_captured_repeated_triples_selected_sparse_257_competitive => (884; false, 55usize, 257usize, "sparse", false);
    primary_captured_repeated_triples_forced_sparse_257, primary_captured_repeated_triples_forced_sparse_257_competitive => (885; false, 55usize, 257usize, "sparse", true);
    primary_captured_repeated_triples_selected_dense_257, primary_captured_repeated_triples_selected_dense_257_competitive => (886; false, 55usize, 257usize, "dense", false);
    primary_captured_repeated_triples_forced_dense_257, primary_captured_repeated_triples_forced_dense_257_competitive => (887; false, 55usize, 257usize, "dense", true);
    primary_captured_repeated_triples_selected_sparse_4096, primary_captured_repeated_triples_selected_sparse_4096_competitive => (888; false, 55usize, 4096usize, "sparse", false);
    primary_captured_repeated_triples_forced_sparse_4096, primary_captured_repeated_triples_forced_sparse_4096_competitive => (889; false, 55usize, 4096usize, "sparse", true);
    primary_captured_repeated_triples_selected_dense_4096, primary_captured_repeated_triples_selected_dense_4096_competitive => (890; false, 55usize, 4096usize, "dense", false);
    primary_captured_repeated_triples_forced_dense_4096, primary_captured_repeated_triples_forced_dense_4096_competitive => (891; false, 55usize, 4096usize, "dense", true);
    primary_captured_repeated_triples_selected_sparse_4097, primary_captured_repeated_triples_selected_sparse_4097_competitive => (892; false, 55usize, 4097usize, "sparse", false);
    primary_captured_repeated_triples_forced_sparse_4097, primary_captured_repeated_triples_forced_sparse_4097_competitive => (893; false, 55usize, 4097usize, "sparse", true);
    primary_captured_repeated_triples_selected_dense_4097, primary_captured_repeated_triples_selected_dense_4097_competitive => (894; false, 55usize, 4097usize, "dense", false);
    primary_captured_repeated_triples_forced_dense_4097, primary_captured_repeated_triples_forced_dense_4097_competitive => (895; false, 55usize, 4097usize, "dense", true);
    primary_captured_assignments_selected_sparse_256, primary_captured_assignments_selected_sparse_256_competitive => (896; false, 56usize, 256usize, "sparse", false);
    primary_captured_assignments_forced_sparse_256, primary_captured_assignments_forced_sparse_256_competitive => (897; false, 56usize, 256usize, "sparse", true);
    primary_captured_assignments_selected_dense_256, primary_captured_assignments_selected_dense_256_competitive => (898; false, 56usize, 256usize, "dense", false);
    primary_captured_assignments_forced_dense_256, primary_captured_assignments_forced_dense_256_competitive => (899; false, 56usize, 256usize, "dense", true);
    primary_captured_assignments_selected_sparse_257, primary_captured_assignments_selected_sparse_257_competitive => (900; false, 56usize, 257usize, "sparse", false);
    primary_captured_assignments_forced_sparse_257, primary_captured_assignments_forced_sparse_257_competitive => (901; false, 56usize, 257usize, "sparse", true);
    primary_captured_assignments_selected_dense_257, primary_captured_assignments_selected_dense_257_competitive => (902; false, 56usize, 257usize, "dense", false);
    primary_captured_assignments_forced_dense_257, primary_captured_assignments_forced_dense_257_competitive => (903; false, 56usize, 257usize, "dense", true);
    primary_captured_assignments_selected_sparse_4096, primary_captured_assignments_selected_sparse_4096_competitive => (904; false, 56usize, 4096usize, "sparse", false);
    primary_captured_assignments_forced_sparse_4096, primary_captured_assignments_forced_sparse_4096_competitive => (905; false, 56usize, 4096usize, "sparse", true);
    primary_captured_assignments_selected_dense_4096, primary_captured_assignments_selected_dense_4096_competitive => (906; false, 56usize, 4096usize, "dense", false);
    primary_captured_assignments_forced_dense_4096, primary_captured_assignments_forced_dense_4096_competitive => (907; false, 56usize, 4096usize, "dense", true);
    primary_captured_assignments_selected_sparse_4097, primary_captured_assignments_selected_sparse_4097_competitive => (908; false, 56usize, 4097usize, "sparse", false);
    primary_captured_assignments_forced_sparse_4097, primary_captured_assignments_forced_sparse_4097_competitive => (909; false, 56usize, 4097usize, "sparse", true);
    primary_captured_assignments_selected_dense_4097, primary_captured_assignments_selected_dense_4097_competitive => (910; false, 56usize, 4097usize, "dense", false);
    primary_captured_assignments_forced_dense_4097, primary_captured_assignments_forced_dense_4097_competitive => (911; false, 56usize, 4097usize, "dense", true);
    primary_ascii_alternation_selected_sparse_256, primary_ascii_alternation_selected_sparse_256_competitive => (912; false, 57usize, 256usize, "sparse", false);
    primary_ascii_alternation_forced_sparse_256, primary_ascii_alternation_forced_sparse_256_competitive => (913; false, 57usize, 256usize, "sparse", true);
    primary_ascii_alternation_selected_dense_256, primary_ascii_alternation_selected_dense_256_competitive => (914; false, 57usize, 256usize, "dense", false);
    primary_ascii_alternation_forced_dense_256, primary_ascii_alternation_forced_dense_256_competitive => (915; false, 57usize, 256usize, "dense", true);
    primary_ascii_alternation_selected_sparse_257, primary_ascii_alternation_selected_sparse_257_competitive => (916; false, 57usize, 257usize, "sparse", false);
    primary_ascii_alternation_forced_sparse_257, primary_ascii_alternation_forced_sparse_257_competitive => (917; false, 57usize, 257usize, "sparse", true);
    primary_ascii_alternation_selected_dense_257, primary_ascii_alternation_selected_dense_257_competitive => (918; false, 57usize, 257usize, "dense", false);
    primary_ascii_alternation_forced_dense_257, primary_ascii_alternation_forced_dense_257_competitive => (919; false, 57usize, 257usize, "dense", true);
    primary_ascii_alternation_selected_sparse_4096, primary_ascii_alternation_selected_sparse_4096_competitive => (920; false, 57usize, 4096usize, "sparse", false);
    primary_ascii_alternation_forced_sparse_4096, primary_ascii_alternation_forced_sparse_4096_competitive => (921; false, 57usize, 4096usize, "sparse", true);
    primary_ascii_alternation_selected_dense_4096, primary_ascii_alternation_selected_dense_4096_competitive => (922; false, 57usize, 4096usize, "dense", false);
    primary_ascii_alternation_forced_dense_4096, primary_ascii_alternation_forced_dense_4096_competitive => (923; false, 57usize, 4096usize, "dense", true);
    primary_ascii_alternation_selected_sparse_4097, primary_ascii_alternation_selected_sparse_4097_competitive => (924; false, 57usize, 4097usize, "sparse", false);
    primary_ascii_alternation_forced_sparse_4097, primary_ascii_alternation_forced_sparse_4097_competitive => (925; false, 57usize, 4097usize, "sparse", true);
    primary_ascii_alternation_selected_dense_4097, primary_ascii_alternation_selected_dense_4097_competitive => (926; false, 57usize, 4097usize, "dense", false);
    primary_ascii_alternation_forced_dense_4097, primary_ascii_alternation_forced_dense_4097_competitive => (927; false, 57usize, 4097usize, "dense", true);
    primary_greedy_any_literal_line_selected_sparse_256, primary_greedy_any_literal_line_selected_sparse_256_competitive => (928; false, 58usize, 256usize, "sparse", false);
    primary_greedy_any_literal_line_forced_sparse_256, primary_greedy_any_literal_line_forced_sparse_256_competitive => (929; false, 58usize, 256usize, "sparse", true);
    primary_greedy_any_literal_line_selected_dense_256, primary_greedy_any_literal_line_selected_dense_256_competitive => (930; false, 58usize, 256usize, "dense", false);
    primary_greedy_any_literal_line_forced_dense_256, primary_greedy_any_literal_line_forced_dense_256_competitive => (931; false, 58usize, 256usize, "dense", true);
    primary_greedy_any_literal_line_selected_sparse_257, primary_greedy_any_literal_line_selected_sparse_257_competitive => (932; false, 58usize, 257usize, "sparse", false);
    primary_greedy_any_literal_line_forced_sparse_257, primary_greedy_any_literal_line_forced_sparse_257_competitive => (933; false, 58usize, 257usize, "sparse", true);
    primary_greedy_any_literal_line_selected_dense_257, primary_greedy_any_literal_line_selected_dense_257_competitive => (934; false, 58usize, 257usize, "dense", false);
    primary_greedy_any_literal_line_forced_dense_257, primary_greedy_any_literal_line_forced_dense_257_competitive => (935; false, 58usize, 257usize, "dense", true);
    primary_greedy_any_literal_line_selected_sparse_4096, primary_greedy_any_literal_line_selected_sparse_4096_competitive => (936; false, 58usize, 4096usize, "sparse", false);
    primary_greedy_any_literal_line_forced_sparse_4096, primary_greedy_any_literal_line_forced_sparse_4096_competitive => (937; false, 58usize, 4096usize, "sparse", true);
    primary_greedy_any_literal_line_selected_dense_4096, primary_greedy_any_literal_line_selected_dense_4096_competitive => (938; false, 58usize, 4096usize, "dense", false);
    primary_greedy_any_literal_line_forced_dense_4096, primary_greedy_any_literal_line_forced_dense_4096_competitive => (939; false, 58usize, 4096usize, "dense", true);
    primary_greedy_any_literal_line_selected_sparse_4097, primary_greedy_any_literal_line_selected_sparse_4097_competitive => (940; false, 58usize, 4097usize, "sparse", false);
    primary_greedy_any_literal_line_forced_sparse_4097, primary_greedy_any_literal_line_forced_sparse_4097_competitive => (941; false, 58usize, 4097usize, "sparse", true);
    primary_greedy_any_literal_line_selected_dense_4097, primary_greedy_any_literal_line_selected_dense_4097_competitive => (942; false, 58usize, 4097usize, "dense", false);
    primary_greedy_any_literal_line_forced_dense_4097, primary_greedy_any_literal_line_forced_dense_4097_competitive => (943; false, 58usize, 4097usize, "dense", true);
    primary_ruff_noqa_selected_sparse_256, primary_ruff_noqa_selected_sparse_256_competitive => (944; false, 59usize, 256usize, "sparse", false);
    primary_ruff_noqa_forced_sparse_256, primary_ruff_noqa_forced_sparse_256_competitive => (945; false, 59usize, 256usize, "sparse", true);
    primary_ruff_noqa_selected_dense_256, primary_ruff_noqa_selected_dense_256_competitive => (946; false, 59usize, 256usize, "dense", false);
    primary_ruff_noqa_forced_dense_256, primary_ruff_noqa_forced_dense_256_competitive => (947; false, 59usize, 256usize, "dense", true);
    primary_ruff_noqa_selected_sparse_257, primary_ruff_noqa_selected_sparse_257_competitive => (948; false, 59usize, 257usize, "sparse", false);
    primary_ruff_noqa_forced_sparse_257, primary_ruff_noqa_forced_sparse_257_competitive => (949; false, 59usize, 257usize, "sparse", true);
    primary_ruff_noqa_selected_dense_257, primary_ruff_noqa_selected_dense_257_competitive => (950; false, 59usize, 257usize, "dense", false);
    primary_ruff_noqa_forced_dense_257, primary_ruff_noqa_forced_dense_257_competitive => (951; false, 59usize, 257usize, "dense", true);
    primary_ruff_noqa_selected_sparse_4096, primary_ruff_noqa_selected_sparse_4096_competitive => (952; false, 59usize, 4096usize, "sparse", false);
    primary_ruff_noqa_forced_sparse_4096, primary_ruff_noqa_forced_sparse_4096_competitive => (953; false, 59usize, 4096usize, "sparse", true);
    primary_ruff_noqa_selected_dense_4096, primary_ruff_noqa_selected_dense_4096_competitive => (954; false, 59usize, 4096usize, "dense", false);
    primary_ruff_noqa_forced_dense_4096, primary_ruff_noqa_forced_dense_4096_competitive => (955; false, 59usize, 4096usize, "dense", true);
    primary_ruff_noqa_selected_sparse_4097, primary_ruff_noqa_selected_sparse_4097_competitive => (956; false, 59usize, 4097usize, "sparse", false);
    primary_ruff_noqa_forced_sparse_4097, primary_ruff_noqa_forced_sparse_4097_competitive => (957; false, 59usize, 4097usize, "sparse", true);
    primary_ruff_noqa_selected_dense_4097, primary_ruff_noqa_selected_dense_4097_competitive => (958; false, 59usize, 4097usize, "dense", false);
    primary_ruff_noqa_forced_dense_4097, primary_ruff_noqa_forced_dense_4097_competitive => (959; false, 59usize, 4097usize, "dense", true);
    primary_ci_exact_literal_selected_sparse_256, primary_ci_exact_literal_selected_sparse_256_competitive => (960; false, 60usize, 256usize, "sparse", false);
    primary_ci_exact_literal_forced_sparse_256, primary_ci_exact_literal_forced_sparse_256_competitive => (961; false, 60usize, 256usize, "sparse", true);
    primary_ci_exact_literal_selected_dense_256, primary_ci_exact_literal_selected_dense_256_competitive => (962; false, 60usize, 256usize, "dense", false);
    primary_ci_exact_literal_forced_dense_256, primary_ci_exact_literal_forced_dense_256_competitive => (963; false, 60usize, 256usize, "dense", true);
    primary_ci_exact_literal_selected_sparse_257, primary_ci_exact_literal_selected_sparse_257_competitive => (964; false, 60usize, 257usize, "sparse", false);
    primary_ci_exact_literal_forced_sparse_257, primary_ci_exact_literal_forced_sparse_257_competitive => (965; false, 60usize, 257usize, "sparse", true);
    primary_ci_exact_literal_selected_dense_257, primary_ci_exact_literal_selected_dense_257_competitive => (966; false, 60usize, 257usize, "dense", false);
    primary_ci_exact_literal_forced_dense_257, primary_ci_exact_literal_forced_dense_257_competitive => (967; false, 60usize, 257usize, "dense", true);
    primary_ci_exact_literal_selected_sparse_4096, primary_ci_exact_literal_selected_sparse_4096_competitive => (968; false, 60usize, 4096usize, "sparse", false);
    primary_ci_exact_literal_forced_sparse_4096, primary_ci_exact_literal_forced_sparse_4096_competitive => (969; false, 60usize, 4096usize, "sparse", true);
    primary_ci_exact_literal_selected_dense_4096, primary_ci_exact_literal_selected_dense_4096_competitive => (970; false, 60usize, 4096usize, "dense", false);
    primary_ci_exact_literal_forced_dense_4096, primary_ci_exact_literal_forced_dense_4096_competitive => (971; false, 60usize, 4096usize, "dense", true);
    primary_ci_exact_literal_selected_sparse_4097, primary_ci_exact_literal_selected_sparse_4097_competitive => (972; false, 60usize, 4097usize, "sparse", false);
    primary_ci_exact_literal_forced_sparse_4097, primary_ci_exact_literal_forced_sparse_4097_competitive => (973; false, 60usize, 4097usize, "sparse", true);
    primary_ci_exact_literal_selected_dense_4097, primary_ci_exact_literal_selected_dense_4097_competitive => (974; false, 60usize, 4097usize, "dense", false);
    primary_ci_exact_literal_forced_dense_4097, primary_ci_exact_literal_forced_dense_4097_competitive => (975; false, 60usize, 4097usize, "dense", true);
    primary_shift_and_line_selected_sparse_256, primary_shift_and_line_selected_sparse_256_competitive => (976; false, 61usize, 256usize, "sparse", false);
    primary_shift_and_line_forced_sparse_256, primary_shift_and_line_forced_sparse_256_competitive => (977; false, 61usize, 256usize, "sparse", true);
    primary_shift_and_line_selected_dense_256, primary_shift_and_line_selected_dense_256_competitive => (978; false, 61usize, 256usize, "dense", false);
    primary_shift_and_line_forced_dense_256, primary_shift_and_line_forced_dense_256_competitive => (979; false, 61usize, 256usize, "dense", true);
    primary_shift_and_line_selected_sparse_257, primary_shift_and_line_selected_sparse_257_competitive => (980; false, 61usize, 257usize, "sparse", false);
    primary_shift_and_line_forced_sparse_257, primary_shift_and_line_forced_sparse_257_competitive => (981; false, 61usize, 257usize, "sparse", true);
    primary_shift_and_line_selected_dense_257, primary_shift_and_line_selected_dense_257_competitive => (982; false, 61usize, 257usize, "dense", false);
    primary_shift_and_line_forced_dense_257, primary_shift_and_line_forced_dense_257_competitive => (983; false, 61usize, 257usize, "dense", true);
    primary_shift_and_line_selected_sparse_4096, primary_shift_and_line_selected_sparse_4096_competitive => (984; false, 61usize, 4096usize, "sparse", false);
    primary_shift_and_line_forced_sparse_4096, primary_shift_and_line_forced_sparse_4096_competitive => (985; false, 61usize, 4096usize, "sparse", true);
    primary_shift_and_line_selected_dense_4096, primary_shift_and_line_selected_dense_4096_competitive => (986; false, 61usize, 4096usize, "dense", false);
    primary_shift_and_line_forced_dense_4096, primary_shift_and_line_forced_dense_4096_competitive => (987; false, 61usize, 4096usize, "dense", true);
    primary_shift_and_line_selected_sparse_4097, primary_shift_and_line_selected_sparse_4097_competitive => (988; false, 61usize, 4097usize, "sparse", false);
    primary_shift_and_line_forced_sparse_4097, primary_shift_and_line_forced_sparse_4097_competitive => (989; false, 61usize, 4097usize, "sparse", true);
    primary_shift_and_line_selected_dense_4097, primary_shift_and_line_selected_dense_4097_competitive => (990; false, 61usize, 4097usize, "dense", false);
    primary_shift_and_line_forced_dense_4097, primary_shift_and_line_forced_dense_4097_competitive => (991; false, 61usize, 4097usize, "dense", true);
    primary_shift_and_selected_sparse_256, primary_shift_and_selected_sparse_256_competitive => (992; false, 62usize, 256usize, "sparse", false);
    primary_shift_and_forced_sparse_256, primary_shift_and_forced_sparse_256_competitive => (993; false, 62usize, 256usize, "sparse", true);
    primary_shift_and_selected_dense_256, primary_shift_and_selected_dense_256_competitive => (994; false, 62usize, 256usize, "dense", false);
    primary_shift_and_forced_dense_256, primary_shift_and_forced_dense_256_competitive => (995; false, 62usize, 256usize, "dense", true);
    primary_shift_and_selected_sparse_257, primary_shift_and_selected_sparse_257_competitive => (996; false, 62usize, 257usize, "sparse", false);
    primary_shift_and_forced_sparse_257, primary_shift_and_forced_sparse_257_competitive => (997; false, 62usize, 257usize, "sparse", true);
    primary_shift_and_selected_dense_257, primary_shift_and_selected_dense_257_competitive => (998; false, 62usize, 257usize, "dense", false);
    primary_shift_and_forced_dense_257, primary_shift_and_forced_dense_257_competitive => (999; false, 62usize, 257usize, "dense", true);
    primary_shift_and_selected_sparse_4096, primary_shift_and_selected_sparse_4096_competitive => (1000; false, 62usize, 4096usize, "sparse", false);
    primary_shift_and_forced_sparse_4096, primary_shift_and_forced_sparse_4096_competitive => (1001; false, 62usize, 4096usize, "sparse", true);
    primary_shift_and_selected_dense_4096, primary_shift_and_selected_dense_4096_competitive => (1002; false, 62usize, 4096usize, "dense", false);
    primary_shift_and_forced_dense_4096, primary_shift_and_forced_dense_4096_competitive => (1003; false, 62usize, 4096usize, "dense", true);
    primary_shift_and_selected_sparse_4097, primary_shift_and_selected_sparse_4097_competitive => (1004; false, 62usize, 4097usize, "sparse", false);
    primary_shift_and_forced_sparse_4097, primary_shift_and_forced_sparse_4097_competitive => (1005; false, 62usize, 4097usize, "sparse", true);
    primary_shift_and_selected_dense_4097, primary_shift_and_selected_dense_4097_competitive => (1006; false, 62usize, 4097usize, "dense", false);
    primary_shift_and_forced_dense_4097, primary_shift_and_forced_dense_4097_competitive => (1007; false, 62usize, 4097usize, "dense", true);
    primary_eager_dfa_selected_sparse_256, primary_eager_dfa_selected_sparse_256_competitive => (1008; false, 63usize, 256usize, "sparse", false);
    primary_eager_dfa_forced_sparse_256, primary_eager_dfa_forced_sparse_256_competitive => (1009; false, 63usize, 256usize, "sparse", true);
    primary_eager_dfa_selected_dense_256, primary_eager_dfa_selected_dense_256_competitive => (1010; false, 63usize, 256usize, "dense", false);
    primary_eager_dfa_forced_dense_256, primary_eager_dfa_forced_dense_256_competitive => (1011; false, 63usize, 256usize, "dense", true);
    primary_eager_dfa_selected_sparse_257, primary_eager_dfa_selected_sparse_257_competitive => (1012; false, 63usize, 257usize, "sparse", false);
    primary_eager_dfa_forced_sparse_257, primary_eager_dfa_forced_sparse_257_competitive => (1013; false, 63usize, 257usize, "sparse", true);
    primary_eager_dfa_selected_dense_257, primary_eager_dfa_selected_dense_257_competitive => (1014; false, 63usize, 257usize, "dense", false);
    primary_eager_dfa_forced_dense_257, primary_eager_dfa_forced_dense_257_competitive => (1015; false, 63usize, 257usize, "dense", true);
    primary_eager_dfa_selected_sparse_4096, primary_eager_dfa_selected_sparse_4096_competitive => (1016; false, 63usize, 4096usize, "sparse", false);
    primary_eager_dfa_forced_sparse_4096, primary_eager_dfa_forced_sparse_4096_competitive => (1017; false, 63usize, 4096usize, "sparse", true);
    primary_eager_dfa_selected_dense_4096, primary_eager_dfa_selected_dense_4096_competitive => (1018; false, 63usize, 4096usize, "dense", false);
    primary_eager_dfa_forced_dense_4096, primary_eager_dfa_forced_dense_4096_competitive => (1019; false, 63usize, 4096usize, "dense", true);
    primary_eager_dfa_selected_sparse_4097, primary_eager_dfa_selected_sparse_4097_competitive => (1020; false, 63usize, 4097usize, "sparse", false);
    primary_eager_dfa_forced_sparse_4097, primary_eager_dfa_forced_sparse_4097_competitive => (1021; false, 63usize, 4097usize, "sparse", true);
    primary_eager_dfa_selected_dense_4097, primary_eager_dfa_selected_dense_4097_competitive => (1022; false, 63usize, 4097usize, "dense", false);
    primary_eager_dfa_forced_dense_4097, primary_eager_dfa_forced_dense_4097_competitive => (1023; false, 63usize, 4097usize, "dense", true);
    primary_reverse_selected_sparse_256, primary_reverse_selected_sparse_256_competitive => (1024; false, 64usize, 256usize, "sparse", false);
    primary_reverse_forced_sparse_256, primary_reverse_forced_sparse_256_competitive => (1025; false, 64usize, 256usize, "sparse", true);
    primary_reverse_selected_dense_256, primary_reverse_selected_dense_256_competitive => (1026; false, 64usize, 256usize, "dense", false);
    primary_reverse_forced_dense_256, primary_reverse_forced_dense_256_competitive => (1027; false, 64usize, 256usize, "dense", true);
    primary_reverse_selected_sparse_257, primary_reverse_selected_sparse_257_competitive => (1028; false, 64usize, 257usize, "sparse", false);
    primary_reverse_forced_sparse_257, primary_reverse_forced_sparse_257_competitive => (1029; false, 64usize, 257usize, "sparse", true);
    primary_reverse_selected_dense_257, primary_reverse_selected_dense_257_competitive => (1030; false, 64usize, 257usize, "dense", false);
    primary_reverse_forced_dense_257, primary_reverse_forced_dense_257_competitive => (1031; false, 64usize, 257usize, "dense", true);
    primary_reverse_selected_sparse_4096, primary_reverse_selected_sparse_4096_competitive => (1032; false, 64usize, 4096usize, "sparse", false);
    primary_reverse_forced_sparse_4096, primary_reverse_forced_sparse_4096_competitive => (1033; false, 64usize, 4096usize, "sparse", true);
    primary_reverse_selected_dense_4096, primary_reverse_selected_dense_4096_competitive => (1034; false, 64usize, 4096usize, "dense", false);
    primary_reverse_forced_dense_4096, primary_reverse_forced_dense_4096_competitive => (1035; false, 64usize, 4096usize, "dense", true);
    primary_reverse_selected_sparse_4097, primary_reverse_selected_sparse_4097_competitive => (1036; false, 64usize, 4097usize, "sparse", false);
    primary_reverse_forced_sparse_4097, primary_reverse_forced_sparse_4097_competitive => (1037; false, 64usize, 4097usize, "sparse", true);
    primary_reverse_selected_dense_4097, primary_reverse_selected_dense_4097_competitive => (1038; false, 64usize, 4097usize, "dense", false);
    primary_reverse_forced_dense_4097, primary_reverse_forced_dense_4097_competitive => (1039; false, 64usize, 4097usize, "dense", true);
    primary_one_pass_selected_sparse_256, primary_one_pass_selected_sparse_256_competitive => (1040; false, 65usize, 256usize, "sparse", false);
    primary_one_pass_forced_sparse_256, primary_one_pass_forced_sparse_256_competitive => (1041; false, 65usize, 256usize, "sparse", true);
    primary_one_pass_selected_dense_256, primary_one_pass_selected_dense_256_competitive => (1042; false, 65usize, 256usize, "dense", false);
    primary_one_pass_forced_dense_256, primary_one_pass_forced_dense_256_competitive => (1043; false, 65usize, 256usize, "dense", true);
    primary_one_pass_selected_sparse_257, primary_one_pass_selected_sparse_257_competitive => (1044; false, 65usize, 257usize, "sparse", false);
    primary_one_pass_forced_sparse_257, primary_one_pass_forced_sparse_257_competitive => (1045; false, 65usize, 257usize, "sparse", true);
    primary_one_pass_selected_dense_257, primary_one_pass_selected_dense_257_competitive => (1046; false, 65usize, 257usize, "dense", false);
    primary_one_pass_forced_dense_257, primary_one_pass_forced_dense_257_competitive => (1047; false, 65usize, 257usize, "dense", true);
    primary_one_pass_selected_sparse_4096, primary_one_pass_selected_sparse_4096_competitive => (1048; false, 65usize, 4096usize, "sparse", false);
    primary_one_pass_forced_sparse_4096, primary_one_pass_forced_sparse_4096_competitive => (1049; false, 65usize, 4096usize, "sparse", true);
    primary_one_pass_selected_dense_4096, primary_one_pass_selected_dense_4096_competitive => (1050; false, 65usize, 4096usize, "dense", false);
    primary_one_pass_forced_dense_4096, primary_one_pass_forced_dense_4096_competitive => (1051; false, 65usize, 4096usize, "dense", true);
    primary_one_pass_selected_sparse_4097, primary_one_pass_selected_sparse_4097_competitive => (1052; false, 65usize, 4097usize, "sparse", false);
    primary_one_pass_forced_sparse_4097, primary_one_pass_forced_sparse_4097_competitive => (1053; false, 65usize, 4097usize, "sparse", true);
    primary_one_pass_selected_dense_4097, primary_one_pass_selected_dense_4097_competitive => (1054; false, 65usize, 4097usize, "dense", false);
    primary_one_pass_forced_dense_4097, primary_one_pass_forced_dense_4097_competitive => (1055; false, 65usize, 4097usize, "dense", true);
    primary_nfa_selected_sparse_256, primary_nfa_selected_sparse_256_competitive => (1056; false, 66usize, 256usize, "sparse", false);
    primary_nfa_forced_sparse_256, primary_nfa_forced_sparse_256_competitive => (1057; false, 66usize, 256usize, "sparse", true);
    primary_nfa_selected_dense_256, primary_nfa_selected_dense_256_competitive => (1058; false, 66usize, 256usize, "dense", false);
    primary_nfa_forced_dense_256, primary_nfa_forced_dense_256_competitive => (1059; false, 66usize, 256usize, "dense", true);
    primary_nfa_selected_sparse_257, primary_nfa_selected_sparse_257_competitive => (1060; false, 66usize, 257usize, "sparse", false);
    primary_nfa_forced_sparse_257, primary_nfa_forced_sparse_257_competitive => (1061; false, 66usize, 257usize, "sparse", true);
    primary_nfa_selected_dense_257, primary_nfa_selected_dense_257_competitive => (1062; false, 66usize, 257usize, "dense", false);
    primary_nfa_forced_dense_257, primary_nfa_forced_dense_257_competitive => (1063; false, 66usize, 257usize, "dense", true);
    primary_nfa_selected_sparse_4096, primary_nfa_selected_sparse_4096_competitive => (1064; false, 66usize, 4096usize, "sparse", false);
    primary_nfa_forced_sparse_4096, primary_nfa_forced_sparse_4096_competitive => (1065; false, 66usize, 4096usize, "sparse", true);
    primary_nfa_selected_dense_4096, primary_nfa_selected_dense_4096_competitive => (1066; false, 66usize, 4096usize, "dense", false);
    primary_nfa_forced_dense_4096, primary_nfa_forced_dense_4096_competitive => (1067; false, 66usize, 4096usize, "dense", true);
    primary_nfa_selected_sparse_4097, primary_nfa_selected_sparse_4097_competitive => (1068; false, 66usize, 4097usize, "sparse", false);
    primary_nfa_forced_sparse_4097, primary_nfa_forced_sparse_4097_competitive => (1069; false, 66usize, 4097usize, "sparse", true);
    primary_nfa_selected_dense_4097, primary_nfa_selected_dense_4097_competitive => (1070; false, 66usize, 4097usize, "dense", false);
    primary_nfa_forced_dense_4097, primary_nfa_forced_dense_4097_competitive => (1071; false, 66usize, 4097usize, "dense", true);
    primary_end_class_probe_selected_sparse_256, primary_end_class_probe_selected_sparse_256_competitive => (1072; false, 67usize, 256usize, "sparse", false);
    primary_end_class_probe_forced_sparse_256, primary_end_class_probe_forced_sparse_256_competitive => (1073; false, 67usize, 256usize, "sparse", true);
    primary_end_class_probe_selected_dense_256, primary_end_class_probe_selected_dense_256_competitive => (1074; false, 67usize, 256usize, "dense", false);
    primary_end_class_probe_forced_dense_256, primary_end_class_probe_forced_dense_256_competitive => (1075; false, 67usize, 256usize, "dense", true);
    primary_end_class_probe_selected_sparse_257, primary_end_class_probe_selected_sparse_257_competitive => (1076; false, 67usize, 257usize, "sparse", false);
    primary_end_class_probe_forced_sparse_257, primary_end_class_probe_forced_sparse_257_competitive => (1077; false, 67usize, 257usize, "sparse", true);
    primary_end_class_probe_selected_dense_257, primary_end_class_probe_selected_dense_257_competitive => (1078; false, 67usize, 257usize, "dense", false);
    primary_end_class_probe_forced_dense_257, primary_end_class_probe_forced_dense_257_competitive => (1079; false, 67usize, 257usize, "dense", true);
    primary_end_class_probe_selected_sparse_4096, primary_end_class_probe_selected_sparse_4096_competitive => (1080; false, 67usize, 4096usize, "sparse", false);
    primary_end_class_probe_forced_sparse_4096, primary_end_class_probe_forced_sparse_4096_competitive => (1081; false, 67usize, 4096usize, "sparse", true);
    primary_end_class_probe_selected_dense_4096, primary_end_class_probe_selected_dense_4096_competitive => (1082; false, 67usize, 4096usize, "dense", false);
    primary_end_class_probe_forced_dense_4096, primary_end_class_probe_forced_dense_4096_competitive => (1083; false, 67usize, 4096usize, "dense", true);
    primary_end_class_probe_selected_sparse_4097, primary_end_class_probe_selected_sparse_4097_competitive => (1084; false, 67usize, 4097usize, "sparse", false);
    primary_end_class_probe_forced_sparse_4097, primary_end_class_probe_forced_sparse_4097_competitive => (1085; false, 67usize, 4097usize, "sparse", true);
    primary_end_class_probe_selected_dense_4097, primary_end_class_probe_selected_dense_4097_competitive => (1086; false, 67usize, 4097usize, "dense", false);
    primary_end_class_probe_forced_dense_4097, primary_end_class_probe_forced_dense_4097_competitive => (1087; false, 67usize, 4097usize, "dense", true);
    primary_general_cps_selected_sparse_256, primary_general_cps_selected_sparse_256_competitive => (1088; false, 68usize, 256usize, "sparse", false);
    primary_general_cps_forced_sparse_256, primary_general_cps_forced_sparse_256_competitive => (1089; false, 68usize, 256usize, "sparse", true);
    primary_general_cps_selected_dense_256, primary_general_cps_selected_dense_256_competitive => (1090; false, 68usize, 256usize, "dense", false);
    primary_general_cps_forced_dense_256, primary_general_cps_forced_dense_256_competitive => (1091; false, 68usize, 256usize, "dense", true);
    primary_general_cps_selected_sparse_257, primary_general_cps_selected_sparse_257_competitive => (1092; false, 68usize, 257usize, "sparse", false);
    primary_general_cps_forced_sparse_257, primary_general_cps_forced_sparse_257_competitive => (1093; false, 68usize, 257usize, "sparse", true);
    primary_general_cps_selected_dense_257, primary_general_cps_selected_dense_257_competitive => (1094; false, 68usize, 257usize, "dense", false);
    primary_general_cps_forced_dense_257, primary_general_cps_forced_dense_257_competitive => (1095; false, 68usize, 257usize, "dense", true);
    primary_general_cps_selected_sparse_4096, primary_general_cps_selected_sparse_4096_competitive => (1096; false, 68usize, 4096usize, "sparse", false);
    primary_general_cps_forced_sparse_4096, primary_general_cps_forced_sparse_4096_competitive => (1097; false, 68usize, 4096usize, "sparse", true);
    primary_general_cps_selected_dense_4096, primary_general_cps_selected_dense_4096_competitive => (1098; false, 68usize, 4096usize, "dense", false);
    primary_general_cps_forced_dense_4096, primary_general_cps_forced_dense_4096_competitive => (1099; false, 68usize, 4096usize, "dense", true);
    primary_general_cps_selected_sparse_4097, primary_general_cps_selected_sparse_4097_competitive => (1100; false, 68usize, 4097usize, "sparse", false);
    primary_general_cps_forced_sparse_4097, primary_general_cps_forced_sparse_4097_competitive => (1101; false, 68usize, 4097usize, "sparse", true);
    primary_general_cps_selected_dense_4097, primary_general_cps_selected_dense_4097_competitive => (1102; false, 68usize, 4097usize, "dense", false);
    primary_general_cps_forced_dense_4097, primary_general_cps_forced_dense_4097_competitive => (1103; false, 68usize, 4097usize, "dense", true);
    core_is_match_dfa_one_pass_selected_sparse_256, core_is_match_dfa_one_pass_selected_sparse_256_competitive => (1104; false, 69usize, 256usize, "sparse", false);
    core_is_match_dfa_one_pass_forced_sparse_256, core_is_match_dfa_one_pass_forced_sparse_256_competitive => (1105; false, 69usize, 256usize, "sparse", true);
    core_is_match_dfa_one_pass_selected_dense_256, core_is_match_dfa_one_pass_selected_dense_256_competitive => (1106; false, 69usize, 256usize, "dense", false);
    core_is_match_dfa_one_pass_forced_dense_256, core_is_match_dfa_one_pass_forced_dense_256_competitive => (1107; false, 69usize, 256usize, "dense", true);
    core_is_match_dfa_one_pass_selected_sparse_257, core_is_match_dfa_one_pass_selected_sparse_257_competitive => (1108; false, 69usize, 257usize, "sparse", false);
    core_is_match_dfa_one_pass_forced_sparse_257, core_is_match_dfa_one_pass_forced_sparse_257_competitive => (1109; false, 69usize, 257usize, "sparse", true);
    core_is_match_dfa_one_pass_selected_dense_257, core_is_match_dfa_one_pass_selected_dense_257_competitive => (1110; false, 69usize, 257usize, "dense", false);
    core_is_match_dfa_one_pass_forced_dense_257, core_is_match_dfa_one_pass_forced_dense_257_competitive => (1111; false, 69usize, 257usize, "dense", true);
    core_is_match_dfa_one_pass_selected_sparse_4096, core_is_match_dfa_one_pass_selected_sparse_4096_competitive => (1112; false, 69usize, 4096usize, "sparse", false);
    core_is_match_dfa_one_pass_forced_sparse_4096, core_is_match_dfa_one_pass_forced_sparse_4096_competitive => (1113; false, 69usize, 4096usize, "sparse", true);
    core_is_match_dfa_one_pass_selected_dense_4096, core_is_match_dfa_one_pass_selected_dense_4096_competitive => (1114; false, 69usize, 4096usize, "dense", false);
    core_is_match_dfa_one_pass_forced_dense_4096, core_is_match_dfa_one_pass_forced_dense_4096_competitive => (1115; false, 69usize, 4096usize, "dense", true);
    core_is_match_dfa_one_pass_selected_sparse_4097, core_is_match_dfa_one_pass_selected_sparse_4097_competitive => (1116; false, 69usize, 4097usize, "sparse", false);
    core_is_match_dfa_one_pass_forced_sparse_4097, core_is_match_dfa_one_pass_forced_sparse_4097_competitive => (1117; false, 69usize, 4097usize, "sparse", true);
    core_is_match_dfa_one_pass_selected_dense_4097, core_is_match_dfa_one_pass_selected_dense_4097_competitive => (1118; false, 69usize, 4097usize, "dense", false);
    core_is_match_dfa_one_pass_forced_dense_4097, core_is_match_dfa_one_pass_forced_dense_4097_competitive => (1119; false, 69usize, 4097usize, "dense", true);
    core_find_one_pass_dfa_selected_sparse_256, core_find_one_pass_dfa_selected_sparse_256_competitive => (1120; false, 70usize, 256usize, "sparse", false);
    core_find_one_pass_dfa_forced_sparse_256, core_find_one_pass_dfa_forced_sparse_256_competitive => (1121; false, 70usize, 256usize, "sparse", true);
    core_find_one_pass_dfa_selected_dense_256, core_find_one_pass_dfa_selected_dense_256_competitive => (1122; false, 70usize, 256usize, "dense", false);
    core_find_one_pass_dfa_forced_dense_256, core_find_one_pass_dfa_forced_dense_256_competitive => (1123; false, 70usize, 256usize, "dense", true);
    core_find_one_pass_dfa_selected_sparse_257, core_find_one_pass_dfa_selected_sparse_257_competitive => (1124; false, 70usize, 257usize, "sparse", false);
    core_find_one_pass_dfa_forced_sparse_257, core_find_one_pass_dfa_forced_sparse_257_competitive => (1125; false, 70usize, 257usize, "sparse", true);
    core_find_one_pass_dfa_selected_dense_257, core_find_one_pass_dfa_selected_dense_257_competitive => (1126; false, 70usize, 257usize, "dense", false);
    core_find_one_pass_dfa_forced_dense_257, core_find_one_pass_dfa_forced_dense_257_competitive => (1127; false, 70usize, 257usize, "dense", true);
    core_find_one_pass_dfa_selected_sparse_4096, core_find_one_pass_dfa_selected_sparse_4096_competitive => (1128; false, 70usize, 4096usize, "sparse", false);
    core_find_one_pass_dfa_forced_sparse_4096, core_find_one_pass_dfa_forced_sparse_4096_competitive => (1129; false, 70usize, 4096usize, "sparse", true);
    core_find_one_pass_dfa_selected_dense_4096, core_find_one_pass_dfa_selected_dense_4096_competitive => (1130; false, 70usize, 4096usize, "dense", false);
    core_find_one_pass_dfa_forced_dense_4096, core_find_one_pass_dfa_forced_dense_4096_competitive => (1131; false, 70usize, 4096usize, "dense", true);
    core_find_one_pass_dfa_selected_sparse_4097, core_find_one_pass_dfa_selected_sparse_4097_competitive => (1132; false, 70usize, 4097usize, "sparse", false);
    core_find_one_pass_dfa_forced_sparse_4097, core_find_one_pass_dfa_forced_sparse_4097_competitive => (1133; false, 70usize, 4097usize, "sparse", true);
    core_find_one_pass_dfa_selected_dense_4097, core_find_one_pass_dfa_selected_dense_4097_competitive => (1134; false, 70usize, 4097usize, "dense", false);
    core_find_one_pass_dfa_forced_dense_4097, core_find_one_pass_dfa_forced_dense_4097_competitive => (1135; false, 70usize, 4097usize, "dense", true);
    core_captures_one_pass_replay_selected_sparse_256, core_captures_one_pass_replay_selected_sparse_256_competitive => (1136; false, 71usize, 256usize, "sparse", false);
    core_captures_one_pass_replay_forced_sparse_256, core_captures_one_pass_replay_forced_sparse_256_competitive => (1137; false, 71usize, 256usize, "sparse", true);
    core_captures_one_pass_replay_selected_dense_256, core_captures_one_pass_replay_selected_dense_256_competitive => (1138; false, 71usize, 256usize, "dense", false);
    core_captures_one_pass_replay_forced_dense_256, core_captures_one_pass_replay_forced_dense_256_competitive => (1139; false, 71usize, 256usize, "dense", true);
    core_captures_one_pass_replay_selected_sparse_257, core_captures_one_pass_replay_selected_sparse_257_competitive => (1140; false, 71usize, 257usize, "sparse", false);
    core_captures_one_pass_replay_forced_sparse_257, core_captures_one_pass_replay_forced_sparse_257_competitive => (1141; false, 71usize, 257usize, "sparse", true);
    core_captures_one_pass_replay_selected_dense_257, core_captures_one_pass_replay_selected_dense_257_competitive => (1142; false, 71usize, 257usize, "dense", false);
    core_captures_one_pass_replay_forced_dense_257, core_captures_one_pass_replay_forced_dense_257_competitive => (1143; false, 71usize, 257usize, "dense", true);
    core_captures_one_pass_replay_selected_sparse_4096, core_captures_one_pass_replay_selected_sparse_4096_competitive => (1144; false, 71usize, 4096usize, "sparse", false);
    core_captures_one_pass_replay_forced_sparse_4096, core_captures_one_pass_replay_forced_sparse_4096_competitive => (1145; false, 71usize, 4096usize, "sparse", true);
    core_captures_one_pass_replay_selected_dense_4096, core_captures_one_pass_replay_selected_dense_4096_competitive => (1146; false, 71usize, 4096usize, "dense", false);
    core_captures_one_pass_replay_forced_dense_4096, core_captures_one_pass_replay_forced_dense_4096_competitive => (1147; false, 71usize, 4096usize, "dense", true);
    core_captures_one_pass_replay_selected_sparse_4097, core_captures_one_pass_replay_selected_sparse_4097_competitive => (1148; false, 71usize, 4097usize, "sparse", false);
    core_captures_one_pass_replay_forced_sparse_4097, core_captures_one_pass_replay_forced_sparse_4097_competitive => (1149; false, 71usize, 4097usize, "sparse", true);
    core_captures_one_pass_replay_selected_dense_4097, core_captures_one_pass_replay_selected_dense_4097_competitive => (1150; false, 71usize, 4097usize, "dense", false);
    core_captures_one_pass_replay_forced_dense_4097, core_captures_one_pass_replay_forced_dense_4097_competitive => (1151; false, 71usize, 4097usize, "dense", true);
    literal_miss_bytes_selected_miss_256, literal_miss_bytes_selected_miss_256_competitive => (1152; true, 0usize, 256usize, "miss", false);
    literal_miss_bytes_forced_miss_256, literal_miss_bytes_forced_miss_256_competitive => (1153; true, 0usize, 256usize, "miss", true);
    literal_miss_bytes_selected_miss_257, literal_miss_bytes_selected_miss_257_competitive => (1154; true, 0usize, 257usize, "miss", false);
    literal_miss_bytes_forced_miss_257, literal_miss_bytes_forced_miss_257_competitive => (1155; true, 0usize, 257usize, "miss", true);
    literal_miss_bytes_selected_miss_4096, literal_miss_bytes_selected_miss_4096_competitive => (1156; true, 0usize, 4096usize, "miss", false);
    literal_miss_bytes_forced_miss_4096, literal_miss_bytes_forced_miss_4096_competitive => (1157; true, 0usize, 4096usize, "miss", true);
    literal_miss_bytes_selected_miss_4097, literal_miss_bytes_selected_miss_4097_competitive => (1158; true, 0usize, 4097usize, "miss", false);
    literal_miss_bytes_forced_miss_4097, literal_miss_bytes_forced_miss_4097_competitive => (1159; true, 0usize, 4097usize, "miss", true);
    literal_miss_foobar_selected_miss_256, literal_miss_foobar_selected_miss_256_competitive => (1160; true, 1usize, 256usize, "miss", false);
    literal_miss_foobar_forced_miss_256, literal_miss_foobar_forced_miss_256_competitive => (1161; true, 1usize, 256usize, "miss", true);
    literal_miss_foobar_selected_miss_257, literal_miss_foobar_selected_miss_257_competitive => (1162; true, 1usize, 257usize, "miss", false);
    literal_miss_foobar_forced_miss_257, literal_miss_foobar_forced_miss_257_competitive => (1163; true, 1usize, 257usize, "miss", true);
    literal_miss_foobar_selected_miss_4096, literal_miss_foobar_selected_miss_4096_competitive => (1164; true, 1usize, 4096usize, "miss", false);
    literal_miss_foobar_forced_miss_4096, literal_miss_foobar_forced_miss_4096_competitive => (1165; true, 1usize, 4096usize, "miss", true);
    literal_miss_foobar_selected_miss_4097, literal_miss_foobar_selected_miss_4097_competitive => (1166; true, 1usize, 4097usize, "miss", false);
    literal_miss_foobar_forced_miss_4097, literal_miss_foobar_forced_miss_4097_competitive => (1167; true, 1usize, 4097usize, "miss", true);
    literal_miss_qwerty_selected_miss_256, literal_miss_qwerty_selected_miss_256_competitive => (1168; true, 2usize, 256usize, "miss", false);
    literal_miss_qwerty_forced_miss_256, literal_miss_qwerty_forced_miss_256_competitive => (1169; true, 2usize, 256usize, "miss", true);
    literal_miss_qwerty_selected_miss_257, literal_miss_qwerty_selected_miss_257_competitive => (1170; true, 2usize, 257usize, "miss", false);
    literal_miss_qwerty_forced_miss_257, literal_miss_qwerty_forced_miss_257_competitive => (1171; true, 2usize, 257usize, "miss", true);
    literal_miss_qwerty_selected_miss_4096, literal_miss_qwerty_selected_miss_4096_competitive => (1172; true, 2usize, 4096usize, "miss", false);
    literal_miss_qwerty_forced_miss_4096, literal_miss_qwerty_forced_miss_4096_competitive => (1173; true, 2usize, 4096usize, "miss", true);
    literal_miss_qwerty_selected_miss_4097, literal_miss_qwerty_selected_miss_4097_competitive => (1174; true, 2usize, 4097usize, "miss", false);
    literal_miss_qwerty_forced_miss_4097, literal_miss_qwerty_forced_miss_4097_competitive => (1175; true, 2usize, 4097usize, "miss", true);
    literal_miss_repeated_selected_miss_256, literal_miss_repeated_selected_miss_256_competitive => (1176; true, 3usize, 256usize, "miss", false);
    literal_miss_repeated_forced_miss_256, literal_miss_repeated_forced_miss_256_competitive => (1177; true, 3usize, 256usize, "miss", true);
    literal_miss_repeated_selected_miss_257, literal_miss_repeated_selected_miss_257_competitive => (1178; true, 3usize, 257usize, "miss", false);
    literal_miss_repeated_forced_miss_257, literal_miss_repeated_forced_miss_257_competitive => (1179; true, 3usize, 257usize, "miss", true);
    literal_miss_repeated_selected_miss_4096, literal_miss_repeated_selected_miss_4096_competitive => (1180; true, 3usize, 4096usize, "miss", false);
    literal_miss_repeated_forced_miss_4096, literal_miss_repeated_forced_miss_4096_competitive => (1181; true, 3usize, 4096usize, "miss", true);
    literal_miss_repeated_selected_miss_4097, literal_miss_repeated_selected_miss_4097_competitive => (1182; true, 3usize, 4097usize, "miss", false);
    literal_miss_repeated_forced_miss_4097, literal_miss_repeated_forced_miss_4097_competitive => (1183; true, 3usize, 4097usize, "miss", true);
    literal_miss_short_selected_miss_256, literal_miss_short_selected_miss_256_competitive => (1184; true, 4usize, 256usize, "miss", false);
    literal_miss_short_forced_miss_256, literal_miss_short_forced_miss_256_competitive => (1185; true, 4usize, 256usize, "miss", true);
    literal_miss_short_selected_miss_257, literal_miss_short_selected_miss_257_competitive => (1186; true, 4usize, 257usize, "miss", false);
    literal_miss_short_forced_miss_257, literal_miss_short_forced_miss_257_competitive => (1187; true, 4usize, 257usize, "miss", true);
    literal_miss_short_selected_miss_4096, literal_miss_short_selected_miss_4096_competitive => (1188; true, 4usize, 4096usize, "miss", false);
    literal_miss_short_forced_miss_4096, literal_miss_short_forced_miss_4096_competitive => (1189; true, 4usize, 4096usize, "miss", true);
    literal_miss_short_selected_miss_4097, literal_miss_short_selected_miss_4097_competitive => (1190; true, 4usize, 4097usize, "miss", false);
    literal_miss_short_forced_miss_4097, literal_miss_short_forced_miss_4097_competitive => (1191; true, 4usize, 4097usize, "miss", true);
    literal_miss_long_selected_miss_256, literal_miss_long_selected_miss_256_competitive => (1192; true, 5usize, 256usize, "miss", false);
    literal_miss_long_forced_miss_256, literal_miss_long_forced_miss_256_competitive => (1193; true, 5usize, 256usize, "miss", true);
    literal_miss_long_selected_miss_257, literal_miss_long_selected_miss_257_competitive => (1194; true, 5usize, 257usize, "miss", false);
    literal_miss_long_forced_miss_257, literal_miss_long_forced_miss_257_competitive => (1195; true, 5usize, 257usize, "miss", true);
    literal_miss_long_selected_miss_4096, literal_miss_long_selected_miss_4096_competitive => (1196; true, 5usize, 4096usize, "miss", false);
    literal_miss_long_forced_miss_4096, literal_miss_long_forced_miss_4096_competitive => (1197; true, 5usize, 4096usize, "miss", true);
    literal_miss_long_selected_miss_4097, literal_miss_long_selected_miss_4097_competitive => (1198; true, 5usize, 4097usize, "miss", false);
    literal_miss_long_forced_miss_4097, literal_miss_long_forced_miss_4097_competitive => (1199; true, 5usize, 4097usize, "miss", true);
    literal_miss_unicode_selected_miss_256, literal_miss_unicode_selected_miss_256_competitive => (1200; true, 6usize, 256usize, "miss", false);
    literal_miss_unicode_forced_miss_256, literal_miss_unicode_forced_miss_256_competitive => (1201; true, 6usize, 256usize, "miss", true);
    literal_miss_unicode_selected_miss_257, literal_miss_unicode_selected_miss_257_competitive => (1202; true, 6usize, 257usize, "miss", false);
    literal_miss_unicode_forced_miss_257, literal_miss_unicode_forced_miss_257_competitive => (1203; true, 6usize, 257usize, "miss", true);
    literal_miss_unicode_selected_miss_4096, literal_miss_unicode_selected_miss_4096_competitive => (1204; true, 6usize, 4096usize, "miss", false);
    literal_miss_unicode_forced_miss_4096, literal_miss_unicode_forced_miss_4096_competitive => (1205; true, 6usize, 4096usize, "miss", true);
    literal_miss_unicode_selected_miss_4097, literal_miss_unicode_selected_miss_4097_competitive => (1206; true, 6usize, 4097usize, "miss", false);
    literal_miss_unicode_forced_miss_4097, literal_miss_unicode_forced_miss_4097_competitive => (1207; true, 6usize, 4097usize, "miss", true);
);
