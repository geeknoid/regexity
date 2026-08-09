//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_alternation_unicode_anchored_003";
regexity::regex!(
    Native0,
    "(?i)\\b(?:token|password|secret|credential|authorization)\\s*[=:]\\s*\\S+",
    dialect = Go
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "(?i)\\b(?:token|password|secret|credential|authorization)\\s*[=:]\\s*\\S+",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "(?i)\\b(?:is|type):(?:pr|pull-?request)\\b",
    dialect = Go
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "(?i)\\b(?:is|type):(?:pr|pull-?request)\\b",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "\\b(?:Partita\\s*IVA|P\\.?\\s?IVA|C\\.?F\\.?)\\s*[:#]?\\s*\\d{11}\\b",
    dialect = Go
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "\\b(?:Partita\\s*IVA|P\\.?\\s?IVA|C\\.?F\\.?)\\s*[:#]?\\s*\\d{11}\\b",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "\\b(?:tcp|udp)\\s+dpt:(\\d+)\\b", dialect = Go);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "\\b(?:tcp|udp)\\s+dpt:(\\d+)\\b", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "\\b(?:CIF|NIF)\\s*[:#]?\\s*[A-HJ-NP-SUVW]\\d{7}[0-9A-J]\\b",
    dialect = Go
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "\\b(?:CIF|NIF)\\s*[:#]?\\s*[A-HJ-NP-SUVW]\\d{7}[0-9A-J]\\b",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "\\b(?:CUI|CIF)\\s*[:#]?\\s*(?:RO)?\\d{2,10}\\b",
    dialect = Go
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "\\b(?:CUI|CIF)\\s*[:#]?\\s*(?:RO)?\\d{2,10}\\b",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "\\b(?:authed|pub|r)\\.(?:Get|Post|Delete)\\(\"([^\"]+)\"",
    dialect = Go
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "\\b(?:authed|pub|r)\\.(?:Get|Post|Delete)\\(\"([^\"]+)\"",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "(?is)\\s+ENCODE\\s+(?:AUTO|RAW|AZ64|BYTEDICT|DELTA|DELTA32K|LZO|MOSTLY8|MOSTLY16|MOSTLY32|RUNLENGTH|TEXT255|TEXT32K|ZSTD)\\b",
    dialect = Go
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "(?is)\\s+ENCODE\\s+(?:AUTO|RAW|AZ64|BYTEDICT|DELTA|DELTA32K|LZO|MOSTLY8|MOSTLY16|MOSTLY32|RUNLENGTH|TEXT255|TEXT32K|ZSTD)\\b",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "(?is)\\s+DISTSTYLE\\s+(?:AUTO|EVEN|KEY|ALL)\\b",
    dialect = Go
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "(?is)\\s+DISTSTYLE\\s+(?:AUTO|EVEN|KEY|ALL)\\b",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "(?is)\\s+(?:LANGUAGE|AS|SET|SECURITY|STABLE|IMMUTABLE|VOLATILE|STRICT|PARALLEL|COST|ROWS|WINDOW|LEAKPROOF|CALLED|RETURNS)\\b",
    dialect = Go
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "(?is)\\s+(?:LANGUAGE|AS|SET|SECURITY|STABLE|IMMUTABLE|VOLATILE|STRICT|PARALLEL|COST|ROWS|WINDOW|LEAKPROOF|CALLED|RETURNS)\\b",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "(?i)<(/?\\w+/\\w+|/[\\w ]+/|/?(html|head|script|style|%|\\?)\\b)",
    dialect = Go
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "(?i)<(/?\\w+/\\w+|/[\\w ]+/|/?(html|head|script|style|%|\\?)\\b)",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "github.com/cockroachdb/cockroach/pkg/(?P<capture>(bytes|context|encoding/binary|errors|fmt|io|math|github\\.com|(google\\.)?golang\\.org)([^a-z]|$$))",
    dialect = Go
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "github.com/cockroachdb/cockroach/pkg/(?P<capture>(bytes|context|encoding/binary|errors|fmt|io|math|github\\.com|(google\\.)?golang\\.org)([^a-z]|$$))",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "(?i)(?:please\\s+wait|try\\s+again\\s+in|retry\\s+after)\\s+(\\d+)\\s*(?:seconds?|secs?|s)\\b",
    dialect = Go
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "(?i)(?:please\\s+wait|try\\s+again\\s+in|retry\\s+after)\\s+(\\d+)\\s*(?:seconds?|secs?|s)\\b",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "(?i:\\s+as\\s+|\\s+)([\\w\\-_\\.]+)$",
    dialect = Go
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "(?i:\\s+as\\s+|\\s+)([\\w\\-_\\.]+)$",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "(?i)(?:^|[\\n.;])\\s*deprecated\\b", dialect = Go);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "(?i)(?:^|[\\n.;])\\s*deprecated\\b", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "(?i)(?:^|[^\\w:.])(\\d+[ \\t]+(?:failed|failures?|errors?|warnings?|problems?))\\b",
    dialect = Go
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "(?i)(?:^|[^\\w:.])(\\d+[ \\t]+(?:failed|failures?|errors?|warnings?|problems?))\\b",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "(?:^|[^\\w~./-])(~?/[\\w~./+@-]+)", dialect = Go);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "(?:^|[^\\w~./-])(~?/[\\w~./+@-]+)", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "(?:^|[^A-Za-z0-9_/])(/(?:api|v\\d+|internal|public|graphql)[A-Za-z0-9_\\-{}:./]*)",
    dialect = Go
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "(?:^|[^A-Za-z0-9_/])(/(?:api|v\\d+|internal|public|graphql)[A-Za-z0-9_\\-{}:./]*)",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "(?:^|\\s)(<[^>]+>|\\[[^\\]]+\\])", dialect = Go);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "(?:^|\\s)(<[^>]+>|\\[[^\\]]+\\])", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "(?i)(?:^|\\s)CYCLE", dialect = Go);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "(?i)(?:^|\\s)CYCLE", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "(?i)(?:^|\\s)MINVALUE\\s+(-?\\d+)", dialect = Go);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "(?i)(?:^|\\s)MINVALUE\\s+(-?\\d+)", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "(?i)(?:^|\\s)MAXVALUE\\s+(-?\\d+)", dialect = Go);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "(?i)(?:^|\\s)MAXVALUE\\s+(-?\\d+)", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "(?:^|[^A-Za-z0-9+/])(?:[A-Za-z0-9+/]{40,}={0,2})(?:$|[^A-Za-z0-9+/=])",
    dialect = Go
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "(?:^|[^A-Za-z0-9+/])(?:[A-Za-z0-9+/]{40,}={0,2})(?:$|[^A-Za-z0-9+/=])",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "(?:^|\\s)sing-box::", dialect = Go);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "(?:^|\\s)sing-box::", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "(?i)(?:^|\\s)(?:/users/|/home/|/private/|/tmp/|~/)\\S+",
    dialect = Go
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "(?i)(?:^|\\s)(?:/users/|/home/|/private/|/tmp/|~/)\\S+",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "(?:^|\\s)(?:<[^>]+>|\\[[^\\]]+\\])", dialect = Go);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "(?:^|\\s)(?:<[^>]+>|\\[[^\\]]+\\])", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "(?:^|/)data/([^/]{2,})$", dialect = Go);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "(?:^|/)data/([^/]{2,})$", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "(?:^|\\n)diff\\s--git.*\\s(\"?)b/(.*)",
    dialect = Go
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "(?:^|\\n)diff\\s--git.*\\s(\"?)b/(.*)",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "(?im)(?:^|[,(])\\s*(\"?[a-z_][a-z0-9_]*\"?)\\s+varchar\\s*\\(\\s*(\\d+)\\s*\\)",
    dialect = Go
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "(?im)(?:^|[,(])\\s*(\"?[a-z_][a-z0-9_]*\"?)\\s+varchar\\s*\\(\\s*(\\d+)\\s*\\)",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "(?m)(?:^|\\n)[^\\n:]*?([A-Za-z_][A-Za-z0-9_]*):\\s+(\\S+)\\s+(model|KV|compute|output|RS)\\s+buffer size\\s*=\\s*([\\d.]+)\\s*MiB",
    dialect = Go
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "(?m)(?:^|\\n)[^\\n:]*?([A-Za-z_][A-Za-z0-9_]*):\\s+(\\S+)\\s+(model|KV|compute|output|RS)\\s+buffer size\\s*=\\s*([\\d.]+)\\s*MiB",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "(?:\\s|^|\\(|\\[)([0-9a-zA-Z-_\\.]+/[0-9a-zA-Z-_\\.]+[#!][0-9]+)(?:\\s|$|\\)|\\]|[:;,.?!]\\s|[:;,.?!]$)",
    dialect = Go
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "(?:\\s|^|\\(|\\[)([0-9a-zA-Z-_\\.]+/[0-9a-zA-Z-_\\.]+[#!][0-9]+)(?:\\s|$|\\)|\\]|[:;,.?!]\\s|[:;,.?!]$)",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "(?:\\s|^|\\(|\\[)(@[-\\w][-.\\w]*?|@[-\\w][-.\\w]*?/[-\\w][-.\\w]*?)(?:\\s|$|[:,;.?!](\\s|$)|'|\\)|\\])",
    dialect = Go
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "(?:\\s|^|\\(|\\[)(@[-\\w][-.\\w]*?|@[-\\w][-.\\w]*?/[-\\w][-.\\w]*?)(?:\\s|$|[:,;.?!](\\s|$)|'|\\)|\\])",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 16493usize,
        id: "9152023c7c4e614f",
        pattern: "(?i)\\b(?:token|password|secret|credential|authorization)\\s*[=:]\\s*\\S+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/johnjallday/ori-agent/blob/4a71292df2217e6d4c28c5b2577c5a5ceeec9c5f/internal/runtimecapability/service.go#L26",
        dialect: "go",
        native: Some(native_count_0),
        rust: Some(rust_count_0),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 1usize,
        index: 1492usize,
        id: "5ebf1ac775da4d7c",
        pattern: "(?i)\\b(?:is|type):(?:pr|pull-?request)\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/cli/cli/blob/cc831722b71c3fc1603e6473bd1d9da27c0605e5/pkg/cmd/issue/list/http.go",
        dialect: "go",
        native: Some(native_count_1),
        rust: Some(rust_count_1),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 2usize,
        index: 16283usize,
        id: "dd6671dfffcac58d",
        pattern: "\\b(?:Partita\\s*IVA|P\\.?\\s?IVA|C\\.?F\\.?)\\s*[:#]?\\s*\\d{11}\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/baditaflorin/go_tos_finder/blob/2b7714f9e9ea5c3b2b71aad173a886671944b9a2/imprint_vat.go#L174",
        dialect: "go",
        native: Some(native_count_2),
        rust: Some(rust_count_2),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 3usize,
        index: 15834usize,
        id: "7759770bf841c1d5",
        pattern: "\\b(?:tcp|udp)\\s+dpt:(\\d+)\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/urnetwork/warp/blob/1282bc30232582afeb321f3afc9521c7201161f1/warpctl/run.go#L2087",
        dialect: "go",
        native: Some(native_count_3),
        rust: Some(rust_count_3),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 4usize,
        index: 16282usize,
        id: "7f1c43086e4ef4ce",
        pattern: "\\b(?:CIF|NIF)\\s*[:#]?\\s*[A-HJ-NP-SUVW]\\d{7}[0-9A-J]\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/baditaflorin/go_tos_finder/blob/2b7714f9e9ea5c3b2b71aad173a886671944b9a2/imprint_vat.go#L172",
        dialect: "go",
        native: Some(native_count_4),
        rust: Some(rust_count_4),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 5usize,
        index: 16276usize,
        id: "d8f19cbbd7f51497",
        pattern: "\\b(?:CUI|CIF)\\s*[:#]?\\s*(?:RO)?\\d{2,10}\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/baditaflorin/go_tos_finder/blob/2b7714f9e9ea5c3b2b71aad173a886671944b9a2/imprint_vat.go#L147",
        dialect: "go",
        native: Some(native_count_5),
        rust: Some(rust_count_5),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 6usize,
        index: 16082usize,
        id: "9120e28891e01468",
        pattern: "\\b(?:authed|pub|r)\\.(?:Get|Post|Delete)\\(\"([^\"]+)\"",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gaboracnicolai/talyvor-lens/blob/074c13ab73bc6b9142d91174d512a97c0ae5f602/cmd/lens/route_registration_scan_table_test.go#L16",
        dialect: "go",
        native: Some(native_count_6),
        rust: Some(rust_count_6),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 7usize,
        index: 16606usize,
        id: "af64542ec7d7d4ac",
        pattern: "(?is)\\s+ENCODE\\s+(?:AUTO|RAW|AZ64|BYTEDICT|DELTA|DELTA32K|LZO|MOSTLY8|MOSTLY16|MOSTLY32|RUNLENGTH|TEXT255|TEXT32K|ZSTD)\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/dosco/graphjin/blob/338293d0ea5d629776a8ba02a23cbddb08ccc1cd/tests/hostedemu/redshift/translate.go#L430",
        dialect: "go",
        native: Some(native_count_7),
        rust: Some(rust_count_7),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 8usize,
        index: 16602usize,
        id: "c2a4cbc5313435f5",
        pattern: "(?is)\\s+DISTSTYLE\\s+(?:AUTO|EVEN|KEY|ALL)\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/dosco/graphjin/blob/338293d0ea5d629776a8ba02a23cbddb08ccc1cd/tests/hostedemu/redshift/translate.go#L426",
        dialect: "go",
        native: Some(native_count_8),
        rust: Some(rust_count_8),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 9usize,
        index: 15867usize,
        id: "a7b16cd7398b8379",
        pattern: "(?is)\\s+(?:LANGUAGE|AS|SET|SECURITY|STABLE|IMMUTABLE|VOLATILE|STRICT|PARALLEL|COST|ROWS|WINDOW|LEAKPROOF|CALLED|RETURNS)\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mstgnz/sqlmapper/blob/2ceecd5ad35b65bd02eb96b29e4524e112ad18a2/postgres/postgres.go#L137",
        dialect: "go",
        native: Some(native_count_9),
        rust: Some(rust_count_9),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 10usize,
        index: 1475usize,
        id: "c12331710a9ce734",
        pattern: "(?i)<(/?\\w+/\\w+|/[\\w ]+/|/?(html|head|script|style|%|\\?)\\b)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/markup/html.go",
        dialect: "go",
        native: Some(native_count_10),
        rust: Some(rust_count_10),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 11usize,
        index: 16675usize,
        id: "b972fda16c027a97",
        pattern: "github.com/cockroachdb/cockroach/pkg/(?P<capture>(bytes|context|encoding/binary|errors|fmt|io|math|github\\.com|(google\\.)?golang\\.org)([^a-z]|$$))",
        engine: "Go regexp (RE2)",
        url: "https://github.com/asozialesnetzwerk/cockroach/blob/91bc1a739e364db7444dc5ce77df4c37fbc990e8/pkg/cmd/protoc-gen-gogoroach/main.go#L25",
        dialect: "go",
        native: Some(native_count_11),
        rust: Some(rust_count_11),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 12usize,
        index: 16377usize,
        id: "d99ab5d40de9281e",
        pattern: "(?i)(?:please\\s+wait|try\\s+again\\s+in|retry\\s+after)\\s+(\\d+)\\s*(?:seconds?|secs?|s)\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/haj/loopback-llm-gateway/blob/706884fb2e5bde2b15426782f76f455bdcd77b18/tests/e2e/clis/clis_test.go#L239",
        dialect: "go",
        native: Some(native_count_12),
        rust: Some(rust_count_12),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 13usize,
        index: 1610usize,
        id: "8391124251e8d1c3",
        pattern: "(?i:\\s+as\\s+|\\s+)([\\w\\-_\\.]+)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/pocketbase/pocketbase/blob/bc8ffed4e7265a70a6e8de76c0b0b48b945e19ef/tools/dbutils/select.go",
        dialect: "go",
        native: Some(native_count_13),
        rust: Some(rust_count_13),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 14usize,
        index: 1447usize,
        id: "6e82a9261394cce9",
        pattern: "(?i)(?:^|[\\n.;])\\s*deprecated\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/build/openapi3gen/convert.go",
        dialect: "go",
        native: Some(native_count_14),
        rust: Some(rust_count_14),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 15usize,
        index: 15673usize,
        id: "f1361f988f22f0c0",
        pattern: "(?i)(?:^|[^\\w:.])(\\d+[ \\t]+(?:failed|failures?|errors?|warnings?|problems?))\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/JuliusBrussee/caveman/blob/17f9f2ec2377b0bfe16b52ee03a462e7f0a02bc8/rewriter/gate.go#L60",
        dialect: "go",
        native: Some(native_count_15),
        rust: Some(rust_count_15),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 16usize,
        index: 16483usize,
        id: "6a04a9d8969094a6",
        pattern: "(?:^|[^\\w~./-])(~?/[\\w~./+@-]+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/jitokim/oh-my-graph/blob/2bffec3abf4d9287946aa0ea7f98f556519a6b26/internal/coordinator/unisolated.go#L80",
        dialect: "go",
        native: Some(native_count_16),
        rust: Some(rust_count_16),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 17usize,
        index: 16688usize,
        id: "f4f809dc1004996c",
        pattern: "(?:^|[^A-Za-z0-9_/])(/(?:api|v\\d+|internal|public|graphql)[A-Za-z0-9_\\-{}:./]*)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/faridzy09/doc-analyzer/blob/fb0a7812101348915724e4da171cbeb438d0126b/prd-analyzer/internal/syncgap/contract.go#L65",
        dialect: "go",
        native: Some(native_count_17),
        rust: Some(rust_count_17),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 18usize,
        index: 15792usize,
        id: "243153e4caf558ce",
        pattern: "(?:^|\\s)(<[^>]+>|\\[[^\\]]+\\])",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mvanhorn/printing-press-library/blob/1af8d703aa36f1da832b5146e0948acfaa7620b9/library/ai/pinecone/internal/mcp/cobratree/typemap.go#L16",
        dialect: "go",
        native: Some(native_count_18),
        rust: Some(rust_count_18),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 19usize,
        index: 15856usize,
        id: "25fa015669342b2b",
        pattern: "(?i)(?:^|\\s)CYCLE",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mstgnz/sqlmapper/blob/2ceecd5ad35b65bd02eb96b29e4524e112ad18a2/postgres/postgres.go#L105",
        dialect: "go",
        native: Some(native_count_19),
        rust: Some(rust_count_19),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 20usize,
        index: 15852usize,
        id: "5eb3ad6697009b00",
        pattern: "(?i)(?:^|\\s)MINVALUE\\s+(-?\\d+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mstgnz/sqlmapper/blob/2ceecd5ad35b65bd02eb96b29e4524e112ad18a2/postgres/postgres.go#L101",
        dialect: "go",
        native: Some(native_count_20),
        rust: Some(rust_count_20),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 21usize,
        index: 15853usize,
        id: "c09b41d260789b3e",
        pattern: "(?i)(?:^|\\s)MAXVALUE\\s+(-?\\d+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mstgnz/sqlmapper/blob/2ceecd5ad35b65bd02eb96b29e4524e112ad18a2/postgres/postgres.go#L102",
        dialect: "go",
        native: Some(native_count_21),
        rust: Some(rust_count_21),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 22usize,
        index: 16142usize,
        id: "bb1537ecc0e0ba3b",
        pattern: "(?:^|[^A-Za-z0-9+/])(?:[A-Za-z0-9+/]{40,}={0,2})(?:$|[^A-Za-z0-9+/=])",
        engine: "Go regexp (RE2)",
        url: "https://github.com/issacnitin/RealDiff/blob/64b7bc2946ce61536f6b7baf9d938c7baf632013/src/RealDiff.Go/internal/runtime/canonical/canonical.go#L41",
        dialect: "go",
        native: Some(native_count_22),
        rust: Some(rust_count_22),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 23usize,
        index: 16021usize,
        id: "09cabb5fb2ee1bdb",
        pattern: "(?:^|\\s)sing-box::",
        engine: "Go regexp (RE2)",
        url: "https://github.com/SealinGp/sing-box-easy/blob/b49da3c5175b88963a07b8cfc9336599746137f6/app/pkg/service/logs.go#L126",
        dialect: "go",
        native: Some(native_count_23),
        rust: Some(rust_count_23),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 24usize,
        index: 16488usize,
        id: "9d543809b988c03b",
        pattern: "(?i)(?:^|\\s)(?:/users/|/home/|/private/|/tmp/|~/)\\S+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/johnjallday/ori-agent/blob/4a71292df2217e6d4c28c5b2577c5a5ceeec9c5f/internal/runtimecapability/service.go#L21",
        dialect: "go",
        native: Some(native_count_24),
        rust: Some(rust_count_24),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 25usize,
        index: 15791usize,
        id: "d7721c236aa7fa9d",
        pattern: "(?:^|\\s)(?:<[^>]+>|\\[[^\\]]+\\])",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mvanhorn/printing-press-library/blob/1af8d703aa36f1da832b5146e0948acfaa7620b9/library/ai/pinecone/internal/mcp/cobratree/typemap.go#L15",
        dialect: "go",
        native: Some(native_count_25),
        rust: Some(rust_count_25),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 26usize,
        index: 1039usize,
        id: "1599ae7df80a505d",
        pattern: "(?:^|/)data/([^/]{2,})$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/rclone/rclone/blob/8869a848f2290681a44f681ce57e3754876a4a8f/cmd/serve/restic/restic.go",
        dialect: "go",
        native: Some(native_count_26),
        rust: Some(rust_count_26),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 27usize,
        index: 1065usize,
        id: "2f5e4eefadba8e5c",
        pattern: "(?:^|\\n)diff\\s--git.*\\s(\"?)b/(.*)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/cli/cli/blob/cc831722b71c3fc1603e6473bd1d9da27c0605e5/pkg/cmd/pr/diff/diff.go",
        dialect: "go",
        native: Some(native_count_27),
        rust: Some(rust_count_27),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 28usize,
        index: 1615usize,
        id: "405c697e233a4eac",
        pattern: "(?im)(?:^|[,(])\\s*(\"?[a-z_][a-z0-9_]*\"?)\\s+varchar\\s*\\(\\s*(\\d+)\\s*\\)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/temporalio/temporal/blob/30e0884ac084ecb923b717c3f3f446f72d615e4d/common/persistence/sql/sqlplugin/sqlite/schema_rewriter.go",
        dialect: "go",
        native: Some(native_count_28),
        rust: Some(rust_count_28),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 29usize,
        index: 15731usize,
        id: "559c2c44e8870aea",
        pattern: "(?m)(?:^|\\n)[^\\n:]*?([A-Za-z_][A-Za-z0-9_]*):\\s+(\\S+)\\s+(model|KV|compute|output|RS)\\s+buffer size\\s*=\\s*([\\d.]+)\\s*MiB",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ollama/ollama/blob/f96e7aa0513b9973a0ccc71be414c2ecb9d65b1a/llm/llama_server.go#L2737",
        dialect: "go",
        native: Some(native_count_29),
        rust: Some(rust_count_29),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 30usize,
        index: 1019usize,
        id: "3734f78d177acafc",
        pattern: "(?:\\s|^|\\(|\\[)([0-9a-zA-Z-_\\.]+/[0-9a-zA-Z-_\\.]+[#!][0-9]+)(?:\\s|$|\\)|\\]|[:;,.?!]\\s|[:;,.?!]$)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/references/references.go",
        dialect: "go",
        native: Some(native_count_30),
        rust: Some(rust_count_30),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 31usize,
        index: 1016usize,
        id: "803abe2f465f5adf",
        pattern: "(?:\\s|^|\\(|\\[)(@[-\\w][-.\\w]*?|@[-\\w][-.\\w]*?/[-\\w][-.\\w]*?)(?:\\s|$|[:,;.?!](\\s|$)|'|\\)|\\])",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/references/references.go",
        dialect: "go",
        native: Some(native_count_31),
        rust: Some(rust_count_31),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
];
mod measurements {
    use super::*;
    fn setup_rust_9152023c7c4e614f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9152023C7C4E614F,
        GROUP_NAME,
        "count_rust_i_b_token_password_9152023c7c4e614f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9152023c7c4e614f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9152023c7c4e614f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9152023c7c4e614f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9152023c7c4e614f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9152023c7c4e614f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9152023c7c4e614f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9152023c7c4e614f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9152023c7c4e614f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9152023c7c4e614f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9152023c7c4e614f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9152023c7c4e614f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9152023c7c4e614f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9152023c7c4e614f)]
    fn rust_9152023c7c4e614f(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9152023c7c4e614f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9152023c7c4e614f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9152023C7C4E614F,
        GROUP_NAME,
        "count_rust_i_b_token_password_9152023c7c4e614f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9152023c7c4e614f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9152023c7c4e614f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9152023c7c4e614f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9152023c7c4e614f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9152023c7c4e614f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9152023c7c4e614f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9152023c7c4e614f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9152023c7c4e614f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9152023c7c4e614f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9152023c7c4e614f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9152023c7c4e614f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9152023c7c4e614f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9152023c7c4e614f)]
    fn reference_9152023c7c4e614f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9152023c7c4e614f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5ebf1ac775da4d7c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5EBF1AC775DA4D7C,
        GROUP_NAME,
        "count_rust_i_b_is_type_5ebf1ac775da4d7c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5ebf1ac775da4d7c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5ebf1ac775da4d7c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5ebf1ac775da4d7c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5ebf1ac775da4d7c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5ebf1ac775da4d7c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5ebf1ac775da4d7c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5ebf1ac775da4d7c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5ebf1ac775da4d7c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5ebf1ac775da4d7c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5ebf1ac775da4d7c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5ebf1ac775da4d7c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5ebf1ac775da4d7c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5ebf1ac775da4d7c)]
    fn rust_5ebf1ac775da4d7c(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5ebf1ac775da4d7c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5ebf1ac775da4d7c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5EBF1AC775DA4D7C,
        GROUP_NAME,
        "count_rust_i_b_is_type_5ebf1ac775da4d7c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5ebf1ac775da4d7c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5ebf1ac775da4d7c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5ebf1ac775da4d7c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5ebf1ac775da4d7c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5ebf1ac775da4d7c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5ebf1ac775da4d7c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5ebf1ac775da4d7c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5ebf1ac775da4d7c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5ebf1ac775da4d7c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5ebf1ac775da4d7c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5ebf1ac775da4d7c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5ebf1ac775da4d7c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5ebf1ac775da4d7c)]
    fn reference_5ebf1ac775da4d7c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5ebf1ac775da4d7c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dd6671dfffcac58d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DD6671DFFFCAC58D,
        GROUP_NAME,
        "count_rust_b_partita_s_iva_dd6671dfffcac58d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dd6671dfffcac58d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dd6671dfffcac58d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dd6671dfffcac58d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dd6671dfffcac58d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dd6671dfffcac58d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dd6671dfffcac58d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dd6671dfffcac58d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dd6671dfffcac58d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dd6671dfffcac58d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dd6671dfffcac58d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dd6671dfffcac58d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dd6671dfffcac58d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dd6671dfffcac58d)]
    fn rust_dd6671dfffcac58d(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dd6671dfffcac58d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dd6671dfffcac58d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DD6671DFFFCAC58D,
        GROUP_NAME,
        "count_rust_b_partita_s_iva_dd6671dfffcac58d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dd6671dfffcac58d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dd6671dfffcac58d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dd6671dfffcac58d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dd6671dfffcac58d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dd6671dfffcac58d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dd6671dfffcac58d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dd6671dfffcac58d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dd6671dfffcac58d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dd6671dfffcac58d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dd6671dfffcac58d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dd6671dfffcac58d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dd6671dfffcac58d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dd6671dfffcac58d)]
    fn reference_dd6671dfffcac58d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dd6671dfffcac58d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7759770bf841c1d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7759770BF841C1D5,
        GROUP_NAME,
        "count_rust_b_tcp_udp_s_7759770bf841c1d5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7759770bf841c1d5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7759770bf841c1d5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7759770bf841c1d5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7759770bf841c1d5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7759770bf841c1d5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7759770bf841c1d5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7759770bf841c1d5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7759770bf841c1d5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7759770bf841c1d5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7759770bf841c1d5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7759770bf841c1d5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7759770bf841c1d5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7759770bf841c1d5)]
    fn rust_7759770bf841c1d5(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7759770bf841c1d5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7759770bf841c1d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7759770BF841C1D5,
        GROUP_NAME,
        "count_rust_b_tcp_udp_s_7759770bf841c1d5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7759770bf841c1d5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7759770bf841c1d5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7759770bf841c1d5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7759770bf841c1d5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7759770bf841c1d5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7759770bf841c1d5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7759770bf841c1d5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7759770bf841c1d5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7759770bf841c1d5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7759770bf841c1d5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7759770bf841c1d5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7759770bf841c1d5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7759770bf841c1d5)]
    fn reference_7759770bf841c1d5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7759770bf841c1d5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7f1c43086e4ef4ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7F1C43086E4EF4CE,
        GROUP_NAME,
        "count_rust_b_cif_nif_s_7f1c43086e4ef4ce"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7f1c43086e4ef4ce)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7f1c43086e4ef4ce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7f1c43086e4ef4ce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7f1c43086e4ef4ce)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7f1c43086e4ef4ce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7f1c43086e4ef4ce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7f1c43086e4ef4ce)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7f1c43086e4ef4ce)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7f1c43086e4ef4ce)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7f1c43086e4ef4ce)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7f1c43086e4ef4ce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7f1c43086e4ef4ce)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7f1c43086e4ef4ce)]
    fn rust_7f1c43086e4ef4ce(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7f1c43086e4ef4ce"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7f1c43086e4ef4ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7F1C43086E4EF4CE,
        GROUP_NAME,
        "count_rust_b_cif_nif_s_7f1c43086e4ef4ce"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7f1c43086e4ef4ce)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7f1c43086e4ef4ce)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7f1c43086e4ef4ce)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7f1c43086e4ef4ce)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7f1c43086e4ef4ce)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7f1c43086e4ef4ce)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7f1c43086e4ef4ce)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7f1c43086e4ef4ce)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7f1c43086e4ef4ce)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7f1c43086e4ef4ce)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7f1c43086e4ef4ce)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7f1c43086e4ef4ce)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7f1c43086e4ef4ce)]
    fn reference_7f1c43086e4ef4ce(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7f1c43086e4ef4ce"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d8f19cbbd7f51497(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D8F19CBBD7F51497,
        GROUP_NAME,
        "count_rust_b_cui_cif_s_d8f19cbbd7f51497"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d8f19cbbd7f51497)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d8f19cbbd7f51497)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d8f19cbbd7f51497)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d8f19cbbd7f51497)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d8f19cbbd7f51497)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d8f19cbbd7f51497)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d8f19cbbd7f51497)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d8f19cbbd7f51497)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d8f19cbbd7f51497)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d8f19cbbd7f51497)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d8f19cbbd7f51497)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d8f19cbbd7f51497)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d8f19cbbd7f51497)]
    fn rust_d8f19cbbd7f51497(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d8f19cbbd7f51497"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d8f19cbbd7f51497(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D8F19CBBD7F51497,
        GROUP_NAME,
        "count_rust_b_cui_cif_s_d8f19cbbd7f51497"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d8f19cbbd7f51497)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d8f19cbbd7f51497)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d8f19cbbd7f51497)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d8f19cbbd7f51497)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d8f19cbbd7f51497)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d8f19cbbd7f51497)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d8f19cbbd7f51497)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d8f19cbbd7f51497)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d8f19cbbd7f51497)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d8f19cbbd7f51497)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d8f19cbbd7f51497)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d8f19cbbd7f51497)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d8f19cbbd7f51497)]
    fn reference_d8f19cbbd7f51497(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d8f19cbbd7f51497"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9120e28891e01468(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9120E28891E01468,
        GROUP_NAME,
        "count_rust_b_authed_pub_r_9120e28891e01468"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9120e28891e01468)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9120e28891e01468)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9120e28891e01468)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9120e28891e01468)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9120e28891e01468)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9120e28891e01468)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9120e28891e01468)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9120e28891e01468)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9120e28891e01468)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9120e28891e01468)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9120e28891e01468)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9120e28891e01468)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9120e28891e01468)]
    fn rust_9120e28891e01468(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9120e28891e01468"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9120e28891e01468(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9120E28891E01468,
        GROUP_NAME,
        "count_rust_b_authed_pub_r_9120e28891e01468"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9120e28891e01468)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9120e28891e01468)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9120e28891e01468)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9120e28891e01468)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9120e28891e01468)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9120e28891e01468)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9120e28891e01468)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9120e28891e01468)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9120e28891e01468)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9120e28891e01468)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9120e28891e01468)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9120e28891e01468)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9120e28891e01468)]
    fn reference_9120e28891e01468(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9120e28891e01468"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_af64542ec7d7d4ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AF64542EC7D7D4AC,
        GROUP_NAME,
        "count_rust_is_s_encode_s_af64542ec7d7d4ac"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_af64542ec7d7d4ac)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_af64542ec7d7d4ac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_af64542ec7d7d4ac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_af64542ec7d7d4ac)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_af64542ec7d7d4ac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_af64542ec7d7d4ac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_af64542ec7d7d4ac)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_af64542ec7d7d4ac)]
    #[bench::space_run(args = (8usize), setup = setup_rust_af64542ec7d7d4ac)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_af64542ec7d7d4ac)]
    #[bench::alternating(args = (10usize), setup = setup_rust_af64542ec7d7d4ac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_af64542ec7d7d4ac)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_af64542ec7d7d4ac)]
    fn rust_af64542ec7d7d4ac(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_af64542ec7d7d4ac"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_af64542ec7d7d4ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AF64542EC7D7D4AC,
        GROUP_NAME,
        "count_rust_is_s_encode_s_af64542ec7d7d4ac"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_af64542ec7d7d4ac)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_af64542ec7d7d4ac)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_af64542ec7d7d4ac)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_af64542ec7d7d4ac)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_af64542ec7d7d4ac)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_af64542ec7d7d4ac)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_af64542ec7d7d4ac)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_af64542ec7d7d4ac)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_af64542ec7d7d4ac)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_af64542ec7d7d4ac)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_af64542ec7d7d4ac)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_af64542ec7d7d4ac)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_af64542ec7d7d4ac)]
    fn reference_af64542ec7d7d4ac(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_af64542ec7d7d4ac"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c2a4cbc5313435f5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C2A4CBC5313435F5,
        GROUP_NAME,
        "count_rust_is_s_diststyle_s_c2a4cbc5313435f5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c2a4cbc5313435f5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c2a4cbc5313435f5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c2a4cbc5313435f5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c2a4cbc5313435f5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c2a4cbc5313435f5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c2a4cbc5313435f5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c2a4cbc5313435f5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c2a4cbc5313435f5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c2a4cbc5313435f5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c2a4cbc5313435f5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c2a4cbc5313435f5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c2a4cbc5313435f5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c2a4cbc5313435f5)]
    fn rust_c2a4cbc5313435f5(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c2a4cbc5313435f5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c2a4cbc5313435f5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C2A4CBC5313435F5,
        GROUP_NAME,
        "count_rust_is_s_diststyle_s_c2a4cbc5313435f5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c2a4cbc5313435f5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c2a4cbc5313435f5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c2a4cbc5313435f5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c2a4cbc5313435f5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c2a4cbc5313435f5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c2a4cbc5313435f5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c2a4cbc5313435f5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c2a4cbc5313435f5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c2a4cbc5313435f5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c2a4cbc5313435f5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c2a4cbc5313435f5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c2a4cbc5313435f5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c2a4cbc5313435f5)]
    fn reference_c2a4cbc5313435f5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c2a4cbc5313435f5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a7b16cd7398b8379(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A7B16CD7398B8379,
        GROUP_NAME,
        "count_rust_is_s_language_as_a7b16cd7398b8379"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a7b16cd7398b8379)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a7b16cd7398b8379)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a7b16cd7398b8379)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a7b16cd7398b8379)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a7b16cd7398b8379)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a7b16cd7398b8379)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a7b16cd7398b8379)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a7b16cd7398b8379)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a7b16cd7398b8379)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a7b16cd7398b8379)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a7b16cd7398b8379)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a7b16cd7398b8379)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a7b16cd7398b8379)]
    fn rust_a7b16cd7398b8379(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a7b16cd7398b8379"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a7b16cd7398b8379(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A7B16CD7398B8379,
        GROUP_NAME,
        "count_rust_is_s_language_as_a7b16cd7398b8379"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a7b16cd7398b8379)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a7b16cd7398b8379)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a7b16cd7398b8379)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a7b16cd7398b8379)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a7b16cd7398b8379)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a7b16cd7398b8379)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a7b16cd7398b8379)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a7b16cd7398b8379)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a7b16cd7398b8379)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a7b16cd7398b8379)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a7b16cd7398b8379)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a7b16cd7398b8379)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a7b16cd7398b8379)]
    fn reference_a7b16cd7398b8379(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a7b16cd7398b8379"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c12331710a9ce734(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C12331710A9CE734,
        GROUP_NAME,
        "count_rust_i_w_w_w_c12331710a9ce734"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c12331710a9ce734)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c12331710a9ce734)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c12331710a9ce734)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c12331710a9ce734)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c12331710a9ce734)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c12331710a9ce734)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c12331710a9ce734)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c12331710a9ce734)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c12331710a9ce734)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c12331710a9ce734)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c12331710a9ce734)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c12331710a9ce734)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c12331710a9ce734)]
    fn rust_c12331710a9ce734(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c12331710a9ce734"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c12331710a9ce734(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C12331710A9CE734,
        GROUP_NAME,
        "count_rust_i_w_w_w_c12331710a9ce734"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c12331710a9ce734)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c12331710a9ce734)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c12331710a9ce734)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c12331710a9ce734)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c12331710a9ce734)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c12331710a9ce734)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c12331710a9ce734)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c12331710a9ce734)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c12331710a9ce734)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c12331710a9ce734)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c12331710a9ce734)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c12331710a9ce734)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c12331710a9ce734)]
    fn reference_c12331710a9ce734(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c12331710a9ce734"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b972fda16c027a97(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B972FDA16C027A97,
        GROUP_NAME,
        "count_rust_github_com_cockroachdb_cockr_b972fda16c027a97"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b972fda16c027a97)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b972fda16c027a97)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b972fda16c027a97)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b972fda16c027a97)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b972fda16c027a97)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b972fda16c027a97)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b972fda16c027a97)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b972fda16c027a97)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b972fda16c027a97)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b972fda16c027a97)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b972fda16c027a97)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b972fda16c027a97)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b972fda16c027a97)]
    fn rust_b972fda16c027a97(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b972fda16c027a97"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b972fda16c027a97(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B972FDA16C027A97,
        GROUP_NAME,
        "count_rust_github_com_cockroachdb_cockr_b972fda16c027a97"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b972fda16c027a97)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b972fda16c027a97)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b972fda16c027a97)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b972fda16c027a97)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b972fda16c027a97)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b972fda16c027a97)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b972fda16c027a97)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b972fda16c027a97)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b972fda16c027a97)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b972fda16c027a97)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b972fda16c027a97)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b972fda16c027a97)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b972fda16c027a97)]
    fn reference_b972fda16c027a97(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b972fda16c027a97"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d99ab5d40de9281e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D99AB5D40DE9281E,
        GROUP_NAME,
        "count_rust_i_please_s_wait_d99ab5d40de9281e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d99ab5d40de9281e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d99ab5d40de9281e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d99ab5d40de9281e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d99ab5d40de9281e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d99ab5d40de9281e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d99ab5d40de9281e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d99ab5d40de9281e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d99ab5d40de9281e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d99ab5d40de9281e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d99ab5d40de9281e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d99ab5d40de9281e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d99ab5d40de9281e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d99ab5d40de9281e)]
    fn rust_d99ab5d40de9281e(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d99ab5d40de9281e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d99ab5d40de9281e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D99AB5D40DE9281E,
        GROUP_NAME,
        "count_rust_i_please_s_wait_d99ab5d40de9281e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d99ab5d40de9281e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d99ab5d40de9281e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d99ab5d40de9281e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d99ab5d40de9281e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d99ab5d40de9281e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d99ab5d40de9281e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d99ab5d40de9281e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d99ab5d40de9281e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d99ab5d40de9281e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d99ab5d40de9281e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d99ab5d40de9281e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d99ab5d40de9281e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d99ab5d40de9281e)]
    fn reference_d99ab5d40de9281e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d99ab5d40de9281e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8391124251e8d1c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8391124251E8D1C3,
        GROUP_NAME,
        "count_rust_i_s_as_s_8391124251e8d1c3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8391124251e8d1c3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8391124251e8d1c3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8391124251e8d1c3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8391124251e8d1c3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8391124251e8d1c3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8391124251e8d1c3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8391124251e8d1c3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8391124251e8d1c3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8391124251e8d1c3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8391124251e8d1c3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8391124251e8d1c3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8391124251e8d1c3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8391124251e8d1c3)]
    fn rust_8391124251e8d1c3(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8391124251e8d1c3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8391124251e8d1c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8391124251E8D1C3,
        GROUP_NAME,
        "count_rust_i_s_as_s_8391124251e8d1c3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8391124251e8d1c3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8391124251e8d1c3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8391124251e8d1c3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8391124251e8d1c3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8391124251e8d1c3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8391124251e8d1c3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8391124251e8d1c3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8391124251e8d1c3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8391124251e8d1c3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8391124251e8d1c3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8391124251e8d1c3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8391124251e8d1c3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8391124251e8d1c3)]
    fn reference_8391124251e8d1c3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8391124251e8d1c3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6e82a9261394cce9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6E82A9261394CCE9,
        GROUP_NAME,
        "count_rust_i_n_s_deprecated_6e82a9261394cce9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6e82a9261394cce9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6e82a9261394cce9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6e82a9261394cce9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6e82a9261394cce9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6e82a9261394cce9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6e82a9261394cce9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6e82a9261394cce9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6e82a9261394cce9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6e82a9261394cce9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6e82a9261394cce9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6e82a9261394cce9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6e82a9261394cce9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6e82a9261394cce9)]
    fn rust_6e82a9261394cce9(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6e82a9261394cce9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6e82a9261394cce9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6E82A9261394CCE9,
        GROUP_NAME,
        "count_rust_i_n_s_deprecated_6e82a9261394cce9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6e82a9261394cce9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6e82a9261394cce9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6e82a9261394cce9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6e82a9261394cce9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6e82a9261394cce9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6e82a9261394cce9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6e82a9261394cce9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6e82a9261394cce9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6e82a9261394cce9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6e82a9261394cce9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6e82a9261394cce9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6e82a9261394cce9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6e82a9261394cce9)]
    fn reference_6e82a9261394cce9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6e82a9261394cce9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f1361f988f22f0c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F1361F988F22F0C0,
        GROUP_NAME,
        "count_rust_i_w_d_t_f1361f988f22f0c0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f1361f988f22f0c0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f1361f988f22f0c0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f1361f988f22f0c0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f1361f988f22f0c0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f1361f988f22f0c0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f1361f988f22f0c0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f1361f988f22f0c0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f1361f988f22f0c0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f1361f988f22f0c0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f1361f988f22f0c0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f1361f988f22f0c0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f1361f988f22f0c0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f1361f988f22f0c0)]
    fn rust_f1361f988f22f0c0(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f1361f988f22f0c0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f1361f988f22f0c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F1361F988F22F0C0,
        GROUP_NAME,
        "count_rust_i_w_d_t_f1361f988f22f0c0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f1361f988f22f0c0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f1361f988f22f0c0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f1361f988f22f0c0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f1361f988f22f0c0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f1361f988f22f0c0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f1361f988f22f0c0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f1361f988f22f0c0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f1361f988f22f0c0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f1361f988f22f0c0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f1361f988f22f0c0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f1361f988f22f0c0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f1361f988f22f0c0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f1361f988f22f0c0)]
    fn reference_f1361f988f22f0c0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f1361f988f22f0c0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6a04a9d8969094a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_6A04A9D8969094A6, GROUP_NAME, "count_rust_w_w_6a04a9d8969094a6")]
    #[bench::empty(args = (0usize), setup = setup_rust_6a04a9d8969094a6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6a04a9d8969094a6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6a04a9d8969094a6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6a04a9d8969094a6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6a04a9d8969094a6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6a04a9d8969094a6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6a04a9d8969094a6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6a04a9d8969094a6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6a04a9d8969094a6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6a04a9d8969094a6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6a04a9d8969094a6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6a04a9d8969094a6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6a04a9d8969094a6)]
    fn rust_6a04a9d8969094a6(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6a04a9d8969094a6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6a04a9d8969094a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6A04A9D8969094A6,
        GROUP_NAME,
        "count_rust_w_w_6a04a9d8969094a6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6a04a9d8969094a6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6a04a9d8969094a6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6a04a9d8969094a6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6a04a9d8969094a6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6a04a9d8969094a6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6a04a9d8969094a6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6a04a9d8969094a6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6a04a9d8969094a6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6a04a9d8969094a6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6a04a9d8969094a6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6a04a9d8969094a6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6a04a9d8969094a6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6a04a9d8969094a6)]
    fn reference_6a04a9d8969094a6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6a04a9d8969094a6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f4f809dc1004996c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F4F809DC1004996C,
        GROUP_NAME,
        "count_rust_a_za_z0_9_f4f809dc1004996c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f4f809dc1004996c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f4f809dc1004996c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f4f809dc1004996c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f4f809dc1004996c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f4f809dc1004996c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f4f809dc1004996c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f4f809dc1004996c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f4f809dc1004996c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f4f809dc1004996c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f4f809dc1004996c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f4f809dc1004996c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f4f809dc1004996c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f4f809dc1004996c)]
    fn rust_f4f809dc1004996c(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f4f809dc1004996c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f4f809dc1004996c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F4F809DC1004996C,
        GROUP_NAME,
        "count_rust_a_za_z0_9_f4f809dc1004996c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f4f809dc1004996c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f4f809dc1004996c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f4f809dc1004996c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f4f809dc1004996c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f4f809dc1004996c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f4f809dc1004996c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f4f809dc1004996c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f4f809dc1004996c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f4f809dc1004996c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f4f809dc1004996c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f4f809dc1004996c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f4f809dc1004996c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f4f809dc1004996c)]
    fn reference_f4f809dc1004996c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f4f809dc1004996c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_243153e4caf558ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_243153E4CAF558CE, GROUP_NAME, "count_rust_s_243153e4caf558ce")]
    #[bench::empty(args = (0usize), setup = setup_rust_243153e4caf558ce)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_243153e4caf558ce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_243153e4caf558ce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_243153e4caf558ce)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_243153e4caf558ce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_243153e4caf558ce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_243153e4caf558ce)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_243153e4caf558ce)]
    #[bench::space_run(args = (8usize), setup = setup_rust_243153e4caf558ce)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_243153e4caf558ce)]
    #[bench::alternating(args = (10usize), setup = setup_rust_243153e4caf558ce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_243153e4caf558ce)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_243153e4caf558ce)]
    fn rust_243153e4caf558ce(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_243153e4caf558ce"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_243153e4caf558ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_243153E4CAF558CE,
        GROUP_NAME,
        "count_rust_s_243153e4caf558ce"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_243153e4caf558ce)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_243153e4caf558ce)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_243153e4caf558ce)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_243153e4caf558ce)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_243153e4caf558ce)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_243153e4caf558ce)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_243153e4caf558ce)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_243153e4caf558ce)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_243153e4caf558ce)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_243153e4caf558ce)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_243153e4caf558ce)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_243153e4caf558ce)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_243153e4caf558ce)]
    fn reference_243153e4caf558ce(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_243153e4caf558ce"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_25fa015669342b2b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_25FA015669342B2B,
        GROUP_NAME,
        "count_rust_i_s_cycle_25fa015669342b2b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_25fa015669342b2b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_25fa015669342b2b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_25fa015669342b2b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_25fa015669342b2b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_25fa015669342b2b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_25fa015669342b2b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_25fa015669342b2b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_25fa015669342b2b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_25fa015669342b2b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_25fa015669342b2b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_25fa015669342b2b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_25fa015669342b2b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_25fa015669342b2b)]
    fn rust_25fa015669342b2b(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_25fa015669342b2b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_25fa015669342b2b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_25FA015669342B2B,
        GROUP_NAME,
        "count_rust_i_s_cycle_25fa015669342b2b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_25fa015669342b2b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_25fa015669342b2b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_25fa015669342b2b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_25fa015669342b2b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_25fa015669342b2b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_25fa015669342b2b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_25fa015669342b2b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_25fa015669342b2b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_25fa015669342b2b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_25fa015669342b2b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_25fa015669342b2b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_25fa015669342b2b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_25fa015669342b2b)]
    fn reference_25fa015669342b2b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_25fa015669342b2b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5eb3ad6697009b00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5EB3AD6697009B00,
        GROUP_NAME,
        "count_rust_i_s_minvalue_s_5eb3ad6697009b00"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5eb3ad6697009b00)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5eb3ad6697009b00)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5eb3ad6697009b00)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5eb3ad6697009b00)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5eb3ad6697009b00)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5eb3ad6697009b00)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5eb3ad6697009b00)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5eb3ad6697009b00)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5eb3ad6697009b00)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5eb3ad6697009b00)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5eb3ad6697009b00)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5eb3ad6697009b00)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5eb3ad6697009b00)]
    fn rust_5eb3ad6697009b00(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5eb3ad6697009b00"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5eb3ad6697009b00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5EB3AD6697009B00,
        GROUP_NAME,
        "count_rust_i_s_minvalue_s_5eb3ad6697009b00"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5eb3ad6697009b00)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5eb3ad6697009b00)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5eb3ad6697009b00)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5eb3ad6697009b00)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5eb3ad6697009b00)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5eb3ad6697009b00)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5eb3ad6697009b00)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5eb3ad6697009b00)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5eb3ad6697009b00)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5eb3ad6697009b00)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5eb3ad6697009b00)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5eb3ad6697009b00)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5eb3ad6697009b00)]
    fn reference_5eb3ad6697009b00(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5eb3ad6697009b00"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c09b41d260789b3e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C09B41D260789B3E,
        GROUP_NAME,
        "count_rust_i_s_maxvalue_s_c09b41d260789b3e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c09b41d260789b3e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c09b41d260789b3e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c09b41d260789b3e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c09b41d260789b3e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c09b41d260789b3e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c09b41d260789b3e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c09b41d260789b3e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c09b41d260789b3e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c09b41d260789b3e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c09b41d260789b3e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c09b41d260789b3e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c09b41d260789b3e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c09b41d260789b3e)]
    fn rust_c09b41d260789b3e(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c09b41d260789b3e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c09b41d260789b3e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C09B41D260789B3E,
        GROUP_NAME,
        "count_rust_i_s_maxvalue_s_c09b41d260789b3e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c09b41d260789b3e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c09b41d260789b3e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c09b41d260789b3e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c09b41d260789b3e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c09b41d260789b3e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c09b41d260789b3e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c09b41d260789b3e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c09b41d260789b3e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c09b41d260789b3e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c09b41d260789b3e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c09b41d260789b3e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c09b41d260789b3e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c09b41d260789b3e)]
    fn reference_c09b41d260789b3e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c09b41d260789b3e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bb1537ecc0e0ba3b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BB1537ECC0E0BA3B,
        GROUP_NAME,
        "count_rust_a_za_z0_9_bb1537ecc0e0ba3b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bb1537ecc0e0ba3b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bb1537ecc0e0ba3b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bb1537ecc0e0ba3b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bb1537ecc0e0ba3b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bb1537ecc0e0ba3b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bb1537ecc0e0ba3b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bb1537ecc0e0ba3b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bb1537ecc0e0ba3b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bb1537ecc0e0ba3b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bb1537ecc0e0ba3b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bb1537ecc0e0ba3b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bb1537ecc0e0ba3b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bb1537ecc0e0ba3b)]
    fn rust_bb1537ecc0e0ba3b(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bb1537ecc0e0ba3b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bb1537ecc0e0ba3b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BB1537ECC0E0BA3B,
        GROUP_NAME,
        "count_rust_a_za_z0_9_bb1537ecc0e0ba3b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bb1537ecc0e0ba3b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bb1537ecc0e0ba3b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bb1537ecc0e0ba3b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bb1537ecc0e0ba3b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bb1537ecc0e0ba3b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bb1537ecc0e0ba3b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bb1537ecc0e0ba3b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bb1537ecc0e0ba3b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bb1537ecc0e0ba3b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bb1537ecc0e0ba3b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bb1537ecc0e0ba3b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bb1537ecc0e0ba3b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bb1537ecc0e0ba3b)]
    fn reference_bb1537ecc0e0ba3b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bb1537ecc0e0ba3b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_09cabb5fb2ee1bdb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_09CABB5FB2EE1BDB,
        GROUP_NAME,
        "count_rust_s_sing_box_09cabb5fb2ee1bdb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_09cabb5fb2ee1bdb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_09cabb5fb2ee1bdb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_09cabb5fb2ee1bdb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_09cabb5fb2ee1bdb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_09cabb5fb2ee1bdb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_09cabb5fb2ee1bdb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_09cabb5fb2ee1bdb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_09cabb5fb2ee1bdb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_09cabb5fb2ee1bdb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_09cabb5fb2ee1bdb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_09cabb5fb2ee1bdb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_09cabb5fb2ee1bdb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_09cabb5fb2ee1bdb)]
    fn rust_09cabb5fb2ee1bdb(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_09cabb5fb2ee1bdb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_09cabb5fb2ee1bdb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_09CABB5FB2EE1BDB,
        GROUP_NAME,
        "count_rust_s_sing_box_09cabb5fb2ee1bdb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_09cabb5fb2ee1bdb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_09cabb5fb2ee1bdb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_09cabb5fb2ee1bdb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_09cabb5fb2ee1bdb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_09cabb5fb2ee1bdb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_09cabb5fb2ee1bdb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_09cabb5fb2ee1bdb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_09cabb5fb2ee1bdb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_09cabb5fb2ee1bdb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_09cabb5fb2ee1bdb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_09cabb5fb2ee1bdb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_09cabb5fb2ee1bdb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_09cabb5fb2ee1bdb)]
    fn reference_09cabb5fb2ee1bdb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_09cabb5fb2ee1bdb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9d543809b988c03b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9D543809B988C03B,
        GROUP_NAME,
        "count_rust_i_s_users_home_9d543809b988c03b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9d543809b988c03b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9d543809b988c03b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9d543809b988c03b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9d543809b988c03b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9d543809b988c03b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9d543809b988c03b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9d543809b988c03b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9d543809b988c03b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9d543809b988c03b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9d543809b988c03b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9d543809b988c03b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9d543809b988c03b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9d543809b988c03b)]
    fn rust_9d543809b988c03b(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9d543809b988c03b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9d543809b988c03b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9D543809B988C03B,
        GROUP_NAME,
        "count_rust_i_s_users_home_9d543809b988c03b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9d543809b988c03b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9d543809b988c03b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9d543809b988c03b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9d543809b988c03b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9d543809b988c03b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9d543809b988c03b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9d543809b988c03b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9d543809b988c03b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9d543809b988c03b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9d543809b988c03b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9d543809b988c03b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9d543809b988c03b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9d543809b988c03b)]
    fn reference_9d543809b988c03b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9d543809b988c03b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d7721c236aa7fa9d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D7721C236AA7FA9D, GROUP_NAME, "count_rust_s_d7721c236aa7fa9d")]
    #[bench::empty(args = (0usize), setup = setup_rust_d7721c236aa7fa9d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d7721c236aa7fa9d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d7721c236aa7fa9d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d7721c236aa7fa9d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d7721c236aa7fa9d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d7721c236aa7fa9d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d7721c236aa7fa9d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d7721c236aa7fa9d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d7721c236aa7fa9d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d7721c236aa7fa9d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d7721c236aa7fa9d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d7721c236aa7fa9d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d7721c236aa7fa9d)]
    fn rust_d7721c236aa7fa9d(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d7721c236aa7fa9d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d7721c236aa7fa9d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D7721C236AA7FA9D,
        GROUP_NAME,
        "count_rust_s_d7721c236aa7fa9d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d7721c236aa7fa9d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d7721c236aa7fa9d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d7721c236aa7fa9d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d7721c236aa7fa9d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d7721c236aa7fa9d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d7721c236aa7fa9d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d7721c236aa7fa9d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d7721c236aa7fa9d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d7721c236aa7fa9d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d7721c236aa7fa9d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d7721c236aa7fa9d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d7721c236aa7fa9d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d7721c236aa7fa9d)]
    fn reference_d7721c236aa7fa9d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d7721c236aa7fa9d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1599ae7df80a505d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1599AE7DF80A505D,
        GROUP_NAME,
        "count_rust_data_2_1599ae7df80a505d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1599ae7df80a505d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1599ae7df80a505d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1599ae7df80a505d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1599ae7df80a505d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1599ae7df80a505d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1599ae7df80a505d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1599ae7df80a505d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1599ae7df80a505d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1599ae7df80a505d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1599ae7df80a505d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1599ae7df80a505d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1599ae7df80a505d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1599ae7df80a505d)]
    fn rust_1599ae7df80a505d(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1599ae7df80a505d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1599ae7df80a505d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1599AE7DF80A505D,
        GROUP_NAME,
        "count_rust_data_2_1599ae7df80a505d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1599ae7df80a505d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1599ae7df80a505d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1599ae7df80a505d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1599ae7df80a505d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1599ae7df80a505d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1599ae7df80a505d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1599ae7df80a505d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1599ae7df80a505d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1599ae7df80a505d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1599ae7df80a505d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1599ae7df80a505d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1599ae7df80a505d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1599ae7df80a505d)]
    fn reference_1599ae7df80a505d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1599ae7df80a505d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2f5e4eefadba8e5c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2F5E4EEFADBA8E5C,
        GROUP_NAME,
        "count_rust_n_diff_s_git_2f5e4eefadba8e5c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2f5e4eefadba8e5c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2f5e4eefadba8e5c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2f5e4eefadba8e5c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2f5e4eefadba8e5c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2f5e4eefadba8e5c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2f5e4eefadba8e5c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2f5e4eefadba8e5c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2f5e4eefadba8e5c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2f5e4eefadba8e5c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2f5e4eefadba8e5c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2f5e4eefadba8e5c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2f5e4eefadba8e5c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2f5e4eefadba8e5c)]
    fn rust_2f5e4eefadba8e5c(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2f5e4eefadba8e5c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2f5e4eefadba8e5c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2F5E4EEFADBA8E5C,
        GROUP_NAME,
        "count_rust_n_diff_s_git_2f5e4eefadba8e5c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2f5e4eefadba8e5c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2f5e4eefadba8e5c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2f5e4eefadba8e5c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2f5e4eefadba8e5c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2f5e4eefadba8e5c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2f5e4eefadba8e5c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2f5e4eefadba8e5c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2f5e4eefadba8e5c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2f5e4eefadba8e5c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2f5e4eefadba8e5c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2f5e4eefadba8e5c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2f5e4eefadba8e5c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2f5e4eefadba8e5c)]
    fn reference_2f5e4eefadba8e5c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2f5e4eefadba8e5c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_405c697e233a4eac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_405C697E233A4EAC,
        GROUP_NAME,
        "count_rust_im_s_a_z_405c697e233a4eac"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_405c697e233a4eac)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_405c697e233a4eac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_405c697e233a4eac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_405c697e233a4eac)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_405c697e233a4eac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_405c697e233a4eac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_405c697e233a4eac)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_405c697e233a4eac)]
    #[bench::space_run(args = (8usize), setup = setup_rust_405c697e233a4eac)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_405c697e233a4eac)]
    #[bench::alternating(args = (10usize), setup = setup_rust_405c697e233a4eac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_405c697e233a4eac)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_405c697e233a4eac)]
    fn rust_405c697e233a4eac(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_405c697e233a4eac"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_405c697e233a4eac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_405C697E233A4EAC,
        GROUP_NAME,
        "count_rust_im_s_a_z_405c697e233a4eac"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_405c697e233a4eac)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_405c697e233a4eac)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_405c697e233a4eac)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_405c697e233a4eac)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_405c697e233a4eac)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_405c697e233a4eac)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_405c697e233a4eac)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_405c697e233a4eac)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_405c697e233a4eac)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_405c697e233a4eac)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_405c697e233a4eac)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_405c697e233a4eac)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_405c697e233a4eac)]
    fn reference_405c697e233a4eac(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_405c697e233a4eac"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_559c2c44e8870aea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_559C2C44E8870AEA,
        GROUP_NAME,
        "count_rust_m_n_n_a_559c2c44e8870aea"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_559c2c44e8870aea)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_559c2c44e8870aea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_559c2c44e8870aea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_559c2c44e8870aea)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_559c2c44e8870aea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_559c2c44e8870aea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_559c2c44e8870aea)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_559c2c44e8870aea)]
    #[bench::space_run(args = (8usize), setup = setup_rust_559c2c44e8870aea)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_559c2c44e8870aea)]
    #[bench::alternating(args = (10usize), setup = setup_rust_559c2c44e8870aea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_559c2c44e8870aea)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_559c2c44e8870aea)]
    fn rust_559c2c44e8870aea(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_559c2c44e8870aea"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_559c2c44e8870aea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_559C2C44E8870AEA,
        GROUP_NAME,
        "count_rust_m_n_n_a_559c2c44e8870aea"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_559c2c44e8870aea)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_559c2c44e8870aea)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_559c2c44e8870aea)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_559c2c44e8870aea)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_559c2c44e8870aea)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_559c2c44e8870aea)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_559c2c44e8870aea)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_559c2c44e8870aea)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_559c2c44e8870aea)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_559c2c44e8870aea)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_559c2c44e8870aea)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_559c2c44e8870aea)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_559c2c44e8870aea)]
    fn reference_559c2c44e8870aea(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_559c2c44e8870aea"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3734f78d177acafc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3734F78D177ACAFC,
        GROUP_NAME,
        "count_rust_s_0_9a_za_3734f78d177acafc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3734f78d177acafc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3734f78d177acafc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3734f78d177acafc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3734f78d177acafc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3734f78d177acafc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3734f78d177acafc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3734f78d177acafc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3734f78d177acafc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3734f78d177acafc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3734f78d177acafc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3734f78d177acafc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3734f78d177acafc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3734f78d177acafc)]
    fn rust_3734f78d177acafc(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3734f78d177acafc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3734f78d177acafc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3734F78D177ACAFC,
        GROUP_NAME,
        "count_rust_s_0_9a_za_3734f78d177acafc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3734f78d177acafc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3734f78d177acafc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3734f78d177acafc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3734f78d177acafc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3734f78d177acafc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3734f78d177acafc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3734f78d177acafc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3734f78d177acafc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3734f78d177acafc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3734f78d177acafc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3734f78d177acafc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3734f78d177acafc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3734f78d177acafc)]
    fn reference_3734f78d177acafc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3734f78d177acafc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_803abe2f465f5adf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_803ABE2F465F5ADF,
        GROUP_NAME,
        "count_rust_s_w_w_w_803abe2f465f5adf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_803abe2f465f5adf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_803abe2f465f5adf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_803abe2f465f5adf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_803abe2f465f5adf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_803abe2f465f5adf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_803abe2f465f5adf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_803abe2f465f5adf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_803abe2f465f5adf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_803abe2f465f5adf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_803abe2f465f5adf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_803abe2f465f5adf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_803abe2f465f5adf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_803abe2f465f5adf)]
    fn rust_803abe2f465f5adf(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_803abe2f465f5adf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_803abe2f465f5adf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_803ABE2F465F5ADF,
        GROUP_NAME,
        "count_rust_s_w_w_w_803abe2f465f5adf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_803abe2f465f5adf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_803abe2f465f5adf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_803abe2f465f5adf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_803abe2f465f5adf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_803abe2f465f5adf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_803abe2f465f5adf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_803abe2f465f5adf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_803abe2f465f5adf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_803abe2f465f5adf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_803abe2f465f5adf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_803abe2f465f5adf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_803abe2f465f5adf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_803abe2f465f5adf)]
    fn reference_803abe2f465f5adf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_803abe2f465f5adf"
        );
        std::hint::black_box(result)
    }
    #[expect(
        clippy::too_many_lines,
        reason = "registers each fixed comparison separately"
    )]
    fn criterion_benchmarks(criterion: &mut criterion::Criterion) {
        let mut group = criterion.benchmark_group(GROUP_NAME);
        group.sample_size(20);
        group.warm_up_time(std::time::Duration::from_millis(500));
        group.measurement_time(std::time::Duration::from_secs(2));
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9152023C7C4E614F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9152023c7c4e614f(regime);
                    bencher.iter(|| rust_9152023c7c4e614f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9152023C7C4E614F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9152023c7c4e614f(regime);
                    bencher.iter(|| reference_9152023c7c4e614f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5EBF1AC775DA4D7C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5ebf1ac775da4d7c(regime);
                    bencher.iter(|| rust_5ebf1ac775da4d7c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5EBF1AC775DA4D7C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5ebf1ac775da4d7c(regime);
                    bencher.iter(|| reference_5ebf1ac775da4d7c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DD6671DFFFCAC58D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dd6671dfffcac58d(regime);
                    bencher.iter(|| rust_dd6671dfffcac58d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DD6671DFFFCAC58D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dd6671dfffcac58d(regime);
                    bencher.iter(|| reference_dd6671dfffcac58d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7759770BF841C1D5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7759770bf841c1d5(regime);
                    bencher.iter(|| rust_7759770bf841c1d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7759770BF841C1D5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7759770bf841c1d5(regime);
                    bencher.iter(|| reference_7759770bf841c1d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7F1C43086E4EF4CE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7f1c43086e4ef4ce(regime);
                    bencher.iter(|| rust_7f1c43086e4ef4ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7F1C43086E4EF4CE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7f1c43086e4ef4ce(regime);
                    bencher.iter(|| reference_7f1c43086e4ef4ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D8F19CBBD7F51497.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d8f19cbbd7f51497(regime);
                    bencher.iter(|| rust_d8f19cbbd7f51497(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D8F19CBBD7F51497.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d8f19cbbd7f51497(regime);
                    bencher.iter(|| reference_d8f19cbbd7f51497(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9120E28891E01468.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9120e28891e01468(regime);
                    bencher.iter(|| rust_9120e28891e01468(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9120E28891E01468.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9120e28891e01468(regime);
                    bencher.iter(|| reference_9120e28891e01468(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AF64542EC7D7D4AC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_af64542ec7d7d4ac(regime);
                    bencher.iter(|| rust_af64542ec7d7d4ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AF64542EC7D7D4AC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_af64542ec7d7d4ac(regime);
                    bencher.iter(|| reference_af64542ec7d7d4ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C2A4CBC5313435F5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c2a4cbc5313435f5(regime);
                    bencher.iter(|| rust_c2a4cbc5313435f5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C2A4CBC5313435F5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c2a4cbc5313435f5(regime);
                    bencher.iter(|| reference_c2a4cbc5313435f5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A7B16CD7398B8379.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a7b16cd7398b8379(regime);
                    bencher.iter(|| rust_a7b16cd7398b8379(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A7B16CD7398B8379.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a7b16cd7398b8379(regime);
                    bencher.iter(|| reference_a7b16cd7398b8379(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C12331710A9CE734.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c12331710a9ce734(regime);
                    bencher.iter(|| rust_c12331710a9ce734(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C12331710A9CE734.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c12331710a9ce734(regime);
                    bencher.iter(|| reference_c12331710a9ce734(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B972FDA16C027A97.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b972fda16c027a97(regime);
                    bencher.iter(|| rust_b972fda16c027a97(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B972FDA16C027A97.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b972fda16c027a97(regime);
                    bencher.iter(|| reference_b972fda16c027a97(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D99AB5D40DE9281E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d99ab5d40de9281e(regime);
                    bencher.iter(|| rust_d99ab5d40de9281e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D99AB5D40DE9281E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d99ab5d40de9281e(regime);
                    bencher.iter(|| reference_d99ab5d40de9281e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8391124251E8D1C3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8391124251e8d1c3(regime);
                    bencher.iter(|| rust_8391124251e8d1c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8391124251E8D1C3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8391124251e8d1c3(regime);
                    bencher.iter(|| reference_8391124251e8d1c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6E82A9261394CCE9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6e82a9261394cce9(regime);
                    bencher.iter(|| rust_6e82a9261394cce9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6E82A9261394CCE9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6e82a9261394cce9(regime);
                    bencher.iter(|| reference_6e82a9261394cce9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F1361F988F22F0C0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f1361f988f22f0c0(regime);
                    bencher.iter(|| rust_f1361f988f22f0c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F1361F988F22F0C0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f1361f988f22f0c0(regime);
                    bencher.iter(|| reference_f1361f988f22f0c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6A04A9D8969094A6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6a04a9d8969094a6(regime);
                    bencher.iter(|| rust_6a04a9d8969094a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6A04A9D8969094A6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6a04a9d8969094a6(regime);
                    bencher.iter(|| reference_6a04a9d8969094a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F4F809DC1004996C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f4f809dc1004996c(regime);
                    bencher.iter(|| rust_f4f809dc1004996c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F4F809DC1004996C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f4f809dc1004996c(regime);
                    bencher.iter(|| reference_f4f809dc1004996c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_243153E4CAF558CE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_243153e4caf558ce(regime);
                    bencher.iter(|| rust_243153e4caf558ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_243153E4CAF558CE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_243153e4caf558ce(regime);
                    bencher.iter(|| reference_243153e4caf558ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_25FA015669342B2B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_25fa015669342b2b(regime);
                    bencher.iter(|| rust_25fa015669342b2b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_25FA015669342B2B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_25fa015669342b2b(regime);
                    bencher.iter(|| reference_25fa015669342b2b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5EB3AD6697009B00.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5eb3ad6697009b00(regime);
                    bencher.iter(|| rust_5eb3ad6697009b00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5EB3AD6697009B00.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5eb3ad6697009b00(regime);
                    bencher.iter(|| reference_5eb3ad6697009b00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C09B41D260789B3E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c09b41d260789b3e(regime);
                    bencher.iter(|| rust_c09b41d260789b3e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C09B41D260789B3E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c09b41d260789b3e(regime);
                    bencher.iter(|| reference_c09b41d260789b3e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BB1537ECC0E0BA3B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bb1537ecc0e0ba3b(regime);
                    bencher.iter(|| rust_bb1537ecc0e0ba3b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BB1537ECC0E0BA3B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bb1537ecc0e0ba3b(regime);
                    bencher.iter(|| reference_bb1537ecc0e0ba3b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_09CABB5FB2EE1BDB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_09cabb5fb2ee1bdb(regime);
                    bencher.iter(|| rust_09cabb5fb2ee1bdb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_09CABB5FB2EE1BDB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_09cabb5fb2ee1bdb(regime);
                    bencher.iter(|| reference_09cabb5fb2ee1bdb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9D543809B988C03B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9d543809b988c03b(regime);
                    bencher.iter(|| rust_9d543809b988c03b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9D543809B988C03B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9d543809b988c03b(regime);
                    bencher.iter(|| reference_9d543809b988c03b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D7721C236AA7FA9D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d7721c236aa7fa9d(regime);
                    bencher.iter(|| rust_d7721c236aa7fa9d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D7721C236AA7FA9D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d7721c236aa7fa9d(regime);
                    bencher.iter(|| reference_d7721c236aa7fa9d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1599AE7DF80A505D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1599ae7df80a505d(regime);
                    bencher.iter(|| rust_1599ae7df80a505d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1599AE7DF80A505D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1599ae7df80a505d(regime);
                    bencher.iter(|| reference_1599ae7df80a505d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2F5E4EEFADBA8E5C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2f5e4eefadba8e5c(regime);
                    bencher.iter(|| rust_2f5e4eefadba8e5c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2F5E4EEFADBA8E5C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2f5e4eefadba8e5c(regime);
                    bencher.iter(|| reference_2f5e4eefadba8e5c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_405C697E233A4EAC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_405c697e233a4eac(regime);
                    bencher.iter(|| rust_405c697e233a4eac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_405C697E233A4EAC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_405c697e233a4eac(regime);
                    bencher.iter(|| reference_405c697e233a4eac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_559C2C44E8870AEA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_559c2c44e8870aea(regime);
                    bencher.iter(|| rust_559c2c44e8870aea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_559C2C44E8870AEA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_559c2c44e8870aea(regime);
                    bencher.iter(|| reference_559c2c44e8870aea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3734F78D177ACAFC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3734f78d177acafc(regime);
                    bencher.iter(|| rust_3734f78d177acafc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3734F78D177ACAFC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3734f78d177acafc(regime);
                    bencher.iter(|| reference_3734f78d177acafc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_803ABE2F465F5ADF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_803abe2f465f5adf(regime);
                    bencher.iter(|| rust_803abe2f465f5adf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_803ABE2F465F5ADF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_803abe2f465f5adf(regime);
                    bencher.iter(|| reference_803abe2f465f5adf(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_9152023C7C4E614F , REFERENCE_9152023C7C4E614F , RUST_5EBF1AC775DA4D7C , REFERENCE_5EBF1AC775DA4D7C , RUST_DD6671DFFFCAC58D , REFERENCE_DD6671DFFFCAC58D , RUST_7759770BF841C1D5 , REFERENCE_7759770BF841C1D5 , RUST_7F1C43086E4EF4CE , REFERENCE_7F1C43086E4EF4CE , RUST_D8F19CBBD7F51497 , REFERENCE_D8F19CBBD7F51497 , RUST_9120E28891E01468 , REFERENCE_9120E28891E01468 , RUST_AF64542EC7D7D4AC , REFERENCE_AF64542EC7D7D4AC , RUST_C2A4CBC5313435F5 , REFERENCE_C2A4CBC5313435F5 , RUST_A7B16CD7398B8379 , REFERENCE_A7B16CD7398B8379 , RUST_C12331710A9CE734 , REFERENCE_C12331710A9CE734 , RUST_B972FDA16C027A97 , REFERENCE_B972FDA16C027A97 , RUST_D99AB5D40DE9281E , REFERENCE_D99AB5D40DE9281E , RUST_8391124251E8D1C3 , REFERENCE_8391124251E8D1C3 , RUST_6E82A9261394CCE9 , REFERENCE_6E82A9261394CCE9 , RUST_F1361F988F22F0C0 , REFERENCE_F1361F988F22F0C0 , RUST_6A04A9D8969094A6 , REFERENCE_6A04A9D8969094A6 , RUST_F4F809DC1004996C , REFERENCE_F4F809DC1004996C , RUST_243153E4CAF558CE , REFERENCE_243153E4CAF558CE , RUST_25FA015669342B2B , REFERENCE_25FA015669342B2B , RUST_5EB3AD6697009B00 , REFERENCE_5EB3AD6697009B00 , RUST_C09B41D260789B3E , REFERENCE_C09B41D260789B3E , RUST_BB1537ECC0E0BA3B , REFERENCE_BB1537ECC0E0BA3B , RUST_09CABB5FB2EE1BDB , REFERENCE_09CABB5FB2EE1BDB , RUST_9D543809B988C03B , REFERENCE_9D543809B988C03B , RUST_D7721C236AA7FA9D , REFERENCE_D7721C236AA7FA9D , RUST_1599AE7DF80A505D , REFERENCE_1599AE7DF80A505D , RUST_2F5E4EEFADBA8E5C , REFERENCE_2F5E4EEFADBA8E5C , RUST_405C697E233A4EAC , REFERENCE_405C697E233A4EAC , RUST_559C2C44E8870AEA , REFERENCE_559C2C44E8870AEA , RUST_3734F78D177ACAFC , REFERENCE_3734F78D177ACAFC , RUST_803ABE2F465F5ADF , REFERENCE_803ABE2F465F5ADF] , } , } ,);
    fn instruction_config() -> gungraun::LibraryBenchmarkConfig {
        let mut config = gungraun::LibraryBenchmarkConfig::default();
        config.tool(
            gungraun::Callgrind::default()
                .soft_limits([(gungraun::EventKind::Ir, 1.0)])
                .fail_fast(false),
        );
        config
    }
    pub(super) fn run() {
        main();
    }
}
fn run_benchmarks() {
    measurements::run();
}
fn main() {
    if !support::handle_command(GROUP_NAME, &ENTRIES) {
        run_benchmarks();
    }
}
