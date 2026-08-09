#![allow(missing_docs, reason = "test code")]

use std::sync::OnceLock;

use regexity::{
    FixedFieldBranch, FixedFieldPiece, Regex, count_fixed_field_sequence,
    count_fixed_opener_field_sequences, regex,
};

const OPTIONAL_SPACES: FixedFieldPiece = FixedFieldPiece::Run {
    ascii_mask: 1 << b' ',
    ascii_only: true,
    min: 0,
    max: 2,
    predicate: |ch| ch == ' ',
};
const UPPERCASE_FIELD: FixedFieldPiece = FixedFieldPiece::Run {
    ascii_mask: ((1 << 26) - 1) << b'A',
    ascii_only: true,
    min: 1,
    max: 4,
    predicate: |ch| ch.is_ascii_uppercase(),
};

static HP_BUILD: &[FixedFieldPiece] = &[
    FixedFieldPiece::Literal(b";"),
    OPTIONAL_SPACES,
    FixedFieldPiece::Literal(b"HP "),
    UPPERCASE_FIELD,
    FixedFieldPiece::Literal(b" Build"),
];
static HP_END: &[FixedFieldPiece] = &[
    FixedFieldPiece::Literal(b";"),
    OPTIONAL_SPACES,
    FixedFieldPiece::Literal(b"HP "),
    UPPERCASE_FIELD,
    FixedFieldPiece::Literal(b") End"),
];
static ZX_DONE: &[FixedFieldPiece] = &[
    FixedFieldPiece::Literal(b";"),
    OPTIONAL_SPACES,
    FixedFieldPiece::Literal(b"ZX "),
    UPPERCASE_FIELD,
    FixedFieldPiece::Literal(b" Done"),
];
static CLASS_ONLY: &[FixedFieldPiece] = &[FixedFieldPiece::Literal(b";"), UPPERCASE_FIELD];

#[test]
fn fixed_field_backtracking_preserves_overlapping_and_unicode_suffixes() {
    const UNICODE_FIELD: FixedFieldPiece = FixedFieldPiece::Run {
        ascii_mask: ((1 << 26) - 1) << b'A',
        ascii_only: false,
        min: 1,
        max: 4,
        predicate: |ch| ch.is_ascii_uppercase() || ch == '\u{e9}',
    };
    static DISJOINT: &[FixedFieldPiece] = &[
        FixedFieldPiece::Literal(b";"),
        UPPERCASE_FIELD,
        FixedFieldPiece::Literal(b" Build"),
    ];
    static OVERLAP: &[FixedFieldPiece] = &[
        FixedFieldPiece::Literal(b";"),
        UPPERCASE_FIELD,
        FixedFieldPiece::Literal(b"AB"),
    ];
    static EMPTY_LITERAL: &[FixedFieldPiece] = &[
        FixedFieldPiece::Literal(b";"),
        UPPERCASE_FIELD,
        FixedFieldPiece::Literal(b""),
        FixedFieldPiece::Literal(b"AB"),
    ];
    static UNICODE: &[FixedFieldPiece] = &[
        FixedFieldPiece::Literal(b";"),
        UNICODE_FIELD,
        FixedFieldPiece::Literal(b" Build"),
    ];
    static HIGH_SUFFIX: &[FixedFieldPiece] = &[
        FixedFieldPiece::Literal(b";"),
        UNICODE_FIELD,
        FixedFieldPiece::Literal(b"\xc3\xa9"),
    ];
    static TWO_RUNS: &[FixedFieldPiece] = &[
        FixedFieldPiece::Literal(b";"),
        UPPERCASE_FIELD,
        UPPERCASE_FIELD,
        FixedFieldPiece::Literal(b"Z"),
    ];
    static NARROW: &[FixedFieldPiece] = &[
        FixedFieldPiece::Literal(b";"),
        FixedFieldPiece::Run {
            ascii_mask: (1 << b'A') | (1 << b'B'),
            ascii_only: true,
            min: 1,
            max: 4,
            predicate: |ch| matches!(ch, 'A' | 'B'),
        },
        FixedFieldPiece::Literal(b" Build"),
    ];
    static NULLABLE: &[FixedFieldPiece] = &[
        FixedFieldPiece::Literal(b";"),
        FixedFieldPiece::Run {
            ascii_mask: ((1 << 25) - 1) << b'A',
            ascii_only: true,
            min: 0,
            max: 4,
            predicate: |ch| matches!(ch, 'A'..='Y'),
        },
        FixedFieldPiece::Literal(b"Z"),
    ];
    for (pieces, pattern, sample) in [
        (DISJOINT, r";[A-Z]{1,4} Build", ";AAAA Build"),
        (OVERLAP, r";[A-Z]{1,4}AB", ";AAAAB"),
        (EMPTY_LITERAL, r";[A-Z]{1,4}(?:)AB", ";AAAAB"),
        (UNICODE, r";[A-Zé]{1,4} Build", ";Aé Build"),
        (HIGH_SUFFIX, r";[A-Zé]{1,4}é", ";Aé"),
        (TWO_RUNS, r";[A-Z]{1,4}[A-Z]{1,4}Z", ";ABZ"),
        (NARROW, r";[AB]{1,4} Build", ";ABAB Build"),
        (NULLABLE, r";[A-Y]{0,4}Z", ";Z"),
    ] {
        let branches = [FixedFieldBranch {
            pieces,
            anchor_piece: 0,
        }];
        let reference = regex::bytes::Regex::new(pattern).unwrap();
        assert_eq!(reference.find_iter(sample.as_bytes()).count(), 1);
        for bytes in [
            b";;;".to_vec(),
            b";AAAAA Build;AAAA Build".to_vec(),
            b";AAAAAB;AAAAB".to_vec(),
            ";ééééé Build;ééé Build".as_bytes().to_vec(),
            b"\xff;;;;;AAAA Build\x80;AAAAB".to_vec(),
            [b";;;;".as_slice(), sample.as_bytes(), b";;;;;"].concat(),
            [
                b";".repeat(4096),
                sample.as_bytes().to_vec(),
                b";".repeat(4096),
            ]
            .concat(),
        ] {
            assert_eq!(
                count_fixed_opener_field_sequences(&bytes, b";", &branches, &OnceLock::new()),
                reference.find_iter(&bytes).count(),
                "{pattern} on {bytes:?}"
            );
            assert_eq!(
                count_fixed_field_sequence(&bytes, b";", &pieces[1..], &OnceLock::new()),
                reference.find_iter(&bytes).count(),
                "{pattern} on {bytes:?}"
            );
        }
    }
}

#[test]
fn shared_opener_required_guard_preserves_failed_and_later_accepted_branches() {
    for (pieces, pattern, haystacks) in [
        (
            [HP_BUILD, HP_END],
            r"; {0,2}HP ([A-Z]{1,4})(?: Build|\) End)",
            &[
                "".as_bytes(),
                b";;;~~~~;;;",
                b";;;; HP A Build;  HP B) End",
                b"; HP A Build;;;;",
                b"; HP / Build;;;;",
                b"; HP A Build; HP / Build;;;;",
                b"\xff;;;;;HP A Build\x80;;; HP B) End",
                b";\xff;;;; HP A Build",
            ][..],
        ),
        (
            [HP_BUILD, ZX_DONE],
            r"; {0,2}(?:HP ([A-Z]{1,4}) Build|ZX ([A-Z]{1,4}) Done)",
            &[
                b";;;~~~~;;;".as_slice(),
                b";;;;; ZX A Done",
                b"; HP / Build;;;; ZX A Done",
                b";ZX A Done;HP B Build",
            ][..],
        ),
        (
            [HP_BUILD, CLASS_ONLY],
            r"; {0,2}HP ([A-Z]{1,4}) Build|;[A-Z]{1,4}",
            &[b";;;~~~~;;;".as_slice(), b";;;;;A", b";A;; HP B Build;;;C"][..],
        ),
    ] {
        let branches = pieces.map(|pieces| FixedFieldBranch {
            pieces,
            anchor_piece: 0,
        });
        let reference = regex::bytes::Regex::new(pattern).unwrap();
        for &bytes in haystacks {
            assert_eq!(
                count_fixed_opener_field_sequences(bytes, b";", &branches, &OnceLock::new()),
                reference.find_iter(bytes).count(),
                "{pattern} on {bytes:?}"
            );
        }
    }
}

regex!(
    ColonIdentifier,
    r":([A-Za-z][A-Za-z0-9_]*)|\*",
    dialect = Rust
);
regex!(
    Options,
    r"(\$[-a-zA-Z0-9_]+|--[-a-zA-Z0-9_]+)",
    dialect = Rust
);
regex!(
    Jwt,
    r"eyJ[A-Za-z0-9_-]{20,}\.[A-Za-z0-9_-]{20,}\.[A-Za-z0-9_-]{20,}",
    dialect = Python
);
regex!(Version, r"-[0-9]+-g[0-9a-f]{7,}", dialect = Go);
regex!(
    OutsideDiff,
    r"<summary>⚠️ Outside diff range comments \(\d+\)</summary>",
    dialect = Python
);
regex!(
    Nitpick,
    r"<summary>🧹 Nitpick comments \(\d+\)</summary>",
    dialect = Python
);
regex!(DollarDigits, r"\$\d+\$", dialect = Go);
regex!(CssClass, r"\.([A-Za-z_][A-Za-z0-9_-]*)", dialect = Go);
regex!(
    SphinxRole,
    r":([A-Za-z0-9_:.+-]+):`([^`]+)`",
    dialect = Rust
);
regex!(FileContext, r"//\s*FILE-CONTEXT", dialect = Rust);
regex!(FromLiteral, r"--from-literal=([^=]+)=(\S+)", dialect = Go);
regex!(
    WakapiProvider,
    r"WAKAPI_OIDC_PROVIDERS_(\d+)_([A-Z_]+)",
    dialect = Go
);
regex!(
    GitlabToken,
    r"glcbt-[0-9a-zA-Z]{1,5}_[0-9a-zA-Z_-]{20}",
    dialect = Go
);
regex!(TimeRecord, r"Time:\s+(\d{4}-\d{2}-\d{2}\S+)", dialect = Go);
regex!(
    PartUuid,
    r"PARTUUID=([0-9A-Fa-f]{8}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{12})",
    dialect = Python
);
regex!(
    StepReference,
    r"\$\{steps\.([a-zA-Z0-9_-]+)\.([a-zA-Z0-9_]+)\}",
    dialect = Go
);
regex!(
    InfoRecord,
    r"INFO\s+(\d{2})-(\d{2})\s+(\d{2}:\d{2}:\d{2})",
    dialect = Python
);
regex!(MaliGpu, r"mali[-_]([a-z]\d+)", dialect = Go);
regex!(
    SlackRelease,
    r"notify slack channel (?P<channel>[A-Z0-9]+) about the latest release in (?P<owner>[A-Za-z0-9_.-]+)/(?P<repo>[A-Za-z0-9_.-]+) with marker (?P<marker>\S+)",
    dialect = Python
);
regex!(
    ReadIssue,
    r"read github issue (?P<owner>[A-Za-z0-9_.-]+)/(?P<repo>[A-Za-z0-9_.-]+)#(?P<num>\d+)",
    dialect = Python
);
regex!(
    CreateIssue,
    r"create a github issue in (?P<owner>[A-Za-z0-9_.-]+)/(?P<repo>[A-Za-z0-9_.-]+) titled",
    dialect = Python
);
regex!(
    CustomerTool,
    r"call\s+the\s+\w+\s+tool\s+with\s+customer_id\s*=",
    dialect = Python
);
regex!(
    SpecsRecord,
    r"Ran (?P<runCount>[\d]+) of (?P<testCount>[\d]+) Specs? in [\d]+\.[\d]+ seconds",
    dialect = Go
);
regex!(
    StoredPages,
    r"Pages\s+stored\s+in\s+compressor:\s*(\d+)\.",
    dialect = Go
);
regex!(
    FileBackedPages,
    r"File-backed\s+pages:\s*(\d+)\.",
    dialect = Go
);
regex!(
    ConstHookStore,
    r"const\s+\w+\s*=\s*(use\w+Store)\s*\(",
    dialect = Rust
);
regex!(
    ConstHook,
    r"const\s+[^=]+=\s*(use[A-Z]\w+)\s*\(",
    dialect = Rust
);
regex!(
    CapturedConstHookStore,
    r"const\s+(\w+)\s*=\s*(use\w+Store)\s*\(",
    dialect = Rust
);
regex!(
    SystemMemory,
    r#""In use system memory"\s*=\s*(\d+)"#,
    dialect = Go
);
regex!(VramBytes, r#""vramUsedBytes"\s*=\s*(\d+)"#, dialect = Go);
regex!(
    VidMemory,
    r#""In use vid memory"\s*=\s*(\d+)"#,
    dialect = Go
);
regex!(SwitchPipe, r"switch[^\n]*[^|]\|[^|]\s*\w", dialect = Go);
regex!(OnHandler, r"on:?[\w-]+\s*=\s*\{\s*(\w+)", dialect = Go);
regex!(PragmaKey, r"PRAGMA\s*key\s*=", dialect = Python);
regex!(SendRecord, r"send\s*\[\s*(\S+)\s+(\d+)\s*\]", dialect = Go);
regex!(
    TimeInAssignment,
    r#"TimeIn\s*=\s*"([^"]*)""#,
    dialect = Rust
);
regex!(
    TimeOutAssignment,
    r#"TimeOut\s*=\s*"([^"]*)""#,
    dialect = Rust
);
regex!(ScopeAssignment, r#"scope\s*=\s*"([^"]*)""#, dialect = Rust);
regex!(
    HrefAssignment,
    r#"href\s*=\s*['"]?([^'"> ]+)"#,
    dialect = Python
);
regex!(ToolAssignment, r#"tool\s*=>\s*"([^"]+)""#, dialect = Rust);
regex!(PathAssignment, r#"path\s*:\s*\"([^\"]+)\""#, dialect = Rust);
regex!(
    DofileCall,
    r#"dofile\s*\(\s*['"]([^'"]+)['"]\s*\)"#,
    dialect = Python
);
regex!(
    RequireCall,
    r#"require\s*\(\s*['"]([^'"]+)['"]\s*\)"#,
    dialect = Python
);
regex!(SourceAssignment, r"source\s*=\s*(\S+)", dialect = Go);
regex!(Return200, r"return\s+200", dialect = Rust);
regex!(
    BasePathAssignment,
    r#"basePath\s*\+\s*["']([^"']+)["']"#,
    dialect = Rust
);
regex!(
    LogoFileAssignment,
    r#"logoFile\s*=\s*(?:"|')([^"']+)(?:"|')"#,
    dialect = Rust
);

fn assert_parity<R: Regex>(regex: &R, pattern: &'static str, haystack: &str) {
    static COLON: OnceLock<regex::Regex> = OnceLock::new();
    static OPTIONS: OnceLock<regex::Regex> = OnceLock::new();
    static JWT: OnceLock<regex::Regex> = OnceLock::new();
    static VERSION: OnceLock<regex::Regex> = OnceLock::new();
    let reference = match pattern {
        r":([A-Za-z][A-Za-z0-9_]*)|\*" => COLON.get_or_init(|| regex::Regex::new(pattern).unwrap()),
        r"(\$[-a-zA-Z0-9_]+|--[-a-zA-Z0-9_]+)" => {
            OPTIONS.get_or_init(|| regex::Regex::new(pattern).unwrap())
        }

        r"eyJ[A-Za-z0-9_-]{20,}\.[A-Za-z0-9_-]{20,}\.[A-Za-z0-9_-]{20,}" => {
            JWT.get_or_init(|| regex::Regex::new(pattern).unwrap())
        }
        _ => VERSION.get_or_init(|| regex::Regex::new(pattern).unwrap()),
    };
    assert_eq!(
        regex.count(haystack),
        reference.find_iter(haystack).count(),
        "{pattern} on {haystack:?}"
    );
}

fn assert_reference_count(regex: &impl Regex<str>, pattern: &str, haystack: &str) {
    let reference = regex::Regex::new(pattern).unwrap();
    assert_eq!(
        regex.count(haystack),
        reference.find_iter(haystack).count(),
        "{pattern:?} on {haystack:?}"
    );
}

#[test]
fn all_forms_bounds_and_adjacent_matches_are_exact() {
    const COLON: &str = r":([A-Za-z][A-Za-z0-9_]*)|\*";
    const OPTIONS: &str = r"(\$[-a-zA-Z0-9_]+|--[-a-zA-Z0-9_]+)";
    const JWT: &str = r"eyJ[A-Za-z0-9_-]{20,}\.[A-Za-z0-9_-]{20,}\.[A-Za-z0-9_-]{20,}";
    const VERSION: &str = r"-[0-9]+-g[0-9a-f]{7,}";

    for haystack in [
        "", ":a", ":Name_1", ":9bad", ":", "*", "**", ":a:b", ":a*:b",
    ] {
        assert_parity(&ColonIdentifier, COLON, haystack);
    }
    for haystack in [
        "$a",
        "$-A_9",
        "$",
        "--flag",
        "---",
        "--a--b",
        "$a--b",
        "x--flag$next",
    ] {
        assert_parity(&Options, OPTIONS, haystack);
    }
    let field20 = "a".repeat(20);
    for haystack in [
        format!("eyJ{field20}.{field20}.{field20}"),
        format!("eyJ{}.{field20}.{field20}", "a".repeat(19)),
        format!("eyJ{field20}.{}.{field20}", "b".repeat(19)),
        format!("eyJ{field20}.{field20}.{}", "c".repeat(19)),
        format!("eyJ{field20}.{field20}.{field20}eyJ{field20}.{field20}.{field20}"),
    ] {
        assert_parity(&Jwt, JWT, &haystack);
    }
    for haystack in [
        "-1-g0123456",
        "-123-gdeadbee",
        "-0-gabcdef0-2-g1234567",
        "-g1234567",
        "-1-g123456",
        "-١-g1234567",
    ] {
        assert_parity(&Version, VERSION, haystack);
    }
}

#[test]
fn malformed_dense_candidates_and_prose_match_reference() {
    let cases = [
        ":9".repeat(64 * 1024),
        "-- ".repeat(64 * 1024),
        "eyJshort.short.short ".repeat(32 * 1024),
        "-x-gzzzzzzz ".repeat(32 * 1024),
        "ordinary Unicode prose 世界 ".repeat(32 * 1024),
    ];
    for haystack in &cases {
        assert_parity(&ColonIdentifier, r":([A-Za-z][A-Za-z0-9_]*)|\*", haystack);
        assert_parity(&Options, r"(\$[-a-zA-Z0-9_]+|--[-a-zA-Z0-9_]+)", haystack);
        assert_parity(
            &Jwt,
            r"eyJ[A-Za-z0-9_-]{20,}\.[A-Za-z0-9_-]{20,}\.[A-Za-z0-9_-]{20,}",
            haystack,
        );
        assert_parity(&Version, r"-[0-9]+-g[0-9a-f]{7,}", haystack);
    }
    let alternating = "-0-0-0-g0-g000000 ".repeat(32 * 1024);
    assert_parity(&Version, r"-[0-9]+-g[0-9a-f]{7,}", &alternating);
}

#[test]
fn randomized_candidate_streams_match_reference() {
    let alphabet = [
        ":a", ":9", "*", "$x", "--y", "eyJ", ".abc", "-1-g", "deadbee", " ", "世界",
    ];
    let mut state = 0x510e_527fu32;
    for _ in 0..512 {
        let mut haystack = String::new();
        for _ in 0..16 {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            haystack.push_str(alphabet[(state as usize) % alphabet.len()]);
        }
        assert_parity(&ColonIdentifier, r":([A-Za-z][A-Za-z0-9_]*)|\*", &haystack);
        assert_parity(&Options, r"(\$[-a-zA-Z0-9_]+|--[-a-zA-Z0-9_]+)", &haystack);
        assert_parity(
            &Jwt,
            r"eyJ[A-Za-z0-9_-]{20,}\.[A-Za-z0-9_-]{20,}\.[A-Za-z0-9_-]{20,}",
            &haystack,
        );
        assert_parity(&Version, r"-[0-9]+-g[0-9a-f]{7,}", &haystack);
    }
}

#[test]
fn captures_remain_generic() {
    assert_eq!(
        ColonIdentifier
            .captures(":Name_1")
            .and_then(|captures| captures.get(1))
            .map(|matched| matched.as_str()),
        Some("Name_1")
    );
    assert_eq!(
        Options
            .captures("--flag")
            .and_then(|captures| captures.get(1))
            .map(|matched| matched.as_str()),
        Some("--flag")
    );
}

fn assert_count_matches_find<R: Regex>(regex: &R, haystack: &str) {
    assert_eq!(regex.count(haystack), regex.find_iter(haystack).count());
}

#[test]
fn unicode_literals_runs_closers_and_whitespace_match_find() {
    for haystack in [
        "<summary>⚠️ Outside diff range comments (12)</summary>",
        "<summary>⚠️ Outside diff range comments (１２)</summary>",
        "<summary>⚠️ Outside diff range comments ()</summary>",
        "<summary>🧹 Nitpick comments (7)</summary><summary>🧹 Nitpick comments (8)</summary>",
    ] {
        assert_count_matches_find(&OutsideDiff, haystack);
        assert_count_matches_find(&Nitpick, haystack);
    }
    for haystack in ["$1$", "$123$$45$", "$١$", "$$", "$12"] {
        assert_count_matches_find(&DollarDigits, haystack);
    }
    for haystack in [".name", "._private-1", ".9bad", "..valid", ".é"] {
        assert_count_matches_find(&CssClass, haystack);
    }
    for haystack in [
        ":role:`body`",
        ":domain:role:`Unicode 世界`",
        ":a::`body`",
        ":bad:`unterminated",
        ":x:`one`:y:`two`",
    ] {
        assert_count_matches_find(&SphinxRole, haystack);
    }
    for haystack in [
        "//FILE-CONTEXT",
        "// \tFILE-CONTEXT",
        "//\u{2003}FILE-CONTEXT",
        "//\nFILE-CONTEXT",
        "/ FILE-CONTEXT",
    ] {
        assert_count_matches_find(&FileContext, haystack);
    }
}

#[test]
fn fixed_opener_target_captures_remain_generic() {
    assert_eq!(
        CssClass
            .captures(".component-name")
            .and_then(|captures| captures.get(1))
            .map(|matched| matched.as_str()),
        Some("component-name")
    );
    let captures = SphinxRole.captures(":domain:role:`body text`").unwrap();
    assert_eq!(captures.get(1).unwrap().as_str(), "domain:role");
    assert_eq!(captures.get(2).unwrap().as_str(), "body text");
    let captures = WakapiProvider
        .captures("WAKAPI_OIDC_PROVIDERS_12_GOOGLE_")
        .unwrap();
    assert_eq!(captures.get(1).unwrap().as_str(), "12");
    assert_eq!(captures.get(2).unwrap().as_str(), "GOOGLE_");
    let captures = StepReference.captures("${steps.build.output_2}").unwrap();
    assert_eq!(captures.get(1).unwrap().as_str(), "build");
    assert_eq!(captures.get(2).unwrap().as_str(), "output_2");
    let captures = InfoRecord.captures("INFO 08-31 04:05:59").unwrap();
    assert_eq!(captures.get(1).unwrap().as_str(), "08");
    assert_eq!(captures.get(2).unwrap().as_str(), "31");
    assert_eq!(captures.get(3).unwrap().as_str(), "04:05:59");
    let captures = SlackRelease
        .captures(
            "notify slack channel RELEASES about the latest release in owner/repo with marker v1",
        )
        .unwrap();
    assert_eq!(captures.name("channel").unwrap().as_str(), "RELEASES");
    assert_eq!(captures.name("owner").unwrap().as_str(), "owner");
    assert_eq!(captures.name("repo").unwrap().as_str(), "repo");
    assert_eq!(captures.name("marker").unwrap().as_str(), "v1");
    let captures = ReadIssue
        .captures("read github issue owner/repo#１２")
        .unwrap();
    assert_eq!(captures.name("owner").unwrap().as_str(), "owner");
    assert_eq!(captures.name("repo").unwrap().as_str(), "repo");
    assert_eq!(captures.name("num").unwrap().as_str(), "１２");
}

#[test]
fn internal_anchor_candidates_do_not_hide_an_earlier_match_start() {
    const PATTERN: &str = r"--from-literal=([^=]+)=(\S+)";
    let reference = regex::Regex::new(PATTERN).unwrap();
    for haystack in [
        PATTERN,
        "--from-literal=name=value",
        "--from-literal=a=b--from-literal=c=d",
        "prefix --from-literal=(x=y",
        "--from-literal=abc",
        "--from-literal==value",
        "--from-literal=name=",
        "=--from-literal=abc",
        "--from-literal=a b=c",
    ] {
        assert_eq!(
            FromLiteral.count(haystack),
            reference.find_iter(haystack).count(),
            "{haystack:?}"
        );
    }
}

fn assert_field_sequence_parity<R: Regex>(regex: &R, haystack: &str) {
    assert_eq!(
        regex.count(haystack),
        regex.find_iter(haystack).count(),
        "{haystack:?}"
    );
}

regex!(
    IdeosRecord,
    r"; {0,2}(?:Ideos |IDEOS )([^;/]{1,50}\s{0,5}|\s{0,5})Build",
    dialect = Rust
);
regex!(
    AsciiIdeosRecord,
    r"; {0,2}(?:Ideos |IDEOS )([A-Za-z0-9 _.-]{1,50}[ \t]{0,5}|[ \t]{0,5})Build",
    dialect = Rust
);
regex!(SuffixRetry, r";A[abBD]{2,4}(?:B|CE)D", dialect = Rust);
regex!(
    SharedFirstByte,
    r"(?:;A|;B)[ab]{1,4}(?:END|DONED)",
    dialect = Rust
);
regex!(
    DifferentFirstByte,
    r"(?:;A|:B)[ab]{1,4}(?:END|DONED)",
    dialect = Rust
);
regex!(UnicodeOpener, r"é[ab]{1,50}(?:END|DONED)", dialect = Rust);
regex!(
    PartialSharedOpener,
    r"(?:;AA|;BC)[ab]{1,4}(?:END|DONED)",
    dialect = Rust
);
regex!(UnboundedSuffixRetry, r";A[abBD]+(?:B|CE)D", dialect = Rust);
regex!(
    BoundedBranchPriority,
    r";([abEND]{1,3}|[abEND]{1,6})END",
    dialect = Rust
);
regex!(
    UnicodeLongOpener,
    r"é界[ab]{1,50}(?:END|DONED)",
    dialect = Rust
);

pub(crate) fn suffix_opener_string_screens() -> usize {
    fn check<R: Regex>(matcher: R, samples: &[String]) -> usize {
        let reference = regex::Regex::new(matcher.as_str()).unwrap();
        for text in samples {
            let expected: Vec<_> = reference
                .find_iter(text)
                .map(|m| (m.start(), m.end()))
                .collect();
            assert_eq!(matcher.count(text), expected.len(), "{text:?}");
            assert_eq!(matcher.is_match(text), !expected.is_empty(), "{text:?}");
            let actual: Vec<_> = matcher
                .find_iter(text)
                .map(|m| (m.start(), m.end()))
                .collect();
            assert_eq!(actual, expected, "{text:?}");
            let expected: Vec<Vec<_>> = reference
                .captures_iter(text)
                .map(|caps| {
                    (0..reference.captures_len())
                        .map(|group| caps.get(group).map(|m| (m.start(), m.end())))
                        .collect()
                })
                .collect();
            let actual: Vec<Vec<_>> = matcher
                .captures_iter(text)
                .map(|caps| {
                    (0..reference.captures_len())
                        .map(|group| caps.get(group).map(|m| (m.start(), m.end())))
                        .collect()
                })
                .collect();
            assert_eq!(actual, expected, "{text:?}");
        }
        samples.len()
    }

    let alphabet = [
        ";", " ", "Ideos ", "IDEOS ", "a", "Build", "é", "/", "\u{2003}",
    ];
    let mut samples = Vec::new();
    for length in 0..=4 {
        for mut index in 0..alphabet.len().pow(length) {
            let mut text = String::new();
            for _ in 0..length {
                text.push_str(alphabet[index % alphabet.len()]);
                index /= alphabet.len();
            }
            samples.push(text);
        }
    }
    for text in [
        ";ABDBBD",
        ";ABDBBD;AaBBD",
        ";AaEND;BbDONED",
        ":BbDONED;AaEND",
        "éaENDébDONED",
        ";AaEND;BbDONED;AAaEND;BCbDONED",
        ":BbDONED;AaEND;aENDEND",
        "éaENDébDONEDé界aENDé界bDONED",
        "Build; Ideos abcBuildBuild",
        "; Ideos abcBuild; IDEOS Build",
        "; Ideos /Build; IDEOS aBuild",
        "; IDEOS \u{2003}Build",
        ";   Ideos aBuild",
        "\0Buildé; IDEOS éBuild",
    ] {
        samples.push(text.to_owned());
    }
    for length in [0, 1, 2, 4, 5, 49, 50, 51, 55, 112, 256, 257, 1024, 4096] {
        for text in [
            "abcBuild ".repeat(length / 9 + 1),
            format!("{}; Ideos abcBuild", "!".repeat(length)),
            format!("{}; IDEOS éBuild", "é".repeat(length)),
            format!("; IDEOS {}Build", "a".repeat(length)),
            format!("; IDEOS {}Build", "é".repeat(length)),
            format!("; Ideos {}Build", " ".repeat(length)),
            "; Ideos abcBuild ".repeat(length / 17 + 1),
            format!("; Wrong {}", "abcBuild ".repeat(length / 9 + 1)),
        ] {
            samples.push(text);
        }
    }
    assert_eq!(SuffixRetry.count(";ABDBBD"), 1);
    assert_eq!(SuffixRetry.count(";ABDBBD;AaBBD"), 2);
    assert_eq!(IdeosRecord.count("Build; Ideos abcBuildBuild"), 1);
    check(IdeosRecord, &samples)
        + check(AsciiIdeosRecord, &samples)
        + check(SuffixRetry, &samples)
        + check(SharedFirstByte, &samples)
        + check(DifferentFirstByte, &samples)
        + check(UnicodeOpener, &samples)
        + check(PartialSharedOpener, &samples)
        + check(UnboundedSuffixRetry, &samples)
        + check(BoundedBranchPriority, &samples)
        + check(UnicodeLongOpener, &samples)
}

#[test]
fn suffix_anchored_opener_skip_preserves_retries_and_unicode_offsets() {
    assert_eq!(suffix_opener_string_screens(), 75_070);
}

#[test]
fn multi_field_sequences_match_generic_find() {
    for haystack in [
        "WAKAPI_OIDC_PROVIDERS_12_GOOGLE_",
        "WAKAPI_OIDC_PROVIDERS_１２_GOOGLE",
        "WAKAPI_OIDC_PROVIDERS__GOOGLE",
        "WAKAPI_OIDC_PROVIDERS_1_lower",
    ] {
        assert_field_sequence_parity(&WakapiProvider, haystack);
    }
    for haystack in [
        "glcbt-Ab9_12345678901234567890",
        "glcbt-abcdef_12345678901234567890",
        "glcbt-a_1234567890123456789",
        "glcbt-a_12345678901234567890_",
    ] {
        assert_field_sequence_parity(&GitlabToken, haystack);
    }
    for haystack in [
        "Time: 2026-08-31T04:00:00Z",
        "Time:\t２０２６-０８-３１suffix",
        "Time:2026-08-31Z",
        "Time: 2026-8-31Z",
    ] {
        assert_field_sequence_parity(&TimeRecord, haystack);
    }
    for haystack in [
        "PARTUUID=01234567-89ab-cdef-0123-456789abcdef",
        "PARTUUID=01234567-89AB-CDEF-0123-456789ABCDEF",
        "PARTUUID=01234567-89ab-cdef-0123-456789abcde",
        "PARTUUID=01234567-89ab-cdef-0123-456789abcdef0",
    ] {
        assert_field_sequence_parity(&PartUuid, haystack);
    }
    for haystack in [
        "${steps.build-one.output_2}",
        "${steps.a.b}${steps.c-d.e_f}",
        "${steps..output}",
        "${steps.build.output-2}",
    ] {
        assert_field_sequence_parity(&StepReference, haystack);
    }
    for haystack in [
        "INFO 08-31 04:05:59",
        "INFO\u{2003}０８-３１\u{2003}０４:０５:５９",
        "INFO 8-31 04:05:59",
        "INFO 08-31 04:05",
    ] {
        assert_field_sequence_parity(&InfoRecord, haystack);
    }
    for haystack in ["mali-g52", "mali_t８６０", "mali-G52", "mali-g", "malig52"] {
        assert_field_sequence_parity(&MaliGpu, haystack);
    }
}

#[test]
fn randomized_multi_field_candidate_streams_match_find() {
    let alphabet = [
        "WAKAPI_OIDC_PROVIDERS_",
        "glcbt-",
        "Time:",
        "PARTUUID=",
        "${steps.",
        "INFO",
        "mali-",
        "12",
        "１２",
        "_",
        "-",
        ":",
        " ",
        "\u{2003}",
        "abc",
        "}",
    ];
    let mut state = 0x243f_6a88u32;
    for _ in 0..256 {
        let mut haystack = String::new();
        for _ in 0..24 {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            haystack.push_str(alphabet[(state as usize) % alphabet.len()]);
        }
        assert_field_sequence_parity(&WakapiProvider, &haystack);
        assert_field_sequence_parity(&GitlabToken, &haystack);
        assert_field_sequence_parity(&TimeRecord, &haystack);
        assert_field_sequence_parity(&PartUuid, &haystack);
        assert_field_sequence_parity(&StepReference, &haystack);
        assert_field_sequence_parity(&InfoRecord, &haystack);
        assert_field_sequence_parity(&MaliGpu, &haystack);
    }
}

#[test]
fn natural_language_records_match_generic_find() {
    for haystack in [
        "notify slack channel RELEASES about the latest release in owner/repo with marker v1",
        "notify slack channel A1 about the latest release in org.name/repo-name with marker 世界",
        "notify slack channel lower about the latest release in owner/repo with marker v1",
        "notify slack channel A about the latest release in owner/repo with marker ",
    ] {
        assert_field_sequence_parity(&SlackRelease, haystack);
    }
    for haystack in [
        "read github issue owner/repo#123",
        "read github issue org.name/repo-name#１２３",
        "read github issue owner/#123",
        "read github issue owner/repo#",
    ] {
        assert_field_sequence_parity(&ReadIssue, haystack);
    }
    for haystack in [
        "create a github issue in owner/repo titled",
        "create a github issue in org.name/repo-name titled",
        "create a github issue in owner/ titled",
        "create a github issue in owner/repo title",
    ] {
        assert_field_sequence_parity(&CreateIssue, haystack);
    }
    for haystack in [
        "call the lookup tool with customer_id=",
        "call\u{2003}the\tlookup_１２\n tool with customer_id \u{2003}=",
        "call the tool with customer_id=",
        "call the lookup tool with customer_id",
    ] {
        assert_field_sequence_parity(&CustomerTool, haystack);
    }
    for haystack in [
        "Ran 12 of 13 Specs in 1.25 seconds",
        "Ran １２ of １３ Spec in １.２５ seconds",
        "Ran 12 of 13 Specss in 1.25 seconds",
        "Ran 12 of Specs in 1.25 seconds",
    ] {
        assert_field_sequence_parity(&SpecsRecord, haystack);
    }
    for haystack in [
        "Pages stored in compressor: 123.",
        "Pages\u{2003}stored\tin\ncompressor:\u{2003}１２３.",
        "Pages stored in compressor: .",
        "File-backed pages: 42.",
        "File-backed\u{2003}pages:\t４２.",
        "File-backed pages: 42",
    ] {
        assert_field_sequence_parity(&StoredPages, haystack);
        assert_field_sequence_parity(&FileBackedPages, haystack);
    }
}

#[test]
fn randomized_natural_language_record_candidates_match_find() {
    let alphabet = [
        "notify slack channel ",
        " about the latest release in ",
        " with marker ",
        "read github issue ",
        "create a github issue in ",
        " titled",
        "call",
        "the",
        "tool",
        "customer_id",
        "Ran ",
        " of ",
        " Specs in ",
        " seconds",
        "Pages",
        "stored",
        "compressor:",
        "File-backed",
        "pages:",
        "owner/repo#",
        "12",
        "１２",
        " ",
        "\u{2003}",
        "=",
        ".",
    ];
    let mut state = 0x1319_8a2eu32;
    for _ in 0..192 {
        let mut haystack = String::new();
        for _ in 0..28 {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            haystack.push_str(alphabet[(state as usize) % alphabet.len()]);
        }
        assert_field_sequence_parity(&SlackRelease, &haystack);
        assert_field_sequence_parity(&ReadIssue, &haystack);
        assert_field_sequence_parity(&CreateIssue, &haystack);
        assert_field_sequence_parity(&CustomerTool, &haystack);
        assert_field_sequence_parity(&SpecsRecord, &haystack);
        assert_field_sequence_parity(&StoredPages, &haystack);
        assert_field_sequence_parity(&FileBackedPages, &haystack);
    }
}

#[test]
fn hook_assignments_and_quoted_metrics_match_generic_find() {
    for haystack in [
        "const value = useAlphaStore(",
        "const\u{2003}名前\t=\u{2003}use状態Store (",
        "const value=useStore(",
        "const value = useAlphaStore",
        "const 9value = useAlphaStore(",
    ] {
        assert_field_sequence_parity(&ConstHookStore, haystack);
        assert_field_sequence_parity(&CapturedConstHookStore, haystack);
    }
    for haystack in [
        "const value=useThing(",
        "const arbitrary text = useURL2(",
        "const a=b=useThing(",
        "const value=uselower(",
        "const value=useThing",
    ] {
        assert_field_sequence_parity(&ConstHook, haystack);
    }
    for haystack in [
        r#""In use system memory" = 123"#,
        "\"In use system memory\"\u{2003}=\t１２３",
        r#""In use system memory" = "#,
        r#""vramUsedBytes"=456"#,
        "\"vramUsedBytes\"\u{2003}=\u{2003}４５６",
        r#""vramUsedBytes" = value"#,
        r#""In use vid memory" = 789"#,
        "\"In use vid memory\"\t=\u{2003}７８９",
        r#""In use vid memory" 789"#,
    ] {
        assert_field_sequence_parity(&SystemMemory, haystack);
        assert_field_sequence_parity(&VramBytes, haystack);
        assert_field_sequence_parity(&VidMemory, haystack);
    }

    let captures = ConstHookStore
        .captures("const value = useAlphaStore(")
        .unwrap();
    assert_eq!(captures.get(1).unwrap().as_str(), "useAlphaStore");
    let captures = CapturedConstHookStore
        .captures("const value = useAlphaStore(")
        .unwrap();
    assert_eq!(captures.get(1).unwrap().as_str(), "value");
    assert_eq!(captures.get(2).unwrap().as_str(), "useAlphaStore");
    assert_eq!(
        SystemMemory
            .captures(r#""In use system memory"=123"#)
            .unwrap()
            .get(1)
            .unwrap()
            .as_str(),
        "123"
    );
}

#[test]
fn dense_hook_and_metric_failures_match_find() {
    let const_dense = "const".repeat(1_024);
    let excluded_dense = "const     not-an-assignment ".repeat(512);
    let metric_dense = r#""In use system memory""#.repeat(512);
    let vram_dense = r#""vramUsedBytes""#.repeat(512);
    for haystack in [&const_dense, &excluded_dense, &metric_dense, &vram_dense] {
        assert_field_sequence_parity(&ConstHookStore, haystack);
        assert_field_sequence_parity(&ConstHook, haystack);
        assert_field_sequence_parity(&CapturedConstHookStore, haystack);
        assert_field_sequence_parity(&SystemMemory, haystack);
        assert_field_sequence_parity(&VramBytes, haystack);
        assert_field_sequence_parity(&VidMemory, haystack);
    }
}

#[test]
fn missing_required_literals_short_circuit_dense_openers() {
    let jwt_dense = "eyJ".repeat(1_024);
    let switch_dense = "switch".repeat(512);
    let handler_dense = "on".repeat(1_024);
    assert_parity(
        &Jwt,
        r"eyJ[A-Za-z0-9_-]{20,}\.[A-Za-z0-9_-]{20,}\.[A-Za-z0-9_-]{20,}",
        &jwt_dense,
    );
    assert_field_sequence_parity(&SwitchPipe, &switch_dense);
    assert_field_sequence_parity(&OnHandler, &handler_dense);

    for haystack in [
        "switch abc|x y",
        "switch a|b\u{2003}名",
        "switch no pipe",
        "switch a||b",
    ] {
        assert_field_sequence_parity(&SwitchPipe, haystack);
    }
    for haystack in [
        "on:event = { handler",
        "on-event=\u{2003}{\u{2003}処理",
        "onevent={handler",
        "on: = { handler",
        "on:event = handler",
    ] {
        assert_field_sequence_parity(&OnHandler, haystack);
    }
}

#[test]
fn whitespace_and_quoted_field_records_match_reference() {
    macro_rules! parity {
        ($regex:expr, $pattern:literal, [$($haystack:expr),+ $(,)?]) => {
            $(assert_reference_count($regex, $pattern, $haystack);)+
        };
    }

    parity!(
        &PragmaKey,
        r"PRAGMA\s*key\s*=",
        [
            "PRAGMAkey=",
            "PRAGMA\u{2003}key\t=",
            "xPRAGMA key =",
            "PRAGMA value="
        ]
    );
    parity!(
        &SendRecord,
        r"send\s*\[\s*(\S+)\s+(\d+)\s*\]",
        [
            "send[topic 12]",
            "send \u{2003}[\t名前\u{2003}１２ ]",
            "send[item]",
            "send[item value]",
        ]
    );
    parity!(
        &TimeInAssignment,
        r#"TimeIn\s*=\s*"([^"]*)""#,
        [
            r#"TimeIn=""#,
            r#"TimeIn = "09:30""#,
            "TimeIn\u{2003}=\t\"値\"",
            r#"TimeIn="open"#
        ]
    );
    parity!(
        &TimeOutAssignment,
        r#"TimeOut\s*=\s*"([^"]*)""#,
        [
            r#"TimeOut="17:00""#,
            "TimeOut\u{2003}=\u{2003}\"値\"",
            r#"TimeOut='17:00'"#
        ]
    );
    parity!(
        &ScopeAssignment,
        r#"scope\s*=\s*"([^"]*)""#,
        [
            r#"scope="read write""#,
            r#"scope=""#,
            r#"scope="unterminated"#
        ]
    );
    parity!(
        &HrefAssignment,
        r#"href\s*=\s*['"]?([^'"> ]+)"#,
        [
            "href=target",
            "href='target",
            "href=\"target",
            "href='bad value",
            "href=>"
        ]
    );
    parity!(
        &ToolAssignment,
        r#"tool\s*=>\s*"([^"]+)""#,
        [
            r#"tool=>"hammer""#,
            "tool\u{2003}=>\t\"工具\"",
            r#"tool=>"""#
        ]
    );
    parity!(
        &PathAssignment,
        r#"path\s*:\s*\"([^\"]+)\""#,
        [r#"path:"/tmp/a""#, "path\u{2003}:\t\"路径\"", r#"path:"""#]
    );
    parity!(
        &DofileCall,
        r#"dofile\s*\(\s*['"]([^'"]+)['"]\s*\)"#,
        [
            r#"dofile("a.lua")"#,
            "dofile\u{2003}(\t'脚本.lua\"\u{2003})",
            r#"dofile("a.lua')"#
        ]
    );
    parity!(
        &RequireCall,
        r#"require\s*\(\s*['"]([^'"]+)['"]\s*\)"#,
        [
            r#"require("module")"#,
            "require\u{2003}(\t'模块\"\u{2003})",
            r#"require(module)"#
        ]
    );
    parity!(
        &SourceAssignment,
        r"source\s*=\s*(\S+)",
        [
            "source=value",
            "source\u{2003}=\t値",
            "source = ",
            "source=a b"
        ]
    );
    parity!(
        &Return200,
        r"return\s+200",
        ["return 200", "return\u{2003}200", "return200", "return 201"]
    );
    parity!(
        &BasePathAssignment,
        r#"basePath\s*\+\s*["']([^"']+)["']"#,
        [
            r#"basePath+"child""#,
            "basePath\u{2003}+\t'子\"",
            r#"basePath+"child'"#
        ]
    );
    parity!(
        &LogoFileAssignment,
        r#"logoFile\s*=\s*(?:"|')([^"']+)(?:"|')"#,
        [
            r#"logoFile="logo.svg""#,
            "logoFile\u{2003}=\t'徽标.svg\"",
            r#"logoFile="mixed'"#
        ]
    );

    assert_eq!(
        HrefAssignment
            .captures("href='target")
            .unwrap()
            .get(1)
            .unwrap()
            .as_str(),
        "target"
    );
    assert_eq!(
        LogoFileAssignment
            .captures(r#"logoFile="mixed'"#)
            .unwrap()
            .get(1)
            .unwrap()
            .as_str(),
        "mixed"
    );
}

#[test]
fn whitespace_and_quoted_fields_handle_dense_random_candidates() {
    let mut state = 0xA24B_AED4_963E_E407u64;
    let mut haystack = String::new();
    let fragments = [
        "PRAGMA key=",
        "send[item 12]",
        r#"TimeIn="value""#,
        r#"scope="read""#,
        "href='target",
        r#"tool=>"hammer""#,
        r#"path:"/a""#,
        r#"dofile("a.lua")"#,
        r#"require('module')"#,
        "source=value",
        "return 200",
        r#"basePath+"child""#,
        r#"logoFile="mixed'"#,
        "return return return",
        "source = ",
        "href='bad value",
    ];
    for _ in 0..512 {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        haystack.push_str(fragments[state as usize % fragments.len()]);
        haystack.push(' ');
    }

    macro_rules! parity {
        ($regex:expr, $pattern:literal) => {
            assert_reference_count($regex, $pattern, &haystack);
        };
    }
    parity!(&PragmaKey, r"PRAGMA\s*key\s*=");
    parity!(&SendRecord, r"send\s*\[\s*(\S+)\s+(\d+)\s*\]");
    parity!(&TimeInAssignment, r#"TimeIn\s*=\s*"([^"]*)""#);
    parity!(&ScopeAssignment, r#"scope\s*=\s*"([^"]*)""#);
    parity!(&HrefAssignment, r#"href\s*=\s*['"]?([^'"> ]+)"#);
    parity!(&ToolAssignment, r#"tool\s*=>\s*"([^"]+)""#);
    parity!(&PathAssignment, r#"path\s*:\s*\"([^\"]+)\""#);
    parity!(&DofileCall, r#"dofile\s*\(\s*['"]([^'"]+)['"]\s*\)"#);
    parity!(&RequireCall, r#"require\s*\(\s*['"]([^'"]+)['"]\s*\)"#);
    parity!(&SourceAssignment, r"source\s*=\s*(\S+)");
    parity!(&Return200, r"return\s+200");
    parity!(&BasePathAssignment, r#"basePath\s*\+\s*["']([^"']+)["']"#);
    parity!(
        &LogoFileAssignment,
        r#"logoFile\s*=\s*(?:"|')([^"']+)(?:"|')"#
    );
}
