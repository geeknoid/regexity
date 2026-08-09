//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_nested_repeat_ascii_anchored_001";
regexity::regex!(Native0, "^[a-z0-9]+(?:-[a-z0-9]+)*$", dialect = Go);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^[a-z0-9]+(?:-[a-z0-9]+)*$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "\\A[0-9]+(?:\\.[0-9a-zA-Z]+)*(?:-[0-9A-Za-z-]+(?:\\.[0-9A-Za-z-]+)*)?\\z",
    dialect = Go
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "\\A[0-9]+(?:\\.[0-9a-zA-Z]+)*(?:-[0-9A-Za-z-]+(?:\\.[0-9A-Za-z-]+)*)?\\z",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^[0-9]+(?:\\.[0-9]+)?$", dialect = Go);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^[0-9]+(?:\\.[0-9]+)?$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "^[0-9a-zA-Z]+=[0-9a-zA-Z]+(:[0-9a-zA-Z]+=[0-9a-zA-Z]+)*$",
    dialect = Go
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "^[0-9a-zA-Z]+=[0-9a-zA-Z]+(:[0-9a-zA-Z]+=[0-9a-zA-Z]+)*$",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "^(?:[A-Fa-f0-9]{0,4}:){1,7}[A-Fa-f0-9]{1,4}$",
    dialect = Go
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "^(?:[A-Fa-f0-9]{0,4}:){1,7}[A-Fa-f0-9]{1,4}$",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^[a-zA-Z]{2}(-[a-zA-Z]{2,8})?$", dialect = Go);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^[a-zA-Z]{2}(-[a-zA-Z]{2,8})?$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "^[0-9a-fA-F]{32}-(?:[0-9A-Za-z][0-9a-fA-F]{16})+$",
    dialect = Go
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "^[0-9a-fA-F]{32}-(?:[0-9A-Za-z][0-9a-fA-F]{16})+$",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "^(([a-zA-Z0-9]|[a-zA-Z0-9][a-zA-Z0-9\\-]*[a-zA-Z0-9])\\.)*([A-Za-z0-9]|[A-Za-z0-9][A-Za-z0-9\\-]*[A-Za-z0-9])$",
    dialect = Go
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "^(([a-zA-Z0-9]|[a-zA-Z0-9][a-zA-Z0-9\\-]*[a-zA-Z0-9])\\.)*([A-Za-z0-9]|[A-Za-z0-9][A-Za-z0-9\\-]*[A-Za-z0-9])$",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^([a-zA-Z0-9]+[-_])*[a-zA-Z0-9]+$", dialect = Go);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^([a-zA-Z0-9]+[-_])*[a-zA-Z0-9]+$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "^[ \\t]*(?:(?:>[ \\t]*)|(?:(?:[-+*]|[0-9]+[.)])[ \\t]+))*$",
    dialect = Go
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "^[ \\t]*(?:(?:>[ \\t]*)|(?:(?:[-+*]|[0-9]+[.)])[ \\t]+))*$",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "^[a-zA-Z0-9.!#$%&'*+-/=?^_`{|}~]*@[a-zA-Z0-9](?:[a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?(?:\\.[a-zA-Z0-9](?:[a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?)*$",
    dialect = Go
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "^[a-zA-Z0-9.!#$%&'*+-/=?^_`{|}~]*@[a-zA-Z0-9](?:[a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?(?:\\.[a-zA-Z0-9](?:[a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?)*$",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "^(@[a-z0-9-][a-z0-9-._]*/)?[a-z0-9-][a-z0-9-._]*$",
    dialect = Go
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "^(@[a-z0-9-][a-z0-9-._]*/)?[a-z0-9-][a-z0-9-._]*$",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "^(@[A-Za-z0-9-._]+/)?[A-Za-z0-9-._]+$",
    dialect = Go
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "^(@[A-Za-z0-9-._]+/)?[A-Za-z0-9-._]+$",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "\\A(?:(0|[1-9][0-9]*):)?[a-zA-Z0-9.+~]+(?:-[a-zA-Z0-9.+-~]+)?\\z",
    dialect = Go
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "\\A(?:(0|[1-9][0-9]*):)?[a-zA-Z0-9.+~]+(?:-[a-zA-Z0-9.+-~]+)?\\z",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "^v?([0-9]+)(\\.[0-9]+)?(\\.[0-9]+)?",
    dialect = Go
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "^v?([0-9]+)(\\.[0-9]+)?(\\.[0-9]+)?",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "^v?[0-9]+\\.[0-9]+\\.[0-9]+(?:-[0-9A-Za-z.-]+)?(?:\\+[0-9A-Za-z.-]+)?$",
    dialect = Go
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "^v?[0-9]+\\.[0-9]+\\.[0-9]+(?:-[0-9A-Za-z.-]+)?(?:\\+[0-9A-Za-z.-]+)?$",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "^@@ -(?P<beginOld>[0-9]+)(,(?P<endOld>[0-9]+))? \\+(?P<beginNew>[0-9]+)(,(?P<endNew>[0-9]+))? @@",
    dialect = Go
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "^@@ -(?P<beginOld>[0-9]+)(,(?P<endOld>[0-9]+))? \\+(?P<beginNew>[0-9]+)(,(?P<endNew>[0-9]+))? @@",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "^memos-instance-setting-[a-z0-9]+(?:-[a-z0-9]+)*\\.json$",
    dialect = Go
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "^memos-instance-setting-[a-z0-9]+(?:-[a-z0-9]+)*\\.json$",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "^memos-idp-[a-z0-9]+(?:-[a-z0-9]+)*\\.json$",
    dialect = Go
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "^memos-idp-[a-z0-9]+(?:-[a-z0-9]+)*\\.json$",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "^\\/[a-zA-Z0-9]{4}(\\/[a-zA-Z0-9]+)?(\\/[a-zA-Z0-9]+)?",
    dialect = Go
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "^\\/[a-zA-Z0-9]{4}(\\/[a-zA-Z0-9]+)?(\\/[a-zA-Z0-9]+)?",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "^@([a-zA-Z0-9_-]+\\.)*[a-zA-Z0-9_-]+$",
    dialect = Go
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "^@([a-zA-Z0-9_-]+\\.)*[a-zA-Z0-9_-]+$",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^\\/([\\x21-\\x7F]{0,510}\\/)?$", dialect = Go);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^\\/([\\x21-\\x7F]{0,510}\\/)?$", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^GET /(?:\\?([a-z0-9=&]+))? HTTP", dialect = Go);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^GET /(?:\\?([a-z0-9=&]+))? HTTP", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "^[a-z0-9]$|^([a-z0-9]+-?[a-z0-9]*)+[a-z0-9]$",
    dialect = Go
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "^[a-z0-9]$|^([a-z0-9]+-?[a-z0-9]*)+[a-z0-9]$",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "\\b[A-Z][A-Z0-9]{2,}(?:_[A-Z0-9]+)*\\b",
    dialect = Go
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "\\b[A-Z][A-Z0-9]{2,}(?:_[A-Z0-9]+)*\\b",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "\\b[a-z][a-z0-9_]*(?:\\.[a-z][a-z0-9_]{2,})+\\b",
    dialect = Go
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "\\b[a-z][a-z0-9_]*(?:\\.[a-z][a-z0-9_]{2,})+\\b",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "\\b[a-z][a-z0-9]*(?:_[a-z0-9]+)+\\b",
    dialect = Go
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "\\b[a-z][a-z0-9]*(?:_[a-z0-9]+)+\\b",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "(\\.[a-zA-Z0-9]{0,3}[a-zA-Z][a-zA-Z0-9]{0,3})*$",
    dialect = Go
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "(\\.[a-zA-Z0-9]{0,3}[a-zA-Z][a-zA-Z0-9]{0,3})*$",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
static ENTRIES: [support::Entry; 28usize] = [
    support::Entry {
        local: 0usize,
        index: 15717usize,
        id: "ab8b0cc4b70ffb78",
        pattern: "^[a-z0-9]+(?:-[a-z0-9]+)*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ollama/ollama/blob/f96e7aa0513b9973a0ccc71be414c2ecb9d65b1a/agent/skills.go#L77",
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
        index: 7103usize,
        id: "9d40be7e32dbf90c",
        pattern: "\\A[0-9]+(?:\\.[0-9a-zA-Z]+)*(?:-[0-9A-Za-z-]+(?:\\.[0-9A-Za-z-]+)*)?\\z",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/packages/rubygems/metadata.go",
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
        index: 16040usize,
        id: "7a7d4f798462b336",
        pattern: "^[0-9]+(?:\\.[0-9]+)?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/LIghtJUNction/api.lmm.best/blob/acee4f3aaaeb9acce0e9bef67608a9b524e3e408/apps/api-go/controller/topup.go#L615",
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
        index: 11117usize,
        id: "2aedfcbc57f13a1a",
        pattern: "^[0-9a-zA-Z]+=[0-9a-zA-Z]+(:[0-9a-zA-Z]+=[0-9a-zA-Z]+)*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/routers/web/repo/githttp.go",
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
        index: 9141usize,
        id: "c392afd5945c2ca8",
        pattern: "^(?:[A-Fa-f0-9]{0,4}:){1,7}[A-Fa-f0-9]{1,4}$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/vsphere/endpoint.go",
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
        index: 16487usize,
        id: "757bd84f810f19e4",
        pattern: "^[a-zA-Z]{2}(-[a-zA-Z]{2,8})?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/stoa-hq/stoa-plugins/blob/76739391780b2783f748390d0bbb1e83e0aa9a64/meilisearch/engine.go#L15",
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
        index: 16665usize,
        id: "1a2a0cfdbaf5dbcb",
        pattern: "^[0-9a-fA-F]{32}-(?:[0-9A-Za-z][0-9a-fA-F]{16})+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/nadiapetrovaramaswamy0001-backuparchive/tidb-backup/blob/943584af86310b53ae299585fe958c8a6072088d/br/pkg/stream/backupmetas/parser.go#L45",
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
        index: 8810usize,
        id: "6aa173efab563e72",
        pattern: "^(([a-zA-Z0-9]|[a-zA-Z0-9][a-zA-Z0-9\\-]*[a-zA-Z0-9])\\.)*([A-Za-z0-9]|[A-Za-z0-9][A-Za-z0-9\\-]*[A-Za-z0-9])$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/8bce1fbde9b512fecc259ea7ba5bcbcfd6097d40/serviceregistration/consul/consul_service_registration.go",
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
        index: 9843usize,
        id: "1b49fb32b1c9fe00",
        pattern: "^([a-zA-Z0-9]+[-_])*[a-zA-Z0-9]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/projectdiscovery/nuclei/blob/84b464e6bdc2e9e964d4be19b1a603b2483f79fb/pkg/templates/parser_config.go",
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
        index: 15618usize,
        id: "ee8744d65cdf3ce6",
        pattern: "^[ \\t]*(?:(?:>[ \\t]*)|(?:(?:[-+*]|[0-9]+[.)])[ \\t]+))*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/openclaw/openclaw/blob/265d34e54e94266ca69acb92991723d3aef53542/scripts/docs-i18n/masking.go#L17",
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
        index: 11501usize,
        id: "a2da1d4eb4808185",
        pattern: "^[a-zA-Z0-9.!#$%&'*+-/=?^_`{|}~]*@[a-zA-Z0-9](?:[a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?(?:\\.[a-zA-Z0-9](?:[a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?)*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/models/user/user.go",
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
        index: 9521usize,
        id: "cf18a0d3665d7a84",
        pattern: "^(@[a-z0-9-][a-z0-9-._]*/)?[a-z0-9-][a-z0-9-._]*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/packages/npm/creator.go",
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
        index: 9517usize,
        id: "3545b44862540fc4",
        pattern: "^(@[A-Za-z0-9-._]+/)?[A-Za-z0-9-._]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/aquasecurity/trivy/blob/dc3c56eed58ab21c7e08d26757c517bc946a86c5/pkg/dependency/parser/nodejs/packagejson/parse.go",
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
        index: 6988usize,
        id: "edaaf71c3224dc6e",
        pattern: "\\A(?:(0|[1-9][0-9]*):)?[a-zA-Z0-9.+~]+(?:-[a-zA-Z0-9.+-~]+)?\\z",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/packages/debian/metadata.go",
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
        index: 16708usize,
        id: "af43584548264644",
        pattern: "^v?([0-9]+)(\\.[0-9]+)?(\\.[0-9]+)?",
        engine: "Go regexp (RE2)",
        url: "https://github.com/open-telemetry/opentelemetry-go/blob/1ad6638a7422b85b1ff820cadab5092af39900fa/exporters/otlp/otlptrace/version_test.go#L16",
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
        index: 16451usize,
        id: "85e9900c7d10cf8f",
        pattern: "^v?[0-9]+\\.[0-9]+\\.[0-9]+(?:-[0-9A-Za-z.-]+)?(?:\\+[0-9A-Za-z.-]+)?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/larksuite/meegle-cli/blob/6d298abaddbd736b86777e2113fcfafecb409288/extension/platform/builder.go#L13",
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
        index: 10646usize,
        id: "3d4681f6a43ee099",
        pattern: "^@@ -(?P<beginOld>[0-9]+)(,(?P<endOld>[0-9]+))? \\+(?P<beginNew>[0-9]+)(,(?P<endNew>[0-9]+))? @@",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/git/diff.go",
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
        index: 16526usize,
        id: "3d6a2dbbdf8c1ee3",
        pattern: "^memos-instance-setting-[a-z0-9]+(?:-[a-z0-9]+)*\\.json$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/usememos/memos/blob/0e9e94e0e8758052ae8ee6cab4510a8266f1e32f/store/deployment_config.go#L33",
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
        index: 16525usize,
        id: "b252c07a72e9d08c",
        pattern: "^memos-idp-[a-z0-9]+(?:-[a-z0-9]+)*\\.json$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/usememos/memos/blob/0e9e94e0e8758052ae8ee6cab4510a8266f1e32f/store/deployment_config.go#L32",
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
        index: 11825usize,
        id: "a57eb39d5c85b43e",
        pattern: "^\\/[a-zA-Z0-9]{4}(\\/[a-zA-Z0-9]+)?(\\/[a-zA-Z0-9]+)?",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gohugoio/hugo/blob/a25af7facfc9de3f17bcd82a9268ded595f0adb4/cache/dynacache/dynacache.go",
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
        index: 10636usize,
        id: "e96ac188f7e0d1d8",
        pattern: "^@([a-zA-Z0-9_-]+\\.)*[a-zA-Z0-9_-]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/pkg/controlplane/apiserver/options/validation.go",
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
        index: 11813usize,
        id: "375023d6bc723732",
        pattern: "^\\/([\\x21-\\x7F]{0,510}\\/)?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/8bce1fbde9b512fecc259ea7ba5bcbcfd6097d40/builtin/logical/aws/path_roles.go",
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
        index: 10720usize,
        id: "b9718206c5fa35e3",
        pattern: "^GET /(?:\\?([a-z0-9=&]+))? HTTP",
        engine: "Go regexp (RE2)",
        url: "https://github.com/junegunn/fzf/blob/f7ae439ff5b2f8298716d39783a546db793b0625/src/server.go",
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
        index: 11453usize,
        id: "4d179cd7faad4146",
        pattern: "^[a-z0-9]$|^([a-z0-9]+-?[a-z0-9]*)+[a-z0-9]$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/caddyserver/caddy/blob/d6637934e866e34f5676210f8a409b139098f954/cmd/commands.go",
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
        index: 16691usize,
        id: "71e6c65ba3730f8d",
        pattern: "\\b[A-Z][A-Z0-9]{2,}(?:_[A-Z0-9]+)*\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/faridzy09/doc-analyzer/blob/fb0a7812101348915724e4da171cbeb438d0126b/prd-analyzer/internal/syncgap/contract.go#L69",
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
        index: 16692usize,
        id: "7839b5dac25502c6",
        pattern: "\\b[a-z][a-z0-9_]*(?:\\.[a-z][a-z0-9_]{2,})+\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/faridzy09/doc-analyzer/blob/fb0a7812101348915724e4da171cbeb438d0126b/prd-analyzer/internal/syncgap/contract.go#L70",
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
        index: 16689usize,
        id: "29f2739671e16800",
        pattern: "\\b[a-z][a-z0-9]*(?:_[a-z0-9]+)+\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/faridzy09/doc-analyzer/blob/fb0a7812101348915724e4da171cbeb438d0126b/prd-analyzer/internal/syncgap/contract.go#L67",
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
        index: 2625usize,
        id: "d95d5a72a4cda3ee",
        pattern: "(\\.[a-zA-Z0-9]{0,3}[a-zA-Z][a-zA-Z0-9]{0,3})*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/tailscale/tailscale/blob/af4b7b03633a5fe06e6fc274e27fc369007a0e66/feature/taildrop/taildrop.go",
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
];
mod measurements {
    use super::*;
    fn setup_rust_ab8b0cc4b70ffb78(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AB8B0CC4B70FFB78,
        GROUP_NAME,
        "count_rust_a_z0_9_a_ab8b0cc4b70ffb78"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ab8b0cc4b70ffb78)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ab8b0cc4b70ffb78)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ab8b0cc4b70ffb78)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ab8b0cc4b70ffb78)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ab8b0cc4b70ffb78)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ab8b0cc4b70ffb78)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ab8b0cc4b70ffb78)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ab8b0cc4b70ffb78)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ab8b0cc4b70ffb78)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ab8b0cc4b70ffb78)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ab8b0cc4b70ffb78)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ab8b0cc4b70ffb78)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ab8b0cc4b70ffb78)]
    fn rust_ab8b0cc4b70ffb78(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ab8b0cc4b70ffb78"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ab8b0cc4b70ffb78(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AB8B0CC4B70FFB78,
        GROUP_NAME,
        "count_rust_a_z0_9_a_ab8b0cc4b70ffb78"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ab8b0cc4b70ffb78)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ab8b0cc4b70ffb78)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ab8b0cc4b70ffb78)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ab8b0cc4b70ffb78)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ab8b0cc4b70ffb78)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ab8b0cc4b70ffb78)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ab8b0cc4b70ffb78)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ab8b0cc4b70ffb78)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ab8b0cc4b70ffb78)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ab8b0cc4b70ffb78)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ab8b0cc4b70ffb78)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ab8b0cc4b70ffb78)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ab8b0cc4b70ffb78)]
    fn reference_ab8b0cc4b70ffb78(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ab8b0cc4b70ffb78"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9d40be7e32dbf90c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9D40BE7E32DBF90C,
        GROUP_NAME,
        "count_rust_a_0_9_0_9d40be7e32dbf90c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9d40be7e32dbf90c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9d40be7e32dbf90c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9d40be7e32dbf90c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9d40be7e32dbf90c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9d40be7e32dbf90c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9d40be7e32dbf90c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9d40be7e32dbf90c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9d40be7e32dbf90c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9d40be7e32dbf90c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9d40be7e32dbf90c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9d40be7e32dbf90c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9d40be7e32dbf90c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9d40be7e32dbf90c)]
    fn rust_9d40be7e32dbf90c(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9d40be7e32dbf90c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9d40be7e32dbf90c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9D40BE7E32DBF90C,
        GROUP_NAME,
        "count_rust_a_0_9_0_9d40be7e32dbf90c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9d40be7e32dbf90c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9d40be7e32dbf90c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9d40be7e32dbf90c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9d40be7e32dbf90c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9d40be7e32dbf90c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9d40be7e32dbf90c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9d40be7e32dbf90c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9d40be7e32dbf90c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9d40be7e32dbf90c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9d40be7e32dbf90c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9d40be7e32dbf90c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9d40be7e32dbf90c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9d40be7e32dbf90c)]
    fn reference_9d40be7e32dbf90c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9d40be7e32dbf90c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7a7d4f798462b336(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7A7D4F798462B336,
        GROUP_NAME,
        "count_rust_0_9_0_9_7a7d4f798462b336"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7a7d4f798462b336)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7a7d4f798462b336)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7a7d4f798462b336)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7a7d4f798462b336)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7a7d4f798462b336)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7a7d4f798462b336)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7a7d4f798462b336)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7a7d4f798462b336)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7a7d4f798462b336)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7a7d4f798462b336)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7a7d4f798462b336)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7a7d4f798462b336)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7a7d4f798462b336)]
    fn rust_7a7d4f798462b336(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7a7d4f798462b336"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7a7d4f798462b336(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7A7D4F798462B336,
        GROUP_NAME,
        "count_rust_0_9_0_9_7a7d4f798462b336"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7a7d4f798462b336)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7a7d4f798462b336)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7a7d4f798462b336)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7a7d4f798462b336)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7a7d4f798462b336)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7a7d4f798462b336)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7a7d4f798462b336)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7a7d4f798462b336)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7a7d4f798462b336)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7a7d4f798462b336)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7a7d4f798462b336)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7a7d4f798462b336)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7a7d4f798462b336)]
    fn reference_7a7d4f798462b336(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7a7d4f798462b336"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2aedfcbc57f13a1a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2AEDFCBC57F13A1A,
        GROUP_NAME,
        "count_rust_0_9a_za_z_2aedfcbc57f13a1a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2aedfcbc57f13a1a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2aedfcbc57f13a1a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2aedfcbc57f13a1a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2aedfcbc57f13a1a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2aedfcbc57f13a1a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2aedfcbc57f13a1a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2aedfcbc57f13a1a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2aedfcbc57f13a1a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2aedfcbc57f13a1a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2aedfcbc57f13a1a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2aedfcbc57f13a1a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2aedfcbc57f13a1a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2aedfcbc57f13a1a)]
    fn rust_2aedfcbc57f13a1a(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2aedfcbc57f13a1a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2aedfcbc57f13a1a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2AEDFCBC57F13A1A,
        GROUP_NAME,
        "count_rust_0_9a_za_z_2aedfcbc57f13a1a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2aedfcbc57f13a1a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2aedfcbc57f13a1a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2aedfcbc57f13a1a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2aedfcbc57f13a1a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2aedfcbc57f13a1a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2aedfcbc57f13a1a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2aedfcbc57f13a1a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2aedfcbc57f13a1a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2aedfcbc57f13a1a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2aedfcbc57f13a1a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2aedfcbc57f13a1a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2aedfcbc57f13a1a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2aedfcbc57f13a1a)]
    fn reference_2aedfcbc57f13a1a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2aedfcbc57f13a1a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c392afd5945c2ca8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C392AFD5945C2CA8,
        GROUP_NAME,
        "count_rust_a_fa_f0_9_c392afd5945c2ca8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c392afd5945c2ca8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c392afd5945c2ca8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c392afd5945c2ca8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c392afd5945c2ca8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c392afd5945c2ca8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c392afd5945c2ca8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c392afd5945c2ca8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c392afd5945c2ca8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c392afd5945c2ca8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c392afd5945c2ca8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c392afd5945c2ca8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c392afd5945c2ca8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c392afd5945c2ca8)]
    fn rust_c392afd5945c2ca8(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c392afd5945c2ca8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c392afd5945c2ca8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C392AFD5945C2CA8,
        GROUP_NAME,
        "count_rust_a_fa_f0_9_c392afd5945c2ca8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c392afd5945c2ca8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c392afd5945c2ca8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c392afd5945c2ca8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c392afd5945c2ca8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c392afd5945c2ca8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c392afd5945c2ca8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c392afd5945c2ca8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c392afd5945c2ca8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c392afd5945c2ca8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c392afd5945c2ca8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c392afd5945c2ca8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c392afd5945c2ca8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c392afd5945c2ca8)]
    fn reference_c392afd5945c2ca8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c392afd5945c2ca8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_757bd84f810f19e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_757BD84F810F19E4,
        GROUP_NAME,
        "count_rust_a_za_z_2_757bd84f810f19e4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_757bd84f810f19e4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_757bd84f810f19e4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_757bd84f810f19e4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_757bd84f810f19e4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_757bd84f810f19e4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_757bd84f810f19e4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_757bd84f810f19e4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_757bd84f810f19e4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_757bd84f810f19e4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_757bd84f810f19e4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_757bd84f810f19e4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_757bd84f810f19e4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_757bd84f810f19e4)]
    fn rust_757bd84f810f19e4(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_757bd84f810f19e4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_757bd84f810f19e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_757BD84F810F19E4,
        GROUP_NAME,
        "count_rust_a_za_z_2_757bd84f810f19e4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_757bd84f810f19e4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_757bd84f810f19e4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_757bd84f810f19e4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_757bd84f810f19e4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_757bd84f810f19e4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_757bd84f810f19e4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_757bd84f810f19e4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_757bd84f810f19e4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_757bd84f810f19e4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_757bd84f810f19e4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_757bd84f810f19e4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_757bd84f810f19e4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_757bd84f810f19e4)]
    fn reference_757bd84f810f19e4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_757bd84f810f19e4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1a2a0cfdbaf5dbcb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1A2A0CFDBAF5DBCB,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_1a2a0cfdbaf5dbcb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1a2a0cfdbaf5dbcb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1a2a0cfdbaf5dbcb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1a2a0cfdbaf5dbcb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1a2a0cfdbaf5dbcb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1a2a0cfdbaf5dbcb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1a2a0cfdbaf5dbcb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1a2a0cfdbaf5dbcb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1a2a0cfdbaf5dbcb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1a2a0cfdbaf5dbcb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1a2a0cfdbaf5dbcb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1a2a0cfdbaf5dbcb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1a2a0cfdbaf5dbcb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1a2a0cfdbaf5dbcb)]
    fn rust_1a2a0cfdbaf5dbcb(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1a2a0cfdbaf5dbcb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1a2a0cfdbaf5dbcb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1A2A0CFDBAF5DBCB,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_1a2a0cfdbaf5dbcb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1a2a0cfdbaf5dbcb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1a2a0cfdbaf5dbcb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1a2a0cfdbaf5dbcb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1a2a0cfdbaf5dbcb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1a2a0cfdbaf5dbcb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1a2a0cfdbaf5dbcb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1a2a0cfdbaf5dbcb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1a2a0cfdbaf5dbcb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1a2a0cfdbaf5dbcb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1a2a0cfdbaf5dbcb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1a2a0cfdbaf5dbcb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1a2a0cfdbaf5dbcb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1a2a0cfdbaf5dbcb)]
    fn reference_1a2a0cfdbaf5dbcb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1a2a0cfdbaf5dbcb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6aa173efab563e72(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6AA173EFAB563E72,
        GROUP_NAME,
        "count_rust_a_za_z0_9_6aa173efab563e72"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6aa173efab563e72)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6aa173efab563e72)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6aa173efab563e72)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6aa173efab563e72)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6aa173efab563e72)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6aa173efab563e72)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6aa173efab563e72)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6aa173efab563e72)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6aa173efab563e72)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6aa173efab563e72)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6aa173efab563e72)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6aa173efab563e72)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6aa173efab563e72)]
    fn rust_6aa173efab563e72(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6aa173efab563e72"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6aa173efab563e72(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6AA173EFAB563E72,
        GROUP_NAME,
        "count_rust_a_za_z0_9_6aa173efab563e72"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6aa173efab563e72)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6aa173efab563e72)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6aa173efab563e72)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6aa173efab563e72)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6aa173efab563e72)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6aa173efab563e72)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6aa173efab563e72)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6aa173efab563e72)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6aa173efab563e72)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6aa173efab563e72)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6aa173efab563e72)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6aa173efab563e72)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6aa173efab563e72)]
    fn reference_6aa173efab563e72(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6aa173efab563e72"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1b49fb32b1c9fe00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1B49FB32B1C9FE00,
        GROUP_NAME,
        "count_rust_a_za_z0_9_1b49fb32b1c9fe00"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1b49fb32b1c9fe00)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1b49fb32b1c9fe00)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1b49fb32b1c9fe00)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1b49fb32b1c9fe00)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1b49fb32b1c9fe00)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1b49fb32b1c9fe00)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1b49fb32b1c9fe00)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1b49fb32b1c9fe00)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1b49fb32b1c9fe00)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1b49fb32b1c9fe00)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1b49fb32b1c9fe00)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1b49fb32b1c9fe00)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1b49fb32b1c9fe00)]
    fn rust_1b49fb32b1c9fe00(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1b49fb32b1c9fe00"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1b49fb32b1c9fe00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1B49FB32B1C9FE00,
        GROUP_NAME,
        "count_rust_a_za_z0_9_1b49fb32b1c9fe00"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1b49fb32b1c9fe00)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1b49fb32b1c9fe00)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1b49fb32b1c9fe00)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1b49fb32b1c9fe00)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1b49fb32b1c9fe00)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1b49fb32b1c9fe00)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1b49fb32b1c9fe00)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1b49fb32b1c9fe00)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1b49fb32b1c9fe00)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1b49fb32b1c9fe00)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1b49fb32b1c9fe00)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1b49fb32b1c9fe00)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1b49fb32b1c9fe00)]
    fn reference_1b49fb32b1c9fe00(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1b49fb32b1c9fe00"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ee8744d65cdf3ce6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EE8744D65CDF3CE6,
        GROUP_NAME,
        "count_rust_t_t_0_9_ee8744d65cdf3ce6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ee8744d65cdf3ce6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ee8744d65cdf3ce6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ee8744d65cdf3ce6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ee8744d65cdf3ce6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ee8744d65cdf3ce6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ee8744d65cdf3ce6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ee8744d65cdf3ce6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ee8744d65cdf3ce6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ee8744d65cdf3ce6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ee8744d65cdf3ce6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ee8744d65cdf3ce6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ee8744d65cdf3ce6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ee8744d65cdf3ce6)]
    fn rust_ee8744d65cdf3ce6(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ee8744d65cdf3ce6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ee8744d65cdf3ce6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EE8744D65CDF3CE6,
        GROUP_NAME,
        "count_rust_t_t_0_9_ee8744d65cdf3ce6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ee8744d65cdf3ce6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ee8744d65cdf3ce6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ee8744d65cdf3ce6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ee8744d65cdf3ce6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ee8744d65cdf3ce6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ee8744d65cdf3ce6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ee8744d65cdf3ce6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ee8744d65cdf3ce6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ee8744d65cdf3ce6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ee8744d65cdf3ce6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ee8744d65cdf3ce6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ee8744d65cdf3ce6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ee8744d65cdf3ce6)]
    fn reference_ee8744d65cdf3ce6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ee8744d65cdf3ce6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a2da1d4eb4808185(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A2DA1D4EB4808185,
        GROUP_NAME,
        "count_rust_a_za_z0_9_a2da1d4eb4808185"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a2da1d4eb4808185)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a2da1d4eb4808185)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a2da1d4eb4808185)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a2da1d4eb4808185)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a2da1d4eb4808185)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a2da1d4eb4808185)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a2da1d4eb4808185)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a2da1d4eb4808185)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a2da1d4eb4808185)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a2da1d4eb4808185)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a2da1d4eb4808185)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a2da1d4eb4808185)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a2da1d4eb4808185)]
    fn rust_a2da1d4eb4808185(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a2da1d4eb4808185"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a2da1d4eb4808185(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A2DA1D4EB4808185,
        GROUP_NAME,
        "count_rust_a_za_z0_9_a2da1d4eb4808185"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a2da1d4eb4808185)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a2da1d4eb4808185)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a2da1d4eb4808185)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a2da1d4eb4808185)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a2da1d4eb4808185)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a2da1d4eb4808185)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a2da1d4eb4808185)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a2da1d4eb4808185)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a2da1d4eb4808185)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a2da1d4eb4808185)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a2da1d4eb4808185)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a2da1d4eb4808185)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a2da1d4eb4808185)]
    fn reference_a2da1d4eb4808185(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a2da1d4eb4808185"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cf18a0d3665d7a84(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CF18A0D3665D7A84,
        GROUP_NAME,
        "count_rust_a_z0_9_a_cf18a0d3665d7a84"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cf18a0d3665d7a84)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cf18a0d3665d7a84)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cf18a0d3665d7a84)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cf18a0d3665d7a84)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cf18a0d3665d7a84)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cf18a0d3665d7a84)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cf18a0d3665d7a84)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cf18a0d3665d7a84)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cf18a0d3665d7a84)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cf18a0d3665d7a84)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cf18a0d3665d7a84)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cf18a0d3665d7a84)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cf18a0d3665d7a84)]
    fn rust_cf18a0d3665d7a84(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cf18a0d3665d7a84"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cf18a0d3665d7a84(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CF18A0D3665D7A84,
        GROUP_NAME,
        "count_rust_a_z0_9_a_cf18a0d3665d7a84"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cf18a0d3665d7a84)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cf18a0d3665d7a84)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cf18a0d3665d7a84)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cf18a0d3665d7a84)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cf18a0d3665d7a84)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cf18a0d3665d7a84)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cf18a0d3665d7a84)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cf18a0d3665d7a84)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cf18a0d3665d7a84)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cf18a0d3665d7a84)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cf18a0d3665d7a84)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cf18a0d3665d7a84)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cf18a0d3665d7a84)]
    fn reference_cf18a0d3665d7a84(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cf18a0d3665d7a84"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3545b44862540fc4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3545B44862540FC4,
        GROUP_NAME,
        "count_rust_a_za_z0_9_3545b44862540fc4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3545b44862540fc4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3545b44862540fc4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3545b44862540fc4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3545b44862540fc4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3545b44862540fc4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3545b44862540fc4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3545b44862540fc4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3545b44862540fc4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3545b44862540fc4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3545b44862540fc4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3545b44862540fc4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3545b44862540fc4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3545b44862540fc4)]
    fn rust_3545b44862540fc4(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3545b44862540fc4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3545b44862540fc4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3545B44862540FC4,
        GROUP_NAME,
        "count_rust_a_za_z0_9_3545b44862540fc4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3545b44862540fc4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3545b44862540fc4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3545b44862540fc4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3545b44862540fc4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3545b44862540fc4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3545b44862540fc4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3545b44862540fc4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3545b44862540fc4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3545b44862540fc4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3545b44862540fc4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3545b44862540fc4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3545b44862540fc4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3545b44862540fc4)]
    fn reference_3545b44862540fc4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3545b44862540fc4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_edaaf71c3224dc6e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EDAAF71C3224DC6E,
        GROUP_NAME,
        "count_rust_a_0_1_9_edaaf71c3224dc6e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_edaaf71c3224dc6e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_edaaf71c3224dc6e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_edaaf71c3224dc6e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_edaaf71c3224dc6e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_edaaf71c3224dc6e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_edaaf71c3224dc6e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_edaaf71c3224dc6e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_edaaf71c3224dc6e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_edaaf71c3224dc6e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_edaaf71c3224dc6e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_edaaf71c3224dc6e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_edaaf71c3224dc6e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_edaaf71c3224dc6e)]
    fn rust_edaaf71c3224dc6e(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_edaaf71c3224dc6e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_edaaf71c3224dc6e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EDAAF71C3224DC6E,
        GROUP_NAME,
        "count_rust_a_0_1_9_edaaf71c3224dc6e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_edaaf71c3224dc6e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_edaaf71c3224dc6e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_edaaf71c3224dc6e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_edaaf71c3224dc6e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_edaaf71c3224dc6e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_edaaf71c3224dc6e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_edaaf71c3224dc6e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_edaaf71c3224dc6e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_edaaf71c3224dc6e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_edaaf71c3224dc6e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_edaaf71c3224dc6e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_edaaf71c3224dc6e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_edaaf71c3224dc6e)]
    fn reference_edaaf71c3224dc6e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_edaaf71c3224dc6e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_af43584548264644(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AF43584548264644,
        GROUP_NAME,
        "count_rust_v_0_9_0_af43584548264644"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_af43584548264644)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_af43584548264644)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_af43584548264644)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_af43584548264644)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_af43584548264644)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_af43584548264644)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_af43584548264644)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_af43584548264644)]
    #[bench::space_run(args = (8usize), setup = setup_rust_af43584548264644)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_af43584548264644)]
    #[bench::alternating(args = (10usize), setup = setup_rust_af43584548264644)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_af43584548264644)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_af43584548264644)]
    fn rust_af43584548264644(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_af43584548264644"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_af43584548264644(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AF43584548264644,
        GROUP_NAME,
        "count_rust_v_0_9_0_af43584548264644"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_af43584548264644)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_af43584548264644)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_af43584548264644)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_af43584548264644)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_af43584548264644)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_af43584548264644)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_af43584548264644)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_af43584548264644)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_af43584548264644)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_af43584548264644)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_af43584548264644)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_af43584548264644)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_af43584548264644)]
    fn reference_af43584548264644(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_af43584548264644"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_85e9900c7d10cf8f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_85E9900C7D10CF8F,
        GROUP_NAME,
        "count_rust_v_0_9_0_85e9900c7d10cf8f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_85e9900c7d10cf8f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_85e9900c7d10cf8f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_85e9900c7d10cf8f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_85e9900c7d10cf8f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_85e9900c7d10cf8f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_85e9900c7d10cf8f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_85e9900c7d10cf8f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_85e9900c7d10cf8f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_85e9900c7d10cf8f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_85e9900c7d10cf8f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_85e9900c7d10cf8f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_85e9900c7d10cf8f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_85e9900c7d10cf8f)]
    fn rust_85e9900c7d10cf8f(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_85e9900c7d10cf8f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_85e9900c7d10cf8f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_85E9900C7D10CF8F,
        GROUP_NAME,
        "count_rust_v_0_9_0_85e9900c7d10cf8f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_85e9900c7d10cf8f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_85e9900c7d10cf8f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_85e9900c7d10cf8f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_85e9900c7d10cf8f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_85e9900c7d10cf8f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_85e9900c7d10cf8f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_85e9900c7d10cf8f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_85e9900c7d10cf8f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_85e9900c7d10cf8f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_85e9900c7d10cf8f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_85e9900c7d10cf8f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_85e9900c7d10cf8f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_85e9900c7d10cf8f)]
    fn reference_85e9900c7d10cf8f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_85e9900c7d10cf8f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3d4681f6a43ee099(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3D4681F6A43EE099,
        GROUP_NAME,
        "count_rust_p_beginold_0_9_3d4681f6a43ee099"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3d4681f6a43ee099)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3d4681f6a43ee099)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3d4681f6a43ee099)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3d4681f6a43ee099)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3d4681f6a43ee099)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3d4681f6a43ee099)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3d4681f6a43ee099)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3d4681f6a43ee099)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3d4681f6a43ee099)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3d4681f6a43ee099)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3d4681f6a43ee099)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3d4681f6a43ee099)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3d4681f6a43ee099)]
    fn rust_3d4681f6a43ee099(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3d4681f6a43ee099"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3d4681f6a43ee099(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3D4681F6A43EE099,
        GROUP_NAME,
        "count_rust_p_beginold_0_9_3d4681f6a43ee099"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3d4681f6a43ee099)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3d4681f6a43ee099)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3d4681f6a43ee099)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3d4681f6a43ee099)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3d4681f6a43ee099)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3d4681f6a43ee099)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3d4681f6a43ee099)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3d4681f6a43ee099)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3d4681f6a43ee099)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3d4681f6a43ee099)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3d4681f6a43ee099)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3d4681f6a43ee099)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3d4681f6a43ee099)]
    fn reference_3d4681f6a43ee099(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3d4681f6a43ee099"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3d6a2dbbdf8c1ee3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3D6A2DBBDF8C1EE3,
        GROUP_NAME,
        "count_rust_memos_instance_setting_a_3d6a2dbbdf8c1ee3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3d6a2dbbdf8c1ee3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3d6a2dbbdf8c1ee3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3d6a2dbbdf8c1ee3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3d6a2dbbdf8c1ee3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3d6a2dbbdf8c1ee3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3d6a2dbbdf8c1ee3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3d6a2dbbdf8c1ee3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3d6a2dbbdf8c1ee3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3d6a2dbbdf8c1ee3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3d6a2dbbdf8c1ee3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3d6a2dbbdf8c1ee3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3d6a2dbbdf8c1ee3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3d6a2dbbdf8c1ee3)]
    fn rust_3d6a2dbbdf8c1ee3(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3d6a2dbbdf8c1ee3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3d6a2dbbdf8c1ee3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3D6A2DBBDF8C1EE3,
        GROUP_NAME,
        "count_rust_memos_instance_setting_a_3d6a2dbbdf8c1ee3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3d6a2dbbdf8c1ee3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3d6a2dbbdf8c1ee3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3d6a2dbbdf8c1ee3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3d6a2dbbdf8c1ee3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3d6a2dbbdf8c1ee3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3d6a2dbbdf8c1ee3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3d6a2dbbdf8c1ee3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3d6a2dbbdf8c1ee3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3d6a2dbbdf8c1ee3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3d6a2dbbdf8c1ee3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3d6a2dbbdf8c1ee3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3d6a2dbbdf8c1ee3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3d6a2dbbdf8c1ee3)]
    fn reference_3d6a2dbbdf8c1ee3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3d6a2dbbdf8c1ee3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b252c07a72e9d08c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B252C07A72E9D08C,
        GROUP_NAME,
        "count_rust_memos_idp_a_z0_b252c07a72e9d08c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b252c07a72e9d08c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b252c07a72e9d08c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b252c07a72e9d08c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b252c07a72e9d08c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b252c07a72e9d08c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b252c07a72e9d08c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b252c07a72e9d08c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b252c07a72e9d08c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b252c07a72e9d08c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b252c07a72e9d08c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b252c07a72e9d08c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b252c07a72e9d08c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b252c07a72e9d08c)]
    fn rust_b252c07a72e9d08c(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b252c07a72e9d08c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b252c07a72e9d08c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B252C07A72E9D08C,
        GROUP_NAME,
        "count_rust_memos_idp_a_z0_b252c07a72e9d08c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b252c07a72e9d08c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b252c07a72e9d08c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b252c07a72e9d08c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b252c07a72e9d08c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b252c07a72e9d08c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b252c07a72e9d08c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b252c07a72e9d08c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b252c07a72e9d08c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b252c07a72e9d08c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b252c07a72e9d08c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b252c07a72e9d08c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b252c07a72e9d08c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b252c07a72e9d08c)]
    fn reference_b252c07a72e9d08c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b252c07a72e9d08c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a57eb39d5c85b43e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A57EB39D5C85B43E,
        GROUP_NAME,
        "count_rust_a_za_z0_9_a57eb39d5c85b43e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a57eb39d5c85b43e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a57eb39d5c85b43e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a57eb39d5c85b43e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a57eb39d5c85b43e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a57eb39d5c85b43e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a57eb39d5c85b43e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a57eb39d5c85b43e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a57eb39d5c85b43e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a57eb39d5c85b43e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a57eb39d5c85b43e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a57eb39d5c85b43e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a57eb39d5c85b43e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a57eb39d5c85b43e)]
    fn rust_a57eb39d5c85b43e(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a57eb39d5c85b43e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a57eb39d5c85b43e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A57EB39D5C85B43E,
        GROUP_NAME,
        "count_rust_a_za_z0_9_a57eb39d5c85b43e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a57eb39d5c85b43e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a57eb39d5c85b43e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a57eb39d5c85b43e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a57eb39d5c85b43e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a57eb39d5c85b43e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a57eb39d5c85b43e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a57eb39d5c85b43e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a57eb39d5c85b43e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a57eb39d5c85b43e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a57eb39d5c85b43e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a57eb39d5c85b43e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a57eb39d5c85b43e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a57eb39d5c85b43e)]
    fn reference_a57eb39d5c85b43e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a57eb39d5c85b43e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e96ac188f7e0d1d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E96AC188F7E0D1D8,
        GROUP_NAME,
        "count_rust_a_za_z0_9_e96ac188f7e0d1d8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e96ac188f7e0d1d8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e96ac188f7e0d1d8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e96ac188f7e0d1d8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e96ac188f7e0d1d8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e96ac188f7e0d1d8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e96ac188f7e0d1d8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e96ac188f7e0d1d8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e96ac188f7e0d1d8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e96ac188f7e0d1d8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e96ac188f7e0d1d8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e96ac188f7e0d1d8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e96ac188f7e0d1d8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e96ac188f7e0d1d8)]
    fn rust_e96ac188f7e0d1d8(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e96ac188f7e0d1d8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e96ac188f7e0d1d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E96AC188F7E0D1D8,
        GROUP_NAME,
        "count_rust_a_za_z0_9_e96ac188f7e0d1d8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e96ac188f7e0d1d8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e96ac188f7e0d1d8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e96ac188f7e0d1d8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e96ac188f7e0d1d8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e96ac188f7e0d1d8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e96ac188f7e0d1d8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e96ac188f7e0d1d8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e96ac188f7e0d1d8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e96ac188f7e0d1d8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e96ac188f7e0d1d8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e96ac188f7e0d1d8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e96ac188f7e0d1d8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e96ac188f7e0d1d8)]
    fn reference_e96ac188f7e0d1d8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e96ac188f7e0d1d8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_375023d6bc723732(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_375023D6BC723732,
        GROUP_NAME,
        "count_rust_x21_x7f_0_510_375023d6bc723732"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_375023d6bc723732)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_375023d6bc723732)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_375023d6bc723732)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_375023d6bc723732)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_375023d6bc723732)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_375023d6bc723732)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_375023d6bc723732)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_375023d6bc723732)]
    #[bench::space_run(args = (8usize), setup = setup_rust_375023d6bc723732)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_375023d6bc723732)]
    #[bench::alternating(args = (10usize), setup = setup_rust_375023d6bc723732)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_375023d6bc723732)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_375023d6bc723732)]
    fn rust_375023d6bc723732(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_375023d6bc723732"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_375023d6bc723732(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_375023D6BC723732,
        GROUP_NAME,
        "count_rust_x21_x7f_0_510_375023d6bc723732"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_375023d6bc723732)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_375023d6bc723732)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_375023d6bc723732)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_375023d6bc723732)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_375023d6bc723732)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_375023d6bc723732)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_375023d6bc723732)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_375023d6bc723732)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_375023d6bc723732)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_375023d6bc723732)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_375023d6bc723732)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_375023d6bc723732)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_375023d6bc723732)]
    fn reference_375023d6bc723732(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_375023d6bc723732"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b9718206c5fa35e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B9718206C5FA35E3,
        GROUP_NAME,
        "count_rust_get_a_z0_9_b9718206c5fa35e3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b9718206c5fa35e3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b9718206c5fa35e3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b9718206c5fa35e3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b9718206c5fa35e3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b9718206c5fa35e3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b9718206c5fa35e3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b9718206c5fa35e3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b9718206c5fa35e3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b9718206c5fa35e3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b9718206c5fa35e3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b9718206c5fa35e3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b9718206c5fa35e3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b9718206c5fa35e3)]
    fn rust_b9718206c5fa35e3(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b9718206c5fa35e3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b9718206c5fa35e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B9718206C5FA35E3,
        GROUP_NAME,
        "count_rust_get_a_z0_9_b9718206c5fa35e3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b9718206c5fa35e3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b9718206c5fa35e3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b9718206c5fa35e3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b9718206c5fa35e3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b9718206c5fa35e3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b9718206c5fa35e3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b9718206c5fa35e3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b9718206c5fa35e3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b9718206c5fa35e3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b9718206c5fa35e3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b9718206c5fa35e3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b9718206c5fa35e3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b9718206c5fa35e3)]
    fn reference_b9718206c5fa35e3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b9718206c5fa35e3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4d179cd7faad4146(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4D179CD7FAAD4146,
        GROUP_NAME,
        "count_rust_a_z0_9_a_4d179cd7faad4146"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4d179cd7faad4146)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4d179cd7faad4146)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4d179cd7faad4146)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4d179cd7faad4146)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4d179cd7faad4146)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4d179cd7faad4146)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4d179cd7faad4146)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4d179cd7faad4146)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4d179cd7faad4146)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4d179cd7faad4146)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4d179cd7faad4146)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4d179cd7faad4146)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4d179cd7faad4146)]
    fn rust_4d179cd7faad4146(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4d179cd7faad4146"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4d179cd7faad4146(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4D179CD7FAAD4146,
        GROUP_NAME,
        "count_rust_a_z0_9_a_4d179cd7faad4146"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4d179cd7faad4146)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4d179cd7faad4146)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4d179cd7faad4146)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4d179cd7faad4146)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4d179cd7faad4146)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4d179cd7faad4146)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4d179cd7faad4146)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4d179cd7faad4146)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4d179cd7faad4146)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4d179cd7faad4146)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4d179cd7faad4146)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4d179cd7faad4146)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4d179cd7faad4146)]
    fn reference_4d179cd7faad4146(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4d179cd7faad4146"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_71e6c65ba3730f8d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_71E6C65BA3730F8D,
        GROUP_NAME,
        "count_rust_b_a_z_a_71e6c65ba3730f8d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_71e6c65ba3730f8d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_71e6c65ba3730f8d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_71e6c65ba3730f8d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_71e6c65ba3730f8d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_71e6c65ba3730f8d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_71e6c65ba3730f8d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_71e6c65ba3730f8d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_71e6c65ba3730f8d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_71e6c65ba3730f8d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_71e6c65ba3730f8d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_71e6c65ba3730f8d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_71e6c65ba3730f8d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_71e6c65ba3730f8d)]
    fn rust_71e6c65ba3730f8d(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_71e6c65ba3730f8d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_71e6c65ba3730f8d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_71E6C65BA3730F8D,
        GROUP_NAME,
        "count_rust_b_a_z_a_71e6c65ba3730f8d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_71e6c65ba3730f8d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_71e6c65ba3730f8d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_71e6c65ba3730f8d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_71e6c65ba3730f8d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_71e6c65ba3730f8d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_71e6c65ba3730f8d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_71e6c65ba3730f8d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_71e6c65ba3730f8d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_71e6c65ba3730f8d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_71e6c65ba3730f8d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_71e6c65ba3730f8d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_71e6c65ba3730f8d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_71e6c65ba3730f8d)]
    fn reference_71e6c65ba3730f8d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_71e6c65ba3730f8d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7839b5dac25502c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7839B5DAC25502C6,
        GROUP_NAME,
        "count_rust_b_a_z_a_7839b5dac25502c6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7839b5dac25502c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7839b5dac25502c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7839b5dac25502c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7839b5dac25502c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7839b5dac25502c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7839b5dac25502c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7839b5dac25502c6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7839b5dac25502c6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7839b5dac25502c6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7839b5dac25502c6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7839b5dac25502c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7839b5dac25502c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7839b5dac25502c6)]
    fn rust_7839b5dac25502c6(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7839b5dac25502c6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7839b5dac25502c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7839B5DAC25502C6,
        GROUP_NAME,
        "count_rust_b_a_z_a_7839b5dac25502c6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7839b5dac25502c6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7839b5dac25502c6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7839b5dac25502c6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7839b5dac25502c6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7839b5dac25502c6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7839b5dac25502c6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7839b5dac25502c6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7839b5dac25502c6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7839b5dac25502c6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7839b5dac25502c6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7839b5dac25502c6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7839b5dac25502c6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7839b5dac25502c6)]
    fn reference_7839b5dac25502c6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7839b5dac25502c6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_29f2739671e16800(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_29F2739671E16800,
        GROUP_NAME,
        "count_rust_b_a_z_a_29f2739671e16800"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_29f2739671e16800)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_29f2739671e16800)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_29f2739671e16800)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_29f2739671e16800)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_29f2739671e16800)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_29f2739671e16800)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_29f2739671e16800)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_29f2739671e16800)]
    #[bench::space_run(args = (8usize), setup = setup_rust_29f2739671e16800)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_29f2739671e16800)]
    #[bench::alternating(args = (10usize), setup = setup_rust_29f2739671e16800)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_29f2739671e16800)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_29f2739671e16800)]
    fn rust_29f2739671e16800(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_29f2739671e16800"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_29f2739671e16800(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_29F2739671E16800,
        GROUP_NAME,
        "count_rust_b_a_z_a_29f2739671e16800"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_29f2739671e16800)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_29f2739671e16800)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_29f2739671e16800)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_29f2739671e16800)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_29f2739671e16800)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_29f2739671e16800)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_29f2739671e16800)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_29f2739671e16800)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_29f2739671e16800)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_29f2739671e16800)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_29f2739671e16800)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_29f2739671e16800)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_29f2739671e16800)]
    fn reference_29f2739671e16800(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_29f2739671e16800"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d95d5a72a4cda3ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D95D5A72A4CDA3EE,
        GROUP_NAME,
        "count_rust_a_za_z0_9_d95d5a72a4cda3ee"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d95d5a72a4cda3ee)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d95d5a72a4cda3ee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d95d5a72a4cda3ee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d95d5a72a4cda3ee)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d95d5a72a4cda3ee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d95d5a72a4cda3ee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d95d5a72a4cda3ee)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d95d5a72a4cda3ee)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d95d5a72a4cda3ee)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d95d5a72a4cda3ee)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d95d5a72a4cda3ee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d95d5a72a4cda3ee)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d95d5a72a4cda3ee)]
    fn rust_d95d5a72a4cda3ee(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d95d5a72a4cda3ee"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d95d5a72a4cda3ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D95D5A72A4CDA3EE,
        GROUP_NAME,
        "count_rust_a_za_z0_9_d95d5a72a4cda3ee"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d95d5a72a4cda3ee)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d95d5a72a4cda3ee)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d95d5a72a4cda3ee)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d95d5a72a4cda3ee)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d95d5a72a4cda3ee)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d95d5a72a4cda3ee)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d95d5a72a4cda3ee)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d95d5a72a4cda3ee)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d95d5a72a4cda3ee)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d95d5a72a4cda3ee)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d95d5a72a4cda3ee)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d95d5a72a4cda3ee)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d95d5a72a4cda3ee)]
    fn reference_d95d5a72a4cda3ee(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d95d5a72a4cda3ee"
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
                criterion::BenchmarkId::new(RUST_AB8B0CC4B70FFB78.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ab8b0cc4b70ffb78(regime);
                    bencher.iter(|| rust_ab8b0cc4b70ffb78(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AB8B0CC4B70FFB78.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ab8b0cc4b70ffb78(regime);
                    bencher.iter(|| reference_ab8b0cc4b70ffb78(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9D40BE7E32DBF90C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9d40be7e32dbf90c(regime);
                    bencher.iter(|| rust_9d40be7e32dbf90c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9D40BE7E32DBF90C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9d40be7e32dbf90c(regime);
                    bencher.iter(|| reference_9d40be7e32dbf90c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7A7D4F798462B336.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7a7d4f798462b336(regime);
                    bencher.iter(|| rust_7a7d4f798462b336(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7A7D4F798462B336.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7a7d4f798462b336(regime);
                    bencher.iter(|| reference_7a7d4f798462b336(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2AEDFCBC57F13A1A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2aedfcbc57f13a1a(regime);
                    bencher.iter(|| rust_2aedfcbc57f13a1a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2AEDFCBC57F13A1A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2aedfcbc57f13a1a(regime);
                    bencher.iter(|| reference_2aedfcbc57f13a1a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C392AFD5945C2CA8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c392afd5945c2ca8(regime);
                    bencher.iter(|| rust_c392afd5945c2ca8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C392AFD5945C2CA8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c392afd5945c2ca8(regime);
                    bencher.iter(|| reference_c392afd5945c2ca8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_757BD84F810F19E4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_757bd84f810f19e4(regime);
                    bencher.iter(|| rust_757bd84f810f19e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_757BD84F810F19E4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_757bd84f810f19e4(regime);
                    bencher.iter(|| reference_757bd84f810f19e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1A2A0CFDBAF5DBCB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1a2a0cfdbaf5dbcb(regime);
                    bencher.iter(|| rust_1a2a0cfdbaf5dbcb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1A2A0CFDBAF5DBCB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1a2a0cfdbaf5dbcb(regime);
                    bencher.iter(|| reference_1a2a0cfdbaf5dbcb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6AA173EFAB563E72.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6aa173efab563e72(regime);
                    bencher.iter(|| rust_6aa173efab563e72(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6AA173EFAB563E72.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6aa173efab563e72(regime);
                    bencher.iter(|| reference_6aa173efab563e72(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1B49FB32B1C9FE00.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1b49fb32b1c9fe00(regime);
                    bencher.iter(|| rust_1b49fb32b1c9fe00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1B49FB32B1C9FE00.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1b49fb32b1c9fe00(regime);
                    bencher.iter(|| reference_1b49fb32b1c9fe00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EE8744D65CDF3CE6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ee8744d65cdf3ce6(regime);
                    bencher.iter(|| rust_ee8744d65cdf3ce6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EE8744D65CDF3CE6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ee8744d65cdf3ce6(regime);
                    bencher.iter(|| reference_ee8744d65cdf3ce6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A2DA1D4EB4808185.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a2da1d4eb4808185(regime);
                    bencher.iter(|| rust_a2da1d4eb4808185(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A2DA1D4EB4808185.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a2da1d4eb4808185(regime);
                    bencher.iter(|| reference_a2da1d4eb4808185(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CF18A0D3665D7A84.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cf18a0d3665d7a84(regime);
                    bencher.iter(|| rust_cf18a0d3665d7a84(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CF18A0D3665D7A84.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cf18a0d3665d7a84(regime);
                    bencher.iter(|| reference_cf18a0d3665d7a84(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3545B44862540FC4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3545b44862540fc4(regime);
                    bencher.iter(|| rust_3545b44862540fc4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3545B44862540FC4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3545b44862540fc4(regime);
                    bencher.iter(|| reference_3545b44862540fc4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EDAAF71C3224DC6E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_edaaf71c3224dc6e(regime);
                    bencher.iter(|| rust_edaaf71c3224dc6e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EDAAF71C3224DC6E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_edaaf71c3224dc6e(regime);
                    bencher.iter(|| reference_edaaf71c3224dc6e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AF43584548264644.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_af43584548264644(regime);
                    bencher.iter(|| rust_af43584548264644(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AF43584548264644.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_af43584548264644(regime);
                    bencher.iter(|| reference_af43584548264644(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_85E9900C7D10CF8F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_85e9900c7d10cf8f(regime);
                    bencher.iter(|| rust_85e9900c7d10cf8f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_85E9900C7D10CF8F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_85e9900c7d10cf8f(regime);
                    bencher.iter(|| reference_85e9900c7d10cf8f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3D4681F6A43EE099.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3d4681f6a43ee099(regime);
                    bencher.iter(|| rust_3d4681f6a43ee099(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3D4681F6A43EE099.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3d4681f6a43ee099(regime);
                    bencher.iter(|| reference_3d4681f6a43ee099(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3D6A2DBBDF8C1EE3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3d6a2dbbdf8c1ee3(regime);
                    bencher.iter(|| rust_3d6a2dbbdf8c1ee3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3D6A2DBBDF8C1EE3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3d6a2dbbdf8c1ee3(regime);
                    bencher.iter(|| reference_3d6a2dbbdf8c1ee3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B252C07A72E9D08C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b252c07a72e9d08c(regime);
                    bencher.iter(|| rust_b252c07a72e9d08c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B252C07A72E9D08C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b252c07a72e9d08c(regime);
                    bencher.iter(|| reference_b252c07a72e9d08c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A57EB39D5C85B43E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a57eb39d5c85b43e(regime);
                    bencher.iter(|| rust_a57eb39d5c85b43e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A57EB39D5C85B43E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a57eb39d5c85b43e(regime);
                    bencher.iter(|| reference_a57eb39d5c85b43e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E96AC188F7E0D1D8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e96ac188f7e0d1d8(regime);
                    bencher.iter(|| rust_e96ac188f7e0d1d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E96AC188F7E0D1D8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e96ac188f7e0d1d8(regime);
                    bencher.iter(|| reference_e96ac188f7e0d1d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_375023D6BC723732.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_375023d6bc723732(regime);
                    bencher.iter(|| rust_375023d6bc723732(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_375023D6BC723732.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_375023d6bc723732(regime);
                    bencher.iter(|| reference_375023d6bc723732(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B9718206C5FA35E3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b9718206c5fa35e3(regime);
                    bencher.iter(|| rust_b9718206c5fa35e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B9718206C5FA35E3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b9718206c5fa35e3(regime);
                    bencher.iter(|| reference_b9718206c5fa35e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4D179CD7FAAD4146.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4d179cd7faad4146(regime);
                    bencher.iter(|| rust_4d179cd7faad4146(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4D179CD7FAAD4146.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4d179cd7faad4146(regime);
                    bencher.iter(|| reference_4d179cd7faad4146(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_71E6C65BA3730F8D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_71e6c65ba3730f8d(regime);
                    bencher.iter(|| rust_71e6c65ba3730f8d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_71E6C65BA3730F8D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_71e6c65ba3730f8d(regime);
                    bencher.iter(|| reference_71e6c65ba3730f8d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7839B5DAC25502C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7839b5dac25502c6(regime);
                    bencher.iter(|| rust_7839b5dac25502c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7839B5DAC25502C6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7839b5dac25502c6(regime);
                    bencher.iter(|| reference_7839b5dac25502c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_29F2739671E16800.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_29f2739671e16800(regime);
                    bencher.iter(|| rust_29f2739671e16800(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_29F2739671E16800.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_29f2739671e16800(regime);
                    bencher.iter(|| reference_29f2739671e16800(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D95D5A72A4CDA3EE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d95d5a72a4cda3ee(regime);
                    bencher.iter(|| rust_d95d5a72a4cda3ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D95D5A72A4CDA3EE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d95d5a72a4cda3ee(regime);
                    bencher.iter(|| reference_d95d5a72a4cda3ee(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_AB8B0CC4B70FFB78 , REFERENCE_AB8B0CC4B70FFB78 , RUST_9D40BE7E32DBF90C , REFERENCE_9D40BE7E32DBF90C , RUST_7A7D4F798462B336 , REFERENCE_7A7D4F798462B336 , RUST_2AEDFCBC57F13A1A , REFERENCE_2AEDFCBC57F13A1A , RUST_C392AFD5945C2CA8 , REFERENCE_C392AFD5945C2CA8 , RUST_757BD84F810F19E4 , REFERENCE_757BD84F810F19E4 , RUST_1A2A0CFDBAF5DBCB , REFERENCE_1A2A0CFDBAF5DBCB , RUST_6AA173EFAB563E72 , REFERENCE_6AA173EFAB563E72 , RUST_1B49FB32B1C9FE00 , REFERENCE_1B49FB32B1C9FE00 , RUST_EE8744D65CDF3CE6 , REFERENCE_EE8744D65CDF3CE6 , RUST_A2DA1D4EB4808185 , REFERENCE_A2DA1D4EB4808185 , RUST_CF18A0D3665D7A84 , REFERENCE_CF18A0D3665D7A84 , RUST_3545B44862540FC4 , REFERENCE_3545B44862540FC4 , RUST_EDAAF71C3224DC6E , REFERENCE_EDAAF71C3224DC6E , RUST_AF43584548264644 , REFERENCE_AF43584548264644 , RUST_85E9900C7D10CF8F , REFERENCE_85E9900C7D10CF8F , RUST_3D4681F6A43EE099 , REFERENCE_3D4681F6A43EE099 , RUST_3D6A2DBBDF8C1EE3 , REFERENCE_3D6A2DBBDF8C1EE3 , RUST_B252C07A72E9D08C , REFERENCE_B252C07A72E9D08C , RUST_A57EB39D5C85B43E , REFERENCE_A57EB39D5C85B43E , RUST_E96AC188F7E0D1D8 , REFERENCE_E96AC188F7E0D1D8 , RUST_375023D6BC723732 , REFERENCE_375023D6BC723732 , RUST_B9718206C5FA35E3 , REFERENCE_B9718206C5FA35E3 , RUST_4D179CD7FAAD4146 , REFERENCE_4D179CD7FAAD4146 , RUST_71E6C65BA3730F8D , REFERENCE_71E6C65BA3730F8D , RUST_7839B5DAC25502C6 , REFERENCE_7839B5DAC25502C6 , RUST_29F2739671E16800 , REFERENCE_29F2739671E16800 , RUST_D95D5A72A4CDA3EE , REFERENCE_D95D5A72A4CDA3EE] , } , } ,);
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
