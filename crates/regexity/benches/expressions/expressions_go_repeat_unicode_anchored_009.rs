//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_repeat_unicode_anchored_009";
regexity::regex!(Native0, "^//\\s+-\\s+([a-z0-9-]+)\\s+—", dialect = Go);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^//\\s+-\\s+([a-z0-9-]+)\\s+—", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^Power mode \\w+:\\s+(\\w+)", dialect = Go);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^Power mode \\w+:\\s+(\\w+)", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "^/sys/plugins/catalog/[\\w-]+/[^/]+$",
    dialect = Go
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "^/sys/plugins/catalog/[\\w-]+/[^/]+$",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "^/sys/plugins/runtimes/catalog/[\\w-]+/[^/]+$",
    dialect = Go
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "^/sys/plugins/runtimes/catalog/[\\w-]+/[^/]+$",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^v\\d+beta\\d+$", dialect = Go);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^v\\d+beta\\d+$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^v\\d+alpha\\d+$", dialect = Go);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^v\\d+alpha\\d+$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "^>> begin log \\d+; lost first \\d+KB <<\\n",
    dialect = Go
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "^>> begin log \\d+; lost first \\d+KB <<\\n",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "^https://github\\.com/[^/]+/[^/]+/issues/\\d+$",
    dialect = Go
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "^https://github\\.com/[^/]+/[^/]+/issues/\\d+$",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^\\(\\S+\\)=\\s*$", dialect = Go);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^\\(\\S+\\)=\\s*$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "^gpg:\\s+using\\s([A-Za-z]+)\\skey\\s([a-zA-Z0-9]+)$",
    dialect = Go
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "^gpg:\\s+using\\s([A-Za-z]+)\\skey\\s([a-zA-Z0-9]+)$",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^\\\\\\\\[^\\\\\\?]+\\\\[^\\\\]", dialect = Go);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^\\\\\\\\[^\\\\\\?]+\\\\[^\\\\]", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^gpg:\\s+issuer\\s.+$", dialect = Go);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^gpg:\\s+issuer\\s.+$", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^CVE-\\d{4}-\\d{4,7}$", dialect = Go);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^CVE-\\d{4}-\\d{4,7}$", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "^\\(Hardware Port:\\s*(.*),\\s*Device:\\s*([^)]*)\\)$",
    dialect = Go
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "^\\(Hardware Port:\\s*(.*),\\s*Device:\\s*([^)]*)\\)$",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "(?i)^/[[:alnum:]._\\-/]*$", dialect = Go);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "(?i)^/[[:alnum:]._\\-/]*$", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^remove.*$", dialect = Go);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^remove.*$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "(?s)^remove.*$", dialect = Go);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "(?s)^remove.*$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^vol-[^/]*$", dialect = Go);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^vol-[^/]*$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^release-.*$", dialect = Go);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^release-.*$", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^/minio.*/(v\\d+)/.*", dialect = Go);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^/minio.*/(v\\d+)/.*", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^\\{\\{[^{}\\n]*\\}\\}", dialect = Go);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^\\{\\{[^{}\\n]*\\}\\}", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^\\{[^{}\\n]*\\}", dialect = Go);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^\\{[^{}\\n]*\\}", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^\\[\\s*\\{", dialect = Go);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^\\[\\s*\\{", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^[`].*[`]$", dialect = Go);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^[`].*[`]$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^\\$\\{[^}]*\\}$", dialect = Go);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^\\$\\{[^}]*\\}$", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "(?s)^error when applying patch:.*\\nfor: \"\\S+\": ",
    dialect = Go
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "(?s)^error when applying patch:.*\\nfor: \"\\S+\": ",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "^uid\\s*\\[\\s*([a-z]+)\\s*\\]\\s+(.*)$",
    dialect = Go
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "^uid\\s*\\[\\s*([a-z]+)\\s*\\]\\s+(.*)$",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^\\{[^{}\\n]*\\}\\s*$", dialect = Go);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^\\{[^{}\\n]*\\}\\s*$", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^arn:scw:sqs:.*:.*:.*$", dialect = Go);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^arn:scw:sqs:.*:.*:.*$", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^load(?:_(with_nhcb))?\\s+(.+?)$", dialect = Go);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^load(?:_(with_nhcb))?\\s+(.+?)$", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^!\\s?name=", dialect = Go);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^!\\s?name=", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "\\A#!/usr/bin/env bash\\nexec \"\\$\\(dirname \"?\\$\\{BASH_SOURCE\\[0\\]\\}\"?\\)/ts-git-hook\" [\\w-]+ \"\\$@\"\\n?\\z",
    dialect = Go
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "\\A#!/usr/bin/env bash\\nexec \"\\$\\(dirname \"?\\$\\{BASH_SOURCE\\[0\\]\\}\"?\\)/ts-git-hook\" [\\w-]+ \"\\$@\"\\n?\\z",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 15949usize,
        id: "ac7beff5a90f2b25",
        pattern: "^//\\s+-\\s+([a-z0-9-]+)\\s+—",
        engine: "Go regexp (RE2)",
        url: "https://github.com/github/gh-aw/blob/99923727a1aedcab02b5862f5984670054ac04a7/pkg/linters/doc_sync_test.go#L20",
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
        index: 10829usize,
        id: "c75b0838da922a78",
        pattern: "^Power mode \\w+:\\s+(\\w+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/smart/smart.go",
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
        index: 10480usize,
        id: "006fa05b55108db9",
        pattern: "^/sys/plugins/catalog/[\\w-]+/[^/]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/8bce1fbde9b512fecc259ea7ba5bcbcfd6097d40/api/sudo_paths.go",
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
        index: 10483usize,
        id: "17d3cb654af64b89",
        pattern: "^/sys/plugins/runtimes/catalog/[\\w-]+/[^/]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/8bce1fbde9b512fecc259ea7ba5bcbcfd6097d40/api/sudo_paths.go",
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
        index: 12934usize,
        id: "51b8f62cd3759d0f",
        pattern: "^v\\d+beta\\d+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/staging/src/k8s.io/apiserver/pkg/server/resourceconfig/helpers.go",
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
        index: 12933usize,
        id: "89fff407ffa42e1d",
        pattern: "^v\\d+alpha\\d+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/staging/src/k8s.io/apiserver/pkg/server/deleted_kinds.go",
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
        index: 16374usize,
        id: "48eae3af27a35082",
        pattern: "^>> begin log \\d+; lost first \\d+KB <<\\n",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mohamedaminemaatoug-art/BIMStreaming/blob/136343c2eef62f3c71695f6596c20bd37b0c5090/.tools/go/src/runtime/debuglog_test.go#L133",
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
        index: 12608usize,
        id: "f30bbbc90d73750d",
        pattern: "^https://github\\.com/[^/]+/[^/]+/issues/\\d+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/open-telemetry/opentelemetry-collector/blob/6e4169a9935304a8722aff6b451b291cd1b721a6/cmd/mdatagen/internal/metadata.go",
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
        index: 16539usize,
        id: "63333d45a54cbcf6",
        pattern: "^\\(\\S+\\)=\\s*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/vale-cli/vale/blob/5d338235328cccff03a0758d0bc692f35428bed8/internal/lint/myst.go#L51",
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
        index: 12558usize,
        id: "acb73cc3cc197ea7",
        pattern: "^gpg:\\s+using\\s([A-Za-z]+)\\skey\\s([a-zA-Z0-9]+)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-cd/blob/1214aeda6bb23a02bf91427c587112899f3a73ea/util/sourceintegrity/gpg.go",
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
        index: 11943usize,
        id: "2f5df51166c2ac3b",
        pattern: "^\\\\\\\\[^\\\\\\?]+\\\\[^\\\\]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/rclone/rclone/blob/8869a848f2290681a44f681ce57e3754876a4a8f/cmd/cmount/mountpoint_windows.go",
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
        index: 12557usize,
        id: "776643de1851d07e",
        pattern: "^gpg:\\s+issuer\\s.+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-cd/blob/1214aeda6bb23a02bf91427c587112899f3a73ea/util/sourceintegrity/gpg.go",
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
        index: 16193usize,
        id: "f0a87f9524b1b89c",
        pattern: "^CVE-\\d{4}-\\d{4,7}$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/golang/build/blob/f316b62ccb11623e56a33090cde1561fb2478334/internal/relui/workflows.go#L140",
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
        index: 16049usize,
        id: "f919b5439e2cdd03",
        pattern: "^\\(Hardware Port:\\s*(.*),\\s*Device:\\s*([^)]*)\\)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/WongLoki/DJ4Hub/blob/5eb9a226459a156040dbe3c812b36a63bbd0c98e/cmd/dj4ghub-macos/activate_darwin.go#L177",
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
        index: 1563usize,
        id: "2152afa967b646dd",
        pattern: "(?i)^/[[:alnum:]._\\-/]*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/traefik/traefik/blob/f2d0794417e4d06343e6e7c4722143f5b34bee45/pkg/provider/kubernetes/ingress-nginx/kubernetes.go",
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
        index: 16367usize,
        id: "236102d8f0944873",
        pattern: "^remove.*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/fieropheonix6/shiny-umbrella/blob/0a097392b44efbd298e7eeb8837560bbca246090/pkg/cmd/pr/create/regexp_writer_test.go#L71",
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
        index: 16369usize,
        id: "400624c38d7f0c56",
        pattern: "(?s)^remove.*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/fieropheonix6/shiny-umbrella/blob/0a097392b44efbd298e7eeb8837560bbca246090/pkg/cmd/pr/create/regexp_writer_test.go#L97",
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
        index: 12943usize,
        id: "53decfc0f5ae9c4e",
        pattern: "^vol-[^/]*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/staging/src/k8s.io/csi-translation-lib/plugins/aws_ebs.go",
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
        index: 16612usize,
        id: "f8563a64ce1062c7",
        pattern: "^release-.*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/jenkins-x/lighthouse/blob/910a39c62d48bc68e539de95588a028acd19dbc5/pkg/plugins/cherrypickunapproved/cherrypick-unapproved_test.go#L179",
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
        index: 10464usize,
        id: "30d661c1060ed012",
        pattern: "^/minio.*/(v\\d+)/.*",
        engine: "Go regexp (RE2)",
        url: "https://github.com/minio/minio/blob/7aac2a2c5b7c882e68c1ce017d8256be2feea27f/cmd/handler-utils.go",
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
        index: 16543usize,
        id: "31fd598a89f0e67d",
        pattern: "^\\{\\{[^{}\\n]*\\}\\}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/vale-cli/vale/blob/5d338235328cccff03a0758d0bc692f35428bed8/internal/lint/myst.go#L59",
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
        index: 16544usize,
        id: "52e965db23e2cc23",
        pattern: "^\\{[^{}\\n]*\\}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/vale-cli/vale/blob/5d338235328cccff03a0758d0bc692f35428bed8/internal/lint/myst.go#L61",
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
        index: 16215usize,
        id: "bffc20f1ccd677b4",
        pattern: "^\\[\\s*\\{",
        engine: "Go regexp (RE2)",
        url: "https://github.com/saltonzhang/Trade/blob/fd7068319ba4991a6f0c6200dc96850d2edd1e2a/kernel/engine_analysis.go#L23",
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
        index: 11420usize,
        id: "37a0e4c6a0e7d053",
        pattern: "^[`].*[`]$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/outputs/iotdb/iotdb.go",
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
        index: 11705usize,
        id: "cdab4bb8a008c95c",
        pattern: "^\\$\\{[^}]*\\}$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/open-telemetry/opentelemetry-collector/blob/6e4169a9935304a8722aff6b451b291cd1b721a6/otelcol/redact.go",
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
        index: 1741usize,
        id: "645b9d65c4e37131",
        pattern: "(?s)^error when applying patch:.*\\nfor: \"\\S+\": ",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-cd/blob/1214aeda6bb23a02bf91427c587112899f3a73ea/gitops-engine/pkg/utils/kube/kube.go",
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
        index: 12888usize,
        id: "138442a9900b5a23",
        pattern: "^uid\\s*\\[\\s*([a-z]+)\\s*\\]\\s+(.*)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-cd/blob/1214aeda6bb23a02bf91427c587112899f3a73ea/util/sourceintegrity/gpg.go",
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
        index: 16540usize,
        id: "a54aa9189895ee9c",
        pattern: "^\\{[^{}\\n]*\\}\\s*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/vale-cli/vale/blob/5d338235328cccff03a0758d0bc692f35428bed8/internal/lint/myst.go#L53",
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
        index: 16357usize,
        id: "f711f6fc12bb1110",
        pattern: "^arn:scw:sqs:.*:.*:.*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/scaleway/terraform-provider-scaleway/blob/753034ac2a06af0a264aa97f5a40970dc14192ef/internal/services/mnq/sqs_queue_test.go#L233",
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
        index: 12703usize,
        id: "f6f2a3c97e482c73",
        pattern: "^load(?:_(with_nhcb))?\\s+(.+?)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/prometheus/prometheus/blob/439e705d3585fe6cdb0186ce1fb46130c08c5a1b/promql/promqltest/test.go",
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
        index: 8610usize,
        id: "25e66cdb0d52a690",
        pattern: "^!\\s?name=",
        engine: "Go regexp (RE2)",
        url: "https://github.com/helm/helm/blob/d62bee21c2dd3ffcd647ae3718288b3760b7d421/pkg/cmd/release_testing.go",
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
        index: 6965usize,
        id: "52a8e3e0ebe943c2",
        pattern: "\\A#!/usr/bin/env bash\\nexec \"\\$\\(dirname \"?\\$\\{BASH_SOURCE\\[0\\]\\}\"?\\)/ts-git-hook\" [\\w-]+ \"\\$@\"\\n?\\z",
        engine: "Go regexp (RE2)",
        url: "https://github.com/tailscale/tailscale/blob/af4b7b03633a5fe06e6fc274e27fc369007a0e66/misc/git_hook/githook/install.go",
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
    fn setup_rust_ac7beff5a90f2b25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AC7BEFF5A90F2B25,
        GROUP_NAME,
        "count_rust_s_s_a_z0_ac7beff5a90f2b25"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ac7beff5a90f2b25)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ac7beff5a90f2b25)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ac7beff5a90f2b25)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ac7beff5a90f2b25)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ac7beff5a90f2b25)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ac7beff5a90f2b25)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ac7beff5a90f2b25)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ac7beff5a90f2b25)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ac7beff5a90f2b25)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ac7beff5a90f2b25)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ac7beff5a90f2b25)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ac7beff5a90f2b25)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ac7beff5a90f2b25)]
    fn rust_ac7beff5a90f2b25(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ac7beff5a90f2b25"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ac7beff5a90f2b25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AC7BEFF5A90F2B25,
        GROUP_NAME,
        "count_rust_s_s_a_z0_ac7beff5a90f2b25"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ac7beff5a90f2b25)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ac7beff5a90f2b25)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ac7beff5a90f2b25)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ac7beff5a90f2b25)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ac7beff5a90f2b25)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ac7beff5a90f2b25)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ac7beff5a90f2b25)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ac7beff5a90f2b25)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ac7beff5a90f2b25)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ac7beff5a90f2b25)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ac7beff5a90f2b25)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ac7beff5a90f2b25)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ac7beff5a90f2b25)]
    fn reference_ac7beff5a90f2b25(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ac7beff5a90f2b25"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c75b0838da922a78(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C75B0838DA922A78,
        GROUP_NAME,
        "count_rust_power_mode_w_s_c75b0838da922a78"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c75b0838da922a78)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c75b0838da922a78)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c75b0838da922a78)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c75b0838da922a78)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c75b0838da922a78)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c75b0838da922a78)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c75b0838da922a78)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c75b0838da922a78)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c75b0838da922a78)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c75b0838da922a78)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c75b0838da922a78)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c75b0838da922a78)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c75b0838da922a78)]
    fn rust_c75b0838da922a78(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c75b0838da922a78"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c75b0838da922a78(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C75B0838DA922A78,
        GROUP_NAME,
        "count_rust_power_mode_w_s_c75b0838da922a78"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c75b0838da922a78)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c75b0838da922a78)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c75b0838da922a78)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c75b0838da922a78)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c75b0838da922a78)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c75b0838da922a78)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c75b0838da922a78)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c75b0838da922a78)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c75b0838da922a78)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c75b0838da922a78)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c75b0838da922a78)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c75b0838da922a78)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c75b0838da922a78)]
    fn reference_c75b0838da922a78(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c75b0838da922a78"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_006fa05b55108db9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_006FA05B55108DB9,
        GROUP_NAME,
        "count_rust_sys_plugins_catalog_w_006fa05b55108db9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_006fa05b55108db9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_006fa05b55108db9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_006fa05b55108db9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_006fa05b55108db9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_006fa05b55108db9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_006fa05b55108db9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_006fa05b55108db9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_006fa05b55108db9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_006fa05b55108db9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_006fa05b55108db9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_006fa05b55108db9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_006fa05b55108db9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_006fa05b55108db9)]
    fn rust_006fa05b55108db9(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_006fa05b55108db9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_006fa05b55108db9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_006FA05B55108DB9,
        GROUP_NAME,
        "count_rust_sys_plugins_catalog_w_006fa05b55108db9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_006fa05b55108db9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_006fa05b55108db9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_006fa05b55108db9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_006fa05b55108db9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_006fa05b55108db9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_006fa05b55108db9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_006fa05b55108db9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_006fa05b55108db9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_006fa05b55108db9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_006fa05b55108db9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_006fa05b55108db9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_006fa05b55108db9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_006fa05b55108db9)]
    fn reference_006fa05b55108db9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_006fa05b55108db9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_17d3cb654af64b89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_17D3CB654AF64B89,
        GROUP_NAME,
        "count_rust_sys_plugins_runtimes_catalog_17d3cb654af64b89"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_17d3cb654af64b89)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_17d3cb654af64b89)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_17d3cb654af64b89)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_17d3cb654af64b89)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_17d3cb654af64b89)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_17d3cb654af64b89)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_17d3cb654af64b89)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_17d3cb654af64b89)]
    #[bench::space_run(args = (8usize), setup = setup_rust_17d3cb654af64b89)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_17d3cb654af64b89)]
    #[bench::alternating(args = (10usize), setup = setup_rust_17d3cb654af64b89)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_17d3cb654af64b89)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_17d3cb654af64b89)]
    fn rust_17d3cb654af64b89(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_17d3cb654af64b89"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_17d3cb654af64b89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_17D3CB654AF64B89,
        GROUP_NAME,
        "count_rust_sys_plugins_runtimes_catalog_17d3cb654af64b89"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_17d3cb654af64b89)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_17d3cb654af64b89)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_17d3cb654af64b89)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_17d3cb654af64b89)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_17d3cb654af64b89)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_17d3cb654af64b89)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_17d3cb654af64b89)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_17d3cb654af64b89)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_17d3cb654af64b89)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_17d3cb654af64b89)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_17d3cb654af64b89)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_17d3cb654af64b89)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_17d3cb654af64b89)]
    fn reference_17d3cb654af64b89(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_17d3cb654af64b89"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_51b8f62cd3759d0f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_51B8F62CD3759D0F,
        GROUP_NAME,
        "count_rust_v_d_beta_d_51b8f62cd3759d0f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_51b8f62cd3759d0f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_51b8f62cd3759d0f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_51b8f62cd3759d0f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_51b8f62cd3759d0f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_51b8f62cd3759d0f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_51b8f62cd3759d0f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_51b8f62cd3759d0f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_51b8f62cd3759d0f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_51b8f62cd3759d0f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_51b8f62cd3759d0f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_51b8f62cd3759d0f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_51b8f62cd3759d0f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_51b8f62cd3759d0f)]
    fn rust_51b8f62cd3759d0f(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_51b8f62cd3759d0f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_51b8f62cd3759d0f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_51B8F62CD3759D0F,
        GROUP_NAME,
        "count_rust_v_d_beta_d_51b8f62cd3759d0f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_51b8f62cd3759d0f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_51b8f62cd3759d0f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_51b8f62cd3759d0f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_51b8f62cd3759d0f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_51b8f62cd3759d0f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_51b8f62cd3759d0f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_51b8f62cd3759d0f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_51b8f62cd3759d0f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_51b8f62cd3759d0f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_51b8f62cd3759d0f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_51b8f62cd3759d0f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_51b8f62cd3759d0f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_51b8f62cd3759d0f)]
    fn reference_51b8f62cd3759d0f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_51b8f62cd3759d0f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_89fff407ffa42e1d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_89FFF407FFA42E1D,
        GROUP_NAME,
        "count_rust_v_d_alpha_d_89fff407ffa42e1d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_89fff407ffa42e1d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_89fff407ffa42e1d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_89fff407ffa42e1d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_89fff407ffa42e1d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_89fff407ffa42e1d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_89fff407ffa42e1d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_89fff407ffa42e1d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_89fff407ffa42e1d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_89fff407ffa42e1d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_89fff407ffa42e1d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_89fff407ffa42e1d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_89fff407ffa42e1d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_89fff407ffa42e1d)]
    fn rust_89fff407ffa42e1d(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_89fff407ffa42e1d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_89fff407ffa42e1d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_89FFF407FFA42E1D,
        GROUP_NAME,
        "count_rust_v_d_alpha_d_89fff407ffa42e1d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_89fff407ffa42e1d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_89fff407ffa42e1d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_89fff407ffa42e1d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_89fff407ffa42e1d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_89fff407ffa42e1d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_89fff407ffa42e1d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_89fff407ffa42e1d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_89fff407ffa42e1d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_89fff407ffa42e1d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_89fff407ffa42e1d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_89fff407ffa42e1d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_89fff407ffa42e1d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_89fff407ffa42e1d)]
    fn reference_89fff407ffa42e1d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_89fff407ffa42e1d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_48eae3af27a35082(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_48EAE3AF27A35082,
        GROUP_NAME,
        "count_rust_begin_log_d_lost_48eae3af27a35082"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_48eae3af27a35082)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_48eae3af27a35082)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_48eae3af27a35082)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_48eae3af27a35082)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_48eae3af27a35082)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_48eae3af27a35082)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_48eae3af27a35082)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_48eae3af27a35082)]
    #[bench::space_run(args = (8usize), setup = setup_rust_48eae3af27a35082)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_48eae3af27a35082)]
    #[bench::alternating(args = (10usize), setup = setup_rust_48eae3af27a35082)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_48eae3af27a35082)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_48eae3af27a35082)]
    fn rust_48eae3af27a35082(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_48eae3af27a35082"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_48eae3af27a35082(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_48EAE3AF27A35082,
        GROUP_NAME,
        "count_rust_begin_log_d_lost_48eae3af27a35082"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_48eae3af27a35082)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_48eae3af27a35082)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_48eae3af27a35082)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_48eae3af27a35082)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_48eae3af27a35082)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_48eae3af27a35082)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_48eae3af27a35082)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_48eae3af27a35082)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_48eae3af27a35082)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_48eae3af27a35082)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_48eae3af27a35082)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_48eae3af27a35082)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_48eae3af27a35082)]
    fn reference_48eae3af27a35082(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_48eae3af27a35082"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f30bbbc90d73750d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F30BBBC90D73750D,
        GROUP_NAME,
        "count_rust_https_github_com_issues_f30bbbc90d73750d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f30bbbc90d73750d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f30bbbc90d73750d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f30bbbc90d73750d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f30bbbc90d73750d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f30bbbc90d73750d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f30bbbc90d73750d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f30bbbc90d73750d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f30bbbc90d73750d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f30bbbc90d73750d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f30bbbc90d73750d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f30bbbc90d73750d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f30bbbc90d73750d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f30bbbc90d73750d)]
    fn rust_f30bbbc90d73750d(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f30bbbc90d73750d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f30bbbc90d73750d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F30BBBC90D73750D,
        GROUP_NAME,
        "count_rust_https_github_com_issues_f30bbbc90d73750d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f30bbbc90d73750d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f30bbbc90d73750d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f30bbbc90d73750d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f30bbbc90d73750d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f30bbbc90d73750d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f30bbbc90d73750d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f30bbbc90d73750d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f30bbbc90d73750d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f30bbbc90d73750d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f30bbbc90d73750d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f30bbbc90d73750d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f30bbbc90d73750d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f30bbbc90d73750d)]
    fn reference_f30bbbc90d73750d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f30bbbc90d73750d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_63333d45a54cbcf6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_63333D45A54CBCF6, GROUP_NAME, "count_rust_s_s_63333d45a54cbcf6")]
    #[bench::empty(args = (0usize), setup = setup_rust_63333d45a54cbcf6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_63333d45a54cbcf6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_63333d45a54cbcf6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_63333d45a54cbcf6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_63333d45a54cbcf6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_63333d45a54cbcf6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_63333d45a54cbcf6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_63333d45a54cbcf6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_63333d45a54cbcf6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_63333d45a54cbcf6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_63333d45a54cbcf6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_63333d45a54cbcf6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_63333d45a54cbcf6)]
    fn rust_63333d45a54cbcf6(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_63333d45a54cbcf6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_63333d45a54cbcf6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_63333D45A54CBCF6,
        GROUP_NAME,
        "count_rust_s_s_63333d45a54cbcf6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_63333d45a54cbcf6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_63333d45a54cbcf6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_63333d45a54cbcf6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_63333d45a54cbcf6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_63333d45a54cbcf6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_63333d45a54cbcf6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_63333d45a54cbcf6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_63333d45a54cbcf6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_63333d45a54cbcf6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_63333d45a54cbcf6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_63333d45a54cbcf6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_63333d45a54cbcf6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_63333d45a54cbcf6)]
    fn reference_63333d45a54cbcf6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_63333d45a54cbcf6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_acb73cc3cc197ea7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ACB73CC3CC197EA7,
        GROUP_NAME,
        "count_rust_gpg_s_using_s_acb73cc3cc197ea7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_acb73cc3cc197ea7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_acb73cc3cc197ea7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_acb73cc3cc197ea7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_acb73cc3cc197ea7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_acb73cc3cc197ea7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_acb73cc3cc197ea7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_acb73cc3cc197ea7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_acb73cc3cc197ea7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_acb73cc3cc197ea7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_acb73cc3cc197ea7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_acb73cc3cc197ea7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_acb73cc3cc197ea7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_acb73cc3cc197ea7)]
    fn rust_acb73cc3cc197ea7(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_acb73cc3cc197ea7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_acb73cc3cc197ea7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ACB73CC3CC197EA7,
        GROUP_NAME,
        "count_rust_gpg_s_using_s_acb73cc3cc197ea7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_acb73cc3cc197ea7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_acb73cc3cc197ea7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_acb73cc3cc197ea7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_acb73cc3cc197ea7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_acb73cc3cc197ea7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_acb73cc3cc197ea7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_acb73cc3cc197ea7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_acb73cc3cc197ea7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_acb73cc3cc197ea7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_acb73cc3cc197ea7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_acb73cc3cc197ea7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_acb73cc3cc197ea7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_acb73cc3cc197ea7)]
    fn reference_acb73cc3cc197ea7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_acb73cc3cc197ea7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2f5df51166c2ac3b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2F5DF51166C2AC3B,
        GROUP_NAME,
        "count_rust_pattern_2f5df51166c2ac3b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2f5df51166c2ac3b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2f5df51166c2ac3b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2f5df51166c2ac3b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2f5df51166c2ac3b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2f5df51166c2ac3b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2f5df51166c2ac3b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2f5df51166c2ac3b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2f5df51166c2ac3b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2f5df51166c2ac3b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2f5df51166c2ac3b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2f5df51166c2ac3b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2f5df51166c2ac3b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2f5df51166c2ac3b)]
    fn rust_2f5df51166c2ac3b(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2f5df51166c2ac3b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2f5df51166c2ac3b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2F5DF51166C2AC3B,
        GROUP_NAME,
        "count_rust_pattern_2f5df51166c2ac3b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2f5df51166c2ac3b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2f5df51166c2ac3b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2f5df51166c2ac3b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2f5df51166c2ac3b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2f5df51166c2ac3b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2f5df51166c2ac3b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2f5df51166c2ac3b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2f5df51166c2ac3b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2f5df51166c2ac3b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2f5df51166c2ac3b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2f5df51166c2ac3b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2f5df51166c2ac3b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2f5df51166c2ac3b)]
    fn reference_2f5df51166c2ac3b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2f5df51166c2ac3b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_776643de1851d07e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_776643DE1851D07E,
        GROUP_NAME,
        "count_rust_gpg_s_issuer_s_776643de1851d07e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_776643de1851d07e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_776643de1851d07e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_776643de1851d07e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_776643de1851d07e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_776643de1851d07e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_776643de1851d07e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_776643de1851d07e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_776643de1851d07e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_776643de1851d07e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_776643de1851d07e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_776643de1851d07e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_776643de1851d07e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_776643de1851d07e)]
    fn rust_776643de1851d07e(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_776643de1851d07e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_776643de1851d07e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_776643DE1851D07E,
        GROUP_NAME,
        "count_rust_gpg_s_issuer_s_776643de1851d07e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_776643de1851d07e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_776643de1851d07e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_776643de1851d07e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_776643de1851d07e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_776643de1851d07e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_776643de1851d07e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_776643de1851d07e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_776643de1851d07e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_776643de1851d07e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_776643de1851d07e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_776643de1851d07e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_776643de1851d07e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_776643de1851d07e)]
    fn reference_776643de1851d07e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_776643de1851d07e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f0a87f9524b1b89c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F0A87F9524B1B89C,
        GROUP_NAME,
        "count_rust_cve_d_4_d_f0a87f9524b1b89c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f0a87f9524b1b89c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f0a87f9524b1b89c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f0a87f9524b1b89c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f0a87f9524b1b89c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f0a87f9524b1b89c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f0a87f9524b1b89c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f0a87f9524b1b89c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f0a87f9524b1b89c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f0a87f9524b1b89c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f0a87f9524b1b89c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f0a87f9524b1b89c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f0a87f9524b1b89c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f0a87f9524b1b89c)]
    fn rust_f0a87f9524b1b89c(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f0a87f9524b1b89c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f0a87f9524b1b89c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F0A87F9524B1B89C,
        GROUP_NAME,
        "count_rust_cve_d_4_d_f0a87f9524b1b89c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f0a87f9524b1b89c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f0a87f9524b1b89c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f0a87f9524b1b89c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f0a87f9524b1b89c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f0a87f9524b1b89c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f0a87f9524b1b89c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f0a87f9524b1b89c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f0a87f9524b1b89c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f0a87f9524b1b89c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f0a87f9524b1b89c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f0a87f9524b1b89c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f0a87f9524b1b89c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f0a87f9524b1b89c)]
    fn reference_f0a87f9524b1b89c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f0a87f9524b1b89c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f919b5439e2cdd03(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F919B5439E2CDD03,
        GROUP_NAME,
        "count_rust_hardware_port_s_s_f919b5439e2cdd03"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f919b5439e2cdd03)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f919b5439e2cdd03)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f919b5439e2cdd03)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f919b5439e2cdd03)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f919b5439e2cdd03)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f919b5439e2cdd03)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f919b5439e2cdd03)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f919b5439e2cdd03)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f919b5439e2cdd03)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f919b5439e2cdd03)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f919b5439e2cdd03)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f919b5439e2cdd03)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f919b5439e2cdd03)]
    fn rust_f919b5439e2cdd03(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f919b5439e2cdd03"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f919b5439e2cdd03(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F919B5439E2CDD03,
        GROUP_NAME,
        "count_rust_hardware_port_s_s_f919b5439e2cdd03"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f919b5439e2cdd03)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f919b5439e2cdd03)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f919b5439e2cdd03)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f919b5439e2cdd03)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f919b5439e2cdd03)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f919b5439e2cdd03)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f919b5439e2cdd03)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f919b5439e2cdd03)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f919b5439e2cdd03)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f919b5439e2cdd03)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f919b5439e2cdd03)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f919b5439e2cdd03)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f919b5439e2cdd03)]
    fn reference_f919b5439e2cdd03(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f919b5439e2cdd03"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2152afa967b646dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2152AFA967B646DD,
        GROUP_NAME,
        "count_rust_i_alnum_2152afa967b646dd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2152afa967b646dd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2152afa967b646dd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2152afa967b646dd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2152afa967b646dd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2152afa967b646dd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2152afa967b646dd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2152afa967b646dd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2152afa967b646dd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2152afa967b646dd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2152afa967b646dd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2152afa967b646dd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2152afa967b646dd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2152afa967b646dd)]
    fn rust_2152afa967b646dd(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2152afa967b646dd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2152afa967b646dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2152AFA967B646DD,
        GROUP_NAME,
        "count_rust_i_alnum_2152afa967b646dd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2152afa967b646dd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2152afa967b646dd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2152afa967b646dd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2152afa967b646dd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2152afa967b646dd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2152afa967b646dd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2152afa967b646dd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2152afa967b646dd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2152afa967b646dd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2152afa967b646dd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2152afa967b646dd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2152afa967b646dd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2152afa967b646dd)]
    fn reference_2152afa967b646dd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2152afa967b646dd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_236102d8f0944873(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_236102D8F0944873,
        GROUP_NAME,
        "count_rust_remove_236102d8f0944873"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_236102d8f0944873)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_236102d8f0944873)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_236102d8f0944873)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_236102d8f0944873)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_236102d8f0944873)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_236102d8f0944873)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_236102d8f0944873)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_236102d8f0944873)]
    #[bench::space_run(args = (8usize), setup = setup_rust_236102d8f0944873)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_236102d8f0944873)]
    #[bench::alternating(args = (10usize), setup = setup_rust_236102d8f0944873)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_236102d8f0944873)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_236102d8f0944873)]
    fn rust_236102d8f0944873(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_236102d8f0944873"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_236102d8f0944873(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_236102D8F0944873,
        GROUP_NAME,
        "count_rust_remove_236102d8f0944873"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_236102d8f0944873)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_236102d8f0944873)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_236102d8f0944873)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_236102d8f0944873)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_236102d8f0944873)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_236102d8f0944873)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_236102d8f0944873)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_236102d8f0944873)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_236102d8f0944873)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_236102d8f0944873)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_236102d8f0944873)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_236102d8f0944873)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_236102d8f0944873)]
    fn reference_236102d8f0944873(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_236102d8f0944873"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_400624c38d7f0c56(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_400624C38D7F0C56,
        GROUP_NAME,
        "count_rust_s_remove_400624c38d7f0c56"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_400624c38d7f0c56)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_400624c38d7f0c56)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_400624c38d7f0c56)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_400624c38d7f0c56)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_400624c38d7f0c56)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_400624c38d7f0c56)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_400624c38d7f0c56)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_400624c38d7f0c56)]
    #[bench::space_run(args = (8usize), setup = setup_rust_400624c38d7f0c56)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_400624c38d7f0c56)]
    #[bench::alternating(args = (10usize), setup = setup_rust_400624c38d7f0c56)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_400624c38d7f0c56)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_400624c38d7f0c56)]
    fn rust_400624c38d7f0c56(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_400624c38d7f0c56"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_400624c38d7f0c56(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_400624C38D7F0C56,
        GROUP_NAME,
        "count_rust_s_remove_400624c38d7f0c56"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_400624c38d7f0c56)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_400624c38d7f0c56)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_400624c38d7f0c56)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_400624c38d7f0c56)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_400624c38d7f0c56)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_400624c38d7f0c56)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_400624c38d7f0c56)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_400624c38d7f0c56)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_400624c38d7f0c56)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_400624c38d7f0c56)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_400624c38d7f0c56)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_400624c38d7f0c56)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_400624c38d7f0c56)]
    fn reference_400624c38d7f0c56(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_400624c38d7f0c56"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_53decfc0f5ae9c4e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_53DECFC0F5AE9C4E, GROUP_NAME, "count_rust_vol_53decfc0f5ae9c4e")]
    #[bench::empty(args = (0usize), setup = setup_rust_53decfc0f5ae9c4e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_53decfc0f5ae9c4e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_53decfc0f5ae9c4e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_53decfc0f5ae9c4e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_53decfc0f5ae9c4e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_53decfc0f5ae9c4e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_53decfc0f5ae9c4e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_53decfc0f5ae9c4e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_53decfc0f5ae9c4e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_53decfc0f5ae9c4e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_53decfc0f5ae9c4e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_53decfc0f5ae9c4e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_53decfc0f5ae9c4e)]
    fn rust_53decfc0f5ae9c4e(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_53decfc0f5ae9c4e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_53decfc0f5ae9c4e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_53DECFC0F5AE9C4E,
        GROUP_NAME,
        "count_rust_vol_53decfc0f5ae9c4e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_53decfc0f5ae9c4e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_53decfc0f5ae9c4e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_53decfc0f5ae9c4e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_53decfc0f5ae9c4e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_53decfc0f5ae9c4e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_53decfc0f5ae9c4e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_53decfc0f5ae9c4e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_53decfc0f5ae9c4e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_53decfc0f5ae9c4e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_53decfc0f5ae9c4e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_53decfc0f5ae9c4e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_53decfc0f5ae9c4e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_53decfc0f5ae9c4e)]
    fn reference_53decfc0f5ae9c4e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_53decfc0f5ae9c4e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f8563a64ce1062c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F8563A64CE1062C7,
        GROUP_NAME,
        "count_rust_release_f8563a64ce1062c7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f8563a64ce1062c7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f8563a64ce1062c7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f8563a64ce1062c7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f8563a64ce1062c7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f8563a64ce1062c7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f8563a64ce1062c7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f8563a64ce1062c7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f8563a64ce1062c7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f8563a64ce1062c7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f8563a64ce1062c7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f8563a64ce1062c7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f8563a64ce1062c7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f8563a64ce1062c7)]
    fn rust_f8563a64ce1062c7(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f8563a64ce1062c7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f8563a64ce1062c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F8563A64CE1062C7,
        GROUP_NAME,
        "count_rust_release_f8563a64ce1062c7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f8563a64ce1062c7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f8563a64ce1062c7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f8563a64ce1062c7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f8563a64ce1062c7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f8563a64ce1062c7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f8563a64ce1062c7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f8563a64ce1062c7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f8563a64ce1062c7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f8563a64ce1062c7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f8563a64ce1062c7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f8563a64ce1062c7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f8563a64ce1062c7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f8563a64ce1062c7)]
    fn reference_f8563a64ce1062c7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f8563a64ce1062c7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_30d661c1060ed012(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_30D661C1060ED012,
        GROUP_NAME,
        "count_rust_minio_v_d_30d661c1060ed012"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_30d661c1060ed012)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_30d661c1060ed012)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_30d661c1060ed012)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_30d661c1060ed012)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_30d661c1060ed012)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_30d661c1060ed012)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_30d661c1060ed012)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_30d661c1060ed012)]
    #[bench::space_run(args = (8usize), setup = setup_rust_30d661c1060ed012)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_30d661c1060ed012)]
    #[bench::alternating(args = (10usize), setup = setup_rust_30d661c1060ed012)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_30d661c1060ed012)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_30d661c1060ed012)]
    fn rust_30d661c1060ed012(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_30d661c1060ed012"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_30d661c1060ed012(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_30D661C1060ED012,
        GROUP_NAME,
        "count_rust_minio_v_d_30d661c1060ed012"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_30d661c1060ed012)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_30d661c1060ed012)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_30d661c1060ed012)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_30d661c1060ed012)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_30d661c1060ed012)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_30d661c1060ed012)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_30d661c1060ed012)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_30d661c1060ed012)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_30d661c1060ed012)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_30d661c1060ed012)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_30d661c1060ed012)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_30d661c1060ed012)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_30d661c1060ed012)]
    fn reference_30d661c1060ed012(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_30d661c1060ed012"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_31fd598a89f0e67d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_31FD598A89F0E67D, GROUP_NAME, "count_rust_n_31fd598a89f0e67d")]
    #[bench::empty(args = (0usize), setup = setup_rust_31fd598a89f0e67d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_31fd598a89f0e67d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_31fd598a89f0e67d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_31fd598a89f0e67d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_31fd598a89f0e67d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_31fd598a89f0e67d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_31fd598a89f0e67d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_31fd598a89f0e67d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_31fd598a89f0e67d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_31fd598a89f0e67d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_31fd598a89f0e67d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_31fd598a89f0e67d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_31fd598a89f0e67d)]
    fn rust_31fd598a89f0e67d(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_31fd598a89f0e67d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_31fd598a89f0e67d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_31FD598A89F0E67D,
        GROUP_NAME,
        "count_rust_n_31fd598a89f0e67d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_31fd598a89f0e67d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_31fd598a89f0e67d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_31fd598a89f0e67d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_31fd598a89f0e67d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_31fd598a89f0e67d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_31fd598a89f0e67d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_31fd598a89f0e67d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_31fd598a89f0e67d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_31fd598a89f0e67d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_31fd598a89f0e67d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_31fd598a89f0e67d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_31fd598a89f0e67d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_31fd598a89f0e67d)]
    fn reference_31fd598a89f0e67d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_31fd598a89f0e67d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_52e965db23e2cc23(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_52E965DB23E2CC23, GROUP_NAME, "count_rust_n_52e965db23e2cc23")]
    #[bench::empty(args = (0usize), setup = setup_rust_52e965db23e2cc23)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_52e965db23e2cc23)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_52e965db23e2cc23)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_52e965db23e2cc23)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_52e965db23e2cc23)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_52e965db23e2cc23)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_52e965db23e2cc23)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_52e965db23e2cc23)]
    #[bench::space_run(args = (8usize), setup = setup_rust_52e965db23e2cc23)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_52e965db23e2cc23)]
    #[bench::alternating(args = (10usize), setup = setup_rust_52e965db23e2cc23)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_52e965db23e2cc23)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_52e965db23e2cc23)]
    fn rust_52e965db23e2cc23(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_52e965db23e2cc23"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_52e965db23e2cc23(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_52E965DB23E2CC23,
        GROUP_NAME,
        "count_rust_n_52e965db23e2cc23"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_52e965db23e2cc23)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_52e965db23e2cc23)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_52e965db23e2cc23)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_52e965db23e2cc23)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_52e965db23e2cc23)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_52e965db23e2cc23)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_52e965db23e2cc23)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_52e965db23e2cc23)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_52e965db23e2cc23)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_52e965db23e2cc23)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_52e965db23e2cc23)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_52e965db23e2cc23)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_52e965db23e2cc23)]
    fn reference_52e965db23e2cc23(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_52e965db23e2cc23"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bffc20f1ccd677b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_BFFC20F1CCD677B4, GROUP_NAME, "count_rust_s_bffc20f1ccd677b4")]
    #[bench::empty(args = (0usize), setup = setup_rust_bffc20f1ccd677b4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bffc20f1ccd677b4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bffc20f1ccd677b4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bffc20f1ccd677b4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bffc20f1ccd677b4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bffc20f1ccd677b4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bffc20f1ccd677b4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bffc20f1ccd677b4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bffc20f1ccd677b4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bffc20f1ccd677b4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bffc20f1ccd677b4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bffc20f1ccd677b4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bffc20f1ccd677b4)]
    fn rust_bffc20f1ccd677b4(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bffc20f1ccd677b4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bffc20f1ccd677b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BFFC20F1CCD677B4,
        GROUP_NAME,
        "count_rust_s_bffc20f1ccd677b4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bffc20f1ccd677b4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bffc20f1ccd677b4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bffc20f1ccd677b4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bffc20f1ccd677b4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bffc20f1ccd677b4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bffc20f1ccd677b4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bffc20f1ccd677b4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bffc20f1ccd677b4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bffc20f1ccd677b4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bffc20f1ccd677b4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bffc20f1ccd677b4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bffc20f1ccd677b4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bffc20f1ccd677b4)]
    fn reference_bffc20f1ccd677b4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bffc20f1ccd677b4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_37a0e4c6a0e7d053(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_37A0E4C6A0E7D053,
        GROUP_NAME,
        "count_rust_pattern_37a0e4c6a0e7d053"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_37a0e4c6a0e7d053)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_37a0e4c6a0e7d053)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_37a0e4c6a0e7d053)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_37a0e4c6a0e7d053)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_37a0e4c6a0e7d053)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_37a0e4c6a0e7d053)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_37a0e4c6a0e7d053)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_37a0e4c6a0e7d053)]
    #[bench::space_run(args = (8usize), setup = setup_rust_37a0e4c6a0e7d053)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_37a0e4c6a0e7d053)]
    #[bench::alternating(args = (10usize), setup = setup_rust_37a0e4c6a0e7d053)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_37a0e4c6a0e7d053)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_37a0e4c6a0e7d053)]
    fn rust_37a0e4c6a0e7d053(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_37a0e4c6a0e7d053"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_37a0e4c6a0e7d053(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_37A0E4C6A0E7D053,
        GROUP_NAME,
        "count_rust_pattern_37a0e4c6a0e7d053"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_37a0e4c6a0e7d053)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_37a0e4c6a0e7d053)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_37a0e4c6a0e7d053)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_37a0e4c6a0e7d053)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_37a0e4c6a0e7d053)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_37a0e4c6a0e7d053)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_37a0e4c6a0e7d053)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_37a0e4c6a0e7d053)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_37a0e4c6a0e7d053)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_37a0e4c6a0e7d053)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_37a0e4c6a0e7d053)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_37a0e4c6a0e7d053)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_37a0e4c6a0e7d053)]
    fn reference_37a0e4c6a0e7d053(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_37a0e4c6a0e7d053"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cdab4bb8a008c95c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CDAB4BB8A008C95C,
        GROUP_NAME,
        "count_rust_pattern_cdab4bb8a008c95c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cdab4bb8a008c95c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cdab4bb8a008c95c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cdab4bb8a008c95c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cdab4bb8a008c95c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cdab4bb8a008c95c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cdab4bb8a008c95c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cdab4bb8a008c95c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cdab4bb8a008c95c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cdab4bb8a008c95c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cdab4bb8a008c95c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cdab4bb8a008c95c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cdab4bb8a008c95c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cdab4bb8a008c95c)]
    fn rust_cdab4bb8a008c95c(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cdab4bb8a008c95c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cdab4bb8a008c95c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CDAB4BB8A008C95C,
        GROUP_NAME,
        "count_rust_pattern_cdab4bb8a008c95c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cdab4bb8a008c95c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cdab4bb8a008c95c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cdab4bb8a008c95c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cdab4bb8a008c95c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cdab4bb8a008c95c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cdab4bb8a008c95c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cdab4bb8a008c95c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cdab4bb8a008c95c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cdab4bb8a008c95c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cdab4bb8a008c95c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cdab4bb8a008c95c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cdab4bb8a008c95c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cdab4bb8a008c95c)]
    fn reference_cdab4bb8a008c95c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cdab4bb8a008c95c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_645b9d65c4e37131(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_645B9D65C4E37131,
        GROUP_NAME,
        "count_rust_s_error_when_applying_645b9d65c4e37131"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_645b9d65c4e37131)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_645b9d65c4e37131)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_645b9d65c4e37131)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_645b9d65c4e37131)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_645b9d65c4e37131)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_645b9d65c4e37131)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_645b9d65c4e37131)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_645b9d65c4e37131)]
    #[bench::space_run(args = (8usize), setup = setup_rust_645b9d65c4e37131)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_645b9d65c4e37131)]
    #[bench::alternating(args = (10usize), setup = setup_rust_645b9d65c4e37131)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_645b9d65c4e37131)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_645b9d65c4e37131)]
    fn rust_645b9d65c4e37131(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_645b9d65c4e37131"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_645b9d65c4e37131(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_645B9D65C4E37131,
        GROUP_NAME,
        "count_rust_s_error_when_applying_645b9d65c4e37131"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_645b9d65c4e37131)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_645b9d65c4e37131)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_645b9d65c4e37131)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_645b9d65c4e37131)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_645b9d65c4e37131)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_645b9d65c4e37131)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_645b9d65c4e37131)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_645b9d65c4e37131)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_645b9d65c4e37131)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_645b9d65c4e37131)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_645b9d65c4e37131)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_645b9d65c4e37131)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_645b9d65c4e37131)]
    fn reference_645b9d65c4e37131(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_645b9d65c4e37131"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_138442a9900b5a23(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_138442A9900B5A23,
        GROUP_NAME,
        "count_rust_uid_s_s_a_138442a9900b5a23"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_138442a9900b5a23)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_138442a9900b5a23)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_138442a9900b5a23)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_138442a9900b5a23)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_138442a9900b5a23)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_138442a9900b5a23)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_138442a9900b5a23)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_138442a9900b5a23)]
    #[bench::space_run(args = (8usize), setup = setup_rust_138442a9900b5a23)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_138442a9900b5a23)]
    #[bench::alternating(args = (10usize), setup = setup_rust_138442a9900b5a23)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_138442a9900b5a23)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_138442a9900b5a23)]
    fn rust_138442a9900b5a23(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_138442a9900b5a23"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_138442a9900b5a23(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_138442A9900B5A23,
        GROUP_NAME,
        "count_rust_uid_s_s_a_138442a9900b5a23"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_138442a9900b5a23)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_138442a9900b5a23)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_138442a9900b5a23)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_138442a9900b5a23)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_138442a9900b5a23)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_138442a9900b5a23)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_138442a9900b5a23)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_138442a9900b5a23)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_138442a9900b5a23)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_138442a9900b5a23)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_138442a9900b5a23)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_138442a9900b5a23)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_138442a9900b5a23)]
    fn reference_138442a9900b5a23(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_138442a9900b5a23"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a54aa9189895ee9c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A54AA9189895EE9C, GROUP_NAME, "count_rust_n_s_a54aa9189895ee9c")]
    #[bench::empty(args = (0usize), setup = setup_rust_a54aa9189895ee9c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a54aa9189895ee9c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a54aa9189895ee9c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a54aa9189895ee9c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a54aa9189895ee9c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a54aa9189895ee9c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a54aa9189895ee9c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a54aa9189895ee9c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a54aa9189895ee9c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a54aa9189895ee9c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a54aa9189895ee9c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a54aa9189895ee9c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a54aa9189895ee9c)]
    fn rust_a54aa9189895ee9c(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a54aa9189895ee9c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a54aa9189895ee9c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A54AA9189895EE9C,
        GROUP_NAME,
        "count_rust_n_s_a54aa9189895ee9c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a54aa9189895ee9c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a54aa9189895ee9c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a54aa9189895ee9c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a54aa9189895ee9c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a54aa9189895ee9c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a54aa9189895ee9c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a54aa9189895ee9c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a54aa9189895ee9c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a54aa9189895ee9c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a54aa9189895ee9c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a54aa9189895ee9c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a54aa9189895ee9c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a54aa9189895ee9c)]
    fn reference_a54aa9189895ee9c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a54aa9189895ee9c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f711f6fc12bb1110(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F711F6FC12BB1110,
        GROUP_NAME,
        "count_rust_arn_scw_sqs_f711f6fc12bb1110"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f711f6fc12bb1110)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f711f6fc12bb1110)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f711f6fc12bb1110)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f711f6fc12bb1110)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f711f6fc12bb1110)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f711f6fc12bb1110)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f711f6fc12bb1110)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f711f6fc12bb1110)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f711f6fc12bb1110)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f711f6fc12bb1110)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f711f6fc12bb1110)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f711f6fc12bb1110)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f711f6fc12bb1110)]
    fn rust_f711f6fc12bb1110(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f711f6fc12bb1110"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f711f6fc12bb1110(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F711F6FC12BB1110,
        GROUP_NAME,
        "count_rust_arn_scw_sqs_f711f6fc12bb1110"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f711f6fc12bb1110)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f711f6fc12bb1110)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f711f6fc12bb1110)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f711f6fc12bb1110)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f711f6fc12bb1110)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f711f6fc12bb1110)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f711f6fc12bb1110)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f711f6fc12bb1110)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f711f6fc12bb1110)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f711f6fc12bb1110)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f711f6fc12bb1110)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f711f6fc12bb1110)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f711f6fc12bb1110)]
    fn reference_f711f6fc12bb1110(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f711f6fc12bb1110"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f6f2a3c97e482c73(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F6F2A3C97E482C73,
        GROUP_NAME,
        "count_rust_load_with_nhcb_s_f6f2a3c97e482c73"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f6f2a3c97e482c73)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f6f2a3c97e482c73)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f6f2a3c97e482c73)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f6f2a3c97e482c73)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f6f2a3c97e482c73)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f6f2a3c97e482c73)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f6f2a3c97e482c73)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f6f2a3c97e482c73)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f6f2a3c97e482c73)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f6f2a3c97e482c73)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f6f2a3c97e482c73)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f6f2a3c97e482c73)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f6f2a3c97e482c73)]
    fn rust_f6f2a3c97e482c73(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f6f2a3c97e482c73"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f6f2a3c97e482c73(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F6F2A3C97E482C73,
        GROUP_NAME,
        "count_rust_load_with_nhcb_s_f6f2a3c97e482c73"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f6f2a3c97e482c73)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f6f2a3c97e482c73)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f6f2a3c97e482c73)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f6f2a3c97e482c73)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f6f2a3c97e482c73)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f6f2a3c97e482c73)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f6f2a3c97e482c73)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f6f2a3c97e482c73)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f6f2a3c97e482c73)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f6f2a3c97e482c73)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f6f2a3c97e482c73)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f6f2a3c97e482c73)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f6f2a3c97e482c73)]
    fn reference_f6f2a3c97e482c73(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f6f2a3c97e482c73"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_25e66cdb0d52a690(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_25E66CDB0D52A690,
        GROUP_NAME,
        "count_rust_s_name_25e66cdb0d52a690"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_25e66cdb0d52a690)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_25e66cdb0d52a690)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_25e66cdb0d52a690)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_25e66cdb0d52a690)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_25e66cdb0d52a690)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_25e66cdb0d52a690)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_25e66cdb0d52a690)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_25e66cdb0d52a690)]
    #[bench::space_run(args = (8usize), setup = setup_rust_25e66cdb0d52a690)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_25e66cdb0d52a690)]
    #[bench::alternating(args = (10usize), setup = setup_rust_25e66cdb0d52a690)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_25e66cdb0d52a690)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_25e66cdb0d52a690)]
    fn rust_25e66cdb0d52a690(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_25e66cdb0d52a690"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_25e66cdb0d52a690(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_25E66CDB0D52A690,
        GROUP_NAME,
        "count_rust_s_name_25e66cdb0d52a690"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_25e66cdb0d52a690)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_25e66cdb0d52a690)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_25e66cdb0d52a690)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_25e66cdb0d52a690)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_25e66cdb0d52a690)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_25e66cdb0d52a690)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_25e66cdb0d52a690)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_25e66cdb0d52a690)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_25e66cdb0d52a690)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_25e66cdb0d52a690)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_25e66cdb0d52a690)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_25e66cdb0d52a690)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_25e66cdb0d52a690)]
    fn reference_25e66cdb0d52a690(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_25e66cdb0d52a690"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_52a8e3e0ebe943c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_52A8E3E0EBE943C2,
        GROUP_NAME,
        "count_rust_a_usr_bin_env_52a8e3e0ebe943c2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_52a8e3e0ebe943c2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_52a8e3e0ebe943c2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_52a8e3e0ebe943c2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_52a8e3e0ebe943c2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_52a8e3e0ebe943c2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_52a8e3e0ebe943c2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_52a8e3e0ebe943c2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_52a8e3e0ebe943c2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_52a8e3e0ebe943c2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_52a8e3e0ebe943c2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_52a8e3e0ebe943c2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_52a8e3e0ebe943c2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_52a8e3e0ebe943c2)]
    fn rust_52a8e3e0ebe943c2(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_52a8e3e0ebe943c2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_52a8e3e0ebe943c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_52A8E3E0EBE943C2,
        GROUP_NAME,
        "count_rust_a_usr_bin_env_52a8e3e0ebe943c2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_52a8e3e0ebe943c2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_52a8e3e0ebe943c2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_52a8e3e0ebe943c2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_52a8e3e0ebe943c2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_52a8e3e0ebe943c2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_52a8e3e0ebe943c2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_52a8e3e0ebe943c2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_52a8e3e0ebe943c2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_52a8e3e0ebe943c2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_52a8e3e0ebe943c2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_52a8e3e0ebe943c2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_52a8e3e0ebe943c2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_52a8e3e0ebe943c2)]
    fn reference_52a8e3e0ebe943c2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_52a8e3e0ebe943c2"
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
                criterion::BenchmarkId::new(RUST_AC7BEFF5A90F2B25.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ac7beff5a90f2b25(regime);
                    bencher.iter(|| rust_ac7beff5a90f2b25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AC7BEFF5A90F2B25.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ac7beff5a90f2b25(regime);
                    bencher.iter(|| reference_ac7beff5a90f2b25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C75B0838DA922A78.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c75b0838da922a78(regime);
                    bencher.iter(|| rust_c75b0838da922a78(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C75B0838DA922A78.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c75b0838da922a78(regime);
                    bencher.iter(|| reference_c75b0838da922a78(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_006FA05B55108DB9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_006fa05b55108db9(regime);
                    bencher.iter(|| rust_006fa05b55108db9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_006FA05B55108DB9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_006fa05b55108db9(regime);
                    bencher.iter(|| reference_006fa05b55108db9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_17D3CB654AF64B89.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_17d3cb654af64b89(regime);
                    bencher.iter(|| rust_17d3cb654af64b89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_17D3CB654AF64B89.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_17d3cb654af64b89(regime);
                    bencher.iter(|| reference_17d3cb654af64b89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_51B8F62CD3759D0F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_51b8f62cd3759d0f(regime);
                    bencher.iter(|| rust_51b8f62cd3759d0f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_51B8F62CD3759D0F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_51b8f62cd3759d0f(regime);
                    bencher.iter(|| reference_51b8f62cd3759d0f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_89FFF407FFA42E1D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_89fff407ffa42e1d(regime);
                    bencher.iter(|| rust_89fff407ffa42e1d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_89FFF407FFA42E1D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_89fff407ffa42e1d(regime);
                    bencher.iter(|| reference_89fff407ffa42e1d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_48EAE3AF27A35082.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_48eae3af27a35082(regime);
                    bencher.iter(|| rust_48eae3af27a35082(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_48EAE3AF27A35082.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_48eae3af27a35082(regime);
                    bencher.iter(|| reference_48eae3af27a35082(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F30BBBC90D73750D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f30bbbc90d73750d(regime);
                    bencher.iter(|| rust_f30bbbc90d73750d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F30BBBC90D73750D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f30bbbc90d73750d(regime);
                    bencher.iter(|| reference_f30bbbc90d73750d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_63333D45A54CBCF6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_63333d45a54cbcf6(regime);
                    bencher.iter(|| rust_63333d45a54cbcf6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_63333D45A54CBCF6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_63333d45a54cbcf6(regime);
                    bencher.iter(|| reference_63333d45a54cbcf6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ACB73CC3CC197EA7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_acb73cc3cc197ea7(regime);
                    bencher.iter(|| rust_acb73cc3cc197ea7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ACB73CC3CC197EA7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_acb73cc3cc197ea7(regime);
                    bencher.iter(|| reference_acb73cc3cc197ea7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2F5DF51166C2AC3B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2f5df51166c2ac3b(regime);
                    bencher.iter(|| rust_2f5df51166c2ac3b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2F5DF51166C2AC3B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2f5df51166c2ac3b(regime);
                    bencher.iter(|| reference_2f5df51166c2ac3b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_776643DE1851D07E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_776643de1851d07e(regime);
                    bencher.iter(|| rust_776643de1851d07e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_776643DE1851D07E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_776643de1851d07e(regime);
                    bencher.iter(|| reference_776643de1851d07e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F0A87F9524B1B89C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f0a87f9524b1b89c(regime);
                    bencher.iter(|| rust_f0a87f9524b1b89c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F0A87F9524B1B89C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f0a87f9524b1b89c(regime);
                    bencher.iter(|| reference_f0a87f9524b1b89c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F919B5439E2CDD03.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f919b5439e2cdd03(regime);
                    bencher.iter(|| rust_f919b5439e2cdd03(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F919B5439E2CDD03.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f919b5439e2cdd03(regime);
                    bencher.iter(|| reference_f919b5439e2cdd03(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2152AFA967B646DD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2152afa967b646dd(regime);
                    bencher.iter(|| rust_2152afa967b646dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2152AFA967B646DD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2152afa967b646dd(regime);
                    bencher.iter(|| reference_2152afa967b646dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_236102D8F0944873.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_236102d8f0944873(regime);
                    bencher.iter(|| rust_236102d8f0944873(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_236102D8F0944873.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_236102d8f0944873(regime);
                    bencher.iter(|| reference_236102d8f0944873(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_400624C38D7F0C56.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_400624c38d7f0c56(regime);
                    bencher.iter(|| rust_400624c38d7f0c56(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_400624C38D7F0C56.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_400624c38d7f0c56(regime);
                    bencher.iter(|| reference_400624c38d7f0c56(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_53DECFC0F5AE9C4E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_53decfc0f5ae9c4e(regime);
                    bencher.iter(|| rust_53decfc0f5ae9c4e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_53DECFC0F5AE9C4E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_53decfc0f5ae9c4e(regime);
                    bencher.iter(|| reference_53decfc0f5ae9c4e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F8563A64CE1062C7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f8563a64ce1062c7(regime);
                    bencher.iter(|| rust_f8563a64ce1062c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F8563A64CE1062C7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f8563a64ce1062c7(regime);
                    bencher.iter(|| reference_f8563a64ce1062c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_30D661C1060ED012.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_30d661c1060ed012(regime);
                    bencher.iter(|| rust_30d661c1060ed012(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_30D661C1060ED012.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_30d661c1060ed012(regime);
                    bencher.iter(|| reference_30d661c1060ed012(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_31FD598A89F0E67D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_31fd598a89f0e67d(regime);
                    bencher.iter(|| rust_31fd598a89f0e67d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_31FD598A89F0E67D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_31fd598a89f0e67d(regime);
                    bencher.iter(|| reference_31fd598a89f0e67d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_52E965DB23E2CC23.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_52e965db23e2cc23(regime);
                    bencher.iter(|| rust_52e965db23e2cc23(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_52E965DB23E2CC23.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_52e965db23e2cc23(regime);
                    bencher.iter(|| reference_52e965db23e2cc23(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BFFC20F1CCD677B4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bffc20f1ccd677b4(regime);
                    bencher.iter(|| rust_bffc20f1ccd677b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BFFC20F1CCD677B4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bffc20f1ccd677b4(regime);
                    bencher.iter(|| reference_bffc20f1ccd677b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_37A0E4C6A0E7D053.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_37a0e4c6a0e7d053(regime);
                    bencher.iter(|| rust_37a0e4c6a0e7d053(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_37A0E4C6A0E7D053.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_37a0e4c6a0e7d053(regime);
                    bencher.iter(|| reference_37a0e4c6a0e7d053(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CDAB4BB8A008C95C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cdab4bb8a008c95c(regime);
                    bencher.iter(|| rust_cdab4bb8a008c95c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CDAB4BB8A008C95C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cdab4bb8a008c95c(regime);
                    bencher.iter(|| reference_cdab4bb8a008c95c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_645B9D65C4E37131.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_645b9d65c4e37131(regime);
                    bencher.iter(|| rust_645b9d65c4e37131(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_645B9D65C4E37131.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_645b9d65c4e37131(regime);
                    bencher.iter(|| reference_645b9d65c4e37131(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_138442A9900B5A23.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_138442a9900b5a23(regime);
                    bencher.iter(|| rust_138442a9900b5a23(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_138442A9900B5A23.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_138442a9900b5a23(regime);
                    bencher.iter(|| reference_138442a9900b5a23(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A54AA9189895EE9C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a54aa9189895ee9c(regime);
                    bencher.iter(|| rust_a54aa9189895ee9c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A54AA9189895EE9C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a54aa9189895ee9c(regime);
                    bencher.iter(|| reference_a54aa9189895ee9c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F711F6FC12BB1110.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f711f6fc12bb1110(regime);
                    bencher.iter(|| rust_f711f6fc12bb1110(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F711F6FC12BB1110.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f711f6fc12bb1110(regime);
                    bencher.iter(|| reference_f711f6fc12bb1110(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F6F2A3C97E482C73.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f6f2a3c97e482c73(regime);
                    bencher.iter(|| rust_f6f2a3c97e482c73(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F6F2A3C97E482C73.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f6f2a3c97e482c73(regime);
                    bencher.iter(|| reference_f6f2a3c97e482c73(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_25E66CDB0D52A690.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_25e66cdb0d52a690(regime);
                    bencher.iter(|| rust_25e66cdb0d52a690(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_25E66CDB0D52A690.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_25e66cdb0d52a690(regime);
                    bencher.iter(|| reference_25e66cdb0d52a690(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_52A8E3E0EBE943C2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_52a8e3e0ebe943c2(regime);
                    bencher.iter(|| rust_52a8e3e0ebe943c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_52A8E3E0EBE943C2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_52a8e3e0ebe943c2(regime);
                    bencher.iter(|| reference_52a8e3e0ebe943c2(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_AC7BEFF5A90F2B25 , REFERENCE_AC7BEFF5A90F2B25 , RUST_C75B0838DA922A78 , REFERENCE_C75B0838DA922A78 , RUST_006FA05B55108DB9 , REFERENCE_006FA05B55108DB9 , RUST_17D3CB654AF64B89 , REFERENCE_17D3CB654AF64B89 , RUST_51B8F62CD3759D0F , REFERENCE_51B8F62CD3759D0F , RUST_89FFF407FFA42E1D , REFERENCE_89FFF407FFA42E1D , RUST_48EAE3AF27A35082 , REFERENCE_48EAE3AF27A35082 , RUST_F30BBBC90D73750D , REFERENCE_F30BBBC90D73750D , RUST_63333D45A54CBCF6 , REFERENCE_63333D45A54CBCF6 , RUST_ACB73CC3CC197EA7 , REFERENCE_ACB73CC3CC197EA7 , RUST_2F5DF51166C2AC3B , REFERENCE_2F5DF51166C2AC3B , RUST_776643DE1851D07E , REFERENCE_776643DE1851D07E , RUST_F0A87F9524B1B89C , REFERENCE_F0A87F9524B1B89C , RUST_F919B5439E2CDD03 , REFERENCE_F919B5439E2CDD03 , RUST_2152AFA967B646DD , REFERENCE_2152AFA967B646DD , RUST_236102D8F0944873 , REFERENCE_236102D8F0944873 , RUST_400624C38D7F0C56 , REFERENCE_400624C38D7F0C56 , RUST_53DECFC0F5AE9C4E , REFERENCE_53DECFC0F5AE9C4E , RUST_F8563A64CE1062C7 , REFERENCE_F8563A64CE1062C7 , RUST_30D661C1060ED012 , REFERENCE_30D661C1060ED012 , RUST_31FD598A89F0E67D , REFERENCE_31FD598A89F0E67D , RUST_52E965DB23E2CC23 , REFERENCE_52E965DB23E2CC23 , RUST_BFFC20F1CCD677B4 , REFERENCE_BFFC20F1CCD677B4 , RUST_37A0E4C6A0E7D053 , REFERENCE_37A0E4C6A0E7D053 , RUST_CDAB4BB8A008C95C , REFERENCE_CDAB4BB8A008C95C , RUST_645B9D65C4E37131 , REFERENCE_645B9D65C4E37131 , RUST_138442A9900B5A23 , REFERENCE_138442A9900B5A23 , RUST_A54AA9189895EE9C , REFERENCE_A54AA9189895EE9C , RUST_F711F6FC12BB1110 , REFERENCE_F711F6FC12BB1110 , RUST_F6F2A3C97E482C73 , REFERENCE_F6F2A3C97E482C73 , RUST_25E66CDB0D52A690 , REFERENCE_25E66CDB0D52A690 , RUST_52A8E3E0EBE943C2 , REFERENCE_52A8E3E0EBE943C2] , } , } ,);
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
