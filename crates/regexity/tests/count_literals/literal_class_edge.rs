#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};
use std::fmt::Write as _;

const NEXT_PATTERN: &str = r"(?x)
    [/\\]next[/\\]dist[/\\]compiled[/\\](?:react|react-dom|react-server-dom-webpack|react-server-dom-turbopack|scheduler)[/\\]
    | node_modules[/\\](?:react|react-dom|scheduler)[/\\]
    | node_modules[/\\]next[/\\]
    | [/\\]\.next[/\\]static[/\\]chunks[/\\]webpack\.js$
    | edge-runtime-webpack\.js$
    | webpack-runtime\.js$";
const EDGE_PATTERN: &str = r#"^[\[\]{}&*!|>%@`#'"-]|:\s|:$|\s#|^\s|\s$"#;

regex!(
    NextPaths,
    r"(?x)
        [/\\]next[/\\]dist[/\\]compiled[/\\](?:react|react-dom|react-server-dom-webpack|react-server-dom-turbopack|scheduler)[/\\]
        | node_modules[/\\](?:react|react-dom|scheduler)[/\\]
        | node_modules[/\\]next[/\\]
        | [/\\]\.next[/\\]static[/\\]chunks[/\\]webpack\.js$
        | edge-runtime-webpack\.js$
        | webpack-runtime\.js$",
    dialect = Rust
);
regex!(Birthday, r"生快", dialect = Go);
regex!(AnchoredNonspaceAddress, r"\A\S+@", dialect = Rust);
regex!(AnchoredDisjointPair, r"\A\w{2,}@", dialect = Rust);
regex!(AnchoredDisjointTriple, r"\A[\w./-]{3,}@", dialect = Rust);
regex!(
    FoldedBoundaryEndpoints,
    r"(?i)\b(?:localstack|127\.3\.5\.7|\[::2\])(?::\d+)?\b",
    dialect = Rust
);
regex!(ClassPrefixWidget, r"[^z]Widget<Q([^:<]*):", dialect = Rust);
regex!(
    ClassPrefixPacket,
    r"[A-F]Packet/([^/;]{2,});",
    dialect = Rust
);
regex!(ClassPrefixLabel, r"\slabel-key=([^=|]+)\|", dialect = Rust);
regex!(
    ClassPrefixQuotedLabel,
    r#"\slabel-key="([^="|]+)""#,
    dialect = Rust
);
regex!(CapturedColonNumbers, r"#(\d+:\d+)", dialect = Rust);
regex!(NestedSlashNumbers, r"!((\d+)/(\d+))", dialect = Rust);
regex!(
    MixedNumericDelimitedFields,
    r"@([^!]+)!([^!]+)!(\d+)!",
    dialect = Rust
);
regex!(
    PacketNumericFields,
    r"<packet><tag>(\d+)</tag><epoch>(\d+)</epoch><bytes>(\d+)</bytes></packet>",
    dialect = Rust
);
regex!(
    WorkerNumericFields,
    r"Worker attached in \[(\d+)ms\] \(init=\[(\d+)ms\], load\+stop=\[(\d+)ms\]\)",
    dialect = Rust
);
regex!(ReleaseNumericFields, r"release\d+\.\d+", dialect = Rust);
regex!(EventNumericFields, r"events=\d+ side=\d+", dialect = Rust);
regex!(
    AsciiAuditRecord,
    r"\[WARN\] \[[a-z0-9]+:[a-z0-9]+ \{trace: [a-z0-9]+\}\]",
    dialect = Rust
);
regex!(TildeFields, r"#([^~]+)~:(/[^!]*)!", dialect = Rust);
regex!(
    RepeatedHashFields,
    r"##([^:!#]+):([^:!#]+)!!",
    dialect = Rust
);
regex!(
    RepeatedPercentFields,
    r"%%([^:;%]+);([^:;%]+)::",
    dialect = Rust
);
regex!(TildeSimpleFields, r"#([^~]+)~(/[^!]*)!", dialect = Rust);
regex!(SemicolonFields, r"!([^;]+);=(#[^?]*)\?", dialect = Rust);
regex!(
    AsciiNoticeRecord,
    r"NOTICE [a-z]+#[0-9]+ ticket=[A-Z]+!",
    dialect = Rust
);
regex!(NullableNumericField, r"#([1-6:]*)z", dialect = Rust);
regex!(NullableLetterField, r"!([b-f,]*)q", dialect = Rust);
regex!(DisjointNever, r"(4|never|off)", dialect = Rust);
regex!(DisjointMaybe, r"(7|maybe|out)", dialect = Rust);
regex!(OptionalLogFields, r"logs?[ /]?tag(a|root)", dialect = Rust);
regex!(OptionalTapFields, r"taps?[ .]?end(u|mark)", dialect = Rust);
regex!(
    AmbiguousOptionalFields,
    r"ab?[bc]?b(b|abbaba)",
    dialect = Rust
);
regex!(
    LazyOptionalLogFields,
    r"logs??[ /]??tag(a|root)",
    dialect = Rust
);
regex!(OptionalRouteDelimiter, r"/svc/items/?", dialect = Rust);
regex!(OptionalColonDelimiter, r":topic/path:?", dialect = Rust);
regex!(LazyRouteDelimiter, r"/svc/items/??", dialect = Rust);
regex!(
    OrderedRouteDelimiters,
    r"(?:/svc/items/|/svc/items)",
    dialect = Rust
);
regex!(
    ShortFirstRouteDelimiters,
    r"(?:/svc/items|/svc/items/)",
    dialect = Rust
);
regex!(ErrorString, r"Error<string>", dialect = Python);
regex!(
    SlashNumericRecord,
    r"node[0-9]+/p/[0-9]+/s/[0-9]+",
    dialect = Rust
);
regex!(
    ColonNumericRecord,
    r"task[0-9]+:x:[0-9]+:y:[0-9]+",
    dialect = Rust
);
regex!(
    UnicodeSlashNumericRecord,
    r"node\d+/p/\d+/s/\d+",
    dialect = Rust
);
regex!(LongAsciiRun, r"[A-Za-z0-9+/=_-]{32,}", dialect = Go);
regex!(ShortRequiredPair, r"!\d+\{q[A-Z]+", dialect = Rust);
regex!(ShortRequiredTriple, r"!\d+\(uv[A-Z]+", dialect = Rust);
regex!(RepeatedDelimiterPair, r":\d+:q[c-f]+", dialect = Rust);
regex!(
    RepeatedAsciiDelimiterPair,
    r":[0-9]+:q[c-f]+",
    dialect = Rust
);
regex!(RepeatedSameBytePair, r":[0-9]+::[c-f]+", dialect = Rust);
regex!(FixedAsciiToken, r"nopr-[0-9a-zA-Z_-]{19}", dialect = Rust);
regex!(FixedAsciiHexToken, r"nopr:[0-9a-f]{23}", dialect = Rust);
regex!(RepeatedBangRun, r"!!+", dialect = Rust);
regex!(RepeatedTabRun, r"\t\t+", dialect = Rust);
regex!(RepeatedThreeBangs, r"!{3,}", dialect = Rust);
regex!(FixedFieldRetry, r"#[A-Za-z_-]*\.settings", dialect = Rust);
regex!(FixedClassRun, r"[b-g1-8]{32}", dialect = Rust);
regex!(BoundedAsciiClass, r"[g-m2-7]{3,11}", dialect = Rust);
regex!(BoundedLetterClass, r"[A-Za-z]{2,19}", dialect = Rust);
regex!(NumericColonToken, r"q[0-9]+:[0-9]+", dialect = Rust);
regex!(NumericSlashToken, r"m[0-9]+/[0-9]+ done", dialect = Rust);
regex!(
    LongPrefixNumericSlashToken,
    r"release[0-9]+/[0-9]+ done",
    dialect = Rust
);
regex!(
    OptionalNumericColonToken,
    r"q[0-9]+(?::[0-9]+)?",
    dialect = Rust
);
regex!(UnicodeNumericColonToken, r"q\d+:\d+", dialect = Rust);
regex!(
    BuildNumericSuffixToken,
    r"build[0-9]+#[0-9]+ ready",
    dialect = Rust
);
regex!(
    OptionalNumericSuffixToken,
    r"release[0-9]+/[0-9]+(?: done)?",
    dialect = Rust
);
regex!(
    UnicodeNumericSuffixToken,
    r"release\d+/\d+ done",
    dialect = Rust
);
regex!(
    NumericLiteralContext,
    r"\b(37|42)(\d{2})\d{4}(?:\.\d+)?\b",
    dialect = Rust
);
regex!(
    AsciiNumericLiteralContext,
    r"\b(57|68)[0-9]{3}(?:/[0-9]+)?\b",
    dialect = Rust
);
regex!(
    LiteralBeforeHorizontalSpace,
    r"(\S[ \t\x0B\f\r]+)(in\s+)",
    dialect = Rust
);
regex!(
    TripleBeforeHorizontalSpace,
    r"(\S[ \t\r]+)(via\s+)",
    dialect = Rust
);
regex!(
    RangeAssignment,
    r#"^(\s*)(?:bind\s*\[\s*)?['"]?([A-Za-z_][A-Za-z0-9_]*)['"]?\s*(?:,|=>|=|:)\s*(.*)$"#,
    dialect = Rust
);
regex!(
    NestedFoldedStarts,
    r"(?i)(^zip(\([^)]*\))?!?:|\bzip(s|ped)?\b|\bjet ?zip\b|\bjotzip\b)",
    dialect = Rust
);
regex!(
    EdgePairs,
    r#"^[\[\]{}&*!|>%@`#'"-]|:\s|:$|\s#|^\s|\s$"#,
    dialect = Python
);

#[expect(
    clippy::needless_pass_by_value,
    reason = "the fixture helper accepts owned inputs to keep matcher and builder call sites uniform"
)]
fn assert_reference_parity<R: Regex<str>>(compiled: R, pattern: &str, haystacks: &[&str]) {
    let reference = regex::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match");
    for haystack in haystacks {
        assert_eq!(
            compiled.count(haystack),
            reference.find_iter(haystack).count(),
            "{pattern:?} on {haystack:?}"
        );
        assert_eq!(
            compiled
                .find_iter(haystack)
                .map(|matched| matched.as_str())
                .collect::<Vec<_>>(),
            reference
                .find_iter(haystack)
                .map(|matched| matched.as_str())
                .collect::<Vec<_>>(),
            "find parity for {pattern:?} on {haystack:?}"
        );
    }
}

#[test]
fn anchored_disjoint_prefixes_preserve_unicode_scalar_minimums() {
    let check = |haystacks: &[&str]| {
        assert_reference_parity(AnchoredDisjointPair, r"\A\w{2,}@", haystacks);
        assert_reference_parity(AnchoredDisjointTriple, r"\A[\w./-]{3,}@", haystacks);
    };
    check(&[
        "",
        "@",
        "@@",
        "a@",
        "α@",
        "界@",
        "ab@",
        "αβ@",
        "αβγ@",
        "α.@",
        "α./@",
        "αβγ@ tail",
        "αβ@γ@ tail",
        "α\u{2003}β@",
        "α\u{200b}β@",
        "\u{3b1}\u{301}@",
        "\u{10400}βγ@",
    ]);
    for length in [1, 2, 3, 15, 16, 31, 32, 63, 64, 255, 256, 4096] {
        let prefix = "β".repeat(length);
        let inputs = [
            format!("{prefix}@ tail"),
            format!("{prefix}\u{2003}@"),
            format!("{prefix}?later@"),
            prefix,
        ];
        let haystacks = inputs.iter().map(String::as_str).collect::<Vec<_>>();
        check(&haystacks);
    }
}

#[test]
fn anchored_nonspace_prefixes_preserve_unicode_whitespace_rejection() {
    const PATTERN: &str = r"\A\S+@";
    assert_reference_parity(
        AnchoredNonspaceAddress,
        PATTERN,
        &[
            "",
            "@",
            "x",
            "α",
            "@@",
            "x@",
            " @",
            "\t@",
            "\u{2003}@",
            "\u{0085}a@",
            "\u{2028}@",
            "\u{200b}@",
            "α@",
            "αβ@",
            "α@ rest",
            "α@β@ rest",
            "a\u{2003}@",
            "α\u{2003}@",
            "no delimiter",
        ],
    );
    for length in [1, 15, 16, 31, 32, 255, 256, 257, 4096] {
        let word = "β".repeat(length);
        let inputs = [
            format!("{word}@ tail"),
            format!("{word}\u{2003}@"),
            format!("\u{2003}{word}@"),
            format!("{word}@other@ tail"),
            word,
        ];
        let haystacks = inputs.iter().map(String::as_str).collect::<Vec<_>>();
        assert_reference_parity(AnchoredNonspaceAddress, PATTERN, &haystacks);
    }
}

#[test]
fn class_prefixed_fields_preserve_unicode_retries_and_nonoverlap() {
    for length in [0, 1, 63, 64, 65, 255, 256, 257, 1_024] {
        let padding = "x".repeat(length);
        let valid = format!("{padding}aWidget<Qbody: APacket/value;");
        let unicode = format!("{padding}界Widget<Qé世界: BPacket/é世界;");
        let absent_prefix = format!("{padding}zWidget<Qbody: GPacket/value;");
        let empty = format!("{padding}aWidget<Q: CPacket/;");
        let short_field = format!("{padding}APacket/x; BPacket/界; CPacket/é界;");
        let labels = format!("{padding} label-key=value|\u{2003}label-key=世界|");
        let invalid_labels = format!("{padding}xlabel-key=value| label-key=|");
        let quoted_labels = format!("{padding} label-key=\"x\"\u{2003}label-key=\"界\"");
        let invalid_quotes = format!("{padding} label-key=\"\" label-key=\"");
        let later = format!("zWidget<Qbad: GPacket/no; {padding}aWidget<Qgood: DPacket/yes;");
        let malformed = format!("{padding}aWidget<Qbad<tail: EPacket/no/;");
        let overlap = "aWidget<QaWidget<Qbody:APacket/APacket/value;".repeat(4);
        let boundary = format!(
            "{}aWidget<Qbody:",
            "x".repeat(length.saturating_sub("aWidget<Qbody:".len()))
        );
        let haystacks = [
            padding.as_str(),
            valid.as_str(),
            unicode.as_str(),
            absent_prefix.as_str(),
            empty.as_str(),
            short_field.as_str(),
            labels.as_str(),
            invalid_labels.as_str(),
            quoted_labels.as_str(),
            invalid_quotes.as_str(),
            later.as_str(),
            malformed.as_str(),
            overlap.as_str(),
            boundary.as_str(),
        ];
        assert_reference_parity(ClassPrefixWidget, r"[^z]Widget<Q([^:<]*):", &haystacks);
        assert_reference_parity(ClassPrefixPacket, r"[A-F]Packet/([^/;]{2,});", &haystacks);
        assert_reference_parity(ClassPrefixLabel, r"\slabel-key=([^=|]+)\|", &haystacks);
        assert_reference_parity(
            ClassPrefixQuotedLabel,
            r#"\slabel-key="([^="|]+)""#,
            &haystacks,
        );
    }
}

#[test]
fn long_boundary_prefix_filters_preserve_later_matches_and_unicode_fallback() {
    let pattern = r"(?i)\b(?:localstack|127\.3\.5\.7|\[::2\])(?::\d+)?\b";
    for length in [
        0, 1, 63, 64, 65, 255, 256, 1_071, 1_072, 1_073, 4_095, 4_096, 4_097,
    ] {
        let padding = format!("z{}", "l [1".repeat(length));
        let ascii = format!("{padding} LOCALSTACK:123 127.3.5.7:45 x[::2]A");
        let unicode =
            format!("{padding} local\u{17f}tack:\u{661}\u{662} localstac\u{212a}:\u{969}\u{96a}");
        let rejected = format!("{padding} xlocalstack localstackx 127.3.5.8 [::3]");
        let later = format!("{rejected} localstack:6 localstack");
        let direct = format!("localstack {ascii}");
        let dense = "localstack".repeat(length);
        let embedded = format!("{}localstack", "z".repeat(length));
        assert_reference_parity(
            FoldedBoundaryEndpoints,
            pattern,
            &[
                padding.as_str(),
                ascii.as_str(),
                unicode.as_str(),
                rejected.as_str(),
                later.as_str(),
                direct.as_str(),
                dense.as_str(),
                embedded.as_str(),
            ],
        );
    }
}

#[test]
fn capture_erased_numeric_pairs_preserve_unicode_retries_and_nonoverlap() {
    for length in [0, 1, 63, 64, 65, 255, 256, 257, 1_024] {
        let padding = "x".repeat(length);
        let ascii = format!("{padding}#12:34 !56/78");
        let unicode = format!("{padding}#١٢:३४ !٥٦/７８");
        let later = format!("{padding}#1x:2 !3x/4 #5:6 !7/8");
        let invalid = format!("{padding}#:12 #12: !/34 !34/");
        let retry = format!("#1:x !2/y {padding}#3:४ !5/６");
        let high_non_digits = format!("#1:x !2/y {padding}#3:é !5/界");
        let dense = "#1:2!3/4#5:6!7/8".repeat(16);
        let haystacks = [
            padding.as_str(),
            ascii.as_str(),
            unicode.as_str(),
            later.as_str(),
            invalid.as_str(),
            retry.as_str(),
            high_non_digits.as_str(),
            dense.as_str(),
            r"#(\d+:\d+)",
            r"!((\d+)/(\d+))",
        ];
        assert_reference_parity(CapturedColonNumbers, r"#(\d+:\d+)", &haystacks);
        assert_reference_parity(NestedSlashNumbers, r"!((\d+)/(\d+))", &haystacks);
    }
}

#[test]
fn short_delimited_numeric_guards_preserve_fields_unicode_and_later_matches() {
    let pattern = r"@([^!]+)!([^!]+)!(\d+)!";
    let valid = "@alpha!beta!12!";
    for length in [0, 1, 15, 16, 17, 63, 64, 65, 128, 1_024] {
        let padding = "x".repeat(length);
        let boundary = format!("{}{valid}", "x".repeat(length.saturating_sub(valid.len())));
        let unicode = format!("{padding}@世界!é!١٢!");
        let absent = format!("{padding}@alpha!beta!zz!");
        let invalid = format!("{padding}@alpha!beta!é!");
        let later = format!("{invalid}{valid}");
        let empty = format!("{padding}@!beta!12! @alpha!!12! @alpha!beta!!");
        let dense = valid.repeat(4);
        assert_reference_parity(
            MixedNumericDelimitedFields,
            pattern,
            &[
                padding.as_str(),
                boundary.as_str(),
                unicode.as_str(),
                absent.as_str(),
                invalid.as_str(),
                later.as_str(),
                empty.as_str(),
                dense.as_str(),
                pattern,
            ],
        );
    }
}

#[test]
fn short_multifield_numeric_guards_preserve_unicode_and_length_boundaries() {
    for length in [0, 1, 63, 64, 65, 127, 128, 129, 256, 1_024] {
        let padding = "x".repeat(length);
        let packet = "<packet><tag>12</tag><epoch>34</epoch><bytes>56</bytes></packet>";
        let worker = "Worker attached in [12ms] (init=[34ms], load+stop=[56ms])";
        let packet_boundary = format!(
            "{}{packet}",
            "x".repeat(length.saturating_sub(packet.len()))
        );
        let worker_boundary = format!(
            "{}{worker}",
            "x".repeat(length.saturating_sub(worker.len()))
        );
        let ascii = format!("{padding}{packet} {worker}");
        let unicode = ascii.replace('1', "١").replace('3', "३").replace('5', "５");
        let invalid = ascii.replace("12", "é").replace("34", "");
        let later = format!("{invalid} {ascii}");
        let packet_pattern =
            r"<packet><tag>(\d+)</tag><epoch>(\d+)</epoch><bytes>(\d+)</bytes></packet>";
        let worker_pattern =
            r"Worker attached in \[(\d+)ms\] \(init=\[(\d+)ms\], load\+stop=\[(\d+)ms\]\)";
        let haystacks = [
            padding.as_str(),
            packet_boundary.as_str(),
            worker_boundary.as_str(),
            ascii.as_str(),
            unicode.as_str(),
            invalid.as_str(),
            later.as_str(),
            packet_pattern,
            worker_pattern,
        ];
        assert_reference_parity(PacketNumericFields, packet_pattern, &haystacks);
        assert_reference_parity(WorkerNumericFields, worker_pattern, &haystacks);
    }
}

#[test]
fn numeric_opener_guards_preserve_long_and_unicode_records() {
    for length in [0, 1, 255, 256, 257, 511, 1_024] {
        let padding = "x".repeat(length);
        let ascii = format!("{padding}release12.34 events=56 side=78");
        let unicode = format!("{padding}release١٢.३४ events=٥٦ side=७८");
        let later = format!("{padding}release12x34 events=56 sidex78 release9.8 events=7 side=6");
        let missing = format!("{padding}release1234 events56 side78");
        let incomplete = format!("{padding}release12. release.34 events=56 side= events= side=78");
        let dense = "release1.2events=3 side=4".repeat(32);
        let haystacks = [
            padding.as_str(),
            ascii.as_str(),
            unicode.as_str(),
            later.as_str(),
            missing.as_str(),
            incomplete.as_str(),
            dense.as_str(),
        ];
        assert_reference_parity(ReleaseNumericFields, r"release\d+\.\d+", &haystacks);
        assert_reference_parity(EventNumericFields, r"events=\d+ side=\d+", &haystacks);
    }
}

#[test]
fn short_repeated_opener_guards_preserve_fields_and_later_matches() {
    for length in [0, 1, 31, 32, 63, 64, 65, 127, 128, 255, 256, 1_024] {
        let padding = "x".repeat(length);
        let valid = format!("{padding}##alpha:beta!! %%alpha;beta::");
        let unicode = format!("{padding}##世界:é!! %%世界;é::");
        let later = format!("{padding}#!bad:part!! %!bad;part:: {valid}");
        let empty_fields = format!("{padding}##:beta!! ##alpha:!! %%;beta:: %%alpha;::");
        let truncated = format!("{padding}##alpha:beta! %%alpha;beta: # %");
        let dense = "##a:b!!##c:d!!%%a;b::%%c;d::".repeat(4);
        let haystacks = [
            "",
            &padding,
            &valid,
            &unicode,
            &later,
            &empty_fields,
            &truncated,
            &dense,
        ];
        assert_reference_parity(RepeatedHashFields, r"##([^:!#]+):([^:!#]+)!!", &haystacks);
        assert_reference_parity(
            RepeatedPercentFields,
            r"%%([^:;%]+);([^:;%]+)::",
            &haystacks,
        );
    }
    for length in [63, 64, 65] {
        let record = "##alpha:beta!!";
        let later = format!("{}{record}", "x".repeat(length - record.len()));
        assert_eq!(later.len(), length);
        assert_reference_parity(RepeatedHashFields, r"##([^:!#]+):([^:!#]+)!!", &[&later]);
    }
}

#[test]
fn short_delimited_field_pairs_preserve_unicode_and_later_matches() {
    for length in [0, 1, 15, 16, 31, 32, 33, 63, 64, 127, 128, 256] {
        let padding = "x".repeat(length);
        let valid = format!("{padding}#abc~:/path! !abc;=#path? #abc~/path!");
        let empty_second = format!("{padding}#abc~:/! !abc;=#? #abc~/!");
        let unicode = format!("{padding}#世界~:/é! !世界;=#é? #世界~/é!");
        let malformed = format!("{padding}#bad~:path! !bad;=path? {valid}");
        let empty_first = format!("{padding}#~:/! !;=#?");
        let raw = r"#([^~]+)~:(/[^!]*)! !([^;]+);=(#[^?]*)\?";
        let haystacks = [
            "",
            &padding,
            &valid,
            &empty_second,
            &unicode,
            &malformed,
            &empty_first,
            raw,
        ];
        assert_reference_parity(TildeFields, r"#([^~]+)~:(/[^!]*)!", &haystacks);
        assert_reference_parity(TildeSimpleFields, r"#([^~]+)~(/[^!]*)!", &haystacks);
        assert_reference_parity(SemicolonFields, r"!([^;]+);=(#[^?]*)\?", &haystacks);
    }
    for length in [31, 32, 33] {
        let record = "#abc~:/path!";
        let later = format!("{}{record}", "x".repeat(length - record.len()));
        assert_eq!(later.len(), length);
        assert_reference_parity(TildeFields, r"#([^~]+)~:(/[^!]*)!", &[&later]);
    }
}

#[test]
fn short_multifield_opener_guards_preserve_later_and_boundary_matches() {
    for length in [63, 64, 65, 127, 128, 129] {
        let record = "[WARN] [a:b {trace: c}]";
        let later = format!("{}{record}", "x".repeat(length - record.len()));
        let partial = format!("{}[WARN] [a:b {{trace:", "x".repeat(length - 19));
        assert_eq!(later.len(), length);
        assert_reference_parity(
            AsciiAuditRecord,
            r"\[WARN\] \[[a-z0-9]+:[a-z0-9]+ \{trace: [a-z0-9]+\}\]",
            &[&later, &partial],
        );
    }
    for length in [0, 1, 31, 32, 63, 64, 65, 127, 128, 129, 255, 256, 1_024] {
        let padding = "x".repeat(length);
        let valid =
            format!("{padding}[WARN] [node7:task2 {{trace: abc123}}] NOTICE jobs#37 ticket=AB!");
        let malformed = format!(
            "{padding}[WARNx] [node7:task2 {{trace: abc123}}] NOTICx jobs#37 ticket=AB! {valid}"
        );
        let unicode = format!("{padding}世界[WARN] [a:b {{trace: c}}]éNOTICE jobs#42 ticket=CD!");
        let missing_fields = format!("{padding}[WARN] [:task {{trace: }}] NOTICE #37 ticket=");
        let haystacks = ["", &padding, &valid, &malformed, &unicode, &missing_fields];
        assert_reference_parity(
            AsciiAuditRecord,
            r"\[WARN\] \[[a-z0-9]+:[a-z0-9]+ \{trace: [a-z0-9]+\}\]",
            &haystacks,
        );
        assert_reference_parity(
            AsciiNoticeRecord,
            r"NOTICE [a-z]+#[0-9]+ ticket=[A-Z]+!",
            &haystacks,
        );
    }
}

#[test]
fn nullable_field_contexts_preserve_empty_runs_and_later_matches() {
    for length in [0, 1, 15, 16, 31, 32, 33, 63, 64, 255, 256, 257, 1_024] {
        let padding = "x".repeat(length);
        let valid = format!("{padding}#z #1z #:z #123:456z !q !bq !,q !bc,defq");
        let later = format!("{padding}#(z #xz ##z #1!q !xq !!q #123:456z");
        let trailing = format!("{padding}#123 !bc # !");
        let unicode = format!("{padding}#世界z #éz #z !世界q !éq !q");
        let dense = format!(
            "{}{}",
            "#z#1:z#(z".repeat(length),
            "!q!bc,q!(q".repeat(length)
        );
        let haystacks = [
            "", "#", "!", &padding, &valid, &later, &trailing, &unicode, &dense,
        ];
        assert_reference_parity(NullableNumericField, r"#([1-6:]*)z", &haystacks);
        assert_reference_parity(NullableLetterField, r"!([b-f,]*)q", &haystacks);
    }
}

#[test]
fn disjoint_literal_counts_skip_only_prefixes_without_any_start() {
    for length in [
        0, 1, 31, 32, 33, 63, 64, 127, 128, 129, 255, 256, 257, 1_024,
    ] {
        let padding = "x".repeat(length);
        let sparse = format!("{padding}never off 4 maybe out 7");
        let false_starts = format!("{padding}n o m o ne of ma ou never4off maybe7out");
        let class_first = format!("4{padding}never off 7{padding}maybe out");
        let unicode = format!("{padding}世界neveré offé 4世界maybeé outé 7");
        let dense = format!(
            "{} {}",
            "444neveroff".repeat(length),
            "777maybeout".repeat(length)
        );
        let haystacks = [
            "",
            &padding,
            &sparse,
            &false_starts,
            &class_first,
            &unicode,
            &dense,
        ];
        assert_reference_parity(DisjointNever, r"(4|never|off)", &haystacks);
        assert_reference_parity(DisjointMaybe, r"(7|maybe|out)", &haystacks);
    }
}

#[test]
fn optional_literal_tail_guards_preserve_all_variants_and_later_matches() {
    for length in [0, 1, 63, 64, 127, 128, 129, 255, 256, 257, 1_024] {
        let padding = "x".repeat(length);
        let mut variants = padding.clone();
        for plural in ["", "s"] {
            for separator in ["", " ", "/"] {
                for ending in ["a", "root"] {
                    write!(variants, " log{plural}{separator}tag{ending}")
                        .expect("writing to a String cannot fail");
                }
            }
        }
        let later = format!("{padding} logs logs/tagx logs/tagroot logtaga");
        let unicode = format!("{padding} 世界logs/tagaé log tagroot 世界taps.endmark");
        let dense = format!("{} logtaga taps.endu", "logs_taps_".repeat(length));
        let haystacks = [
            "",
            "logtaga",
            &padding,
            &variants,
            &later,
            &unicode,
            &dense,
            "taps.endu tap endmark taps.endmark",
        ];
        assert_reference_parity(OptionalLogFields, r"logs?[ /]?tag(a|root)", &haystacks);
        assert_reference_parity(OptionalTapFields, r"taps?[ .]?end(u|mark)", &haystacks);
        let ambiguous = format!("{padding}abbbabbaba");
        assert_reference_parity(
            AmbiguousOptionalFields,
            r"ab?[bc]?b(b|abbaba)",
            &[&ambiguous],
        );
        assert_reference_parity(
            LazyOptionalLogFields,
            r"logs??[ /]??tag(a|root)",
            &haystacks,
        );
    }
}

#[test]
fn numeric_record_prechecks_preserve_later_matches_and_required_field_context() {
    for length in [0, 1, 63, 64, 255, 256, 257, 1_024] {
        let padding = "x".repeat(length);
        let valid = format!("{padding} node12/p/34/s/56 task12:x:34:y:56");
        let later = format!("{padding} node/p/3/s/4 node1/p/2/s/3 task:x:3:y:4 task1:x:2:y:3");
        let context = format!("{padding} e1 k2 node[x]/p/3/s/4 task[x]:x:3:y:4");
        let missing = format!("{padding} node1/p/2 task1:x:2");
        let unicode = format!("{padding} node١/p/٢/s/٣ node1/p/2/s/3 task١:x:٢:y:٣");
        let dense = format!(
            "{} node1/p/2/s/3 task1:x:2:y:3",
            "node_task_".repeat(length)
        );
        let haystacks = [
            "",
            "node[0-9]+/p/[0-9]+/s/[0-9]+",
            &valid,
            &later,
            &context,
            &missing,
            &unicode,
            &dense,
        ];
        assert_reference_parity(
            SlashNumericRecord,
            r"node[0-9]+/p/[0-9]+/s/[0-9]+",
            &haystacks,
        );
        assert_reference_parity(
            ColonNumericRecord,
            r"task[0-9]+:x:[0-9]+:y:[0-9]+",
            &haystacks,
        );
        assert_reference_parity(
            UnicodeSlashNumericRecord,
            r"node\d+/p/\d+/s/\d+",
            &haystacks,
        );
    }
}

#[test]
fn optional_delimiters_preserve_greedy_overlap_and_literal_priority() {
    for length in [0, 1, 63, 64, 255, 256, 257, 1_024] {
        let padding = "x".repeat(length);
        let overlap = format!("{padding}/svc/items/svc/items :topic/path:topic/path");
        let adjacent = format!("{padding}/svc/items//svc/items/ :topic/path::topic/path:");
        let later = format!("{padding}/svc/item /svc/items// /svc/items :topic/path:");
        let unicode = format!("{padding}世界/svc/items/é/svc/items :topic/path:世界:topic/path");
        let dense = format!("{padding}{}", "/svc/items/svc/items//".repeat(40));
        let haystacks = [
            "",
            "/svc/items",
            &overlap,
            &adjacent,
            &later,
            &unicode,
            &dense,
        ];
        assert_reference_parity(OptionalRouteDelimiter, r"/svc/items/?", &haystacks);
        assert_reference_parity(OptionalColonDelimiter, r":topic/path:?", &haystacks);
        assert_reference_parity(LazyRouteDelimiter, r"/svc/items/??", &haystacks);
        assert_reference_parity(
            OrderedRouteDelimiters,
            r"(?:/svc/items/|/svc/items)",
            &haystacks,
        );
        assert_reference_parity(
            ShortFirstRouteDelimiters,
            r"(?:/svc/items|/svc/items/)",
            &haystacks,
        );
        assert_eq!(OptionalRouteDelimiter.count(overlap.as_str()), 1);
        assert_eq!(LazyRouteDelimiter.count(overlap.as_str()), 2);
    }
}

#[test]
fn numeric_literal_contexts_preserve_later_pairs_unicode_and_boundaries() {
    for length in [0, 1, 63, 64, 255, 256, 257, 1_024] {
        let padding = format!("32x47x58x67x {}", "x".repeat(length));
        let valid = format!("{padding} 37123456 42123456.123 57123/456 68123");
        let short = format!("{padding} 370 420 570 680");
        let later = format!("{padding} 370 420 37123456 68123");
        let crossed = format!("{padding} 32123456 47123456 58123 67123");
        let unicode = format!("{padding} 37١٢٣٤٥٦ 42١٢٣٤٥٦ 37١23456 37١x");
        let boundaries = format!("{padding} é37١٢٣٤٥٦ é 37123456 _42123456 37123456x");
        let dense = format!("{} 37123456 57123", "37x42x32x47x58x67x".repeat(length));
        let trailing = format!("{padding} 37 42 57 68 371 421 571 681");
        let haystacks = [
            "",
            "37123456",
            "57123",
            &valid,
            &short,
            &later,
            &crossed,
            &unicode,
            &boundaries,
            &dense,
            &trailing,
        ];
        assert_reference_parity(
            NumericLiteralContext,
            r"\b(37|42)(\d{2})\d{4}(?:\.\d+)?\b",
            &haystacks,
        );
        assert_reference_parity(
            AsciiNumericLiteralContext,
            r"\b(57|68)[0-9]{3}(?:/[0-9]+)?\b",
            &haystacks,
        );
    }
}

#[test]
fn numeric_suffix_prechecks_preserve_later_optional_and_unicode_matches() {
    for length in [0, 1, 63, 64, 255, 256, 257, 1_024] {
        let padding = format!("/ nope # nope {}", "x".repeat(length));
        let later = format!("{padding} release12/34 done build12#34 ready");
        let missing = format!("{padding} release12/34 undone build12#34 unready");
        let later_suffix = format!("{padding} release12/34 nope release56/78 done");
        let earlier_suffix = format!("{padding} done ready release12/34 nope build12#34 nope");
        let repeated = format!("{padding} release1/2 done release3/4 done");
        let unicode = format!("{padding} release١٢/٣٤ done release12/34 done");
        let trailing = format!("{padding} release1/2");
        let haystacks = [
            "",
            "release1/2 done",
            "build1#2 ready",
            &later,
            &missing,
            &later_suffix,
            &earlier_suffix,
            &repeated,
            &unicode,
            &trailing,
        ];
        assert_reference_parity(
            LongPrefixNumericSlashToken,
            r"release[0-9]+/[0-9]+ done",
            &haystacks,
        );
        assert_reference_parity(
            BuildNumericSuffixToken,
            r"build[0-9]+#[0-9]+ ready",
            &haystacks,
        );
        assert_reference_parity(
            OptionalNumericSuffixToken,
            r"release[0-9]+/[0-9]+(?: done)?",
            &haystacks,
        );
        assert_reference_parity(
            UnicodeNumericSuffixToken,
            r"release\d+/\d+ done",
            &haystacks,
        );
    }
}

#[test]
fn numeric_separator_guards_preserve_later_pairs_optional_groups_and_unicode() {
    for length in [0, 1, 63, 64, 255, 256, 257, 1_024] {
        let padding = format!(": {}", "x".repeat(length));
        let later = format!("{padding} q12:34 m12/34 done release12/34 done q1:2");
        let missing = format!("{padding} q12: nope m12/nope done release12/nope done");
        let optional = format!("{padding} q12 q34 q56:789");
        let unicode = format!("{padding} q١٢:٣٤ q12:34");
        let overlapping = format!("{padding} q1::2 q2:34 m1//2 done release1//2 done");
        let trailing = format!("{padding} q1: m1/ release1/");
        let haystacks = [
            "",
            "q1:2",
            "m1/2 done",
            "release1/2 done",
            &later,
            &missing,
            &optional,
            &unicode,
            &overlapping,
            &trailing,
        ];
        assert_reference_parity(NumericColonToken, r"q[0-9]+:[0-9]+", &haystacks);
        assert_reference_parity(NumericSlashToken, r"m[0-9]+/[0-9]+ done", &haystacks);
        assert_reference_parity(
            LongPrefixNumericSlashToken,
            r"release[0-9]+/[0-9]+ done",
            &haystacks,
        );
        assert_reference_parity(
            OptionalNumericColonToken,
            r"q[0-9]+(?::[0-9]+)?",
            &haystacks,
        );
        assert_reference_parity(UnicodeNumericColonToken, r"q\d+:\d+", &haystacks);
    }
}

#[test]
fn bounded_ascii_class_counts_preserve_greedy_chunks_and_short_remainders() {
    for length in [
        0, 1, 2, 3, 10, 11, 12, 19, 20, 21, 22, 23, 31, 32, 63, 64, 255, 256, 257, 1_024,
    ] {
        let run = "g".repeat(length);
        let mixed = format!("{run}#{}#gg#ggg#ggggggggggg#世界g", "k".repeat(length + 1));
        let sparse = format!("{}ggg#{}{run}", "#".repeat(length), "#".repeat(257));
        let prose = "A b cc ddd eeee gggggg hhhhhhhhhhhh café 世界 ".repeat(length.min(64));
        let haystacks = ["", "#", "世界", &run, &mixed, &sparse, &prose];
        assert_reference_parity(BoundedAsciiClass, r"[g-m2-7]{3,11}", &haystacks);
        assert_reference_parity(BoundedLetterClass, r"[A-Za-z]{2,19}", &haystacks);
    }
}

#[test]
fn fixed_width_class_runs_preserve_chunks_and_vector_boundaries() {
    for length in [0, 1, 7, 31, 32, 33, 63, 64, 65, 255, 256, 257, 1_024] {
        let run = "b".repeat(length);
        let short_runs = "bbbq11111 ".repeat(length);
        let joined = format!("{run}q{run}世界{run}");
        let mixed = format!("{}{run}q{}q{run}", "q".repeat(257), "bbq".repeat(4));
        let trailing_short_runs = format!("{}{run}qbbqbbqbbqbb", "q".repeat(257));
        for offset in [0, 1, 15, 16, 31, 32, 63] {
            let padded = format!("{}{run}q{}", "q".repeat(offset), "1".repeat(65));
            assert_reference_parity(
                FixedClassRun,
                r"[b-g1-8]{32}",
                &[
                    "",
                    "q",
                    &run,
                    &short_runs,
                    &joined,
                    &mixed,
                    &trailing_short_runs,
                    &padded,
                ],
            );
        }
    }
}

#[test]
fn fixed_field_pair_retries_preserve_later_pairs_and_openers() {
    for length in [0, 1, 63, 64, 255, 256, 257, 1_024] {
        let padding = format!(". {}", "x".repeat(length));
        let missing_opener = format!("{padding}..x.settings.settings");
        let missing_pair = format!("{padding}#abc.records");
        let later_pair = format!("{padding}#abc.settings #.settings");
        let later_opener = format!("{padding}.settings #tail.settings");
        let split_field = format!("{padding}#abcβ.settings #good.settings");
        let unicode = format!("{padding}世界 #good_name.settings");
        assert_reference_parity(
            FixedFieldRetry,
            r"#[A-Za-z_-]*\.settings",
            &[
                "",
                "#.settings",
                "#abc.settings",
                ".settings #",
                &missing_opener,
                &missing_pair,
                &later_pair,
                &later_opener,
                &split_field,
                &unicode,
            ],
        );
    }
}

#[test]
fn literal_first_space_guards_preserve_unicode_context_and_match_spans() {
    for padding in [0, 1, 63, 64, 255, 256, 257, 1_024] {
        let haystack = format!(
            "{}é \t in\u{2003}世界\r via\nx \u{2003}in x in\u{a0}y via z inx ",
            "x".repeat(padding),
        );
        let dense = "xin via in\u{2003}x".repeat(256);
        let whitespace = " \t\u{b}\u{c}\r\n\u{2003}".repeat(64);
        let haystacks = ["", "x in ", "x via ", &haystack, &dense, &whitespace];
        assert_reference_parity(
            LiteralBeforeHorizontalSpace,
            r"(\S[ \t\x0B\f\r]+)(in\s+)",
            &haystacks,
        );
        assert_reference_parity(
            TripleBeforeHorizontalSpace,
            r"(\S[ \t\r]+)(via\s+)",
            &haystacks,
        );
    }
}

#[test]
fn assignment_ranges_preserve_prefix_quotes_unicode_and_identifier_limits() {
    let pattern =
        r#"^(\s*)(?:bind\s*\[\s*)?['"]?([A-Za-z_][A-Za-z0-9_]*)['"]?\s*(?:,|=>|=|:)\s*(.*)$"#;
    for length in [0, 1, 7, 31, 32, 63, 64, 255, 256, 1_024] {
        let identifier = format!("a{}9_", "B".repeat(length));
        let plain = format!("{identifier}=value");
        let quoted = format!("\u{2003}bind [\"{identifier}' => tail");
        let whitespace = format!("{}'{identifier}'=>\u{2003}value", " \t".repeat(length));
        let unicode_whitespace = format!(
            "{}bind[\u{2003}{identifier},{}",
            "\u{2003}".repeat(length),
            "\t\u{3000}".repeat(length)
        );
        let newline = format!("{identifier}: value\nnext");
        let haystacks = [
            "",
            "x=",
            "bind=tail",
            "bind[",
            "9x=value",
            "β=value",
            "xβ=value",
            "x=\n",
            "'x=tail",
            "x'=tail",
            &plain,
            &quoted,
            &whitespace,
            &unicode_whitespace,
            &newline,
        ];
        assert_reference_parity(RangeAssignment, pattern, &haystacks);
    }
}

#[test]
fn nested_folded_starts_preserve_anchors_boundaries_and_continuations() {
    let pattern = r"(?i)(^zip(\([^)]*\))?!?:|\bzip(s|ped)?\b|\bjet ?zip\b|\bjotzip\b)";
    for padding in [0, 1, 7, 31, 32, 63, 255, 256, 257, 1_024, 4_096] {
        let sparse = format!("{}jjotzip{}", "x".repeat(padding), "y".repeat(padding));
        let positive = format!("{} jotZIP jetZIP ZIPped ", "x".repeat(padding));
        let dense = "jjotzip".repeat(padding.max(1));
        assert_reference_parity(
            NestedFoldedStarts,
            pattern,
            &[
                "",
                "ZIP",
                "zips",
                "zipped",
                "zip\u{17f}",
                "zip(): jotzip",
                "ZIP(value)!: jetzip",
                "zip(",
                "zip(value)",
                "jet zip",
                "jetzip",
                "xjotzipy",
                "x\nzip():",
                "\u{212a}zip",
                "\u{301}ZIP",
                "🦀ZIP",
                &sparse,
                &positive,
                &dense,
            ],
        );
    }
}

#[test]
fn short_required_probes_preserve_context_and_rescans() {
    for padding in [0, 1, 254, 255, 256, 257, 512, 1_024] {
        let prefix = "x".repeat(padding);
        let absent = format!("{prefix}é世界");
        let rejected = format!("{prefix}{{qz(uvz!123{{qz!456(uvz");
        let pair = format!("{prefix}!123{{qAZ!456{{qB");
        let triple = format!("{prefix}!123(uvAZ!456(uvB");
        let dense = format!("{}!123{{qAZ!456(uvB", "{qz(uvz".repeat(256));
        let unicode_digits = format!("{prefix}!١٢٣{{qAZ!٤٥٦(uvB");
        let haystacks = [
            absent.as_str(),
            rejected.as_str(),
            pair.as_str(),
            triple.as_str(),
            dense.as_str(),
            unicode_digits.as_str(),
        ];
        assert_reference_parity(ShortRequiredPair, r"!\d+\{q[A-Z]+", &haystacks);
        assert_reference_parity(ShortRequiredTriple, r"!\d+\(uv[A-Z]+", &haystacks);
    }
}

#[test]
fn finite_path_alternatives_preserve_priority_and_end_anchors() {
    let dense_misses =
        "node_modules/reactx/webpack-runtime.jsx/next/dist/compiled/reactx/".repeat(2_048);
    assert_reference_parity(
        NextPaths,
        NEXT_PATTERN,
        &[
            "",
            "/next/dist/compiled/react/",
            r"\next\dist\compiled\react-dom\",
            "/next/dist/compiled/react-server-dom-webpack/",
            "/next/dist/compiled/react-server-dom-turbopack/",
            "node_modules/react/",
            r"node_modules\scheduler\",
            "node_modules/next/",
            "prefix/.next/static/chunks/webpack.js",
            "prefix/.next/static/chunks/webpack.js suffix",
            "prefix edge-runtime-webpack.js",
            "webpack-runtime.js",
            "webpack-runtime.jsx",
            &dense_misses,
        ],
    );
}

#[test]
fn exact_literals_preserve_utf8_and_non_overlapping_counts() {
    let unicode_dense = "生生日快生快快".repeat(8_192);
    assert_reference_parity(
        Birthday,
        r"生快",
        &[
            "",
            "生快",
            "生日快乐",
            "生快生快",
            "生生快",
            "é生快世界",
            &unicode_dense,
        ],
    );

    let ascii_dense = "Error<strinG>Error<stringx>".repeat(8_192);
    assert_reference_parity(
        ErrorString,
        r"Error<string>",
        &[
            "",
            "Error<string>",
            "xError<string>yError<string>",
            "error<string>",
            "Error<string",
            "Error<string>>",
            &ascii_dense,
        ],
    );
}

#[test]
fn long_ascii_class_runs_preserve_maximal_extent_and_threshold() {
    let below = "A".repeat(31);
    let exact = "A".repeat(32);
    let long = "A+/=_-z09".repeat(8_192);
    let split = format!("{exact}é{exact}!{below}");
    assert_reference_parity(
        LongAsciiRun,
        r"[A-Za-z0-9+/=_-]{32,}",
        &["", &below, &exact, &long, &split, "ordinary short tokens"],
    );
}

#[test]
fn repeated_delimiter_runs_preserve_minimums_and_maximal_extents() {
    for gap in [0, 1, 63, 64, 255, 256, 257, 511, 512, 1_024] {
        let prefix = "x".repeat(gap);
        let isolated = format!("{prefix}{}", "a!b\tc".repeat(1_024));
        let pairs = format!("{isolated}!!\t\t! !!\t");
        let long = format!("{prefix}{} {} end", "!".repeat(65), "\t".repeat(65));
        let boundary = format!("{prefix}!!!\t\t\t! !!\t\t");
        let leading = format!("!!!\t\t\t{isolated}!!!\t\t\t");
        let inputs = ["", "!", "\t", &isolated, &pairs, &long, &boundary, &leading];
        assert_reference_parity(RepeatedBangRun, r"!!+", &inputs);
        assert_reference_parity(RepeatedTabRun, r"\t\t+", &inputs);
        assert_reference_parity(RepeatedThreeBangs, r"!{3,}", &inputs);
    }
}

#[test]
fn fixed_ascii_fields_preserve_delimiters_extents_and_dense_prefixes() {
    let dense = "nopr".repeat(2_048);
    for gap in [0, 1, 63, 64, 255, 256, 257, 4_096] {
        let prefix = format!("{dense}{}", "x".repeat(gap));
        let valid = format!("{prefix}nopr-{} nopr:{}", "a".repeat(19), "f".repeat(23));
        let short = format!("{prefix}nopr-{} nopr:{}", "a".repeat(18), "f".repeat(22));
        let unicode = format!("{prefix}nopr-{}é nopr:{}é", "a".repeat(18), "f".repeat(22));
        let overlapping = format!(
            "{prefix}nopr-nopr-{}nopr-{}",
            "a".repeat(19),
            "b".repeat(19)
        );
        let absent = format!("{}nopr", "x".repeat(gap));
        let inputs = [&*dense, &valid, &short, &unicode, &overlapping, &absent];
        assert_reference_parity(FixedAsciiToken, r"nopr-[0-9a-zA-Z_-]{19}", &inputs);
        assert_reference_parity(FixedAsciiHexToken, r"nopr:[0-9a-f]{23}", &inputs);
    }
}

#[test]
fn repeated_delimiter_pairs_preserve_unicode_runs_and_dense_misses() {
    let dense = ":0:qz :1:qf :qce :q :١٢:qcef ".repeat(1_024);
    for gap in [0, 1, 63, 64, 255, 256, 257, 4_096] {
        let prefix = "x".repeat(gap);
        let positive = format!("{prefix}:١٢:qcef :42:qd");
        let negative = format!("{prefix}:١٢:qz :qce :0: :");
        assert_reference_parity(
            RepeatedDelimiterPair,
            r":\d+:q[c-f]+",
            &["", ":", ":1:q", ":1:qf", &positive, &negative, &dense],
        );
        let separated = format!("{prefix}: xq :42:qd :5::qf :٣:qcef");
        let overlapping = format!("{prefix}: x:7::cf :9:::de :2::e");
        assert_reference_parity(
            RepeatedAsciiDelimiterPair,
            r":[0-9]+:q[c-f]+",
            &[&positive, &negative, &dense, &separated, &overlapping],
        );
        assert_reference_parity(
            RepeatedSameBytePair,
            r":[0-9]+::[c-f]+",
            &[&positive, &negative, &dense, &separated, &overlapping],
        );
    }
}

#[test]
fn mixed_edge_alternatives_preserve_python_whitespace_and_priority() {
    let dense_pairs = ":# \t".repeat(16_384);
    let dense_misses = "ordinary alpha numeric prose".repeat(4_096);
    for haystack in [
        "",
        "[text",
        ": ",
        ":\t",
        ":\u{2003}",
        "text:",
        "text #",
        " #",
        " text",
        "text ",
        "x:\u{00a0}y",
        "x\u{2003}#y",
        "x:\n",
        "x \n",
        "x:\n\n",
        &dense_pairs,
        &dense_misses,
    ] {
        assert_eq!(
            EdgePairs.count(haystack),
            EdgePairs.find_iter(haystack).count(),
            "{EDGE_PATTERN:?} on {haystack:?}"
        );
    }
}
