//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_nested_repeat_unicode_anchored_000";
regexity::regex!(
    Native0,
    "(?i)(^fix(\\([^)]*\\))?!?:|\\bfix(es|ed)?\\b|\\bbug ?fix\\b|\\bhotfix\\b)",
    dialect = Go
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "(?i)(^fix(\\([^)]*\\))?!?:|\\bfix(es|ed)?\\b|\\bbug ?fix\\b|\\bhotfix\\b)",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "(^.*?)LDAPPassword=([^&]*?)(&(.*?))?$",
    dialect = Go
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "(^.*?)LDAPPassword=([^&]*?)(&(.*?))?$",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "(?P<path>.+?)(?:\\s*\\((?:.*?)\\).*?)?$",
    dialect = Go
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "(?P<path>.+?)(?:\\s*\\((?:.*?)\\).*?)?$",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "(?i)(^|[;&|(]\\s*|\\b(?:sudo|nohup|exec|env)\\s+)claude(?:\\s+--?[\\w-]+(?:=\\S+|\\s+[^-\\s]\\S*)?)*\\s+(-p|--print|-c|--continue|-r|--resume)(\\s|$|=)",
    dialect = Go
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "(?i)(^|[;&|(]\\s*|\\b(?:sudo|nohup|exec|env)\\s+)claude(?:\\s+--?[\\w-]+(?:=\\S+|\\s+[^-\\s]\\S*)?)*\\s+(-p|--print|-c|--continue|-r|--resume)(\\s|$|=)",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "^((latest|stable)+(-[1-9](\\.[1-9](\\d)?)?)?)\\z",
    dialect = Go
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "^((latest|stable)+(-[1-9](\\.[1-9](\\d)?)?)?)\\z",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "^(\\d+(\\.\\d+)*) ?([kKmMgGtTpP])?[bB]?$",
    dialect = Go
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "^(\\d+(\\.\\d+)*) ?([kKmMgGtTpP])?[bB]?$",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^(\\d+(?:\\.\\d+)?)(ms|s|m)$", dialect = Go);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^(\\d+(?:\\.\\d+)?)(ms|s|m)$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "^(.*minio\\s+server\\s+)(--[^\\s]+\\s+[^\\s]+\\s+)*(.*)",
    dialect = Go
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "^(.*minio\\s+server\\s+)(--[^\\s]+\\s+[^\\s]+\\s+)*(.*)",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "^(-?[\\d]*)(:-?[\\d]*)?(:-?[\\d]*)?$",
    dialect = Go
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "^(-?[\\d]*)(:-?[\\d]*)?(:-?[\\d]*)?$",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "^(\\w[\\w\\s]*?)\\s*\\((\\d+)(?:\\s*,\\s*(\\d+))?\\)$",
    dialect = Go
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "^(\\w[\\w\\s]*?)\\s*\\((\\d+)(?:\\s*,\\s*(\\d+))?\\)$",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "^(?P<name>/[^:]+):(?P<unit>[^:*/]+(?:[*/][^:*/]+)*)$",
    dialect = Go
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "^(?P<name>/[^:]+):(?P<unit>[^:*/]+(?:[*/][^:*/]+)*)$",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "^(oci://[^:]+(:\\d{1,5})?[^:]+):(.*)$",
    dialect = Go
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "^(oci://[^:]+(:\\d{1,5})?[^:]+):(.*)$",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "^(Benchmark\\S*)\\s+(\\d+)\\s+([\\d\\.]+) ns/op(?:\\s+([\\d\\.]+) MB/s)?(?:\\s+([\\d\\.]+) B/op)?(?:\\s+([\\d\\.]+) allocs/op)?\\s*$",
    dialect = Go
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "^(Benchmark\\S*)\\s+(\\d+)\\s+([\\d\\.]+) ns/op(?:\\s+([\\d\\.]+) MB/s)?(?:\\s+([\\d\\.]+) B/op)?(?:\\s+([\\d\\.]+) allocs/op)?\\s*$",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "^(https?):\\/\\/(\\[[\\w:.]+\\]|[\\w\\._-]+)?(:\\d+)?(.*)$",
    dialect = Go
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "^(https?):\\/\\/(\\[[\\w:.]+\\]|[\\w\\._-]+)?(:\\d+)?(.*)$",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "^((?:/|\\.\\.?/).*?)(?:\\.([^./]+))?$",
    dialect = Go
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "^((?:/|\\.\\.?/).*?)(?:\\.([^./]+))?$",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^(.+?)(?:/([^/\"]+))?$", dialect = Go);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^(.+?)(?:/([^/\"]+))?$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "^(?P<area>[A-Z]+)(?P<no>[0-9]+)\\.(?P<type>[A-Z]+)(?P<start>[0-9]+)(?:\\.(?P<extra>.*))?$",
    dialect = Go
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "^(?P<area>[A-Z]+)(?P<no>[0-9]+)\\.(?P<type>[A-Z]+)(?P<start>[0-9]+)(?:\\.(?P<extra>.*))?$",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "^(?P<realAnalogUnit>[^,]+)(?:,\\s*(?P<statusDesc>.*))?",
    dialect = Go
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "^(?P<realAnalogUnit>[^,]+)(?:,\\s*(?P<statusDesc>.*))?",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "^([^=]+)=([\\d\\.\\-\\+eE]+)([\\w\\/%]*);?([\\d\\.\\-\\+eE:~@]+)?;?([\\d\\.\\-\\+eE:~@]+)?;?([\\d\\.\\-\\+eE]+)?;?([\\d\\.\\-\\+eE]+)?;?\\s*",
    dialect = Go
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "^([^=]+)=([\\d\\.\\-\\+eE]+)([\\w\\/%]*);?([\\d\\.\\-\\+eE:~@]+)?;?([\\d\\.\\-\\+eE:~@]+)?;?([\\d\\.\\-\\+eE]+)?;?([\\d\\.\\-\\+eE]+)?;?\\s*",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "^(\\d+)_([^.]+)(\\.[a-z0-9]+)?(\\.autocommit)?\\.(up|down)\\.(sql)$",
    dialect = Go
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "^(\\d+)_([^.]+)(\\.[a-z0-9]+)?(\\.autocommit)?\\.(up|down)\\.(sql)$",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^(\\d+)\\.log(\\..*)?", dialect = Go);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^(\\d+)\\.log(\\..*)?", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "(?s)^(?P<content>.*?)(?P<sep>^|^\\n|^-{3,}\\n+|\\n+-{3,}\\n+|\\n{2,})(?P<trailer>(?:[A-Za-z0-9][-\\w]*:[^\\n]*(\\n\\s+[^\\n]*)*\\n?)*\\n*)$",
    dialect = Go
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "(?s)^(?P<content>.*?)(?P<sep>^|^\\n|^-{3,}\\n+|\\n+-{3,}\\n+|\\n{2,})(?P<trailer>(?:[A-Za-z0-9][-\\w]*:[^\\n]*(\\n\\s+[^\\n]*)*\\n?)*\\n*)$",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^(.*?) \\(copy(?: (\\d+))?\\)$", dialect = Go);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^(.*?) \\(copy(?: (\\d+))?\\)$", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "^(\\s*)(?:define\\s*\\(\\s*)?['\"]?([A-Za-z_][A-Za-z0-9_]*)['\"]?\\s*(?:,|=>|=|:)\\s*(.*)$",
    dialect = Go
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "^(\\s*)(?:define\\s*\\(\\s*)?['\"]?([A-Za-z_][A-Za-z0-9_]*)['\"]?\\s*(?:,|=>|=|:)\\s*(.*)$",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "^(?P<name>[^|]*)\\|[^|]+\\|(?P<status_code>[^|]*)\\|(?P<entity_id>[^|]*)\\|(?:(?P<description>[^|]+))?",
    dialect = Go
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "^(?P<name>[^|]*)\\|[^|]+\\|(?P<status_code>[^|]*)\\|(?P<entity_id>[^|]*)\\|(?:(?P<description>[^|]+))?",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "^(?P<name>[^|]*)\\:(?P<value>.* Watts)?",
    dialect = Go
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "^(?P<name>[^|]*)\\:(?P<value>.* Watts)?",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "^((\\W*\\{\\{.*?\\}\\} ?.?\\/?.?(bps)?\\W*)+(\\.stignore)?|[^a-zA-Z]+.?[^a-zA-Z]*|[kMGT]?B|Twitter|JS\\W?|DEV|https?://\\S+|TechUi)$",
    dialect = Go
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "^((\\W*\\{\\{.*?\\}\\} ?.?\\/?.?(bps)?\\W*)+(\\.stignore)?|[^a-zA-Z]+.?[^a-zA-Z]*|[kMGT]?B|Twitter|JS\\W?|DEV|https?://\\S+|TechUi)$",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^(\\d+(\\.\\d*)?|(\\.\\d+))$", dialect = Go);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^(\\d+(\\.\\d*)?|(\\.\\d+))$", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "^(NaN|-?((\\d*\\.\\d+|\\d+)([Ee][+-]?\\d+)?|Infinity))$",
    dialect = Go
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "^(NaN|-?((\\d*\\.\\d+|\\d+)([Ee][+-]?\\d+)?|Infinity))$",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^[A-Za-z](\\w*)(\\[\\d*\\])*$", dialect = Go);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^[A-Za-z](\\w*)(\\[\\d*\\])*$", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "^(?i:application\\/json(;\\s*charset=(\"utf-8\"|utf-8))?)$",
    dialect = Go
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "^(?i:application\\/json(;\\s*charset=(\"utf-8\"|utf-8))?)$",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "(?is)^CREATE\\s+(?:UNIQUE\\s+)?INDEX\\s+(?:CONCURRENTLY\\s+)?(?:IF\\s+NOT\\s+EXISTS\\s+)?(\"[^\"]+\"|[A-Za-z_][A-Za-z0-9_$]*)",
    dialect = Go
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "(?is)^CREATE\\s+(?:UNIQUE\\s+)?INDEX\\s+(?:CONCURRENTLY\\s+)?(?:IF\\s+NOT\\s+EXISTS\\s+)?(\"[^\"]+\"|[A-Za-z_][A-Za-z0-9_$]*)",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 16199usize,
        id: "63e561aca23565dc",
        pattern: "(?i)(^fix(\\([^)]*\\))?!?:|\\bfix(es|ed)?\\b|\\bbug ?fix\\b|\\bhotfix\\b)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/zzet/gortex/blob/f9e3f442f49b3ebeca85869a45ba41e1abaa24a7/internal/mcp/tools_analyze_history.go#L24",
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
        index: 2885usize,
        id: "37b27c8dfb462e0a",
        pattern: "(^.*?)LDAPPassword=([^&]*?)(&(.*?))?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/minio/minio/blob/7aac2a2c5b7c882e68c1ce017d8256be2feea27f/cmd/http-tracer.go",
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
        index: 1411usize,
        id: "7cfd52c736c93927",
        pattern: "(?P<path>.+?)(?:\\s*\\((?:.*?)\\).*?)?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/aquasecurity/trivy/blob/dc3c56eed58ab21c7e08d26757c517bc946a86c5/pkg/report/sarif.go",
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
        index: 16502usize,
        id: "5ca8c337719240b2",
        pattern: "(?i)(^|[;&|(]\\s*|\\b(?:sudo|nohup|exec|env)\\s+)claude(?:\\s+--?[\\w-]+(?:=\\S+|\\s+[^-\\s]\\S*)?)*\\s+(-p|--print|-c|--continue|-r|--resume)(\\s|$|=)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/dopesoft/infinity/blob/33a6cc7f2f4288dbf96bed242a8cc5740f647f57/core/internal/tools/claude_raw_guard.go#L26",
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
        index: 8817usize,
        id: "5cc5363fa731f20d",
        pattern: "^((latest|stable)+(-[1-9](\\.[1-9](\\d)?)?)?)\\z",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/cmd/kubeadm/app/util/version.go",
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
        index: 9949usize,
        id: "e7538f8d713ee513",
        pattern: "^(\\d+(\\.\\d+)*) ?([kKmMgGtTpP])?[bB]?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/docker/docker.go",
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
        index: 9947usize,
        id: "d1aa55466998b18e",
        pattern: "^(\\d+(?:\\.\\d+)?)(ms|s|m)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/temporalio/temporal/blob/30e0884ac084ecb923b717c3f3f446f72d615e4d/common/nexus/nexusrpc/api.go",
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
        index: 8904usize,
        id: "cf578fa30007e5a3",
        pattern: "^(.*minio\\s+server\\s+)(--[^\\s]+\\s+[^\\s]+\\s+)*(.*)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/minio/minio/blob/7aac2a2c5b7c882e68c1ce017d8256be2feea27f/cmd/admin-handlers.go",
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
        index: 8828usize,
        id: "bcabb0e7c9cc047e",
        pattern: "^(-?[\\d]*)(:-?[\\d]*)?(:-?[\\d]*)?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/staging/src/k8s.io/client-go/util/jsonpath/parser.go",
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
        index: 15876usize,
        id: "1528cbc46d72bbb9",
        pattern: "^(\\w[\\w\\s]*?)\\s*\\((\\d+)(?:\\s*,\\s*(\\d+))?\\)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mstgnz/sqlmapper/blob/2ceecd5ad35b65bd02eb96b29e4524e112ad18a2/postgres/postgres.go#L160",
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
        index: 16085usize,
        id: "8c2812bd4756a521",
        pattern: "^(?P<name>/[^:]+):(?P<unit>[^:*/]+(?:[*/][^:*/]+)*)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mohamedaminemaatoug-art/BIMStreaming/blob/136343c2eef62f3c71695f6596c20bd37b0c5090/.tools/go/src/runtime/metrics/description_test.go#L34",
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
        index: 10239usize,
        id: "6c10979586d909d8",
        pattern: "^(oci://[^:]+(:\\d{1,5})?[^:]+):(.*)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/helm/helm/blob/d62bee21c2dd3ffcd647ae3718288b3760b7d421/pkg/downloader/manager.go",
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
        index: 16405usize,
        id: "9c3a7ae7e54b3640",
        pattern: "^(Benchmark\\S*)\\s+(\\d+)\\s+([\\d\\.]+) ns/op(?:\\s+([\\d\\.]+) MB/s)?(?:\\s+([\\d\\.]+) B/op)?(?:\\s+([\\d\\.]+) allocs/op)?\\s*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/test-infra/blob/5ac82dcc21be4d390f90297e23d722c75c2d8117/pkg/benchmarkjunit/parse.go#L44",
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
        index: 10163usize,
        id: "e3af94695ce0bc8c",
        pattern: "^(https?):\\/\\/(\\[[\\w:.]+\\]|[\\w\\._-]+)?(:\\d+)?(.*)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/traefik/traefik/blob/f2d0794417e4d06343e6e7c4722143f5b34bee45/pkg/middlewares/redirect/redirect.go",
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
        index: 8768usize,
        id: "71923643caac6642",
        pattern: "^((?:/|\\.\\.?/).*?)(?:\\.([^./]+))?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/open-telemetry/opentelemetry-collector/blob/6e4169a9935304a8722aff6b451b291cd1b721a6/internal/schemagen/namespace.go",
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
        index: 8928usize,
        id: "de2378c906a05237",
        pattern: "^(.+?)(?:/([^/\"]+))?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/open-telemetry/opentelemetry-collector/blob/6e4169a9935304a8722aff6b451b291cd1b721a6/cmd/schemagen/internal/ast_helpers.go",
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
        index: 9472usize,
        id: "56425285c251a6fa",
        pattern: "^(?P<area>[A-Z]+)(?P<no>[0-9]+)\\.(?P<type>[A-Z]+)(?P<start>[0-9]+)(?:\\.(?P<extra>.*))?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/s7comm/s7comm.go",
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
        index: 9501usize,
        id: "9faf24b47b75c7fd",
        pattern: "^(?P<realAnalogUnit>[^,]+)(?:,\\s*(?P<statusDesc>.*))?",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/ipmi_sensor/ipmi_sensor.go",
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
        index: 9798usize,
        id: "06e997619fe2e972",
        pattern: "^([^=]+)=([\\d\\.\\-\\+eE]+)([\\w\\/%]*);?([\\d\\.\\-\\+eE:~@]+)?;?([\\d\\.\\-\\+eE:~@]+)?;?([\\d\\.\\-\\+eE]+)?;?([\\d\\.\\-\\+eE]+)?;?\\s*",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/parsers/nagios/parser.go",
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
        index: 9978usize,
        id: "1ed5d787f42cfba2",
        pattern: "^(\\d+)_([^.]+)(\\.[a-z0-9]+)?(\\.autocommit)?\\.(up|down)\\.(sql)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ory/kratos/blob/b86338da04a040247a07f46100a86dcfb3875909/oryx/popx/match.go",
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
        index: 9974usize,
        id: "03e2ca2e2bceb00d",
        pattern: "^(\\d+)\\.log(\\..*)?",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/pkg/kubelet/kuberuntime/kuberuntime_container.go",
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
        index: 1729usize,
        id: "f98e5cd5cde85a64",
        pattern: "(?s)^(?P<content>.*?)(?P<sep>^|^\\n|^-{3,}\\n+|\\n+-{3,}\\n+|\\n{2,})(?P<trailer>(?:[A-Za-z0-9][-\\w]*:[^\\n]*(\\n\\s+[^\\n]*)*\\n?)*\\n*)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/git/commit_message.go",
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
        index: 16133usize,
        id: "f0d01355ba0e95aa",
        pattern: "^(.*?) \\(copy(?: (\\d+))?\\)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/warmbly/warmbly/blob/89ce0c9f5a4fd4539128f8f6cb60991111354b87/internal/app/campaign/handlers.go#L332",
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
        index: 16209usize,
        id: "a725f5b8d94301bb",
        pattern: "^(\\s*)(?:define\\s*\\(\\s*)?['\"]?([A-Za-z_][A-Za-z0-9_]*)['\"]?\\s*(?:,|=>|=|:)\\s*(.*)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/girginos/gpanel/blob/35fc06ca610d09c80d22d0426c6a1f2a91fda5ba/internal/tasima/aktar.go#L1019",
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
        index: 9490usize,
        id: "7ff02634238b5284",
        pattern: "^(?P<name>[^|]*)\\|[^|]+\\|(?P<status_code>[^|]*)\\|(?P<entity_id>[^|]*)\\|(?:(?P<description>[^|]+))?",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/ipmi_sensor/ipmi_sensor.go",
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
        index: 9488usize,
        id: "99bb2ed4e61e3ceb",
        pattern: "^(?P<name>[^|]*)\\:(?P<value>.* Watts)?",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/ipmi_sensor/ipmi_sensor.go",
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
        index: 8811usize,
        id: "9beea111577190c5",
        pattern: "^((\\W*\\{\\{.*?\\}\\} ?.?\\/?.?(bps)?\\W*)+(\\.stignore)?|[^a-zA-Z]+.?[^a-zA-Z]*|[kMGT]?B|Twitter|JS\\W?|DEV|https?://\\S+|TechUi)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/syncthing/syncthing/blob/9af3c75f377c51a7e3f285704025385104d8f428/script/translate.go",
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
        index: 9948usize,
        id: "23471ba10f3b43fb",
        pattern: "^(\\d+(\\.\\d*)?|(\\.\\d+))$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/temporalio/temporal/blob/30e0884ac084ecb923b717c3f3f446f72d615e4d/common/primitives/timestamp/parse_duration.go",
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
        index: 9577usize,
        id: "1791eb531acf872b",
        pattern: "^(NaN|-?((\\d*\\.\\d+|\\d+)([Ee][+-]?\\d+)?|Infinity))$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ethereum/go-ethereum/blob/af7c0fd8ee09de71b1034dbe6d1112556b49b59f/internal/jsre/completion.go",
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
        index: 11190usize,
        id: "97ca028742700746",
        pattern: "^[A-Za-z](\\w*)(\\[\\d*\\])*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ethereum/go-ethereum/blob/af7c0fd8ee09de71b1034dbe6d1112556b49b59f/signer/core/apitypes/types.go",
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
        index: 9514usize,
        id: "50828fefddda45e9",
        pattern: "^(?i:application\\/json(;\\s*charset=(\"utf-8\"|utf-8))?)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/prometheus/prometheus/blob/439e705d3585fe6cdb0186ce1fb46130c08c5a1b/discovery/http/http.go",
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
        index: 16684usize,
        id: "b217d5ec4778d557",
        pattern: "(?is)^CREATE\\s+(?:UNIQUE\\s+)?INDEX\\s+(?:CONCURRENTLY\\s+)?(?:IF\\s+NOT\\s+EXISTS\\s+)?(\"[^\"]+\"|[A-Za-z_][A-Za-z0-9_$]*)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/norman6464/FreStyle/blob/1234c819001183b4a171033138de5252e63ed4c1/backend/internal/infra/database/schema_ddl.go#L70",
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
    fn setup_rust_63e561aca23565dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_63E561ACA23565DC,
        GROUP_NAME,
        "count_rust_i_fix_bfix_es_63e561aca23565dc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_63e561aca23565dc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_63e561aca23565dc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_63e561aca23565dc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_63e561aca23565dc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_63e561aca23565dc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_63e561aca23565dc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_63e561aca23565dc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_63e561aca23565dc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_63e561aca23565dc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_63e561aca23565dc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_63e561aca23565dc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_63e561aca23565dc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_63e561aca23565dc)]
    fn rust_63e561aca23565dc(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_63e561aca23565dc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_63e561aca23565dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_63E561ACA23565DC,
        GROUP_NAME,
        "count_rust_i_fix_bfix_es_63e561aca23565dc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_63e561aca23565dc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_63e561aca23565dc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_63e561aca23565dc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_63e561aca23565dc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_63e561aca23565dc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_63e561aca23565dc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_63e561aca23565dc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_63e561aca23565dc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_63e561aca23565dc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_63e561aca23565dc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_63e561aca23565dc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_63e561aca23565dc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_63e561aca23565dc)]
    fn reference_63e561aca23565dc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_63e561aca23565dc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_37b27c8dfb462e0a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_37B27C8DFB462E0A,
        GROUP_NAME,
        "count_rust_ldappassword_37b27c8dfb462e0a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_37b27c8dfb462e0a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_37b27c8dfb462e0a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_37b27c8dfb462e0a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_37b27c8dfb462e0a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_37b27c8dfb462e0a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_37b27c8dfb462e0a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_37b27c8dfb462e0a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_37b27c8dfb462e0a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_37b27c8dfb462e0a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_37b27c8dfb462e0a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_37b27c8dfb462e0a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_37b27c8dfb462e0a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_37b27c8dfb462e0a)]
    fn rust_37b27c8dfb462e0a(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_37b27c8dfb462e0a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_37b27c8dfb462e0a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_37B27C8DFB462E0A,
        GROUP_NAME,
        "count_rust_ldappassword_37b27c8dfb462e0a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_37b27c8dfb462e0a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_37b27c8dfb462e0a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_37b27c8dfb462e0a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_37b27c8dfb462e0a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_37b27c8dfb462e0a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_37b27c8dfb462e0a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_37b27c8dfb462e0a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_37b27c8dfb462e0a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_37b27c8dfb462e0a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_37b27c8dfb462e0a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_37b27c8dfb462e0a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_37b27c8dfb462e0a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_37b27c8dfb462e0a)]
    fn reference_37b27c8dfb462e0a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_37b27c8dfb462e0a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7cfd52c736c93927(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7CFD52C736C93927,
        GROUP_NAME,
        "count_rust_p_path_s_7cfd52c736c93927"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7cfd52c736c93927)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7cfd52c736c93927)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7cfd52c736c93927)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7cfd52c736c93927)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7cfd52c736c93927)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7cfd52c736c93927)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7cfd52c736c93927)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7cfd52c736c93927)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7cfd52c736c93927)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7cfd52c736c93927)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7cfd52c736c93927)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7cfd52c736c93927)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7cfd52c736c93927)]
    fn rust_7cfd52c736c93927(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7cfd52c736c93927"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7cfd52c736c93927(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7CFD52C736C93927,
        GROUP_NAME,
        "count_rust_p_path_s_7cfd52c736c93927"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7cfd52c736c93927)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7cfd52c736c93927)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7cfd52c736c93927)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7cfd52c736c93927)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7cfd52c736c93927)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7cfd52c736c93927)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7cfd52c736c93927)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7cfd52c736c93927)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7cfd52c736c93927)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7cfd52c736c93927)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7cfd52c736c93927)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7cfd52c736c93927)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7cfd52c736c93927)]
    fn reference_7cfd52c736c93927(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7cfd52c736c93927"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5ca8c337719240b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5CA8C337719240B2,
        GROUP_NAME,
        "count_rust_i_s_b_sudo_5ca8c337719240b2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5ca8c337719240b2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5ca8c337719240b2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5ca8c337719240b2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5ca8c337719240b2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5ca8c337719240b2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5ca8c337719240b2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5ca8c337719240b2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5ca8c337719240b2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5ca8c337719240b2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5ca8c337719240b2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5ca8c337719240b2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5ca8c337719240b2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5ca8c337719240b2)]
    fn rust_5ca8c337719240b2(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5ca8c337719240b2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5ca8c337719240b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5CA8C337719240B2,
        GROUP_NAME,
        "count_rust_i_s_b_sudo_5ca8c337719240b2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5ca8c337719240b2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5ca8c337719240b2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5ca8c337719240b2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5ca8c337719240b2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5ca8c337719240b2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5ca8c337719240b2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5ca8c337719240b2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5ca8c337719240b2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5ca8c337719240b2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5ca8c337719240b2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5ca8c337719240b2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5ca8c337719240b2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5ca8c337719240b2)]
    fn reference_5ca8c337719240b2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5ca8c337719240b2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5cc5363fa731f20d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5CC5363FA731F20D,
        GROUP_NAME,
        "count_rust_latest_stable_1_9_5cc5363fa731f20d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5cc5363fa731f20d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5cc5363fa731f20d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5cc5363fa731f20d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5cc5363fa731f20d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5cc5363fa731f20d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5cc5363fa731f20d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5cc5363fa731f20d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5cc5363fa731f20d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5cc5363fa731f20d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5cc5363fa731f20d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5cc5363fa731f20d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5cc5363fa731f20d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5cc5363fa731f20d)]
    fn rust_5cc5363fa731f20d(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5cc5363fa731f20d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5cc5363fa731f20d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5CC5363FA731F20D,
        GROUP_NAME,
        "count_rust_latest_stable_1_9_5cc5363fa731f20d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5cc5363fa731f20d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5cc5363fa731f20d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5cc5363fa731f20d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5cc5363fa731f20d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5cc5363fa731f20d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5cc5363fa731f20d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5cc5363fa731f20d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5cc5363fa731f20d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5cc5363fa731f20d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5cc5363fa731f20d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5cc5363fa731f20d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5cc5363fa731f20d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5cc5363fa731f20d)]
    fn reference_5cc5363fa731f20d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5cc5363fa731f20d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e7538f8d713ee513(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E7538F8D713EE513,
        GROUP_NAME,
        "count_rust_d_d_kkmmggttpp_bb_e7538f8d713ee513"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e7538f8d713ee513)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e7538f8d713ee513)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e7538f8d713ee513)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e7538f8d713ee513)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e7538f8d713ee513)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e7538f8d713ee513)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e7538f8d713ee513)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e7538f8d713ee513)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e7538f8d713ee513)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e7538f8d713ee513)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e7538f8d713ee513)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e7538f8d713ee513)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e7538f8d713ee513)]
    fn rust_e7538f8d713ee513(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e7538f8d713ee513"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e7538f8d713ee513(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E7538F8D713EE513,
        GROUP_NAME,
        "count_rust_d_d_kkmmggttpp_bb_e7538f8d713ee513"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e7538f8d713ee513)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e7538f8d713ee513)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e7538f8d713ee513)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e7538f8d713ee513)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e7538f8d713ee513)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e7538f8d713ee513)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e7538f8d713ee513)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e7538f8d713ee513)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e7538f8d713ee513)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e7538f8d713ee513)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e7538f8d713ee513)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e7538f8d713ee513)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e7538f8d713ee513)]
    fn reference_e7538f8d713ee513(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e7538f8d713ee513"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d1aa55466998b18e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D1AA55466998B18E,
        GROUP_NAME,
        "count_rust_d_d_ms_s_d1aa55466998b18e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d1aa55466998b18e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d1aa55466998b18e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d1aa55466998b18e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d1aa55466998b18e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d1aa55466998b18e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d1aa55466998b18e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d1aa55466998b18e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d1aa55466998b18e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d1aa55466998b18e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d1aa55466998b18e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d1aa55466998b18e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d1aa55466998b18e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d1aa55466998b18e)]
    fn rust_d1aa55466998b18e(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d1aa55466998b18e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d1aa55466998b18e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D1AA55466998B18E,
        GROUP_NAME,
        "count_rust_d_d_ms_s_d1aa55466998b18e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d1aa55466998b18e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d1aa55466998b18e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d1aa55466998b18e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d1aa55466998b18e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d1aa55466998b18e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d1aa55466998b18e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d1aa55466998b18e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d1aa55466998b18e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d1aa55466998b18e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d1aa55466998b18e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d1aa55466998b18e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d1aa55466998b18e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d1aa55466998b18e)]
    fn reference_d1aa55466998b18e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d1aa55466998b18e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cf578fa30007e5a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CF578FA30007E5A3,
        GROUP_NAME,
        "count_rust_minio_s_server_s_cf578fa30007e5a3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cf578fa30007e5a3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cf578fa30007e5a3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cf578fa30007e5a3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cf578fa30007e5a3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cf578fa30007e5a3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cf578fa30007e5a3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cf578fa30007e5a3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cf578fa30007e5a3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cf578fa30007e5a3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cf578fa30007e5a3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cf578fa30007e5a3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cf578fa30007e5a3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cf578fa30007e5a3)]
    fn rust_cf578fa30007e5a3(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cf578fa30007e5a3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cf578fa30007e5a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CF578FA30007E5A3,
        GROUP_NAME,
        "count_rust_minio_s_server_s_cf578fa30007e5a3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cf578fa30007e5a3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cf578fa30007e5a3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cf578fa30007e5a3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cf578fa30007e5a3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cf578fa30007e5a3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cf578fa30007e5a3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cf578fa30007e5a3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cf578fa30007e5a3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cf578fa30007e5a3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cf578fa30007e5a3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cf578fa30007e5a3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cf578fa30007e5a3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cf578fa30007e5a3)]
    fn reference_cf578fa30007e5a3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cf578fa30007e5a3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bcabb0e7c9cc047e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_BCABB0E7C9CC047E, GROUP_NAME, "count_rust_d_d_d_bcabb0e7c9cc047e")]
    #[bench::empty(args = (0usize), setup = setup_rust_bcabb0e7c9cc047e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bcabb0e7c9cc047e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bcabb0e7c9cc047e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bcabb0e7c9cc047e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bcabb0e7c9cc047e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bcabb0e7c9cc047e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bcabb0e7c9cc047e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bcabb0e7c9cc047e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bcabb0e7c9cc047e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bcabb0e7c9cc047e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bcabb0e7c9cc047e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bcabb0e7c9cc047e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bcabb0e7c9cc047e)]
    fn rust_bcabb0e7c9cc047e(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bcabb0e7c9cc047e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bcabb0e7c9cc047e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BCABB0E7C9CC047E,
        GROUP_NAME,
        "count_rust_d_d_d_bcabb0e7c9cc047e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bcabb0e7c9cc047e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bcabb0e7c9cc047e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bcabb0e7c9cc047e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bcabb0e7c9cc047e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bcabb0e7c9cc047e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bcabb0e7c9cc047e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bcabb0e7c9cc047e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bcabb0e7c9cc047e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bcabb0e7c9cc047e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bcabb0e7c9cc047e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bcabb0e7c9cc047e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bcabb0e7c9cc047e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bcabb0e7c9cc047e)]
    fn reference_bcabb0e7c9cc047e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bcabb0e7c9cc047e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1528cbc46d72bbb9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1528CBC46D72BBB9,
        GROUP_NAME,
        "count_rust_w_w_s_s_1528cbc46d72bbb9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1528cbc46d72bbb9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1528cbc46d72bbb9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1528cbc46d72bbb9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1528cbc46d72bbb9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1528cbc46d72bbb9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1528cbc46d72bbb9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1528cbc46d72bbb9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1528cbc46d72bbb9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1528cbc46d72bbb9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1528cbc46d72bbb9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1528cbc46d72bbb9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1528cbc46d72bbb9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1528cbc46d72bbb9)]
    fn rust_1528cbc46d72bbb9(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1528cbc46d72bbb9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1528cbc46d72bbb9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1528CBC46D72BBB9,
        GROUP_NAME,
        "count_rust_w_w_s_s_1528cbc46d72bbb9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1528cbc46d72bbb9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1528cbc46d72bbb9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1528cbc46d72bbb9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1528cbc46d72bbb9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1528cbc46d72bbb9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1528cbc46d72bbb9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1528cbc46d72bbb9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1528cbc46d72bbb9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1528cbc46d72bbb9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1528cbc46d72bbb9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1528cbc46d72bbb9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1528cbc46d72bbb9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1528cbc46d72bbb9)]
    fn reference_1528cbc46d72bbb9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1528cbc46d72bbb9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8c2812bd4756a521(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8C2812BD4756A521,
        GROUP_NAME,
        "count_rust_p_name_p_unit_8c2812bd4756a521"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8c2812bd4756a521)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8c2812bd4756a521)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8c2812bd4756a521)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8c2812bd4756a521)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8c2812bd4756a521)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8c2812bd4756a521)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8c2812bd4756a521)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8c2812bd4756a521)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8c2812bd4756a521)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8c2812bd4756a521)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8c2812bd4756a521)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8c2812bd4756a521)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8c2812bd4756a521)]
    fn rust_8c2812bd4756a521(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8c2812bd4756a521"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8c2812bd4756a521(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8C2812BD4756A521,
        GROUP_NAME,
        "count_rust_p_name_p_unit_8c2812bd4756a521"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8c2812bd4756a521)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8c2812bd4756a521)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8c2812bd4756a521)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8c2812bd4756a521)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8c2812bd4756a521)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8c2812bd4756a521)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8c2812bd4756a521)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8c2812bd4756a521)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8c2812bd4756a521)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8c2812bd4756a521)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8c2812bd4756a521)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8c2812bd4756a521)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8c2812bd4756a521)]
    fn reference_8c2812bd4756a521(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8c2812bd4756a521"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6c10979586d909d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6C10979586D909D8,
        GROUP_NAME,
        "count_rust_oci_d_1_5_6c10979586d909d8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6c10979586d909d8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6c10979586d909d8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6c10979586d909d8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6c10979586d909d8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6c10979586d909d8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6c10979586d909d8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6c10979586d909d8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6c10979586d909d8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6c10979586d909d8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6c10979586d909d8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6c10979586d909d8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6c10979586d909d8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6c10979586d909d8)]
    fn rust_6c10979586d909d8(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6c10979586d909d8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6c10979586d909d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6C10979586D909D8,
        GROUP_NAME,
        "count_rust_oci_d_1_5_6c10979586d909d8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6c10979586d909d8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6c10979586d909d8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6c10979586d909d8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6c10979586d909d8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6c10979586d909d8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6c10979586d909d8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6c10979586d909d8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6c10979586d909d8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6c10979586d909d8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6c10979586d909d8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6c10979586d909d8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6c10979586d909d8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6c10979586d909d8)]
    fn reference_6c10979586d909d8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6c10979586d909d8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9c3a7ae7e54b3640(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9C3A7AE7E54B3640,
        GROUP_NAME,
        "count_rust_benchmark_s_s_d_9c3a7ae7e54b3640"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9c3a7ae7e54b3640)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9c3a7ae7e54b3640)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9c3a7ae7e54b3640)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9c3a7ae7e54b3640)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9c3a7ae7e54b3640)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9c3a7ae7e54b3640)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9c3a7ae7e54b3640)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9c3a7ae7e54b3640)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9c3a7ae7e54b3640)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9c3a7ae7e54b3640)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9c3a7ae7e54b3640)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9c3a7ae7e54b3640)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9c3a7ae7e54b3640)]
    fn rust_9c3a7ae7e54b3640(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9c3a7ae7e54b3640"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9c3a7ae7e54b3640(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9C3A7AE7E54B3640,
        GROUP_NAME,
        "count_rust_benchmark_s_s_d_9c3a7ae7e54b3640"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9c3a7ae7e54b3640)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9c3a7ae7e54b3640)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9c3a7ae7e54b3640)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9c3a7ae7e54b3640)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9c3a7ae7e54b3640)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9c3a7ae7e54b3640)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9c3a7ae7e54b3640)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9c3a7ae7e54b3640)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9c3a7ae7e54b3640)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9c3a7ae7e54b3640)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9c3a7ae7e54b3640)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9c3a7ae7e54b3640)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9c3a7ae7e54b3640)]
    fn reference_9c3a7ae7e54b3640(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9c3a7ae7e54b3640"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e3af94695ce0bc8c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E3AF94695CE0BC8C,
        GROUP_NAME,
        "count_rust_https_w_w_d_e3af94695ce0bc8c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e3af94695ce0bc8c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e3af94695ce0bc8c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e3af94695ce0bc8c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e3af94695ce0bc8c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e3af94695ce0bc8c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e3af94695ce0bc8c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e3af94695ce0bc8c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e3af94695ce0bc8c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e3af94695ce0bc8c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e3af94695ce0bc8c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e3af94695ce0bc8c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e3af94695ce0bc8c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e3af94695ce0bc8c)]
    fn rust_e3af94695ce0bc8c(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e3af94695ce0bc8c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e3af94695ce0bc8c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E3AF94695CE0BC8C,
        GROUP_NAME,
        "count_rust_https_w_w_d_e3af94695ce0bc8c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e3af94695ce0bc8c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e3af94695ce0bc8c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e3af94695ce0bc8c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e3af94695ce0bc8c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e3af94695ce0bc8c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e3af94695ce0bc8c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e3af94695ce0bc8c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e3af94695ce0bc8c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e3af94695ce0bc8c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e3af94695ce0bc8c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e3af94695ce0bc8c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e3af94695ce0bc8c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e3af94695ce0bc8c)]
    fn reference_e3af94695ce0bc8c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e3af94695ce0bc8c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_71923643caac6642(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_71923643CAAC6642,
        GROUP_NAME,
        "count_rust_pattern_71923643caac6642"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_71923643caac6642)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_71923643caac6642)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_71923643caac6642)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_71923643caac6642)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_71923643caac6642)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_71923643caac6642)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_71923643caac6642)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_71923643caac6642)]
    #[bench::space_run(args = (8usize), setup = setup_rust_71923643caac6642)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_71923643caac6642)]
    #[bench::alternating(args = (10usize), setup = setup_rust_71923643caac6642)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_71923643caac6642)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_71923643caac6642)]
    fn rust_71923643caac6642(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_71923643caac6642"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_71923643caac6642(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_71923643CAAC6642,
        GROUP_NAME,
        "count_rust_pattern_71923643caac6642"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_71923643caac6642)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_71923643caac6642)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_71923643caac6642)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_71923643caac6642)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_71923643caac6642)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_71923643caac6642)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_71923643caac6642)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_71923643caac6642)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_71923643caac6642)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_71923643caac6642)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_71923643caac6642)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_71923643caac6642)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_71923643caac6642)]
    fn reference_71923643caac6642(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_71923643caac6642"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_de2378c906a05237(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DE2378C906A05237,
        GROUP_NAME,
        "count_rust_pattern_de2378c906a05237"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_de2378c906a05237)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_de2378c906a05237)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_de2378c906a05237)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_de2378c906a05237)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_de2378c906a05237)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_de2378c906a05237)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_de2378c906a05237)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_de2378c906a05237)]
    #[bench::space_run(args = (8usize), setup = setup_rust_de2378c906a05237)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_de2378c906a05237)]
    #[bench::alternating(args = (10usize), setup = setup_rust_de2378c906a05237)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_de2378c906a05237)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_de2378c906a05237)]
    fn rust_de2378c906a05237(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_de2378c906a05237"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_de2378c906a05237(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DE2378C906A05237,
        GROUP_NAME,
        "count_rust_pattern_de2378c906a05237"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_de2378c906a05237)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_de2378c906a05237)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_de2378c906a05237)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_de2378c906a05237)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_de2378c906a05237)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_de2378c906a05237)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_de2378c906a05237)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_de2378c906a05237)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_de2378c906a05237)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_de2378c906a05237)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_de2378c906a05237)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_de2378c906a05237)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_de2378c906a05237)]
    fn reference_de2378c906a05237(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_de2378c906a05237"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_56425285c251a6fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_56425285C251A6FA,
        GROUP_NAME,
        "count_rust_p_area_a_z_56425285c251a6fa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_56425285c251a6fa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_56425285c251a6fa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_56425285c251a6fa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_56425285c251a6fa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_56425285c251a6fa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_56425285c251a6fa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_56425285c251a6fa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_56425285c251a6fa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_56425285c251a6fa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_56425285c251a6fa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_56425285c251a6fa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_56425285c251a6fa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_56425285c251a6fa)]
    fn rust_56425285c251a6fa(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_56425285c251a6fa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_56425285c251a6fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_56425285C251A6FA,
        GROUP_NAME,
        "count_rust_p_area_a_z_56425285c251a6fa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_56425285c251a6fa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_56425285c251a6fa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_56425285c251a6fa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_56425285c251a6fa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_56425285c251a6fa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_56425285c251a6fa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_56425285c251a6fa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_56425285c251a6fa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_56425285c251a6fa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_56425285c251a6fa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_56425285c251a6fa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_56425285c251a6fa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_56425285c251a6fa)]
    fn reference_56425285c251a6fa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_56425285c251a6fa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9faf24b47b75c7fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9FAF24B47B75C7FD,
        GROUP_NAME,
        "count_rust_p_realanalogunit_s_p_9faf24b47b75c7fd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9faf24b47b75c7fd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9faf24b47b75c7fd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9faf24b47b75c7fd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9faf24b47b75c7fd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9faf24b47b75c7fd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9faf24b47b75c7fd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9faf24b47b75c7fd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9faf24b47b75c7fd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9faf24b47b75c7fd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9faf24b47b75c7fd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9faf24b47b75c7fd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9faf24b47b75c7fd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9faf24b47b75c7fd)]
    fn rust_9faf24b47b75c7fd(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9faf24b47b75c7fd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9faf24b47b75c7fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9FAF24B47B75C7FD,
        GROUP_NAME,
        "count_rust_p_realanalogunit_s_p_9faf24b47b75c7fd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9faf24b47b75c7fd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9faf24b47b75c7fd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9faf24b47b75c7fd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9faf24b47b75c7fd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9faf24b47b75c7fd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9faf24b47b75c7fd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9faf24b47b75c7fd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9faf24b47b75c7fd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9faf24b47b75c7fd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9faf24b47b75c7fd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9faf24b47b75c7fd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9faf24b47b75c7fd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9faf24b47b75c7fd)]
    fn reference_9faf24b47b75c7fd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9faf24b47b75c7fd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_06e997619fe2e972(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_06E997619FE2E972,
        GROUP_NAME,
        "count_rust_d_ee_w_d_06e997619fe2e972"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_06e997619fe2e972)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_06e997619fe2e972)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_06e997619fe2e972)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_06e997619fe2e972)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_06e997619fe2e972)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_06e997619fe2e972)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_06e997619fe2e972)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_06e997619fe2e972)]
    #[bench::space_run(args = (8usize), setup = setup_rust_06e997619fe2e972)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_06e997619fe2e972)]
    #[bench::alternating(args = (10usize), setup = setup_rust_06e997619fe2e972)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_06e997619fe2e972)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_06e997619fe2e972)]
    fn rust_06e997619fe2e972(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_06e997619fe2e972"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_06e997619fe2e972(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_06E997619FE2E972,
        GROUP_NAME,
        "count_rust_d_ee_w_d_06e997619fe2e972"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_06e997619fe2e972)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_06e997619fe2e972)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_06e997619fe2e972)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_06e997619fe2e972)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_06e997619fe2e972)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_06e997619fe2e972)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_06e997619fe2e972)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_06e997619fe2e972)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_06e997619fe2e972)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_06e997619fe2e972)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_06e997619fe2e972)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_06e997619fe2e972)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_06e997619fe2e972)]
    fn reference_06e997619fe2e972(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_06e997619fe2e972"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1ed5d787f42cfba2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1ED5D787F42CFBA2,
        GROUP_NAME,
        "count_rust_d_a_z0_9_1ed5d787f42cfba2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1ed5d787f42cfba2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1ed5d787f42cfba2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1ed5d787f42cfba2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1ed5d787f42cfba2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1ed5d787f42cfba2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1ed5d787f42cfba2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1ed5d787f42cfba2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1ed5d787f42cfba2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1ed5d787f42cfba2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1ed5d787f42cfba2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1ed5d787f42cfba2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1ed5d787f42cfba2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1ed5d787f42cfba2)]
    fn rust_1ed5d787f42cfba2(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1ed5d787f42cfba2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1ed5d787f42cfba2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1ED5D787F42CFBA2,
        GROUP_NAME,
        "count_rust_d_a_z0_9_1ed5d787f42cfba2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1ed5d787f42cfba2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1ed5d787f42cfba2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1ed5d787f42cfba2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1ed5d787f42cfba2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1ed5d787f42cfba2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1ed5d787f42cfba2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1ed5d787f42cfba2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1ed5d787f42cfba2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1ed5d787f42cfba2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1ed5d787f42cfba2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1ed5d787f42cfba2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1ed5d787f42cfba2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1ed5d787f42cfba2)]
    fn reference_1ed5d787f42cfba2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1ed5d787f42cfba2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_03e2ca2e2bceb00d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_03E2CA2E2BCEB00D, GROUP_NAME, "count_rust_d_log_03e2ca2e2bceb00d")]
    #[bench::empty(args = (0usize), setup = setup_rust_03e2ca2e2bceb00d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_03e2ca2e2bceb00d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_03e2ca2e2bceb00d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_03e2ca2e2bceb00d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_03e2ca2e2bceb00d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_03e2ca2e2bceb00d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_03e2ca2e2bceb00d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_03e2ca2e2bceb00d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_03e2ca2e2bceb00d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_03e2ca2e2bceb00d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_03e2ca2e2bceb00d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_03e2ca2e2bceb00d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_03e2ca2e2bceb00d)]
    fn rust_03e2ca2e2bceb00d(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_03e2ca2e2bceb00d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_03e2ca2e2bceb00d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_03E2CA2E2BCEB00D,
        GROUP_NAME,
        "count_rust_d_log_03e2ca2e2bceb00d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_03e2ca2e2bceb00d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_03e2ca2e2bceb00d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_03e2ca2e2bceb00d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_03e2ca2e2bceb00d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_03e2ca2e2bceb00d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_03e2ca2e2bceb00d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_03e2ca2e2bceb00d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_03e2ca2e2bceb00d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_03e2ca2e2bceb00d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_03e2ca2e2bceb00d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_03e2ca2e2bceb00d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_03e2ca2e2bceb00d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_03e2ca2e2bceb00d)]
    fn reference_03e2ca2e2bceb00d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_03e2ca2e2bceb00d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f98e5cd5cde85a64(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F98E5CD5CDE85A64,
        GROUP_NAME,
        "count_rust_s_p_content_p_f98e5cd5cde85a64"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f98e5cd5cde85a64)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f98e5cd5cde85a64)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f98e5cd5cde85a64)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f98e5cd5cde85a64)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f98e5cd5cde85a64)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f98e5cd5cde85a64)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f98e5cd5cde85a64)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f98e5cd5cde85a64)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f98e5cd5cde85a64)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f98e5cd5cde85a64)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f98e5cd5cde85a64)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f98e5cd5cde85a64)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f98e5cd5cde85a64)]
    fn rust_f98e5cd5cde85a64(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f98e5cd5cde85a64"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f98e5cd5cde85a64(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F98E5CD5CDE85A64,
        GROUP_NAME,
        "count_rust_s_p_content_p_f98e5cd5cde85a64"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f98e5cd5cde85a64)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f98e5cd5cde85a64)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f98e5cd5cde85a64)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f98e5cd5cde85a64)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f98e5cd5cde85a64)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f98e5cd5cde85a64)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f98e5cd5cde85a64)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f98e5cd5cde85a64)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f98e5cd5cde85a64)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f98e5cd5cde85a64)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f98e5cd5cde85a64)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f98e5cd5cde85a64)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f98e5cd5cde85a64)]
    fn reference_f98e5cd5cde85a64(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f98e5cd5cde85a64"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f0d01355ba0e95aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F0D01355BA0E95AA,
        GROUP_NAME,
        "count_rust_copy_d_f0d01355ba0e95aa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f0d01355ba0e95aa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f0d01355ba0e95aa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f0d01355ba0e95aa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f0d01355ba0e95aa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f0d01355ba0e95aa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f0d01355ba0e95aa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f0d01355ba0e95aa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f0d01355ba0e95aa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f0d01355ba0e95aa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f0d01355ba0e95aa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f0d01355ba0e95aa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f0d01355ba0e95aa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f0d01355ba0e95aa)]
    fn rust_f0d01355ba0e95aa(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f0d01355ba0e95aa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f0d01355ba0e95aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F0D01355BA0E95AA,
        GROUP_NAME,
        "count_rust_copy_d_f0d01355ba0e95aa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f0d01355ba0e95aa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f0d01355ba0e95aa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f0d01355ba0e95aa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f0d01355ba0e95aa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f0d01355ba0e95aa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f0d01355ba0e95aa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f0d01355ba0e95aa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f0d01355ba0e95aa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f0d01355ba0e95aa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f0d01355ba0e95aa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f0d01355ba0e95aa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f0d01355ba0e95aa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f0d01355ba0e95aa)]
    fn reference_f0d01355ba0e95aa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f0d01355ba0e95aa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a725f5b8d94301bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A725F5B8D94301BB,
        GROUP_NAME,
        "count_rust_s_define_s_s_a725f5b8d94301bb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a725f5b8d94301bb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a725f5b8d94301bb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a725f5b8d94301bb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a725f5b8d94301bb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a725f5b8d94301bb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a725f5b8d94301bb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a725f5b8d94301bb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a725f5b8d94301bb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a725f5b8d94301bb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a725f5b8d94301bb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a725f5b8d94301bb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a725f5b8d94301bb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a725f5b8d94301bb)]
    fn rust_a725f5b8d94301bb(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a725f5b8d94301bb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a725f5b8d94301bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A725F5B8D94301BB,
        GROUP_NAME,
        "count_rust_s_define_s_s_a725f5b8d94301bb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a725f5b8d94301bb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a725f5b8d94301bb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a725f5b8d94301bb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a725f5b8d94301bb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a725f5b8d94301bb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a725f5b8d94301bb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a725f5b8d94301bb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a725f5b8d94301bb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a725f5b8d94301bb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a725f5b8d94301bb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a725f5b8d94301bb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a725f5b8d94301bb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a725f5b8d94301bb)]
    fn reference_a725f5b8d94301bb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a725f5b8d94301bb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7ff02634238b5284(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7FF02634238B5284,
        GROUP_NAME,
        "count_rust_p_name_p_status_7ff02634238b5284"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7ff02634238b5284)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7ff02634238b5284)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7ff02634238b5284)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7ff02634238b5284)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7ff02634238b5284)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7ff02634238b5284)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7ff02634238b5284)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7ff02634238b5284)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7ff02634238b5284)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7ff02634238b5284)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7ff02634238b5284)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7ff02634238b5284)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7ff02634238b5284)]
    fn rust_7ff02634238b5284(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7ff02634238b5284"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7ff02634238b5284(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7FF02634238B5284,
        GROUP_NAME,
        "count_rust_p_name_p_status_7ff02634238b5284"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7ff02634238b5284)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7ff02634238b5284)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7ff02634238b5284)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7ff02634238b5284)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7ff02634238b5284)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7ff02634238b5284)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7ff02634238b5284)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7ff02634238b5284)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7ff02634238b5284)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7ff02634238b5284)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7ff02634238b5284)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7ff02634238b5284)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7ff02634238b5284)]
    fn reference_7ff02634238b5284(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7ff02634238b5284"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_99bb2ed4e61e3ceb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_99BB2ED4E61E3CEB,
        GROUP_NAME,
        "count_rust_p_name_p_value_99bb2ed4e61e3ceb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_99bb2ed4e61e3ceb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_99bb2ed4e61e3ceb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_99bb2ed4e61e3ceb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_99bb2ed4e61e3ceb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_99bb2ed4e61e3ceb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_99bb2ed4e61e3ceb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_99bb2ed4e61e3ceb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_99bb2ed4e61e3ceb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_99bb2ed4e61e3ceb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_99bb2ed4e61e3ceb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_99bb2ed4e61e3ceb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_99bb2ed4e61e3ceb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_99bb2ed4e61e3ceb)]
    fn rust_99bb2ed4e61e3ceb(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_99bb2ed4e61e3ceb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_99bb2ed4e61e3ceb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_99BB2ED4E61E3CEB,
        GROUP_NAME,
        "count_rust_p_name_p_value_99bb2ed4e61e3ceb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_99bb2ed4e61e3ceb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_99bb2ed4e61e3ceb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_99bb2ed4e61e3ceb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_99bb2ed4e61e3ceb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_99bb2ed4e61e3ceb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_99bb2ed4e61e3ceb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_99bb2ed4e61e3ceb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_99bb2ed4e61e3ceb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_99bb2ed4e61e3ceb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_99bb2ed4e61e3ceb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_99bb2ed4e61e3ceb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_99bb2ed4e61e3ceb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_99bb2ed4e61e3ceb)]
    fn reference_99bb2ed4e61e3ceb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_99bb2ed4e61e3ceb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9beea111577190c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9BEEA111577190C5,
        GROUP_NAME,
        "count_rust_w_bps_w_stignore_9beea111577190c5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9beea111577190c5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9beea111577190c5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9beea111577190c5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9beea111577190c5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9beea111577190c5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9beea111577190c5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9beea111577190c5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9beea111577190c5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9beea111577190c5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9beea111577190c5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9beea111577190c5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9beea111577190c5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9beea111577190c5)]
    fn rust_9beea111577190c5(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9beea111577190c5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9beea111577190c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9BEEA111577190C5,
        GROUP_NAME,
        "count_rust_w_bps_w_stignore_9beea111577190c5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9beea111577190c5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9beea111577190c5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9beea111577190c5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9beea111577190c5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9beea111577190c5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9beea111577190c5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9beea111577190c5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9beea111577190c5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9beea111577190c5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9beea111577190c5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9beea111577190c5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9beea111577190c5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9beea111577190c5)]
    fn reference_9beea111577190c5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9beea111577190c5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_23471ba10f3b43fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_23471BA10F3B43FB, GROUP_NAME, "count_rust_d_d_d_23471ba10f3b43fb")]
    #[bench::empty(args = (0usize), setup = setup_rust_23471ba10f3b43fb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_23471ba10f3b43fb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_23471ba10f3b43fb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_23471ba10f3b43fb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_23471ba10f3b43fb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_23471ba10f3b43fb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_23471ba10f3b43fb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_23471ba10f3b43fb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_23471ba10f3b43fb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_23471ba10f3b43fb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_23471ba10f3b43fb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_23471ba10f3b43fb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_23471ba10f3b43fb)]
    fn rust_23471ba10f3b43fb(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_23471ba10f3b43fb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_23471ba10f3b43fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_23471BA10F3B43FB,
        GROUP_NAME,
        "count_rust_d_d_d_23471ba10f3b43fb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_23471ba10f3b43fb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_23471ba10f3b43fb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_23471ba10f3b43fb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_23471ba10f3b43fb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_23471ba10f3b43fb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_23471ba10f3b43fb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_23471ba10f3b43fb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_23471ba10f3b43fb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_23471ba10f3b43fb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_23471ba10f3b43fb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_23471ba10f3b43fb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_23471ba10f3b43fb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_23471ba10f3b43fb)]
    fn reference_23471ba10f3b43fb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_23471ba10f3b43fb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1791eb531acf872b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1791EB531ACF872B,
        GROUP_NAME,
        "count_rust_nan_d_d_d_1791eb531acf872b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1791eb531acf872b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1791eb531acf872b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1791eb531acf872b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1791eb531acf872b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1791eb531acf872b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1791eb531acf872b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1791eb531acf872b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1791eb531acf872b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1791eb531acf872b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1791eb531acf872b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1791eb531acf872b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1791eb531acf872b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1791eb531acf872b)]
    fn rust_1791eb531acf872b(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1791eb531acf872b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1791eb531acf872b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1791EB531ACF872B,
        GROUP_NAME,
        "count_rust_nan_d_d_d_1791eb531acf872b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1791eb531acf872b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1791eb531acf872b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1791eb531acf872b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1791eb531acf872b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1791eb531acf872b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1791eb531acf872b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1791eb531acf872b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1791eb531acf872b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1791eb531acf872b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1791eb531acf872b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1791eb531acf872b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1791eb531acf872b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1791eb531acf872b)]
    fn reference_1791eb531acf872b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1791eb531acf872b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_97ca028742700746(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_97CA028742700746,
        GROUP_NAME,
        "count_rust_a_za_z_w_97ca028742700746"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_97ca028742700746)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_97ca028742700746)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_97ca028742700746)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_97ca028742700746)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_97ca028742700746)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_97ca028742700746)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_97ca028742700746)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_97ca028742700746)]
    #[bench::space_run(args = (8usize), setup = setup_rust_97ca028742700746)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_97ca028742700746)]
    #[bench::alternating(args = (10usize), setup = setup_rust_97ca028742700746)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_97ca028742700746)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_97ca028742700746)]
    fn rust_97ca028742700746(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_97ca028742700746"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_97ca028742700746(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_97CA028742700746,
        GROUP_NAME,
        "count_rust_a_za_z_w_97ca028742700746"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_97ca028742700746)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_97ca028742700746)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_97ca028742700746)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_97ca028742700746)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_97ca028742700746)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_97ca028742700746)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_97ca028742700746)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_97ca028742700746)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_97ca028742700746)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_97ca028742700746)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_97ca028742700746)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_97ca028742700746)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_97ca028742700746)]
    fn reference_97ca028742700746(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_97ca028742700746"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_50828fefddda45e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_50828FEFDDDA45E9,
        GROUP_NAME,
        "count_rust_i_application_json_s_50828fefddda45e9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_50828fefddda45e9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_50828fefddda45e9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_50828fefddda45e9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_50828fefddda45e9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_50828fefddda45e9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_50828fefddda45e9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_50828fefddda45e9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_50828fefddda45e9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_50828fefddda45e9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_50828fefddda45e9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_50828fefddda45e9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_50828fefddda45e9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_50828fefddda45e9)]
    fn rust_50828fefddda45e9(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_50828fefddda45e9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_50828fefddda45e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_50828FEFDDDA45E9,
        GROUP_NAME,
        "count_rust_i_application_json_s_50828fefddda45e9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_50828fefddda45e9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_50828fefddda45e9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_50828fefddda45e9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_50828fefddda45e9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_50828fefddda45e9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_50828fefddda45e9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_50828fefddda45e9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_50828fefddda45e9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_50828fefddda45e9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_50828fefddda45e9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_50828fefddda45e9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_50828fefddda45e9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_50828fefddda45e9)]
    fn reference_50828fefddda45e9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_50828fefddda45e9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b217d5ec4778d557(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B217D5EC4778D557,
        GROUP_NAME,
        "count_rust_is_create_s_unique_b217d5ec4778d557"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b217d5ec4778d557)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b217d5ec4778d557)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b217d5ec4778d557)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b217d5ec4778d557)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b217d5ec4778d557)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b217d5ec4778d557)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b217d5ec4778d557)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b217d5ec4778d557)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b217d5ec4778d557)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b217d5ec4778d557)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b217d5ec4778d557)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b217d5ec4778d557)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b217d5ec4778d557)]
    fn rust_b217d5ec4778d557(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b217d5ec4778d557"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b217d5ec4778d557(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B217D5EC4778D557,
        GROUP_NAME,
        "count_rust_is_create_s_unique_b217d5ec4778d557"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b217d5ec4778d557)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b217d5ec4778d557)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b217d5ec4778d557)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b217d5ec4778d557)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b217d5ec4778d557)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b217d5ec4778d557)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b217d5ec4778d557)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b217d5ec4778d557)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b217d5ec4778d557)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b217d5ec4778d557)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b217d5ec4778d557)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b217d5ec4778d557)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b217d5ec4778d557)]
    fn reference_b217d5ec4778d557(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b217d5ec4778d557"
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
                criterion::BenchmarkId::new(RUST_63E561ACA23565DC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_63e561aca23565dc(regime);
                    bencher.iter(|| rust_63e561aca23565dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_63E561ACA23565DC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_63e561aca23565dc(regime);
                    bencher.iter(|| reference_63e561aca23565dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_37B27C8DFB462E0A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_37b27c8dfb462e0a(regime);
                    bencher.iter(|| rust_37b27c8dfb462e0a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_37B27C8DFB462E0A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_37b27c8dfb462e0a(regime);
                    bencher.iter(|| reference_37b27c8dfb462e0a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7CFD52C736C93927.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7cfd52c736c93927(regime);
                    bencher.iter(|| rust_7cfd52c736c93927(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7CFD52C736C93927.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7cfd52c736c93927(regime);
                    bencher.iter(|| reference_7cfd52c736c93927(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5CA8C337719240B2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5ca8c337719240b2(regime);
                    bencher.iter(|| rust_5ca8c337719240b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5CA8C337719240B2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5ca8c337719240b2(regime);
                    bencher.iter(|| reference_5ca8c337719240b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5CC5363FA731F20D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5cc5363fa731f20d(regime);
                    bencher.iter(|| rust_5cc5363fa731f20d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5CC5363FA731F20D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5cc5363fa731f20d(regime);
                    bencher.iter(|| reference_5cc5363fa731f20d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E7538F8D713EE513.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e7538f8d713ee513(regime);
                    bencher.iter(|| rust_e7538f8d713ee513(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E7538F8D713EE513.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e7538f8d713ee513(regime);
                    bencher.iter(|| reference_e7538f8d713ee513(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D1AA55466998B18E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d1aa55466998b18e(regime);
                    bencher.iter(|| rust_d1aa55466998b18e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D1AA55466998B18E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d1aa55466998b18e(regime);
                    bencher.iter(|| reference_d1aa55466998b18e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CF578FA30007E5A3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cf578fa30007e5a3(regime);
                    bencher.iter(|| rust_cf578fa30007e5a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CF578FA30007E5A3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cf578fa30007e5a3(regime);
                    bencher.iter(|| reference_cf578fa30007e5a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BCABB0E7C9CC047E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bcabb0e7c9cc047e(regime);
                    bencher.iter(|| rust_bcabb0e7c9cc047e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BCABB0E7C9CC047E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bcabb0e7c9cc047e(regime);
                    bencher.iter(|| reference_bcabb0e7c9cc047e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1528CBC46D72BBB9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1528cbc46d72bbb9(regime);
                    bencher.iter(|| rust_1528cbc46d72bbb9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1528CBC46D72BBB9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1528cbc46d72bbb9(regime);
                    bencher.iter(|| reference_1528cbc46d72bbb9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8C2812BD4756A521.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8c2812bd4756a521(regime);
                    bencher.iter(|| rust_8c2812bd4756a521(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8C2812BD4756A521.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8c2812bd4756a521(regime);
                    bencher.iter(|| reference_8c2812bd4756a521(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6C10979586D909D8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6c10979586d909d8(regime);
                    bencher.iter(|| rust_6c10979586d909d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6C10979586D909D8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6c10979586d909d8(regime);
                    bencher.iter(|| reference_6c10979586d909d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9C3A7AE7E54B3640.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9c3a7ae7e54b3640(regime);
                    bencher.iter(|| rust_9c3a7ae7e54b3640(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9C3A7AE7E54B3640.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9c3a7ae7e54b3640(regime);
                    bencher.iter(|| reference_9c3a7ae7e54b3640(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E3AF94695CE0BC8C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e3af94695ce0bc8c(regime);
                    bencher.iter(|| rust_e3af94695ce0bc8c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E3AF94695CE0BC8C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e3af94695ce0bc8c(regime);
                    bencher.iter(|| reference_e3af94695ce0bc8c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_71923643CAAC6642.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_71923643caac6642(regime);
                    bencher.iter(|| rust_71923643caac6642(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_71923643CAAC6642.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_71923643caac6642(regime);
                    bencher.iter(|| reference_71923643caac6642(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DE2378C906A05237.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_de2378c906a05237(regime);
                    bencher.iter(|| rust_de2378c906a05237(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DE2378C906A05237.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_de2378c906a05237(regime);
                    bencher.iter(|| reference_de2378c906a05237(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_56425285C251A6FA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_56425285c251a6fa(regime);
                    bencher.iter(|| rust_56425285c251a6fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_56425285C251A6FA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_56425285c251a6fa(regime);
                    bencher.iter(|| reference_56425285c251a6fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9FAF24B47B75C7FD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9faf24b47b75c7fd(regime);
                    bencher.iter(|| rust_9faf24b47b75c7fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9FAF24B47B75C7FD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9faf24b47b75c7fd(regime);
                    bencher.iter(|| reference_9faf24b47b75c7fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_06E997619FE2E972.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_06e997619fe2e972(regime);
                    bencher.iter(|| rust_06e997619fe2e972(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_06E997619FE2E972.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_06e997619fe2e972(regime);
                    bencher.iter(|| reference_06e997619fe2e972(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1ED5D787F42CFBA2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1ed5d787f42cfba2(regime);
                    bencher.iter(|| rust_1ed5d787f42cfba2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1ED5D787F42CFBA2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1ed5d787f42cfba2(regime);
                    bencher.iter(|| reference_1ed5d787f42cfba2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_03E2CA2E2BCEB00D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_03e2ca2e2bceb00d(regime);
                    bencher.iter(|| rust_03e2ca2e2bceb00d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_03E2CA2E2BCEB00D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_03e2ca2e2bceb00d(regime);
                    bencher.iter(|| reference_03e2ca2e2bceb00d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F98E5CD5CDE85A64.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f98e5cd5cde85a64(regime);
                    bencher.iter(|| rust_f98e5cd5cde85a64(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F98E5CD5CDE85A64.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f98e5cd5cde85a64(regime);
                    bencher.iter(|| reference_f98e5cd5cde85a64(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F0D01355BA0E95AA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f0d01355ba0e95aa(regime);
                    bencher.iter(|| rust_f0d01355ba0e95aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F0D01355BA0E95AA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f0d01355ba0e95aa(regime);
                    bencher.iter(|| reference_f0d01355ba0e95aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A725F5B8D94301BB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a725f5b8d94301bb(regime);
                    bencher.iter(|| rust_a725f5b8d94301bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A725F5B8D94301BB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a725f5b8d94301bb(regime);
                    bencher.iter(|| reference_a725f5b8d94301bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7FF02634238B5284.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7ff02634238b5284(regime);
                    bencher.iter(|| rust_7ff02634238b5284(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7FF02634238B5284.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7ff02634238b5284(regime);
                    bencher.iter(|| reference_7ff02634238b5284(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_99BB2ED4E61E3CEB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_99bb2ed4e61e3ceb(regime);
                    bencher.iter(|| rust_99bb2ed4e61e3ceb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_99BB2ED4E61E3CEB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_99bb2ed4e61e3ceb(regime);
                    bencher.iter(|| reference_99bb2ed4e61e3ceb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9BEEA111577190C5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9beea111577190c5(regime);
                    bencher.iter(|| rust_9beea111577190c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9BEEA111577190C5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9beea111577190c5(regime);
                    bencher.iter(|| reference_9beea111577190c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_23471BA10F3B43FB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_23471ba10f3b43fb(regime);
                    bencher.iter(|| rust_23471ba10f3b43fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_23471BA10F3B43FB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_23471ba10f3b43fb(regime);
                    bencher.iter(|| reference_23471ba10f3b43fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1791EB531ACF872B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1791eb531acf872b(regime);
                    bencher.iter(|| rust_1791eb531acf872b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1791EB531ACF872B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1791eb531acf872b(regime);
                    bencher.iter(|| reference_1791eb531acf872b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_97CA028742700746.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_97ca028742700746(regime);
                    bencher.iter(|| rust_97ca028742700746(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_97CA028742700746.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_97ca028742700746(regime);
                    bencher.iter(|| reference_97ca028742700746(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_50828FEFDDDA45E9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_50828fefddda45e9(regime);
                    bencher.iter(|| rust_50828fefddda45e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_50828FEFDDDA45E9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_50828fefddda45e9(regime);
                    bencher.iter(|| reference_50828fefddda45e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B217D5EC4778D557.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b217d5ec4778d557(regime);
                    bencher.iter(|| rust_b217d5ec4778d557(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B217D5EC4778D557.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b217d5ec4778d557(regime);
                    bencher.iter(|| reference_b217d5ec4778d557(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_63E561ACA23565DC , REFERENCE_63E561ACA23565DC , RUST_37B27C8DFB462E0A , REFERENCE_37B27C8DFB462E0A , RUST_7CFD52C736C93927 , REFERENCE_7CFD52C736C93927 , RUST_5CA8C337719240B2 , REFERENCE_5CA8C337719240B2 , RUST_5CC5363FA731F20D , REFERENCE_5CC5363FA731F20D , RUST_E7538F8D713EE513 , REFERENCE_E7538F8D713EE513 , RUST_D1AA55466998B18E , REFERENCE_D1AA55466998B18E , RUST_CF578FA30007E5A3 , REFERENCE_CF578FA30007E5A3 , RUST_BCABB0E7C9CC047E , REFERENCE_BCABB0E7C9CC047E , RUST_1528CBC46D72BBB9 , REFERENCE_1528CBC46D72BBB9 , RUST_8C2812BD4756A521 , REFERENCE_8C2812BD4756A521 , RUST_6C10979586D909D8 , REFERENCE_6C10979586D909D8 , RUST_9C3A7AE7E54B3640 , REFERENCE_9C3A7AE7E54B3640 , RUST_E3AF94695CE0BC8C , REFERENCE_E3AF94695CE0BC8C , RUST_71923643CAAC6642 , REFERENCE_71923643CAAC6642 , RUST_DE2378C906A05237 , REFERENCE_DE2378C906A05237 , RUST_56425285C251A6FA , REFERENCE_56425285C251A6FA , RUST_9FAF24B47B75C7FD , REFERENCE_9FAF24B47B75C7FD , RUST_06E997619FE2E972 , REFERENCE_06E997619FE2E972 , RUST_1ED5D787F42CFBA2 , REFERENCE_1ED5D787F42CFBA2 , RUST_03E2CA2E2BCEB00D , REFERENCE_03E2CA2E2BCEB00D , RUST_F98E5CD5CDE85A64 , REFERENCE_F98E5CD5CDE85A64 , RUST_F0D01355BA0E95AA , REFERENCE_F0D01355BA0E95AA , RUST_A725F5B8D94301BB , REFERENCE_A725F5B8D94301BB , RUST_7FF02634238B5284 , REFERENCE_7FF02634238B5284 , RUST_99BB2ED4E61E3CEB , REFERENCE_99BB2ED4E61E3CEB , RUST_9BEEA111577190C5 , REFERENCE_9BEEA111577190C5 , RUST_23471BA10F3B43FB , REFERENCE_23471BA10F3B43FB , RUST_1791EB531ACF872B , REFERENCE_1791EB531ACF872B , RUST_97CA028742700746 , REFERENCE_97CA028742700746 , RUST_50828FEFDDDA45E9 , REFERENCE_50828FEFDDDA45E9 , RUST_B217D5EC4778D557 , REFERENCE_B217D5EC4778D557] , } , } ,);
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
