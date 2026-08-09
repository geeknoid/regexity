//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_repeat_unicode_001";
regexity::regex!(Native0, "(\\d+)/(\\d+)([smh])", dialect = Go);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "(\\d+)/(\\d+)([smh])", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "(.+):(\\d+)", dialect = Go);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "(.+):(\\d+)", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "([^:,]+):([^,]+)", dialect = Go);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "([^:,]+):([^,]+)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "(.+);(.+);(.+)", dialect = Go);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "(.+);(.+);(.+)", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "(\\d+):(\\d+):(\\d+)", dialect = Go);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "(\\d+):(\\d+):(\\d+)", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "(.+)\\.(\\w+)\\.(\\d+)\\.(.+)", dialect = Go);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "(.+)\\.(\\w+)\\.(\\d+)\\.(.+)", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "(\\d+)xx\\.mdx", dialect = Go);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "(\\d+)xx\\.mdx", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "(.+)(?::\\d+)", dialect = Go);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "(.+)(?::\\d+)", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "(.+)(?::\\d+);(\\d+)", dialect = Go);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "(.+)(?::\\d+);(\\d+)", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "(\\d+)%\\s+to\\s+(\\S+)", dialect = Go);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "(\\d+)%\\s+to\\s+(\\S+)", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "(\\d+) blocks .*\\[(\\d+)/(\\d+)\\] \\[([U_]+)\\]",
    dialect = Go
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "(\\d+) blocks .*\\[(\\d+)/(\\d+)\\] \\[([U_]+)\\]",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "(?s)(\\w+)Table\\s*=\\s*&schema\\.Table\\{(.*?)\\n\\t\\}",
    dialect = Go
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "(?s)(\\w+)Table\\s*=\\s*&schema\\.Table\\{(.*?)\\n\\t\\}",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "(.*) release (\\d[\\d\\.]*)", dialect = Go);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "(.*) release (\\d[\\d\\.]*)", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "(.*)=(\\S+)", dialect = Go);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "(.*)=(\\S+)", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "([\\w\\-]*)\\.(?P<_field>[\\w\\-.]*)",
    dialect = Go
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "([\\w\\-]*)\\.(?P<_field>[\\w\\-.]*)",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "(.*)\\[\\d+\\]", dialect = Go);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "(.*)\\[\\d+\\]", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "(.*)-\\d+\\..*", dialect = Go);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "(.*)-\\d+\\..*", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "(id=\"revisionText\" x=)(\"\\d*\")", dialect = Go);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "(id=\"revisionText\" x=)(\"\\d*\")", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "(internal key \")[^\"]+(\", len=)[0-9]+",
    dialect = Go
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "(internal key \")[^\"]+(\", len=)[0-9]+",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "[<\\[](\\d{4}-\\d{2}-\\d{2}) .*[>\\]]",
    dialect = Go
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "[<\\[](\\d{4}-\\d{2}-\\d{2}) .*[>\\]]",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "(?i)Authorization:\\s*[^\\r\\n]+", dialect = Go);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "(?i)Authorization:\\s*[^\\r\\n]+", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "(?i)COMMENT\\s+ON\\s+COLUMN\\s+([\\w.]+)\\.(\\w+)\\s+IS\\s+'([^']+)'\\s*;",
    dialect = Go
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "(?i)COMMENT\\s+ON\\s+COLUMN\\s+([\\w.]+)\\.(\\w+)\\s+IS\\s+'([^']+)'\\s*;",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "(?i)COMMENT\\s+ON\\s+TABLE\\s+([\\w.]+)\\s+IS\\s+'([^']+)'\\s*;",
    dialect = Go
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "(?i)COMMENT\\s+ON\\s+TABLE\\s+([\\w.]+)\\s+IS\\s+'([^']+)'\\s*;",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "(?i)PRIMARY\\s+KEY\\s*\\(([^)]+)\\)",
    dialect = Go
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "(?i)PRIMARY\\s+KEY\\s*\\(([^)]+)\\)",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "(?i)FOREIGN\\s+KEY\\s*\\(([^)]+)\\)\\s*REFERENCES\\s+([\\w.]+)\\s*\\(([^)]+)\\)",
    dialect = Go
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "(?i)FOREIGN\\s+KEY\\s*\\(([^)]+)\\)\\s*REFERENCES\\s+([\\w.]+)\\s*\\(([^)]+)\\)",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "(?i)CREATE\\s+DATABASE\\s+(\\w+)", dialect = Go);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "(?i)CREATE\\s+DATABASE\\s+(\\w+)", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "(?i)CREATE\\s+TYPE\\s+([\\w.]+)\\s+AS\\s+ENUM\\s*\\(([^)]+)\\);",
    dialect = Go
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "(?i)CREATE\\s+TYPE\\s+([\\w.]+)\\s+AS\\s+ENUM\\s*\\(([^)]+)\\);",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "(?i)CREATE\\s+TYPE\\s+([\\w.]+)\\s+AS\\s*\\(([^)]+)\\);",
    dialect = Go
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "(?i)CREATE\\s+TYPE\\s+([\\w.]+)\\s+AS\\s*\\(([^)]+)\\);",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "(?i)Bearer\\s+[A-Za-z0-9._\\-+/=]{20,}",
    dialect = Go
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "(?i)Bearer\\s+[A-Za-z0-9._\\-+/=]{20,}",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "(?i)Bearer\\s+[A-Za-z0-9\\-._~+/]+=*",
    dialect = Go
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "(?i)Bearer\\s+[A-Za-z0-9\\-._~+/]+=*",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "(?i)UNIQUE\\s*\\(([^)]+)\\)", dialect = Go);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "(?i)UNIQUE\\s*\\(([^)]+)\\)", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "(?i)CACHE\\s+(-?\\d+)", dialect = Go);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "(?i)CACHE\\s+(-?\\d+)", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 16184usize,
        id: "6e0a22fc54415249",
        pattern: "(\\d+)/(\\d+)([smh])",
        engine: "Go regexp (RE2)",
        url: "https://github.com/muety/wakapi/blob/8143ca13ade1c14959be8a79c1d736d9889013e4/config/config.go#L491",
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
        index: 703usize,
        id: "427f5c72e60adbcd",
        pattern: "(.+):(\\d+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/k3s-io/k3s/blob/33c19246e5c14cac5a4d839b2b8d5773f7173f46/pkg/configfilearg/parser.go",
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
        index: 15967usize,
        id: "abf8e99caeedd1af",
        pattern: "([^:,]+):([^,]+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/openshift/hypershift/blob/406d7c4f2bd0037d48e86306abb7d1ca9ae7fc35/test/e2e/util/external_oidc.go#L235",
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
        index: 704usize,
        id: "c6c85390543289fd",
        pattern: "(.+);(.+);(.+)",
        engine: "RE2 (Prometheus relabeling)",
        url: "https://github.com/clemenko/prometheus/blob/5fe03387bd3e9e2d39fcfa5afe49c126e28d3f98/k8s/prometheus.yml",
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
        index: 2738usize,
        id: "d8e53228db471db3",
        pattern: "(\\d+):(\\d+):(\\d+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gohugoio/hugo/blob/a25af7facfc9de3f17bcd82a9268ded595f0adb4/commands/import.go",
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
        index: 708usize,
        id: "fc1f1c2bb9652a80",
        pattern: "(.+)\\.(\\w+)\\.(\\d+)\\.(.+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/traefik/traefik/blob/f2d0794417e4d06343e6e7c4722143f5b34bee45/pkg/provider/kubernetes/ingress/annotations.go",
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
        index: 2760usize,
        id: "e945921958ab3f2c",
        pattern: "(\\d+)xx\\.mdx",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/8bce1fbde9b512fecc259ea7ba5bcbcfd6097d40/internal/releaseinfo/release_info.go",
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
        index: 700usize,
        id: "7388792282b6da02",
        pattern: "(.+)(?::\\d+)",
        engine: "RE2 (Prometheus relabeling)",
        url: "https://github.com/linkerd/linkerd-viz/blob/eae7c5f4b305ceb24c40217e032cc89af06e52a3/k8s/prometheus-k8s.yml",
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
        index: 701usize,
        id: "e0dce060bc856a05",
        pattern: "(.+)(?::\\d+);(\\d+)",
        engine: "RE2 (Prometheus relabeling)",
        url: "https://github.com/clemenko/prometheus/blob/5fe03387bd3e9e2d39fcfa5afe49c126e28d3f98/k8s/prometheus.yml",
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
        index: 16005usize,
        id: "fb48fc7c36f4751e",
        pattern: "(\\d+)%\\s+to\\s+(\\S+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/LerianStudio/midaz-sdk-golang/blob/ebf6d232aa8871aaf09d6e55ad7e4ef45d567a78/pkg/generator/dsl_convert.go#L16",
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
        index: 2726usize,
        id: "8b4e677d5ca172b4",
        pattern: "(\\d+) blocks .*\\[(\\d+)/(\\d+)\\] \\[([U_]+)\\]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/mdstat/mdstat.go",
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
        index: 16466usize,
        id: "2582ced6c41f0b59",
        pattern: "(?s)(\\w+)Table\\s*=\\s*&schema\\.Table\\{(.*?)\\n\\t\\}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/theopenlane/core/blob/c53c07b8c7181ed0fffb9f339e39e35b881a7e2e/internal/ent/generate/entdrop/main.go#L893",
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
        index: 636usize,
        id: "8d6edc1c0ba952d8",
        pattern: "(.*) release (\\d[\\d\\.]*)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/aquasecurity/trivy/blob/dc3c56eed58ab21c7e08d26757c517bc946a86c5/pkg/fanal/analyzer/os/redhatbase/redhatbase.go",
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
        index: 16420usize,
        id: "f905f3ef7490a8be",
        pattern: "(.*)=(\\S+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Azure/azure-dev/blob/699e26accecc51c66193b4e4676ba64dbef34994/cli/azd/pkg/exec/sanitizer.go#L61",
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
        index: 2444usize,
        id: "c8c6ef60a4921741",
        pattern: "([\\w\\-]*)\\.(?P<_field>[\\w\\-.]*)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/varnish/varnish.go",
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
        index: 660usize,
        id: "feacbfd1753fc487",
        pattern: "(.*)\\[\\d+\\]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/mdstat/mdstat.go",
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
        index: 645usize,
        id: "cd4432223ae11848",
        pattern: "(.*)-\\d+\\..*",
        engine: "Go regexp (RE2)",
        url: "https://github.com/helm/helm/blob/d62bee21c2dd3ffcd647ae3718288b3760b7d421/internal/plugin/installer/extractor.go",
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
        index: 3102usize,
        id: "134a8fcecf9296e2",
        pattern: "(id=\"revisionText\" x=)(\"\\d*\")",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-cd/blob/1214aeda6bb23a02bf91427c587112899f3a73ea/server/badge/badge.go",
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
        index: 3110usize,
        id: "770449f404fb7313",
        pattern: "(internal key \")[^\"]+(\", len=)[0-9]+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/syncthing/syncthing/blob/9af3c75f377c51a7e3f285704025385104d8f428/cmd/infra/stcrashreceiver/sentry.go",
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
        index: 5543usize,
        id: "28861b67d9d97f16",
        pattern: "[<\\[](\\d{4}-\\d{2}-\\d{2}) .*[>\\]]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gohugoio/hugo/blob/a25af7facfc9de3f17bcd82a9268ded595f0adb4/parser/metadecoders/decoder.go",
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
        index: 16108usize,
        id: "d76b42e14e6238d9",
        pattern: "(?i)Authorization:\\s*[^\\r\\n]+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kdlbs/kandev/blob/4d8763e4de852701f22345c7ac115ffdfac30664/apps/backend/internal/agent/runtime/routingerr/sanitize.go#L32",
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
        index: 15875usize,
        id: "e001607d928dd4c1",
        pattern: "(?i)COMMENT\\s+ON\\s+COLUMN\\s+([\\w.]+)\\.(\\w+)\\s+IS\\s+'([^']+)'\\s*;",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mstgnz/sqlmapper/blob/2ceecd5ad35b65bd02eb96b29e4524e112ad18a2/postgres/postgres.go#L158",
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
        index: 15874usize,
        id: "4c3cbfde3a7a04fc",
        pattern: "(?i)COMMENT\\s+ON\\s+TABLE\\s+([\\w.]+)\\s+IS\\s+'([^']+)'\\s*;",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mstgnz/sqlmapper/blob/2ceecd5ad35b65bd02eb96b29e4524e112ad18a2/postgres/postgres.go#L157",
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
        index: 15879usize,
        id: "cf6aab1893523cd2",
        pattern: "(?i)PRIMARY\\s+KEY\\s*\\(([^)]+)\\)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mstgnz/sqlmapper/blob/2ceecd5ad35b65bd02eb96b29e4524e112ad18a2/postgres/postgres.go#L163",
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
        index: 15880usize,
        id: "2429cfe1f94bb8c1",
        pattern: "(?i)FOREIGN\\s+KEY\\s*\\(([^)]+)\\)\\s*REFERENCES\\s+([\\w.]+)\\s*\\(([^)]+)\\)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mstgnz/sqlmapper/blob/2ceecd5ad35b65bd02eb96b29e4524e112ad18a2/postgres/postgres.go#L164",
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
        index: 15845usize,
        id: "2dd4e8bd34200e02",
        pattern: "(?i)CREATE\\s+DATABASE\\s+(\\w+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mstgnz/sqlmapper/blob/2ceecd5ad35b65bd02eb96b29e4524e112ad18a2/postgres/postgres.go#L92",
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
        index: 15847usize,
        id: "48d4bc352527f4da",
        pattern: "(?i)CREATE\\s+TYPE\\s+([\\w.]+)\\s+AS\\s+ENUM\\s*\\(([^)]+)\\);",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mstgnz/sqlmapper/blob/2ceecd5ad35b65bd02eb96b29e4524e112ad18a2/postgres/postgres.go#L94",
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
        index: 15848usize,
        id: "cb503fd74c257bad",
        pattern: "(?i)CREATE\\s+TYPE\\s+([\\w.]+)\\s+AS\\s*\\(([^)]+)\\);",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mstgnz/sqlmapper/blob/2ceecd5ad35b65bd02eb96b29e4524e112ad18a2/postgres/postgres.go#L95",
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
        index: 16107usize,
        id: "63b4aaa3b662448a",
        pattern: "(?i)Bearer\\s+[A-Za-z0-9._\\-+/=]{20,}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kdlbs/kandev/blob/4d8763e4de852701f22345c7ac115ffdfac30664/apps/backend/internal/agent/runtime/routingerr/sanitize.go#L31",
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
        index: 1480usize,
        id: "609b702d5d19a999",
        pattern: "(?i)Bearer\\s+[A-Za-z0-9\\-._~+/]+=*",
        engine: "Go regexp (RE2)",
        url: "https://github.com/aquasecurity/trivy/blob/dc3c56eed58ab21c7e08d26757c517bc946a86c5/pkg/x/http/trace.go",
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
        index: 15881usize,
        id: "02f0a692087d079a",
        pattern: "(?i)UNIQUE\\s*\\(([^)]+)\\)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mstgnz/sqlmapper/blob/2ceecd5ad35b65bd02eb96b29e4524e112ad18a2/postgres/postgres.go#L165",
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
        index: 15855usize,
        id: "eef7fac41a37f04a",
        pattern: "(?i)CACHE\\s+(-?\\d+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mstgnz/sqlmapper/blob/2ceecd5ad35b65bd02eb96b29e4524e112ad18a2/postgres/postgres.go#L104",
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
    fn setup_rust_6e0a22fc54415249(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6E0A22FC54415249,
        GROUP_NAME,
        "count_rust_d_d_smh_6e0a22fc54415249"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6e0a22fc54415249)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6e0a22fc54415249)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6e0a22fc54415249)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6e0a22fc54415249)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6e0a22fc54415249)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6e0a22fc54415249)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6e0a22fc54415249)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6e0a22fc54415249)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6e0a22fc54415249)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6e0a22fc54415249)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6e0a22fc54415249)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6e0a22fc54415249)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6e0a22fc54415249)]
    fn rust_6e0a22fc54415249(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6e0a22fc54415249"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6e0a22fc54415249(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6E0A22FC54415249,
        GROUP_NAME,
        "count_rust_d_d_smh_6e0a22fc54415249"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6e0a22fc54415249)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6e0a22fc54415249)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6e0a22fc54415249)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6e0a22fc54415249)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6e0a22fc54415249)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6e0a22fc54415249)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6e0a22fc54415249)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6e0a22fc54415249)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6e0a22fc54415249)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6e0a22fc54415249)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6e0a22fc54415249)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6e0a22fc54415249)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6e0a22fc54415249)]
    fn reference_6e0a22fc54415249(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6e0a22fc54415249"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_427f5c72e60adbcd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_427F5C72E60ADBCD, GROUP_NAME, "count_rust_d_427f5c72e60adbcd")]
    #[bench::empty(args = (0usize), setup = setup_rust_427f5c72e60adbcd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_427f5c72e60adbcd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_427f5c72e60adbcd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_427f5c72e60adbcd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_427f5c72e60adbcd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_427f5c72e60adbcd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_427f5c72e60adbcd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_427f5c72e60adbcd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_427f5c72e60adbcd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_427f5c72e60adbcd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_427f5c72e60adbcd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_427f5c72e60adbcd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_427f5c72e60adbcd)]
    fn rust_427f5c72e60adbcd(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_427f5c72e60adbcd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_427f5c72e60adbcd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_427F5C72E60ADBCD,
        GROUP_NAME,
        "count_rust_d_427f5c72e60adbcd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_427f5c72e60adbcd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_427f5c72e60adbcd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_427f5c72e60adbcd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_427f5c72e60adbcd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_427f5c72e60adbcd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_427f5c72e60adbcd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_427f5c72e60adbcd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_427f5c72e60adbcd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_427f5c72e60adbcd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_427f5c72e60adbcd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_427f5c72e60adbcd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_427f5c72e60adbcd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_427f5c72e60adbcd)]
    fn reference_427f5c72e60adbcd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_427f5c72e60adbcd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_abf8e99caeedd1af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ABF8E99CAEEDD1AF,
        GROUP_NAME,
        "count_rust_pattern_abf8e99caeedd1af"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_abf8e99caeedd1af)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_abf8e99caeedd1af)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_abf8e99caeedd1af)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_abf8e99caeedd1af)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_abf8e99caeedd1af)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_abf8e99caeedd1af)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_abf8e99caeedd1af)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_abf8e99caeedd1af)]
    #[bench::space_run(args = (8usize), setup = setup_rust_abf8e99caeedd1af)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_abf8e99caeedd1af)]
    #[bench::alternating(args = (10usize), setup = setup_rust_abf8e99caeedd1af)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_abf8e99caeedd1af)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_abf8e99caeedd1af)]
    fn rust_abf8e99caeedd1af(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_abf8e99caeedd1af"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_abf8e99caeedd1af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ABF8E99CAEEDD1AF,
        GROUP_NAME,
        "count_rust_pattern_abf8e99caeedd1af"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_abf8e99caeedd1af)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_abf8e99caeedd1af)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_abf8e99caeedd1af)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_abf8e99caeedd1af)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_abf8e99caeedd1af)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_abf8e99caeedd1af)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_abf8e99caeedd1af)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_abf8e99caeedd1af)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_abf8e99caeedd1af)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_abf8e99caeedd1af)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_abf8e99caeedd1af)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_abf8e99caeedd1af)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_abf8e99caeedd1af)]
    fn reference_abf8e99caeedd1af(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_abf8e99caeedd1af"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c6c85390543289fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C6C85390543289FD,
        GROUP_NAME,
        "count_rust_pattern_c6c85390543289fd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c6c85390543289fd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c6c85390543289fd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c6c85390543289fd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c6c85390543289fd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c6c85390543289fd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c6c85390543289fd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c6c85390543289fd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c6c85390543289fd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c6c85390543289fd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c6c85390543289fd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c6c85390543289fd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c6c85390543289fd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c6c85390543289fd)]
    fn rust_c6c85390543289fd(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c6c85390543289fd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c6c85390543289fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C6C85390543289FD,
        GROUP_NAME,
        "count_rust_pattern_c6c85390543289fd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c6c85390543289fd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c6c85390543289fd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c6c85390543289fd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c6c85390543289fd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c6c85390543289fd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c6c85390543289fd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c6c85390543289fd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c6c85390543289fd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c6c85390543289fd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c6c85390543289fd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c6c85390543289fd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c6c85390543289fd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c6c85390543289fd)]
    fn reference_c6c85390543289fd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c6c85390543289fd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d8e53228db471db3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D8E53228DB471DB3, GROUP_NAME, "count_rust_d_d_d_d8e53228db471db3")]
    #[bench::empty(args = (0usize), setup = setup_rust_d8e53228db471db3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d8e53228db471db3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d8e53228db471db3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d8e53228db471db3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d8e53228db471db3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d8e53228db471db3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d8e53228db471db3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d8e53228db471db3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d8e53228db471db3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d8e53228db471db3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d8e53228db471db3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d8e53228db471db3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d8e53228db471db3)]
    fn rust_d8e53228db471db3(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d8e53228db471db3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d8e53228db471db3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D8E53228DB471DB3,
        GROUP_NAME,
        "count_rust_d_d_d_d8e53228db471db3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d8e53228db471db3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d8e53228db471db3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d8e53228db471db3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d8e53228db471db3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d8e53228db471db3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d8e53228db471db3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d8e53228db471db3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d8e53228db471db3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d8e53228db471db3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d8e53228db471db3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d8e53228db471db3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d8e53228db471db3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d8e53228db471db3)]
    fn reference_d8e53228db471db3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d8e53228db471db3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fc1f1c2bb9652a80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_FC1F1C2BB9652A80, GROUP_NAME, "count_rust_w_d_fc1f1c2bb9652a80")]
    #[bench::empty(args = (0usize), setup = setup_rust_fc1f1c2bb9652a80)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fc1f1c2bb9652a80)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fc1f1c2bb9652a80)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fc1f1c2bb9652a80)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fc1f1c2bb9652a80)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fc1f1c2bb9652a80)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fc1f1c2bb9652a80)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fc1f1c2bb9652a80)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fc1f1c2bb9652a80)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fc1f1c2bb9652a80)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fc1f1c2bb9652a80)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fc1f1c2bb9652a80)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fc1f1c2bb9652a80)]
    fn rust_fc1f1c2bb9652a80(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fc1f1c2bb9652a80"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fc1f1c2bb9652a80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FC1F1C2BB9652A80,
        GROUP_NAME,
        "count_rust_w_d_fc1f1c2bb9652a80"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fc1f1c2bb9652a80)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fc1f1c2bb9652a80)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fc1f1c2bb9652a80)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fc1f1c2bb9652a80)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fc1f1c2bb9652a80)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fc1f1c2bb9652a80)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fc1f1c2bb9652a80)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fc1f1c2bb9652a80)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fc1f1c2bb9652a80)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fc1f1c2bb9652a80)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fc1f1c2bb9652a80)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fc1f1c2bb9652a80)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fc1f1c2bb9652a80)]
    fn reference_fc1f1c2bb9652a80(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fc1f1c2bb9652a80"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e945921958ab3f2c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E945921958AB3F2C,
        GROUP_NAME,
        "count_rust_d_xx_mdx_e945921958ab3f2c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e945921958ab3f2c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e945921958ab3f2c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e945921958ab3f2c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e945921958ab3f2c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e945921958ab3f2c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e945921958ab3f2c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e945921958ab3f2c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e945921958ab3f2c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e945921958ab3f2c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e945921958ab3f2c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e945921958ab3f2c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e945921958ab3f2c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e945921958ab3f2c)]
    fn rust_e945921958ab3f2c(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e945921958ab3f2c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e945921958ab3f2c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E945921958AB3F2C,
        GROUP_NAME,
        "count_rust_d_xx_mdx_e945921958ab3f2c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e945921958ab3f2c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e945921958ab3f2c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e945921958ab3f2c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e945921958ab3f2c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e945921958ab3f2c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e945921958ab3f2c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e945921958ab3f2c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e945921958ab3f2c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e945921958ab3f2c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e945921958ab3f2c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e945921958ab3f2c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e945921958ab3f2c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e945921958ab3f2c)]
    fn reference_e945921958ab3f2c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e945921958ab3f2c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7388792282b6da02(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7388792282B6DA02, GROUP_NAME, "count_rust_d_7388792282b6da02")]
    #[bench::empty(args = (0usize), setup = setup_rust_7388792282b6da02)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7388792282b6da02)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7388792282b6da02)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7388792282b6da02)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7388792282b6da02)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7388792282b6da02)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7388792282b6da02)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7388792282b6da02)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7388792282b6da02)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7388792282b6da02)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7388792282b6da02)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7388792282b6da02)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7388792282b6da02)]
    fn rust_7388792282b6da02(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7388792282b6da02"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7388792282b6da02(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7388792282B6DA02,
        GROUP_NAME,
        "count_rust_d_7388792282b6da02"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7388792282b6da02)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7388792282b6da02)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7388792282b6da02)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7388792282b6da02)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7388792282b6da02)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7388792282b6da02)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7388792282b6da02)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7388792282b6da02)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7388792282b6da02)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7388792282b6da02)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7388792282b6da02)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7388792282b6da02)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7388792282b6da02)]
    fn reference_7388792282b6da02(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7388792282b6da02"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e0dce060bc856a05(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_E0DCE060BC856A05, GROUP_NAME, "count_go_d_d_e0dce060bc856a05")]
    #[bench::empty(args = (0usize), setup = setup_native_e0dce060bc856a05)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e0dce060bc856a05)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e0dce060bc856a05)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e0dce060bc856a05)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e0dce060bc856a05)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e0dce060bc856a05)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e0dce060bc856a05)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e0dce060bc856a05)]
    #[bench::space_run(args = (8usize), setup = setup_native_e0dce060bc856a05)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e0dce060bc856a05)]
    #[bench::alternating(args = (10usize), setup = setup_native_e0dce060bc856a05)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e0dce060bc856a05)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e0dce060bc856a05)]
    fn native_e0dce060bc856a05(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e0dce060bc856a05"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e0dce060bc856a05(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E0DCE060BC856A05, GROUP_NAME, "count_rust_d_d_e0dce060bc856a05")]
    #[bench::empty(args = (0usize), setup = setup_rust_e0dce060bc856a05)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e0dce060bc856a05)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e0dce060bc856a05)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e0dce060bc856a05)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e0dce060bc856a05)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e0dce060bc856a05)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e0dce060bc856a05)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e0dce060bc856a05)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e0dce060bc856a05)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e0dce060bc856a05)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e0dce060bc856a05)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e0dce060bc856a05)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e0dce060bc856a05)]
    fn rust_e0dce060bc856a05(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e0dce060bc856a05"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e0dce060bc856a05(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E0DCE060BC856A05,
        GROUP_NAME,
        "count_rust_d_d_e0dce060bc856a05"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e0dce060bc856a05)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e0dce060bc856a05)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e0dce060bc856a05)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e0dce060bc856a05)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e0dce060bc856a05)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e0dce060bc856a05)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e0dce060bc856a05)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e0dce060bc856a05)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e0dce060bc856a05)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e0dce060bc856a05)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e0dce060bc856a05)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e0dce060bc856a05)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e0dce060bc856a05)]
    fn reference_e0dce060bc856a05(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e0dce060bc856a05"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fb48fc7c36f4751e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FB48FC7C36F4751E,
        GROUP_NAME,
        "count_rust_d_s_to_s_fb48fc7c36f4751e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fb48fc7c36f4751e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fb48fc7c36f4751e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fb48fc7c36f4751e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fb48fc7c36f4751e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fb48fc7c36f4751e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fb48fc7c36f4751e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fb48fc7c36f4751e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fb48fc7c36f4751e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fb48fc7c36f4751e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fb48fc7c36f4751e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fb48fc7c36f4751e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fb48fc7c36f4751e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fb48fc7c36f4751e)]
    fn rust_fb48fc7c36f4751e(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fb48fc7c36f4751e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fb48fc7c36f4751e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FB48FC7C36F4751E,
        GROUP_NAME,
        "count_rust_d_s_to_s_fb48fc7c36f4751e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fb48fc7c36f4751e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fb48fc7c36f4751e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fb48fc7c36f4751e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fb48fc7c36f4751e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fb48fc7c36f4751e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fb48fc7c36f4751e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fb48fc7c36f4751e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fb48fc7c36f4751e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fb48fc7c36f4751e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fb48fc7c36f4751e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fb48fc7c36f4751e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fb48fc7c36f4751e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fb48fc7c36f4751e)]
    fn reference_fb48fc7c36f4751e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fb48fc7c36f4751e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8b4e677d5ca172b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8B4E677D5CA172B4,
        GROUP_NAME,
        "count_rust_d_blocks_d_d_8b4e677d5ca172b4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8b4e677d5ca172b4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8b4e677d5ca172b4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8b4e677d5ca172b4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8b4e677d5ca172b4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8b4e677d5ca172b4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8b4e677d5ca172b4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8b4e677d5ca172b4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8b4e677d5ca172b4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8b4e677d5ca172b4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8b4e677d5ca172b4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8b4e677d5ca172b4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8b4e677d5ca172b4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8b4e677d5ca172b4)]
    fn rust_8b4e677d5ca172b4(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8b4e677d5ca172b4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8b4e677d5ca172b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8B4E677D5CA172B4,
        GROUP_NAME,
        "count_rust_d_blocks_d_d_8b4e677d5ca172b4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8b4e677d5ca172b4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8b4e677d5ca172b4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8b4e677d5ca172b4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8b4e677d5ca172b4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8b4e677d5ca172b4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8b4e677d5ca172b4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8b4e677d5ca172b4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8b4e677d5ca172b4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8b4e677d5ca172b4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8b4e677d5ca172b4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8b4e677d5ca172b4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8b4e677d5ca172b4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8b4e677d5ca172b4)]
    fn reference_8b4e677d5ca172b4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8b4e677d5ca172b4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2582ced6c41f0b59(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2582CED6C41F0B59,
        GROUP_NAME,
        "count_rust_s_w_table_s_2582ced6c41f0b59"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2582ced6c41f0b59)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2582ced6c41f0b59)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2582ced6c41f0b59)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2582ced6c41f0b59)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2582ced6c41f0b59)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2582ced6c41f0b59)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2582ced6c41f0b59)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2582ced6c41f0b59)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2582ced6c41f0b59)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2582ced6c41f0b59)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2582ced6c41f0b59)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2582ced6c41f0b59)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2582ced6c41f0b59)]
    fn rust_2582ced6c41f0b59(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2582ced6c41f0b59"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2582ced6c41f0b59(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2582CED6C41F0B59,
        GROUP_NAME,
        "count_rust_s_w_table_s_2582ced6c41f0b59"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2582ced6c41f0b59)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2582ced6c41f0b59)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2582ced6c41f0b59)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2582ced6c41f0b59)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2582ced6c41f0b59)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2582ced6c41f0b59)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2582ced6c41f0b59)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2582ced6c41f0b59)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2582ced6c41f0b59)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2582ced6c41f0b59)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2582ced6c41f0b59)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2582ced6c41f0b59)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2582ced6c41f0b59)]
    fn reference_2582ced6c41f0b59(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2582ced6c41f0b59"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8d6edc1c0ba952d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8D6EDC1C0BA952D8,
        GROUP_NAME,
        "count_rust_release_d_d_8d6edc1c0ba952d8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8d6edc1c0ba952d8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8d6edc1c0ba952d8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8d6edc1c0ba952d8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8d6edc1c0ba952d8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8d6edc1c0ba952d8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8d6edc1c0ba952d8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8d6edc1c0ba952d8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8d6edc1c0ba952d8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8d6edc1c0ba952d8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8d6edc1c0ba952d8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8d6edc1c0ba952d8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8d6edc1c0ba952d8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8d6edc1c0ba952d8)]
    fn rust_8d6edc1c0ba952d8(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8d6edc1c0ba952d8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8d6edc1c0ba952d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8D6EDC1C0BA952D8,
        GROUP_NAME,
        "count_rust_release_d_d_8d6edc1c0ba952d8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8d6edc1c0ba952d8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8d6edc1c0ba952d8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8d6edc1c0ba952d8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8d6edc1c0ba952d8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8d6edc1c0ba952d8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8d6edc1c0ba952d8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8d6edc1c0ba952d8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8d6edc1c0ba952d8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8d6edc1c0ba952d8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8d6edc1c0ba952d8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8d6edc1c0ba952d8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8d6edc1c0ba952d8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8d6edc1c0ba952d8)]
    fn reference_8d6edc1c0ba952d8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8d6edc1c0ba952d8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f905f3ef7490a8be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F905F3EF7490A8BE, GROUP_NAME, "count_rust_s_f905f3ef7490a8be")]
    #[bench::empty(args = (0usize), setup = setup_rust_f905f3ef7490a8be)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f905f3ef7490a8be)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f905f3ef7490a8be)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f905f3ef7490a8be)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f905f3ef7490a8be)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f905f3ef7490a8be)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f905f3ef7490a8be)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f905f3ef7490a8be)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f905f3ef7490a8be)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f905f3ef7490a8be)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f905f3ef7490a8be)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f905f3ef7490a8be)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f905f3ef7490a8be)]
    fn rust_f905f3ef7490a8be(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f905f3ef7490a8be"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f905f3ef7490a8be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F905F3EF7490A8BE,
        GROUP_NAME,
        "count_rust_s_f905f3ef7490a8be"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f905f3ef7490a8be)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f905f3ef7490a8be)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f905f3ef7490a8be)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f905f3ef7490a8be)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f905f3ef7490a8be)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f905f3ef7490a8be)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f905f3ef7490a8be)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f905f3ef7490a8be)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f905f3ef7490a8be)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f905f3ef7490a8be)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f905f3ef7490a8be)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f905f3ef7490a8be)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f905f3ef7490a8be)]
    fn reference_f905f3ef7490a8be(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f905f3ef7490a8be"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c8c6ef60a4921741(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C8C6EF60A4921741,
        GROUP_NAME,
        "count_rust_w_p_field_w_c8c6ef60a4921741"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c8c6ef60a4921741)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c8c6ef60a4921741)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c8c6ef60a4921741)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c8c6ef60a4921741)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c8c6ef60a4921741)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c8c6ef60a4921741)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c8c6ef60a4921741)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c8c6ef60a4921741)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c8c6ef60a4921741)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c8c6ef60a4921741)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c8c6ef60a4921741)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c8c6ef60a4921741)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c8c6ef60a4921741)]
    fn rust_c8c6ef60a4921741(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c8c6ef60a4921741"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c8c6ef60a4921741(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C8C6EF60A4921741,
        GROUP_NAME,
        "count_rust_w_p_field_w_c8c6ef60a4921741"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c8c6ef60a4921741)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c8c6ef60a4921741)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c8c6ef60a4921741)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c8c6ef60a4921741)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c8c6ef60a4921741)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c8c6ef60a4921741)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c8c6ef60a4921741)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c8c6ef60a4921741)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c8c6ef60a4921741)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c8c6ef60a4921741)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c8c6ef60a4921741)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c8c6ef60a4921741)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c8c6ef60a4921741)]
    fn reference_c8c6ef60a4921741(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c8c6ef60a4921741"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_feacbfd1753fc487(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_FEACBFD1753FC487, GROUP_NAME, "count_rust_d_feacbfd1753fc487")]
    #[bench::empty(args = (0usize), setup = setup_rust_feacbfd1753fc487)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_feacbfd1753fc487)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_feacbfd1753fc487)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_feacbfd1753fc487)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_feacbfd1753fc487)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_feacbfd1753fc487)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_feacbfd1753fc487)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_feacbfd1753fc487)]
    #[bench::space_run(args = (8usize), setup = setup_rust_feacbfd1753fc487)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_feacbfd1753fc487)]
    #[bench::alternating(args = (10usize), setup = setup_rust_feacbfd1753fc487)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_feacbfd1753fc487)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_feacbfd1753fc487)]
    fn rust_feacbfd1753fc487(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_feacbfd1753fc487"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_feacbfd1753fc487(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FEACBFD1753FC487,
        GROUP_NAME,
        "count_rust_d_feacbfd1753fc487"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_feacbfd1753fc487)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_feacbfd1753fc487)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_feacbfd1753fc487)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_feacbfd1753fc487)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_feacbfd1753fc487)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_feacbfd1753fc487)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_feacbfd1753fc487)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_feacbfd1753fc487)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_feacbfd1753fc487)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_feacbfd1753fc487)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_feacbfd1753fc487)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_feacbfd1753fc487)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_feacbfd1753fc487)]
    fn reference_feacbfd1753fc487(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_feacbfd1753fc487"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cd4432223ae11848(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_CD4432223AE11848, GROUP_NAME, "count_rust_d_cd4432223ae11848")]
    #[bench::empty(args = (0usize), setup = setup_rust_cd4432223ae11848)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cd4432223ae11848)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cd4432223ae11848)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cd4432223ae11848)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cd4432223ae11848)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cd4432223ae11848)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cd4432223ae11848)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cd4432223ae11848)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cd4432223ae11848)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cd4432223ae11848)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cd4432223ae11848)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cd4432223ae11848)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cd4432223ae11848)]
    fn rust_cd4432223ae11848(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cd4432223ae11848"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cd4432223ae11848(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CD4432223AE11848,
        GROUP_NAME,
        "count_rust_d_cd4432223ae11848"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cd4432223ae11848)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cd4432223ae11848)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cd4432223ae11848)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cd4432223ae11848)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cd4432223ae11848)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cd4432223ae11848)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cd4432223ae11848)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cd4432223ae11848)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cd4432223ae11848)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cd4432223ae11848)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cd4432223ae11848)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cd4432223ae11848)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cd4432223ae11848)]
    fn reference_cd4432223ae11848(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cd4432223ae11848"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_134a8fcecf9296e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_134A8FCECF9296E2,
        GROUP_NAME,
        "count_rust_id_revisiontext_x_d_134a8fcecf9296e2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_134a8fcecf9296e2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_134a8fcecf9296e2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_134a8fcecf9296e2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_134a8fcecf9296e2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_134a8fcecf9296e2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_134a8fcecf9296e2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_134a8fcecf9296e2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_134a8fcecf9296e2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_134a8fcecf9296e2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_134a8fcecf9296e2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_134a8fcecf9296e2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_134a8fcecf9296e2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_134a8fcecf9296e2)]
    fn rust_134a8fcecf9296e2(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_134a8fcecf9296e2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_134a8fcecf9296e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_134A8FCECF9296E2,
        GROUP_NAME,
        "count_rust_id_revisiontext_x_d_134a8fcecf9296e2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_134a8fcecf9296e2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_134a8fcecf9296e2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_134a8fcecf9296e2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_134a8fcecf9296e2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_134a8fcecf9296e2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_134a8fcecf9296e2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_134a8fcecf9296e2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_134a8fcecf9296e2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_134a8fcecf9296e2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_134a8fcecf9296e2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_134a8fcecf9296e2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_134a8fcecf9296e2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_134a8fcecf9296e2)]
    fn reference_134a8fcecf9296e2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_134a8fcecf9296e2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_770449f404fb7313(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_770449F404FB7313,
        GROUP_NAME,
        "count_rust_internal_key_len_0_770449f404fb7313"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_770449f404fb7313)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_770449f404fb7313)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_770449f404fb7313)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_770449f404fb7313)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_770449f404fb7313)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_770449f404fb7313)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_770449f404fb7313)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_770449f404fb7313)]
    #[bench::space_run(args = (8usize), setup = setup_rust_770449f404fb7313)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_770449f404fb7313)]
    #[bench::alternating(args = (10usize), setup = setup_rust_770449f404fb7313)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_770449f404fb7313)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_770449f404fb7313)]
    fn rust_770449f404fb7313(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_770449f404fb7313"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_770449f404fb7313(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_770449F404FB7313,
        GROUP_NAME,
        "count_rust_internal_key_len_0_770449f404fb7313"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_770449f404fb7313)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_770449f404fb7313)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_770449f404fb7313)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_770449f404fb7313)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_770449f404fb7313)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_770449f404fb7313)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_770449f404fb7313)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_770449f404fb7313)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_770449f404fb7313)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_770449f404fb7313)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_770449f404fb7313)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_770449f404fb7313)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_770449f404fb7313)]
    fn reference_770449f404fb7313(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_770449f404fb7313"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_28861b67d9d97f16(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_28861B67D9D97F16,
        GROUP_NAME,
        "count_rust_d_4_d_2_28861b67d9d97f16"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_28861b67d9d97f16)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_28861b67d9d97f16)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_28861b67d9d97f16)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_28861b67d9d97f16)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_28861b67d9d97f16)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_28861b67d9d97f16)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_28861b67d9d97f16)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_28861b67d9d97f16)]
    #[bench::space_run(args = (8usize), setup = setup_rust_28861b67d9d97f16)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_28861b67d9d97f16)]
    #[bench::alternating(args = (10usize), setup = setup_rust_28861b67d9d97f16)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_28861b67d9d97f16)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_28861b67d9d97f16)]
    fn rust_28861b67d9d97f16(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_28861b67d9d97f16"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_28861b67d9d97f16(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_28861B67D9D97F16,
        GROUP_NAME,
        "count_rust_d_4_d_2_28861b67d9d97f16"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_28861b67d9d97f16)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_28861b67d9d97f16)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_28861b67d9d97f16)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_28861b67d9d97f16)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_28861b67d9d97f16)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_28861b67d9d97f16)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_28861b67d9d97f16)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_28861b67d9d97f16)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_28861b67d9d97f16)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_28861b67d9d97f16)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_28861b67d9d97f16)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_28861b67d9d97f16)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_28861b67d9d97f16)]
    fn reference_28861b67d9d97f16(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_28861b67d9d97f16"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d76b42e14e6238d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D76B42E14E6238D9,
        GROUP_NAME,
        "count_rust_i_authorization_s_r_d76b42e14e6238d9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d76b42e14e6238d9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d76b42e14e6238d9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d76b42e14e6238d9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d76b42e14e6238d9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d76b42e14e6238d9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d76b42e14e6238d9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d76b42e14e6238d9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d76b42e14e6238d9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d76b42e14e6238d9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d76b42e14e6238d9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d76b42e14e6238d9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d76b42e14e6238d9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d76b42e14e6238d9)]
    fn rust_d76b42e14e6238d9(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d76b42e14e6238d9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d76b42e14e6238d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D76B42E14E6238D9,
        GROUP_NAME,
        "count_rust_i_authorization_s_r_d76b42e14e6238d9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d76b42e14e6238d9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d76b42e14e6238d9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d76b42e14e6238d9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d76b42e14e6238d9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d76b42e14e6238d9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d76b42e14e6238d9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d76b42e14e6238d9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d76b42e14e6238d9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d76b42e14e6238d9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d76b42e14e6238d9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d76b42e14e6238d9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d76b42e14e6238d9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d76b42e14e6238d9)]
    fn reference_d76b42e14e6238d9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d76b42e14e6238d9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e001607d928dd4c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E001607D928DD4C1,
        GROUP_NAME,
        "count_rust_i_comment_s_on_e001607d928dd4c1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e001607d928dd4c1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e001607d928dd4c1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e001607d928dd4c1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e001607d928dd4c1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e001607d928dd4c1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e001607d928dd4c1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e001607d928dd4c1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e001607d928dd4c1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e001607d928dd4c1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e001607d928dd4c1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e001607d928dd4c1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e001607d928dd4c1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e001607d928dd4c1)]
    fn rust_e001607d928dd4c1(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e001607d928dd4c1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e001607d928dd4c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E001607D928DD4C1,
        GROUP_NAME,
        "count_rust_i_comment_s_on_e001607d928dd4c1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e001607d928dd4c1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e001607d928dd4c1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e001607d928dd4c1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e001607d928dd4c1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e001607d928dd4c1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e001607d928dd4c1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e001607d928dd4c1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e001607d928dd4c1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e001607d928dd4c1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e001607d928dd4c1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e001607d928dd4c1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e001607d928dd4c1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e001607d928dd4c1)]
    fn reference_e001607d928dd4c1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e001607d928dd4c1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4c3cbfde3a7a04fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4C3CBFDE3A7A04FC,
        GROUP_NAME,
        "count_rust_i_comment_s_on_4c3cbfde3a7a04fc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4c3cbfde3a7a04fc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4c3cbfde3a7a04fc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4c3cbfde3a7a04fc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4c3cbfde3a7a04fc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4c3cbfde3a7a04fc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4c3cbfde3a7a04fc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4c3cbfde3a7a04fc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4c3cbfde3a7a04fc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4c3cbfde3a7a04fc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4c3cbfde3a7a04fc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4c3cbfde3a7a04fc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4c3cbfde3a7a04fc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4c3cbfde3a7a04fc)]
    fn rust_4c3cbfde3a7a04fc(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4c3cbfde3a7a04fc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4c3cbfde3a7a04fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4C3CBFDE3A7A04FC,
        GROUP_NAME,
        "count_rust_i_comment_s_on_4c3cbfde3a7a04fc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4c3cbfde3a7a04fc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4c3cbfde3a7a04fc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4c3cbfde3a7a04fc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4c3cbfde3a7a04fc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4c3cbfde3a7a04fc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4c3cbfde3a7a04fc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4c3cbfde3a7a04fc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4c3cbfde3a7a04fc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4c3cbfde3a7a04fc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4c3cbfde3a7a04fc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4c3cbfde3a7a04fc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4c3cbfde3a7a04fc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4c3cbfde3a7a04fc)]
    fn reference_4c3cbfde3a7a04fc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4c3cbfde3a7a04fc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cf6aab1893523cd2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CF6AAB1893523CD2,
        GROUP_NAME,
        "count_rust_i_primary_s_key_cf6aab1893523cd2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cf6aab1893523cd2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cf6aab1893523cd2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cf6aab1893523cd2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cf6aab1893523cd2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cf6aab1893523cd2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cf6aab1893523cd2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cf6aab1893523cd2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cf6aab1893523cd2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cf6aab1893523cd2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cf6aab1893523cd2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cf6aab1893523cd2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cf6aab1893523cd2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cf6aab1893523cd2)]
    fn rust_cf6aab1893523cd2(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cf6aab1893523cd2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cf6aab1893523cd2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CF6AAB1893523CD2,
        GROUP_NAME,
        "count_rust_i_primary_s_key_cf6aab1893523cd2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cf6aab1893523cd2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cf6aab1893523cd2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cf6aab1893523cd2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cf6aab1893523cd2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cf6aab1893523cd2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cf6aab1893523cd2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cf6aab1893523cd2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cf6aab1893523cd2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cf6aab1893523cd2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cf6aab1893523cd2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cf6aab1893523cd2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cf6aab1893523cd2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cf6aab1893523cd2)]
    fn reference_cf6aab1893523cd2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cf6aab1893523cd2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2429cfe1f94bb8c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2429CFE1F94BB8C1,
        GROUP_NAME,
        "count_rust_i_foreign_s_key_2429cfe1f94bb8c1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2429cfe1f94bb8c1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2429cfe1f94bb8c1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2429cfe1f94bb8c1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2429cfe1f94bb8c1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2429cfe1f94bb8c1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2429cfe1f94bb8c1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2429cfe1f94bb8c1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2429cfe1f94bb8c1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2429cfe1f94bb8c1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2429cfe1f94bb8c1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2429cfe1f94bb8c1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2429cfe1f94bb8c1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2429cfe1f94bb8c1)]
    fn rust_2429cfe1f94bb8c1(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2429cfe1f94bb8c1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2429cfe1f94bb8c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2429CFE1F94BB8C1,
        GROUP_NAME,
        "count_rust_i_foreign_s_key_2429cfe1f94bb8c1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2429cfe1f94bb8c1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2429cfe1f94bb8c1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2429cfe1f94bb8c1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2429cfe1f94bb8c1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2429cfe1f94bb8c1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2429cfe1f94bb8c1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2429cfe1f94bb8c1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2429cfe1f94bb8c1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2429cfe1f94bb8c1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2429cfe1f94bb8c1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2429cfe1f94bb8c1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2429cfe1f94bb8c1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2429cfe1f94bb8c1)]
    fn reference_2429cfe1f94bb8c1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2429cfe1f94bb8c1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2dd4e8bd34200e02(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2DD4E8BD34200E02,
        GROUP_NAME,
        "count_rust_i_create_s_database_2dd4e8bd34200e02"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2dd4e8bd34200e02)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2dd4e8bd34200e02)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2dd4e8bd34200e02)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2dd4e8bd34200e02)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2dd4e8bd34200e02)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2dd4e8bd34200e02)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2dd4e8bd34200e02)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2dd4e8bd34200e02)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2dd4e8bd34200e02)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2dd4e8bd34200e02)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2dd4e8bd34200e02)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2dd4e8bd34200e02)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2dd4e8bd34200e02)]
    fn rust_2dd4e8bd34200e02(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2dd4e8bd34200e02"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2dd4e8bd34200e02(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2DD4E8BD34200E02,
        GROUP_NAME,
        "count_rust_i_create_s_database_2dd4e8bd34200e02"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2dd4e8bd34200e02)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2dd4e8bd34200e02)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2dd4e8bd34200e02)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2dd4e8bd34200e02)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2dd4e8bd34200e02)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2dd4e8bd34200e02)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2dd4e8bd34200e02)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2dd4e8bd34200e02)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2dd4e8bd34200e02)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2dd4e8bd34200e02)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2dd4e8bd34200e02)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2dd4e8bd34200e02)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2dd4e8bd34200e02)]
    fn reference_2dd4e8bd34200e02(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2dd4e8bd34200e02"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_48d4bc352527f4da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_48D4BC352527F4DA,
        GROUP_NAME,
        "count_rust_i_create_s_type_48d4bc352527f4da"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_48d4bc352527f4da)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_48d4bc352527f4da)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_48d4bc352527f4da)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_48d4bc352527f4da)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_48d4bc352527f4da)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_48d4bc352527f4da)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_48d4bc352527f4da)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_48d4bc352527f4da)]
    #[bench::space_run(args = (8usize), setup = setup_rust_48d4bc352527f4da)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_48d4bc352527f4da)]
    #[bench::alternating(args = (10usize), setup = setup_rust_48d4bc352527f4da)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_48d4bc352527f4da)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_48d4bc352527f4da)]
    fn rust_48d4bc352527f4da(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_48d4bc352527f4da"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_48d4bc352527f4da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_48D4BC352527F4DA,
        GROUP_NAME,
        "count_rust_i_create_s_type_48d4bc352527f4da"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_48d4bc352527f4da)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_48d4bc352527f4da)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_48d4bc352527f4da)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_48d4bc352527f4da)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_48d4bc352527f4da)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_48d4bc352527f4da)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_48d4bc352527f4da)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_48d4bc352527f4da)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_48d4bc352527f4da)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_48d4bc352527f4da)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_48d4bc352527f4da)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_48d4bc352527f4da)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_48d4bc352527f4da)]
    fn reference_48d4bc352527f4da(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_48d4bc352527f4da"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cb503fd74c257bad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CB503FD74C257BAD,
        GROUP_NAME,
        "count_rust_i_create_s_type_cb503fd74c257bad"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cb503fd74c257bad)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cb503fd74c257bad)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cb503fd74c257bad)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cb503fd74c257bad)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cb503fd74c257bad)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cb503fd74c257bad)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cb503fd74c257bad)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cb503fd74c257bad)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cb503fd74c257bad)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cb503fd74c257bad)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cb503fd74c257bad)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cb503fd74c257bad)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cb503fd74c257bad)]
    fn rust_cb503fd74c257bad(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cb503fd74c257bad"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cb503fd74c257bad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CB503FD74C257BAD,
        GROUP_NAME,
        "count_rust_i_create_s_type_cb503fd74c257bad"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cb503fd74c257bad)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cb503fd74c257bad)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cb503fd74c257bad)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cb503fd74c257bad)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cb503fd74c257bad)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cb503fd74c257bad)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cb503fd74c257bad)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cb503fd74c257bad)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cb503fd74c257bad)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cb503fd74c257bad)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cb503fd74c257bad)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cb503fd74c257bad)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cb503fd74c257bad)]
    fn reference_cb503fd74c257bad(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cb503fd74c257bad"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_63b4aaa3b662448a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_63B4AAA3B662448A,
        GROUP_NAME,
        "count_rust_i_bearer_s_a_63b4aaa3b662448a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_63b4aaa3b662448a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_63b4aaa3b662448a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_63b4aaa3b662448a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_63b4aaa3b662448a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_63b4aaa3b662448a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_63b4aaa3b662448a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_63b4aaa3b662448a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_63b4aaa3b662448a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_63b4aaa3b662448a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_63b4aaa3b662448a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_63b4aaa3b662448a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_63b4aaa3b662448a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_63b4aaa3b662448a)]
    fn rust_63b4aaa3b662448a(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_63b4aaa3b662448a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_63b4aaa3b662448a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_63B4AAA3B662448A,
        GROUP_NAME,
        "count_rust_i_bearer_s_a_63b4aaa3b662448a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_63b4aaa3b662448a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_63b4aaa3b662448a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_63b4aaa3b662448a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_63b4aaa3b662448a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_63b4aaa3b662448a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_63b4aaa3b662448a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_63b4aaa3b662448a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_63b4aaa3b662448a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_63b4aaa3b662448a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_63b4aaa3b662448a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_63b4aaa3b662448a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_63b4aaa3b662448a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_63b4aaa3b662448a)]
    fn reference_63b4aaa3b662448a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_63b4aaa3b662448a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_609b702d5d19a999(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_609B702D5D19A999,
        GROUP_NAME,
        "count_rust_i_bearer_s_a_609b702d5d19a999"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_609b702d5d19a999)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_609b702d5d19a999)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_609b702d5d19a999)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_609b702d5d19a999)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_609b702d5d19a999)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_609b702d5d19a999)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_609b702d5d19a999)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_609b702d5d19a999)]
    #[bench::space_run(args = (8usize), setup = setup_rust_609b702d5d19a999)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_609b702d5d19a999)]
    #[bench::alternating(args = (10usize), setup = setup_rust_609b702d5d19a999)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_609b702d5d19a999)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_609b702d5d19a999)]
    fn rust_609b702d5d19a999(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_609b702d5d19a999"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_609b702d5d19a999(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_609B702D5D19A999,
        GROUP_NAME,
        "count_rust_i_bearer_s_a_609b702d5d19a999"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_609b702d5d19a999)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_609b702d5d19a999)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_609b702d5d19a999)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_609b702d5d19a999)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_609b702d5d19a999)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_609b702d5d19a999)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_609b702d5d19a999)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_609b702d5d19a999)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_609b702d5d19a999)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_609b702d5d19a999)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_609b702d5d19a999)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_609b702d5d19a999)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_609b702d5d19a999)]
    fn reference_609b702d5d19a999(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_609b702d5d19a999"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_02f0a692087d079a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_02F0A692087D079A,
        GROUP_NAME,
        "count_rust_i_unique_s_02f0a692087d079a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_02f0a692087d079a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_02f0a692087d079a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_02f0a692087d079a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_02f0a692087d079a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_02f0a692087d079a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_02f0a692087d079a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_02f0a692087d079a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_02f0a692087d079a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_02f0a692087d079a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_02f0a692087d079a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_02f0a692087d079a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_02f0a692087d079a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_02f0a692087d079a)]
    fn rust_02f0a692087d079a(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_02f0a692087d079a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_02f0a692087d079a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_02F0A692087D079A,
        GROUP_NAME,
        "count_rust_i_unique_s_02f0a692087d079a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_02f0a692087d079a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_02f0a692087d079a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_02f0a692087d079a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_02f0a692087d079a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_02f0a692087d079a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_02f0a692087d079a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_02f0a692087d079a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_02f0a692087d079a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_02f0a692087d079a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_02f0a692087d079a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_02f0a692087d079a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_02f0a692087d079a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_02f0a692087d079a)]
    fn reference_02f0a692087d079a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_02f0a692087d079a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eef7fac41a37f04a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EEF7FAC41A37F04A,
        GROUP_NAME,
        "count_rust_i_cache_s_d_eef7fac41a37f04a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_eef7fac41a37f04a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eef7fac41a37f04a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eef7fac41a37f04a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eef7fac41a37f04a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eef7fac41a37f04a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eef7fac41a37f04a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eef7fac41a37f04a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eef7fac41a37f04a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eef7fac41a37f04a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eef7fac41a37f04a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eef7fac41a37f04a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eef7fac41a37f04a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eef7fac41a37f04a)]
    fn rust_eef7fac41a37f04a(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eef7fac41a37f04a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eef7fac41a37f04a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EEF7FAC41A37F04A,
        GROUP_NAME,
        "count_rust_i_cache_s_d_eef7fac41a37f04a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eef7fac41a37f04a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eef7fac41a37f04a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eef7fac41a37f04a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eef7fac41a37f04a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eef7fac41a37f04a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eef7fac41a37f04a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eef7fac41a37f04a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eef7fac41a37f04a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eef7fac41a37f04a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eef7fac41a37f04a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eef7fac41a37f04a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eef7fac41a37f04a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eef7fac41a37f04a)]
    fn reference_eef7fac41a37f04a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eef7fac41a37f04a"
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
                criterion::BenchmarkId::new(RUST_6E0A22FC54415249.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6e0a22fc54415249(regime);
                    bencher.iter(|| rust_6e0a22fc54415249(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6E0A22FC54415249.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6e0a22fc54415249(regime);
                    bencher.iter(|| reference_6e0a22fc54415249(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_427F5C72E60ADBCD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_427f5c72e60adbcd(regime);
                    bencher.iter(|| rust_427f5c72e60adbcd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_427F5C72E60ADBCD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_427f5c72e60adbcd(regime);
                    bencher.iter(|| reference_427f5c72e60adbcd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ABF8E99CAEEDD1AF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_abf8e99caeedd1af(regime);
                    bencher.iter(|| rust_abf8e99caeedd1af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ABF8E99CAEEDD1AF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_abf8e99caeedd1af(regime);
                    bencher.iter(|| reference_abf8e99caeedd1af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C6C85390543289FD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c6c85390543289fd(regime);
                    bencher.iter(|| rust_c6c85390543289fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C6C85390543289FD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c6c85390543289fd(regime);
                    bencher.iter(|| reference_c6c85390543289fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D8E53228DB471DB3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d8e53228db471db3(regime);
                    bencher.iter(|| rust_d8e53228db471db3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D8E53228DB471DB3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d8e53228db471db3(regime);
                    bencher.iter(|| reference_d8e53228db471db3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FC1F1C2BB9652A80.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fc1f1c2bb9652a80(regime);
                    bencher.iter(|| rust_fc1f1c2bb9652a80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FC1F1C2BB9652A80.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fc1f1c2bb9652a80(regime);
                    bencher.iter(|| reference_fc1f1c2bb9652a80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E945921958AB3F2C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e945921958ab3f2c(regime);
                    bencher.iter(|| rust_e945921958ab3f2c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E945921958AB3F2C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e945921958ab3f2c(regime);
                    bencher.iter(|| reference_e945921958ab3f2c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7388792282B6DA02.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7388792282b6da02(regime);
                    bencher.iter(|| rust_7388792282b6da02(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7388792282B6DA02.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7388792282b6da02(regime);
                    bencher.iter(|| reference_7388792282b6da02(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E0DCE060BC856A05.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e0dce060bc856a05(regime);
                    bencher.iter(|| native_e0dce060bc856a05(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E0DCE060BC856A05.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e0dce060bc856a05(regime);
                    bencher.iter(|| rust_e0dce060bc856a05(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E0DCE060BC856A05.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e0dce060bc856a05(regime);
                    bencher.iter(|| reference_e0dce060bc856a05(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FB48FC7C36F4751E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fb48fc7c36f4751e(regime);
                    bencher.iter(|| rust_fb48fc7c36f4751e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FB48FC7C36F4751E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fb48fc7c36f4751e(regime);
                    bencher.iter(|| reference_fb48fc7c36f4751e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8B4E677D5CA172B4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8b4e677d5ca172b4(regime);
                    bencher.iter(|| rust_8b4e677d5ca172b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8B4E677D5CA172B4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8b4e677d5ca172b4(regime);
                    bencher.iter(|| reference_8b4e677d5ca172b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2582CED6C41F0B59.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2582ced6c41f0b59(regime);
                    bencher.iter(|| rust_2582ced6c41f0b59(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2582CED6C41F0B59.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2582ced6c41f0b59(regime);
                    bencher.iter(|| reference_2582ced6c41f0b59(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8D6EDC1C0BA952D8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8d6edc1c0ba952d8(regime);
                    bencher.iter(|| rust_8d6edc1c0ba952d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8D6EDC1C0BA952D8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8d6edc1c0ba952d8(regime);
                    bencher.iter(|| reference_8d6edc1c0ba952d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F905F3EF7490A8BE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f905f3ef7490a8be(regime);
                    bencher.iter(|| rust_f905f3ef7490a8be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F905F3EF7490A8BE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f905f3ef7490a8be(regime);
                    bencher.iter(|| reference_f905f3ef7490a8be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C8C6EF60A4921741.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c8c6ef60a4921741(regime);
                    bencher.iter(|| rust_c8c6ef60a4921741(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C8C6EF60A4921741.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c8c6ef60a4921741(regime);
                    bencher.iter(|| reference_c8c6ef60a4921741(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FEACBFD1753FC487.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_feacbfd1753fc487(regime);
                    bencher.iter(|| rust_feacbfd1753fc487(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FEACBFD1753FC487.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_feacbfd1753fc487(regime);
                    bencher.iter(|| reference_feacbfd1753fc487(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CD4432223AE11848.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cd4432223ae11848(regime);
                    bencher.iter(|| rust_cd4432223ae11848(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CD4432223AE11848.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cd4432223ae11848(regime);
                    bencher.iter(|| reference_cd4432223ae11848(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_134A8FCECF9296E2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_134a8fcecf9296e2(regime);
                    bencher.iter(|| rust_134a8fcecf9296e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_134A8FCECF9296E2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_134a8fcecf9296e2(regime);
                    bencher.iter(|| reference_134a8fcecf9296e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_770449F404FB7313.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_770449f404fb7313(regime);
                    bencher.iter(|| rust_770449f404fb7313(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_770449F404FB7313.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_770449f404fb7313(regime);
                    bencher.iter(|| reference_770449f404fb7313(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_28861B67D9D97F16.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_28861b67d9d97f16(regime);
                    bencher.iter(|| rust_28861b67d9d97f16(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_28861B67D9D97F16.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_28861b67d9d97f16(regime);
                    bencher.iter(|| reference_28861b67d9d97f16(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D76B42E14E6238D9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d76b42e14e6238d9(regime);
                    bencher.iter(|| rust_d76b42e14e6238d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D76B42E14E6238D9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d76b42e14e6238d9(regime);
                    bencher.iter(|| reference_d76b42e14e6238d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E001607D928DD4C1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e001607d928dd4c1(regime);
                    bencher.iter(|| rust_e001607d928dd4c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E001607D928DD4C1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e001607d928dd4c1(regime);
                    bencher.iter(|| reference_e001607d928dd4c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4C3CBFDE3A7A04FC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4c3cbfde3a7a04fc(regime);
                    bencher.iter(|| rust_4c3cbfde3a7a04fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4C3CBFDE3A7A04FC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4c3cbfde3a7a04fc(regime);
                    bencher.iter(|| reference_4c3cbfde3a7a04fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CF6AAB1893523CD2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cf6aab1893523cd2(regime);
                    bencher.iter(|| rust_cf6aab1893523cd2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CF6AAB1893523CD2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cf6aab1893523cd2(regime);
                    bencher.iter(|| reference_cf6aab1893523cd2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2429CFE1F94BB8C1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2429cfe1f94bb8c1(regime);
                    bencher.iter(|| rust_2429cfe1f94bb8c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2429CFE1F94BB8C1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2429cfe1f94bb8c1(regime);
                    bencher.iter(|| reference_2429cfe1f94bb8c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2DD4E8BD34200E02.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2dd4e8bd34200e02(regime);
                    bencher.iter(|| rust_2dd4e8bd34200e02(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2DD4E8BD34200E02.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2dd4e8bd34200e02(regime);
                    bencher.iter(|| reference_2dd4e8bd34200e02(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_48D4BC352527F4DA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_48d4bc352527f4da(regime);
                    bencher.iter(|| rust_48d4bc352527f4da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_48D4BC352527F4DA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_48d4bc352527f4da(regime);
                    bencher.iter(|| reference_48d4bc352527f4da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CB503FD74C257BAD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cb503fd74c257bad(regime);
                    bencher.iter(|| rust_cb503fd74c257bad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CB503FD74C257BAD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cb503fd74c257bad(regime);
                    bencher.iter(|| reference_cb503fd74c257bad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_63B4AAA3B662448A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_63b4aaa3b662448a(regime);
                    bencher.iter(|| rust_63b4aaa3b662448a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_63B4AAA3B662448A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_63b4aaa3b662448a(regime);
                    bencher.iter(|| reference_63b4aaa3b662448a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_609B702D5D19A999.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_609b702d5d19a999(regime);
                    bencher.iter(|| rust_609b702d5d19a999(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_609B702D5D19A999.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_609b702d5d19a999(regime);
                    bencher.iter(|| reference_609b702d5d19a999(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_02F0A692087D079A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_02f0a692087d079a(regime);
                    bencher.iter(|| rust_02f0a692087d079a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_02F0A692087D079A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_02f0a692087d079a(regime);
                    bencher.iter(|| reference_02f0a692087d079a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EEF7FAC41A37F04A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eef7fac41a37f04a(regime);
                    bencher.iter(|| rust_eef7fac41a37f04a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EEF7FAC41A37F04A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eef7fac41a37f04a(regime);
                    bencher.iter(|| reference_eef7fac41a37f04a(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_6E0A22FC54415249 , REFERENCE_6E0A22FC54415249 , RUST_427F5C72E60ADBCD , REFERENCE_427F5C72E60ADBCD , RUST_ABF8E99CAEEDD1AF , REFERENCE_ABF8E99CAEEDD1AF , RUST_C6C85390543289FD , REFERENCE_C6C85390543289FD , RUST_D8E53228DB471DB3 , REFERENCE_D8E53228DB471DB3 , RUST_FC1F1C2BB9652A80 , REFERENCE_FC1F1C2BB9652A80 , RUST_E945921958AB3F2C , REFERENCE_E945921958AB3F2C , RUST_7388792282B6DA02 , REFERENCE_7388792282B6DA02 , NATIVE_E0DCE060BC856A05 , RUST_E0DCE060BC856A05 , REFERENCE_E0DCE060BC856A05 , RUST_FB48FC7C36F4751E , REFERENCE_FB48FC7C36F4751E , RUST_8B4E677D5CA172B4 , REFERENCE_8B4E677D5CA172B4 , RUST_2582CED6C41F0B59 , REFERENCE_2582CED6C41F0B59 , RUST_8D6EDC1C0BA952D8 , REFERENCE_8D6EDC1C0BA952D8 , RUST_F905F3EF7490A8BE , REFERENCE_F905F3EF7490A8BE , RUST_C8C6EF60A4921741 , REFERENCE_C8C6EF60A4921741 , RUST_FEACBFD1753FC487 , REFERENCE_FEACBFD1753FC487 , RUST_CD4432223AE11848 , REFERENCE_CD4432223AE11848 , RUST_134A8FCECF9296E2 , REFERENCE_134A8FCECF9296E2 , RUST_770449F404FB7313 , REFERENCE_770449F404FB7313 , RUST_28861B67D9D97F16 , REFERENCE_28861B67D9D97F16 , RUST_D76B42E14E6238D9 , REFERENCE_D76B42E14E6238D9 , RUST_E001607D928DD4C1 , REFERENCE_E001607D928DD4C1 , RUST_4C3CBFDE3A7A04FC , REFERENCE_4C3CBFDE3A7A04FC , RUST_CF6AAB1893523CD2 , REFERENCE_CF6AAB1893523CD2 , RUST_2429CFE1F94BB8C1 , REFERENCE_2429CFE1F94BB8C1 , RUST_2DD4E8BD34200E02 , REFERENCE_2DD4E8BD34200E02 , RUST_48D4BC352527F4DA , REFERENCE_48D4BC352527F4DA , RUST_CB503FD74C257BAD , REFERENCE_CB503FD74C257BAD , RUST_63B4AAA3B662448A , REFERENCE_63B4AAA3B662448A , RUST_609B702D5D19A999 , REFERENCE_609B702D5D19A999 , RUST_02F0A692087D079A , REFERENCE_02F0A692087D079A , RUST_EEF7FAC41A37F04A , REFERENCE_EEF7FAC41A37F04A] , } , } ,);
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
