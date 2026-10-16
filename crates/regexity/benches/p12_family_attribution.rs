#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::panic,
    clippy::unwrap_used,
    reason = "benchmark harness"
)]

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
// `(?:alpha|bravo|charlie)` above is case-sensitive, so `literal_run`'s
// preconditions (non-folded literal text) also match it and `LiteralRun`
// -- already correctly calibrated earlier this session, and offered
// first -- wins the selection outright; that fixture's measured cost
// never actually exercises `PrimaryBody::LiteralSet`'s own code path.
// `literal_run`'s `literal()` helper explicitly requires `!folded`, so a
// case-insensitive pure literal alternation is excluded from `LiteralRun`
// and free to let `LiteralSet` win on its own merits instead.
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
        while text.len() + case.sample.len() + 1 <= len {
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

fn main() {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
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
            if format!("{forced_backend:?}") != target {
                panic!(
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
            }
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
        "selected" => (case.selected)(std::hint::black_box(&text)),
        "forced" => (case.forced)(std::hint::black_box(&text)),
        other => panic!("unknown variant `{other}`"),
    };
    if regime == InputRegime::Miss {
        assert_eq!(got, 0, "{} matches the miss background", case.name);
    }
    if args.get(4).is_some_and(|arg| arg == "--check") {
        let selected = (case.selected)(std::hint::black_box(&text));
        let forced = (case.forced)(std::hint::black_box(&text));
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
