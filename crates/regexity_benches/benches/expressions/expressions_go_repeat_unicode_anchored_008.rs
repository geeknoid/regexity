//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_repeat_unicode_anchored_008";
regexity::regex!(Native0, "^Pages\\s+(\\w+):\\s*(\\d+)\\.", dialect = Go);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^Pages\\s+(\\w+):\\s*(\\d+)\\.", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^nameserver\\s+([^\\s]*)", dialect = Go);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^nameserver\\s+([^\\s]*)", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^LU WWN Device Id:\\s+(.*)$", dialect = Go);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^LU WWN Device Id:\\s+(.*)$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^\\|\\s+", dialect = Go);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^\\|\\s+", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^slave\\d+", dialect = Go);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^slave\\d+", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^/k8s/clusters/[^/]+", dialect = Go);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^/k8s/clusters/[^/]+", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^v[\\d.]+", dialect = Go);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^v[\\d.]+", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "^/sys/storage/raft/snapshot-auto/config/[^/]+$",
    dialect = Go
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "^/sys/storage/raft/snapshot-auto/config/[^/]+$",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^/sys/internal/inspect/router/.+$", dialect = Go);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^/sys/internal/inspect/router/.+$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^/sys/leases/revoke-prefix/.+$", dialect = Go);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^/sys/leases/revoke-prefix/.+$", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^virtio\\d+$", dialect = Go);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^virtio\\d+$", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^/sys/leases/revoke-force/.+$", dialect = Go);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^/sys/leases/revoke-force/.+$", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "^/sys/config/oauth-resource-server/id/[^/]+$",
    dialect = Go
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "^/sys/config/oauth-resource-server/id/[^/]+$",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^/sys/plugins/catalog/[^/]+$", dialect = Go);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^/sys/plugins/catalog/[^/]+$", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^/sys/audit/.+$", dialect = Go);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^/sys/audit/.+$", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^/sys/plugins/catalog/[\\w-]+$", dialect = Go);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^/sys/plugins/catalog/[\\w-]+$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^/sys/config/ui/headers/.+$", dialect = Go);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^/sys/config/ui/headers/.+$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "^/sys/config/oauth-resource-server/[^/]+$",
    dialect = Go
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "^/sys/config/oauth-resource-server/[^/]+$",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^session\\d+$", dialect = Go);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^session\\d+$", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^/sys/revoke-prefix/.+$", dialect = Go);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^/sys/revoke-prefix/.+$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^\\+[\\d\\s\\-().]+$", dialect = Go);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^\\+[\\d\\s\\-().]+$", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "^/sys/config/auditing/request-headers/.+$",
    dialect = Go
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "^/sys/config/auditing/request-headers/.+$",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^/sys/auth/.+$", dialect = Go);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^/sys/auth/.+$", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^/sys/revoke-force/.+$", dialect = Go);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^/sys/revoke-force/.+$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^#\\s+[A-Z]", dialect = Go);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^#\\s+[A-Z]", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^HTTP/[\\d.]+\\s+2\\d{2}", dialect = Go);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^HTTP/[\\d.]+\\s+2\\d{2}", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "^Request passed into \\w+\\.?\\s*", dialect = Go);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^Request passed into \\w+\\.?\\s*", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^\\[\\s+\\{", dialect = Go);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^\\[\\s+\\{", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^/sys/mounts/auth/.+/tune$", dialect = Go);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^/sys/mounts/auth/.+/tune$", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^/sys/auth/.+/tune$", dialect = Go);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^/sys/auth/.+/tune$", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^gistfile\\d+\\.txt$", dialect = Go);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^gistfile\\d+\\.txt$", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^\"[^\"]+\"$", dialect = Go);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^\"[^\"]+\"$", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 16323usize,
        id: "61b164660f211193",
        pattern: "^Pages\\s+(\\w+):\\s*(\\d+)\\.",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ruohki/xysat-go/blob/3c99a0d2568058fd6f337737485122d6befded28/internal/sysinfo/sysinfo.go#L1305",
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
        index: 12727usize,
        id: "915d79e5e4bba7fb",
        pattern: "^nameserver\\s+([^\\s]*)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/k3s-io/k3s/blob/33c19246e5c14cac5a4d839b2b8d5773f7173f46/pkg/agent/config/config.go",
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
        index: 10792usize,
        id: "860f96c66ef1fa72",
        pattern: "^LU WWN Device Id:\\s+(.*)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/smart/smart.go",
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
        index: 15950usize,
        id: "1d34fa23f6542175",
        pattern: "^\\|\\s+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/github/gh-aw/blob/99923727a1aedcab02b5862f5984670054ac04a7/pkg/linters/doc_sync_test.go#L21",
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
        index: 12849usize,
        id: "6ded566dc652fbc5",
        pattern: "^slave\\d+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/redis/redis.go",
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
        index: 16145usize,
        id: "737ca133b83dc4ad",
        pattern: "^/k8s/clusters/[^/]+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kerringtonwells/rancher/blob/1a21d7b790a3644cb203f3dec2ef273c7d1d6ce3/pkg/api/steve/aggregation/aggregation.go#L22",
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
        index: 12924usize,
        id: "7a6641ca722a2a80",
        pattern: "^v[\\d.]+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/temporalio/temporal/blob/30e0884ac084ecb923b717c3f3f446f72d615e4d/tools/common/schema/updatetask.go",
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
        index: 10488usize,
        id: "02dc7738d18ae50c",
        pattern: "^/sys/storage/raft/snapshot-auto/config/[^/]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/8bce1fbde9b512fecc259ea7ba5bcbcfd6097d40/api/sudo_paths.go",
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
        index: 10474usize,
        id: "03d9ab9679f943b8",
        pattern: "^/sys/internal/inspect/router/.+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/8bce1fbde9b512fecc259ea7ba5bcbcfd6097d40/api/sudo_paths.go",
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
        index: 10477usize,
        id: "2e69de5800bbd0f7",
        pattern: "^/sys/leases/revoke-prefix/.+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/8bce1fbde9b512fecc259ea7ba5bcbcfd6097d40/api/sudo_paths.go",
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
        index: 16128usize,
        id: "44c3a49b0a3efe8d",
        pattern: "^virtio\\d+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/liken-sh/liken/blob/f2098f5535d8172c927f74bfe7ff36b7ebbbe479/init/diskpaths.go#L43",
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
        index: 10476usize,
        id: "49a85855b548cc2e",
        pattern: "^/sys/leases/revoke-force/.+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/8bce1fbde9b512fecc259ea7ba5bcbcfd6097d40/api/sudo_paths.go",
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
        index: 10471usize,
        id: "67d850f109ef0bc8",
        pattern: "^/sys/config/oauth-resource-server/id/[^/]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/8bce1fbde9b512fecc259ea7ba5bcbcfd6097d40/api/sudo_paths.go",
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
        index: 10481usize,
        id: "69c379154f70f31b",
        pattern: "^/sys/plugins/catalog/[^/]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/8bce1fbde9b512fecc259ea7ba5bcbcfd6097d40/api/sudo_paths.go",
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
        index: 10466usize,
        id: "8335fbc052cc3145",
        pattern: "^/sys/audit/.+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/8bce1fbde9b512fecc259ea7ba5bcbcfd6097d40/api/sudo_paths.go",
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
        index: 10479usize,
        id: "9de342fa9f94c376",
        pattern: "^/sys/plugins/catalog/[\\w-]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/8bce1fbde9b512fecc259ea7ba5bcbcfd6097d40/api/sudo_paths.go",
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
        index: 10472usize,
        id: "9fc539ecbd76dd86",
        pattern: "^/sys/config/ui/headers/.+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/8bce1fbde9b512fecc259ea7ba5bcbcfd6097d40/api/sudo_paths.go",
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
        index: 10470usize,
        id: "a7348b5107280a2a",
        pattern: "^/sys/config/oauth-resource-server/[^/]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/8bce1fbde9b512fecc259ea7ba5bcbcfd6097d40/api/sudo_paths.go",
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
        index: 16130usize,
        id: "ae1b9820412890cc",
        pattern: "^session\\d+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/liken-sh/liken/blob/f2098f5535d8172c927f74bfe7ff36b7ebbbe479/init/diskpaths.go#L58",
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
        index: 10486usize,
        id: "ae58429fcdfb768f",
        pattern: "^/sys/revoke-prefix/.+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/8bce1fbde9b512fecc259ea7ba5bcbcfd6097d40/api/sudo_paths.go",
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
        index: 11769usize,
        id: "ba8b50aca50ea582",
        pattern: "^\\+[\\d\\s\\-().]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ory/kratos/blob/b86338da04a040247a07f46100a86dcfb3875909/cmd/migrate/normalize_phone_handler.go",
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
        index: 10469usize,
        id: "c2e60db0093c4369",
        pattern: "^/sys/config/auditing/request-headers/.+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/8bce1fbde9b512fecc259ea7ba5bcbcfd6097d40/api/sudo_paths.go",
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
        index: 10467usize,
        id: "eb63ccb905900b80",
        pattern: "^/sys/auth/.+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/8bce1fbde9b512fecc259ea7ba5bcbcfd6097d40/api/sudo_paths.go",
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
        index: 10485usize,
        id: "f73cedee9c5d7106",
        pattern: "^/sys/revoke-force/.+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/8bce1fbde9b512fecc259ea7ba5bcbcfd6097d40/api/sudo_paths.go",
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
        index: 16565usize,
        id: "459e9b27bfa2593a",
        pattern: "^#\\s+[A-Z]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/TencentBlueKing/blueking-dbm/blob/7d0aa32bbc1512879f81e6166edcfcf540495fb7/dbm-services/common/db-event-consumer/pkg/model/mysql_slow_log_extractor.go#L29",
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
        index: 10735usize,
        id: "6fa9def42969e78d",
        pattern: "^HTTP/[\\d.]+\\s+2\\d{2}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/rclone/rclone/blob/8869a848f2290681a44f681ce57e3754876a4a8f/backend/webdav/api/types.go",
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
        index: 16201usize,
        id: "746f9813e643a9f6",
        pattern: "^Request passed into \\w+\\.?\\s*",
        engine: "Go regexp (RE2)",
        url: "https://github.com/buildbuddy-io/buildbuddy/blob/35ee418e2a4074c9337407d4c440af106d2f28f4/enterprise/server/mcp/mcptoolgen/main.go#L46",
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
        index: 16216usize,
        id: "b54df7f1c63765b7",
        pattern: "^\\[\\s+\\{",
        engine: "Go regexp (RE2)",
        url: "https://github.com/saltonzhang/Trade/blob/fd7068319ba4991a6f0c6200dc96850d2edd1e2a/kernel/engine_analysis.go#L24",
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
        index: 10478usize,
        id: "0fd75fd4731f475c",
        pattern: "^/sys/mounts/auth/.+/tune$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/8bce1fbde9b512fecc259ea7ba5bcbcfd6097d40/api/sudo_paths.go",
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
        index: 10468usize,
        id: "469be9c9e7274c31",
        pattern: "^/sys/auth/.+/tune$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/8bce1fbde9b512fecc259ea7ba5bcbcfd6097d40/api/sudo_paths.go",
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
        index: 12531usize,
        id: "7b959d4dcaf312bf",
        pattern: "^gistfile\\d+\\.txt$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/cli/cli/blob/cc831722b71c3fc1603e6473bd1d9da27c0605e5/pkg/cmd/gist/create/create.go",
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
        index: 8629usize,
        id: "7d8bfd8e888e3e08",
        pattern: "^\"[^\"]+\"$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/minio/minio/blob/7aac2a2c5b7c882e68c1ce017d8256be2feea27f/internal/event/target/postgresql.go",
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
    fn setup_rust_61b164660f211193(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_61B164660F211193,
        GROUP_NAME,
        "count_rust_pages_s_w_s_61b164660f211193"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_61b164660f211193)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_61b164660f211193)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_61b164660f211193)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_61b164660f211193)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_61b164660f211193)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_61b164660f211193)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_61b164660f211193)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_61b164660f211193)]
    #[bench::space_run(args = (8usize), setup = setup_rust_61b164660f211193)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_61b164660f211193)]
    #[bench::alternating(args = (10usize), setup = setup_rust_61b164660f211193)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_61b164660f211193)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_61b164660f211193)]
    fn rust_61b164660f211193(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_61b164660f211193"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_61b164660f211193(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_61B164660F211193,
        GROUP_NAME,
        "count_rust_pages_s_w_s_61b164660f211193"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_61b164660f211193)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_61b164660f211193)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_61b164660f211193)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_61b164660f211193)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_61b164660f211193)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_61b164660f211193)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_61b164660f211193)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_61b164660f211193)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_61b164660f211193)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_61b164660f211193)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_61b164660f211193)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_61b164660f211193)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_61b164660f211193)]
    fn reference_61b164660f211193(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_61b164660f211193"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_915d79e5e4bba7fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_915D79E5E4BBA7FB,
        GROUP_NAME,
        "count_rust_nameserver_s_s_915d79e5e4bba7fb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_915d79e5e4bba7fb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_915d79e5e4bba7fb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_915d79e5e4bba7fb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_915d79e5e4bba7fb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_915d79e5e4bba7fb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_915d79e5e4bba7fb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_915d79e5e4bba7fb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_915d79e5e4bba7fb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_915d79e5e4bba7fb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_915d79e5e4bba7fb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_915d79e5e4bba7fb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_915d79e5e4bba7fb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_915d79e5e4bba7fb)]
    fn rust_915d79e5e4bba7fb(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_915d79e5e4bba7fb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_915d79e5e4bba7fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_915D79E5E4BBA7FB,
        GROUP_NAME,
        "count_rust_nameserver_s_s_915d79e5e4bba7fb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_915d79e5e4bba7fb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_915d79e5e4bba7fb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_915d79e5e4bba7fb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_915d79e5e4bba7fb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_915d79e5e4bba7fb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_915d79e5e4bba7fb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_915d79e5e4bba7fb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_915d79e5e4bba7fb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_915d79e5e4bba7fb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_915d79e5e4bba7fb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_915d79e5e4bba7fb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_915d79e5e4bba7fb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_915d79e5e4bba7fb)]
    fn reference_915d79e5e4bba7fb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_915d79e5e4bba7fb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_860f96c66ef1fa72(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_860F96C66EF1FA72,
        GROUP_NAME,
        "count_rust_lu_wwn_device_id_860f96c66ef1fa72"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_860f96c66ef1fa72)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_860f96c66ef1fa72)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_860f96c66ef1fa72)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_860f96c66ef1fa72)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_860f96c66ef1fa72)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_860f96c66ef1fa72)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_860f96c66ef1fa72)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_860f96c66ef1fa72)]
    #[bench::space_run(args = (8usize), setup = setup_rust_860f96c66ef1fa72)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_860f96c66ef1fa72)]
    #[bench::alternating(args = (10usize), setup = setup_rust_860f96c66ef1fa72)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_860f96c66ef1fa72)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_860f96c66ef1fa72)]
    fn rust_860f96c66ef1fa72(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_860f96c66ef1fa72"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_860f96c66ef1fa72(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_860F96C66EF1FA72,
        GROUP_NAME,
        "count_rust_lu_wwn_device_id_860f96c66ef1fa72"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_860f96c66ef1fa72)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_860f96c66ef1fa72)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_860f96c66ef1fa72)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_860f96c66ef1fa72)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_860f96c66ef1fa72)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_860f96c66ef1fa72)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_860f96c66ef1fa72)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_860f96c66ef1fa72)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_860f96c66ef1fa72)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_860f96c66ef1fa72)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_860f96c66ef1fa72)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_860f96c66ef1fa72)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_860f96c66ef1fa72)]
    fn reference_860f96c66ef1fa72(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_860f96c66ef1fa72"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1d34fa23f6542175(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1D34FA23F6542175, GROUP_NAME, "count_rust_s_1d34fa23f6542175")]
    #[bench::empty(args = (0usize), setup = setup_rust_1d34fa23f6542175)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1d34fa23f6542175)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1d34fa23f6542175)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1d34fa23f6542175)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1d34fa23f6542175)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1d34fa23f6542175)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1d34fa23f6542175)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1d34fa23f6542175)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1d34fa23f6542175)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1d34fa23f6542175)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1d34fa23f6542175)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1d34fa23f6542175)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1d34fa23f6542175)]
    fn rust_1d34fa23f6542175(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1d34fa23f6542175"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1d34fa23f6542175(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1D34FA23F6542175,
        GROUP_NAME,
        "count_rust_s_1d34fa23f6542175"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1d34fa23f6542175)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1d34fa23f6542175)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1d34fa23f6542175)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1d34fa23f6542175)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1d34fa23f6542175)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1d34fa23f6542175)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1d34fa23f6542175)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1d34fa23f6542175)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1d34fa23f6542175)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1d34fa23f6542175)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1d34fa23f6542175)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1d34fa23f6542175)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1d34fa23f6542175)]
    fn reference_1d34fa23f6542175(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1d34fa23f6542175"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6ded566dc652fbc5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6DED566DC652FBC5,
        GROUP_NAME,
        "count_rust_slave_d_6ded566dc652fbc5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6ded566dc652fbc5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6ded566dc652fbc5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6ded566dc652fbc5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6ded566dc652fbc5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6ded566dc652fbc5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6ded566dc652fbc5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6ded566dc652fbc5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6ded566dc652fbc5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6ded566dc652fbc5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6ded566dc652fbc5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6ded566dc652fbc5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6ded566dc652fbc5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6ded566dc652fbc5)]
    fn rust_6ded566dc652fbc5(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6ded566dc652fbc5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6ded566dc652fbc5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6DED566DC652FBC5,
        GROUP_NAME,
        "count_rust_slave_d_6ded566dc652fbc5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6ded566dc652fbc5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6ded566dc652fbc5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6ded566dc652fbc5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6ded566dc652fbc5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6ded566dc652fbc5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6ded566dc652fbc5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6ded566dc652fbc5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6ded566dc652fbc5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6ded566dc652fbc5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6ded566dc652fbc5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6ded566dc652fbc5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6ded566dc652fbc5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6ded566dc652fbc5)]
    fn reference_6ded566dc652fbc5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6ded566dc652fbc5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_737ca133b83dc4ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_737CA133B83DC4AD,
        GROUP_NAME,
        "count_rust_k8s_clusters_737ca133b83dc4ad"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_737ca133b83dc4ad)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_737ca133b83dc4ad)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_737ca133b83dc4ad)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_737ca133b83dc4ad)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_737ca133b83dc4ad)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_737ca133b83dc4ad)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_737ca133b83dc4ad)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_737ca133b83dc4ad)]
    #[bench::space_run(args = (8usize), setup = setup_rust_737ca133b83dc4ad)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_737ca133b83dc4ad)]
    #[bench::alternating(args = (10usize), setup = setup_rust_737ca133b83dc4ad)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_737ca133b83dc4ad)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_737ca133b83dc4ad)]
    fn rust_737ca133b83dc4ad(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_737ca133b83dc4ad"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_737ca133b83dc4ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_737CA133B83DC4AD,
        GROUP_NAME,
        "count_rust_k8s_clusters_737ca133b83dc4ad"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_737ca133b83dc4ad)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_737ca133b83dc4ad)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_737ca133b83dc4ad)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_737ca133b83dc4ad)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_737ca133b83dc4ad)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_737ca133b83dc4ad)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_737ca133b83dc4ad)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_737ca133b83dc4ad)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_737ca133b83dc4ad)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_737ca133b83dc4ad)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_737ca133b83dc4ad)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_737ca133b83dc4ad)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_737ca133b83dc4ad)]
    fn reference_737ca133b83dc4ad(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_737ca133b83dc4ad"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7a6641ca722a2a80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7A6641CA722A2A80, GROUP_NAME, "count_rust_v_d_7a6641ca722a2a80")]
    #[bench::empty(args = (0usize), setup = setup_rust_7a6641ca722a2a80)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7a6641ca722a2a80)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7a6641ca722a2a80)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7a6641ca722a2a80)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7a6641ca722a2a80)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7a6641ca722a2a80)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7a6641ca722a2a80)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7a6641ca722a2a80)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7a6641ca722a2a80)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7a6641ca722a2a80)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7a6641ca722a2a80)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7a6641ca722a2a80)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7a6641ca722a2a80)]
    fn rust_7a6641ca722a2a80(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7a6641ca722a2a80"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7a6641ca722a2a80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7A6641CA722A2A80,
        GROUP_NAME,
        "count_rust_v_d_7a6641ca722a2a80"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7a6641ca722a2a80)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7a6641ca722a2a80)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7a6641ca722a2a80)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7a6641ca722a2a80)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7a6641ca722a2a80)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7a6641ca722a2a80)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7a6641ca722a2a80)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7a6641ca722a2a80)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7a6641ca722a2a80)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7a6641ca722a2a80)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7a6641ca722a2a80)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7a6641ca722a2a80)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7a6641ca722a2a80)]
    fn reference_7a6641ca722a2a80(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7a6641ca722a2a80"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_02dc7738d18ae50c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_02DC7738D18AE50C,
        GROUP_NAME,
        "count_rust_sys_storage_raft_snapshot_02dc7738d18ae50c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_02dc7738d18ae50c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_02dc7738d18ae50c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_02dc7738d18ae50c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_02dc7738d18ae50c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_02dc7738d18ae50c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_02dc7738d18ae50c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_02dc7738d18ae50c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_02dc7738d18ae50c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_02dc7738d18ae50c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_02dc7738d18ae50c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_02dc7738d18ae50c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_02dc7738d18ae50c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_02dc7738d18ae50c)]
    fn rust_02dc7738d18ae50c(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_02dc7738d18ae50c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_02dc7738d18ae50c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_02DC7738D18AE50C,
        GROUP_NAME,
        "count_rust_sys_storage_raft_snapshot_02dc7738d18ae50c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_02dc7738d18ae50c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_02dc7738d18ae50c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_02dc7738d18ae50c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_02dc7738d18ae50c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_02dc7738d18ae50c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_02dc7738d18ae50c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_02dc7738d18ae50c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_02dc7738d18ae50c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_02dc7738d18ae50c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_02dc7738d18ae50c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_02dc7738d18ae50c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_02dc7738d18ae50c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_02dc7738d18ae50c)]
    fn reference_02dc7738d18ae50c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_02dc7738d18ae50c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_03d9ab9679f943b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_03D9AB9679F943B8,
        GROUP_NAME,
        "count_rust_sys_internal_inspect_router_03d9ab9679f943b8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_03d9ab9679f943b8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_03d9ab9679f943b8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_03d9ab9679f943b8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_03d9ab9679f943b8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_03d9ab9679f943b8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_03d9ab9679f943b8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_03d9ab9679f943b8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_03d9ab9679f943b8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_03d9ab9679f943b8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_03d9ab9679f943b8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_03d9ab9679f943b8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_03d9ab9679f943b8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_03d9ab9679f943b8)]
    fn rust_03d9ab9679f943b8(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_03d9ab9679f943b8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_03d9ab9679f943b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_03D9AB9679F943B8,
        GROUP_NAME,
        "count_rust_sys_internal_inspect_router_03d9ab9679f943b8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_03d9ab9679f943b8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_03d9ab9679f943b8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_03d9ab9679f943b8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_03d9ab9679f943b8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_03d9ab9679f943b8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_03d9ab9679f943b8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_03d9ab9679f943b8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_03d9ab9679f943b8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_03d9ab9679f943b8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_03d9ab9679f943b8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_03d9ab9679f943b8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_03d9ab9679f943b8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_03d9ab9679f943b8)]
    fn reference_03d9ab9679f943b8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_03d9ab9679f943b8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2e69de5800bbd0f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2E69DE5800BBD0F7,
        GROUP_NAME,
        "count_rust_sys_leases_revoke_prefix_2e69de5800bbd0f7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2e69de5800bbd0f7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2e69de5800bbd0f7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2e69de5800bbd0f7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2e69de5800bbd0f7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2e69de5800bbd0f7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2e69de5800bbd0f7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2e69de5800bbd0f7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2e69de5800bbd0f7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2e69de5800bbd0f7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2e69de5800bbd0f7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2e69de5800bbd0f7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2e69de5800bbd0f7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2e69de5800bbd0f7)]
    fn rust_2e69de5800bbd0f7(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2e69de5800bbd0f7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2e69de5800bbd0f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2E69DE5800BBD0F7,
        GROUP_NAME,
        "count_rust_sys_leases_revoke_prefix_2e69de5800bbd0f7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2e69de5800bbd0f7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2e69de5800bbd0f7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2e69de5800bbd0f7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2e69de5800bbd0f7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2e69de5800bbd0f7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2e69de5800bbd0f7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2e69de5800bbd0f7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2e69de5800bbd0f7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2e69de5800bbd0f7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2e69de5800bbd0f7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2e69de5800bbd0f7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2e69de5800bbd0f7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2e69de5800bbd0f7)]
    fn reference_2e69de5800bbd0f7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2e69de5800bbd0f7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_44c3a49b0a3efe8d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_44C3A49B0A3EFE8D,
        GROUP_NAME,
        "count_rust_virtio_d_44c3a49b0a3efe8d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_44c3a49b0a3efe8d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_44c3a49b0a3efe8d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_44c3a49b0a3efe8d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_44c3a49b0a3efe8d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_44c3a49b0a3efe8d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_44c3a49b0a3efe8d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_44c3a49b0a3efe8d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_44c3a49b0a3efe8d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_44c3a49b0a3efe8d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_44c3a49b0a3efe8d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_44c3a49b0a3efe8d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_44c3a49b0a3efe8d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_44c3a49b0a3efe8d)]
    fn rust_44c3a49b0a3efe8d(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_44c3a49b0a3efe8d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_44c3a49b0a3efe8d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_44C3A49B0A3EFE8D,
        GROUP_NAME,
        "count_rust_virtio_d_44c3a49b0a3efe8d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_44c3a49b0a3efe8d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_44c3a49b0a3efe8d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_44c3a49b0a3efe8d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_44c3a49b0a3efe8d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_44c3a49b0a3efe8d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_44c3a49b0a3efe8d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_44c3a49b0a3efe8d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_44c3a49b0a3efe8d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_44c3a49b0a3efe8d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_44c3a49b0a3efe8d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_44c3a49b0a3efe8d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_44c3a49b0a3efe8d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_44c3a49b0a3efe8d)]
    fn reference_44c3a49b0a3efe8d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_44c3a49b0a3efe8d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_49a85855b548cc2e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_49A85855B548CC2E,
        GROUP_NAME,
        "count_rust_sys_leases_revoke_force_49a85855b548cc2e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_49a85855b548cc2e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_49a85855b548cc2e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_49a85855b548cc2e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_49a85855b548cc2e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_49a85855b548cc2e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_49a85855b548cc2e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_49a85855b548cc2e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_49a85855b548cc2e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_49a85855b548cc2e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_49a85855b548cc2e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_49a85855b548cc2e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_49a85855b548cc2e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_49a85855b548cc2e)]
    fn rust_49a85855b548cc2e(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_49a85855b548cc2e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_49a85855b548cc2e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_49A85855B548CC2E,
        GROUP_NAME,
        "count_rust_sys_leases_revoke_force_49a85855b548cc2e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_49a85855b548cc2e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_49a85855b548cc2e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_49a85855b548cc2e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_49a85855b548cc2e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_49a85855b548cc2e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_49a85855b548cc2e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_49a85855b548cc2e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_49a85855b548cc2e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_49a85855b548cc2e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_49a85855b548cc2e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_49a85855b548cc2e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_49a85855b548cc2e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_49a85855b548cc2e)]
    fn reference_49a85855b548cc2e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_49a85855b548cc2e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_67d850f109ef0bc8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_67D850F109EF0BC8,
        GROUP_NAME,
        "count_rust_sys_config_oauth_resource_67d850f109ef0bc8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_67d850f109ef0bc8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_67d850f109ef0bc8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_67d850f109ef0bc8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_67d850f109ef0bc8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_67d850f109ef0bc8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_67d850f109ef0bc8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_67d850f109ef0bc8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_67d850f109ef0bc8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_67d850f109ef0bc8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_67d850f109ef0bc8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_67d850f109ef0bc8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_67d850f109ef0bc8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_67d850f109ef0bc8)]
    fn rust_67d850f109ef0bc8(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_67d850f109ef0bc8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_67d850f109ef0bc8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_67D850F109EF0BC8,
        GROUP_NAME,
        "count_rust_sys_config_oauth_resource_67d850f109ef0bc8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_67d850f109ef0bc8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_67d850f109ef0bc8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_67d850f109ef0bc8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_67d850f109ef0bc8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_67d850f109ef0bc8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_67d850f109ef0bc8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_67d850f109ef0bc8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_67d850f109ef0bc8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_67d850f109ef0bc8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_67d850f109ef0bc8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_67d850f109ef0bc8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_67d850f109ef0bc8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_67d850f109ef0bc8)]
    fn reference_67d850f109ef0bc8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_67d850f109ef0bc8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_69c379154f70f31b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_69C379154F70F31B,
        GROUP_NAME,
        "count_rust_sys_plugins_catalog_69c379154f70f31b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_69c379154f70f31b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_69c379154f70f31b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_69c379154f70f31b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_69c379154f70f31b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_69c379154f70f31b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_69c379154f70f31b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_69c379154f70f31b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_69c379154f70f31b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_69c379154f70f31b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_69c379154f70f31b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_69c379154f70f31b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_69c379154f70f31b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_69c379154f70f31b)]
    fn rust_69c379154f70f31b(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_69c379154f70f31b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_69c379154f70f31b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_69C379154F70F31B,
        GROUP_NAME,
        "count_rust_sys_plugins_catalog_69c379154f70f31b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_69c379154f70f31b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_69c379154f70f31b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_69c379154f70f31b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_69c379154f70f31b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_69c379154f70f31b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_69c379154f70f31b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_69c379154f70f31b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_69c379154f70f31b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_69c379154f70f31b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_69c379154f70f31b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_69c379154f70f31b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_69c379154f70f31b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_69c379154f70f31b)]
    fn reference_69c379154f70f31b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_69c379154f70f31b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8335fbc052cc3145(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8335FBC052CC3145,
        GROUP_NAME,
        "count_rust_sys_audit_8335fbc052cc3145"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8335fbc052cc3145)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8335fbc052cc3145)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8335fbc052cc3145)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8335fbc052cc3145)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8335fbc052cc3145)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8335fbc052cc3145)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8335fbc052cc3145)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8335fbc052cc3145)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8335fbc052cc3145)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8335fbc052cc3145)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8335fbc052cc3145)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8335fbc052cc3145)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8335fbc052cc3145)]
    fn rust_8335fbc052cc3145(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8335fbc052cc3145"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8335fbc052cc3145(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8335FBC052CC3145,
        GROUP_NAME,
        "count_rust_sys_audit_8335fbc052cc3145"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8335fbc052cc3145)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8335fbc052cc3145)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8335fbc052cc3145)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8335fbc052cc3145)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8335fbc052cc3145)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8335fbc052cc3145)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8335fbc052cc3145)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8335fbc052cc3145)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8335fbc052cc3145)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8335fbc052cc3145)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8335fbc052cc3145)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8335fbc052cc3145)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8335fbc052cc3145)]
    fn reference_8335fbc052cc3145(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8335fbc052cc3145"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9de342fa9f94c376(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9DE342FA9F94C376,
        GROUP_NAME,
        "count_rust_sys_plugins_catalog_w_9de342fa9f94c376"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9de342fa9f94c376)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9de342fa9f94c376)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9de342fa9f94c376)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9de342fa9f94c376)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9de342fa9f94c376)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9de342fa9f94c376)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9de342fa9f94c376)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9de342fa9f94c376)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9de342fa9f94c376)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9de342fa9f94c376)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9de342fa9f94c376)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9de342fa9f94c376)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9de342fa9f94c376)]
    fn rust_9de342fa9f94c376(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9de342fa9f94c376"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9de342fa9f94c376(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9DE342FA9F94C376,
        GROUP_NAME,
        "count_rust_sys_plugins_catalog_w_9de342fa9f94c376"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9de342fa9f94c376)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9de342fa9f94c376)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9de342fa9f94c376)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9de342fa9f94c376)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9de342fa9f94c376)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9de342fa9f94c376)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9de342fa9f94c376)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9de342fa9f94c376)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9de342fa9f94c376)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9de342fa9f94c376)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9de342fa9f94c376)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9de342fa9f94c376)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9de342fa9f94c376)]
    fn reference_9de342fa9f94c376(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9de342fa9f94c376"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9fc539ecbd76dd86(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9FC539ECBD76DD86,
        GROUP_NAME,
        "count_rust_sys_config_ui_headers_9fc539ecbd76dd86"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9fc539ecbd76dd86)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9fc539ecbd76dd86)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9fc539ecbd76dd86)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9fc539ecbd76dd86)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9fc539ecbd76dd86)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9fc539ecbd76dd86)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9fc539ecbd76dd86)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9fc539ecbd76dd86)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9fc539ecbd76dd86)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9fc539ecbd76dd86)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9fc539ecbd76dd86)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9fc539ecbd76dd86)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9fc539ecbd76dd86)]
    fn rust_9fc539ecbd76dd86(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9fc539ecbd76dd86"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9fc539ecbd76dd86(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9FC539ECBD76DD86,
        GROUP_NAME,
        "count_rust_sys_config_ui_headers_9fc539ecbd76dd86"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9fc539ecbd76dd86)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9fc539ecbd76dd86)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9fc539ecbd76dd86)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9fc539ecbd76dd86)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9fc539ecbd76dd86)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9fc539ecbd76dd86)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9fc539ecbd76dd86)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9fc539ecbd76dd86)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9fc539ecbd76dd86)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9fc539ecbd76dd86)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9fc539ecbd76dd86)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9fc539ecbd76dd86)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9fc539ecbd76dd86)]
    fn reference_9fc539ecbd76dd86(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9fc539ecbd76dd86"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a7348b5107280a2a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A7348B5107280A2A,
        GROUP_NAME,
        "count_rust_sys_config_oauth_resource_a7348b5107280a2a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a7348b5107280a2a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a7348b5107280a2a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a7348b5107280a2a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a7348b5107280a2a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a7348b5107280a2a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a7348b5107280a2a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a7348b5107280a2a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a7348b5107280a2a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a7348b5107280a2a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a7348b5107280a2a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a7348b5107280a2a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a7348b5107280a2a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a7348b5107280a2a)]
    fn rust_a7348b5107280a2a(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a7348b5107280a2a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a7348b5107280a2a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A7348B5107280A2A,
        GROUP_NAME,
        "count_rust_sys_config_oauth_resource_a7348b5107280a2a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a7348b5107280a2a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a7348b5107280a2a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a7348b5107280a2a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a7348b5107280a2a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a7348b5107280a2a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a7348b5107280a2a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a7348b5107280a2a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a7348b5107280a2a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a7348b5107280a2a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a7348b5107280a2a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a7348b5107280a2a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a7348b5107280a2a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a7348b5107280a2a)]
    fn reference_a7348b5107280a2a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a7348b5107280a2a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ae1b9820412890cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AE1B9820412890CC,
        GROUP_NAME,
        "count_rust_session_d_ae1b9820412890cc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ae1b9820412890cc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ae1b9820412890cc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ae1b9820412890cc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ae1b9820412890cc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ae1b9820412890cc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ae1b9820412890cc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ae1b9820412890cc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ae1b9820412890cc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ae1b9820412890cc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ae1b9820412890cc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ae1b9820412890cc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ae1b9820412890cc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ae1b9820412890cc)]
    fn rust_ae1b9820412890cc(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ae1b9820412890cc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ae1b9820412890cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AE1B9820412890CC,
        GROUP_NAME,
        "count_rust_session_d_ae1b9820412890cc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ae1b9820412890cc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ae1b9820412890cc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ae1b9820412890cc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ae1b9820412890cc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ae1b9820412890cc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ae1b9820412890cc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ae1b9820412890cc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ae1b9820412890cc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ae1b9820412890cc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ae1b9820412890cc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ae1b9820412890cc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ae1b9820412890cc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ae1b9820412890cc)]
    fn reference_ae1b9820412890cc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ae1b9820412890cc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ae58429fcdfb768f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AE58429FCDFB768F,
        GROUP_NAME,
        "count_rust_sys_revoke_prefix_ae58429fcdfb768f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ae58429fcdfb768f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ae58429fcdfb768f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ae58429fcdfb768f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ae58429fcdfb768f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ae58429fcdfb768f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ae58429fcdfb768f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ae58429fcdfb768f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ae58429fcdfb768f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ae58429fcdfb768f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ae58429fcdfb768f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ae58429fcdfb768f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ae58429fcdfb768f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ae58429fcdfb768f)]
    fn rust_ae58429fcdfb768f(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ae58429fcdfb768f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ae58429fcdfb768f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AE58429FCDFB768F,
        GROUP_NAME,
        "count_rust_sys_revoke_prefix_ae58429fcdfb768f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ae58429fcdfb768f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ae58429fcdfb768f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ae58429fcdfb768f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ae58429fcdfb768f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ae58429fcdfb768f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ae58429fcdfb768f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ae58429fcdfb768f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ae58429fcdfb768f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ae58429fcdfb768f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ae58429fcdfb768f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ae58429fcdfb768f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ae58429fcdfb768f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ae58429fcdfb768f)]
    fn reference_ae58429fcdfb768f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ae58429fcdfb768f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ba8b50aca50ea582(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_BA8B50ACA50EA582, GROUP_NAME, "count_rust_d_s_ba8b50aca50ea582")]
    #[bench::empty(args = (0usize), setup = setup_rust_ba8b50aca50ea582)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ba8b50aca50ea582)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ba8b50aca50ea582)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ba8b50aca50ea582)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ba8b50aca50ea582)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ba8b50aca50ea582)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ba8b50aca50ea582)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ba8b50aca50ea582)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ba8b50aca50ea582)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ba8b50aca50ea582)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ba8b50aca50ea582)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ba8b50aca50ea582)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ba8b50aca50ea582)]
    fn rust_ba8b50aca50ea582(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ba8b50aca50ea582"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ba8b50aca50ea582(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BA8B50ACA50EA582,
        GROUP_NAME,
        "count_rust_d_s_ba8b50aca50ea582"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ba8b50aca50ea582)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ba8b50aca50ea582)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ba8b50aca50ea582)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ba8b50aca50ea582)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ba8b50aca50ea582)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ba8b50aca50ea582)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ba8b50aca50ea582)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ba8b50aca50ea582)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ba8b50aca50ea582)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ba8b50aca50ea582)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ba8b50aca50ea582)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ba8b50aca50ea582)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ba8b50aca50ea582)]
    fn reference_ba8b50aca50ea582(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ba8b50aca50ea582"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c2e60db0093c4369(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C2E60DB0093C4369,
        GROUP_NAME,
        "count_rust_sys_config_auditing_request_c2e60db0093c4369"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c2e60db0093c4369)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c2e60db0093c4369)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c2e60db0093c4369)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c2e60db0093c4369)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c2e60db0093c4369)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c2e60db0093c4369)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c2e60db0093c4369)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c2e60db0093c4369)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c2e60db0093c4369)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c2e60db0093c4369)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c2e60db0093c4369)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c2e60db0093c4369)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c2e60db0093c4369)]
    fn rust_c2e60db0093c4369(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c2e60db0093c4369"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c2e60db0093c4369(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C2E60DB0093C4369,
        GROUP_NAME,
        "count_rust_sys_config_auditing_request_c2e60db0093c4369"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c2e60db0093c4369)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c2e60db0093c4369)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c2e60db0093c4369)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c2e60db0093c4369)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c2e60db0093c4369)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c2e60db0093c4369)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c2e60db0093c4369)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c2e60db0093c4369)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c2e60db0093c4369)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c2e60db0093c4369)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c2e60db0093c4369)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c2e60db0093c4369)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c2e60db0093c4369)]
    fn reference_c2e60db0093c4369(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c2e60db0093c4369"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eb63ccb905900b80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EB63CCB905900B80,
        GROUP_NAME,
        "count_rust_sys_auth_eb63ccb905900b80"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_eb63ccb905900b80)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eb63ccb905900b80)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eb63ccb905900b80)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eb63ccb905900b80)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eb63ccb905900b80)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eb63ccb905900b80)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eb63ccb905900b80)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eb63ccb905900b80)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eb63ccb905900b80)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eb63ccb905900b80)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eb63ccb905900b80)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eb63ccb905900b80)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eb63ccb905900b80)]
    fn rust_eb63ccb905900b80(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eb63ccb905900b80"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eb63ccb905900b80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EB63CCB905900B80,
        GROUP_NAME,
        "count_rust_sys_auth_eb63ccb905900b80"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eb63ccb905900b80)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eb63ccb905900b80)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eb63ccb905900b80)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eb63ccb905900b80)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eb63ccb905900b80)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eb63ccb905900b80)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eb63ccb905900b80)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eb63ccb905900b80)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eb63ccb905900b80)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eb63ccb905900b80)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eb63ccb905900b80)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eb63ccb905900b80)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eb63ccb905900b80)]
    fn reference_eb63ccb905900b80(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eb63ccb905900b80"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f73cedee9c5d7106(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F73CEDEE9C5D7106,
        GROUP_NAME,
        "count_rust_sys_revoke_force_f73cedee9c5d7106"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f73cedee9c5d7106)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f73cedee9c5d7106)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f73cedee9c5d7106)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f73cedee9c5d7106)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f73cedee9c5d7106)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f73cedee9c5d7106)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f73cedee9c5d7106)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f73cedee9c5d7106)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f73cedee9c5d7106)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f73cedee9c5d7106)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f73cedee9c5d7106)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f73cedee9c5d7106)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f73cedee9c5d7106)]
    fn rust_f73cedee9c5d7106(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f73cedee9c5d7106"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f73cedee9c5d7106(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F73CEDEE9C5D7106,
        GROUP_NAME,
        "count_rust_sys_revoke_force_f73cedee9c5d7106"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f73cedee9c5d7106)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f73cedee9c5d7106)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f73cedee9c5d7106)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f73cedee9c5d7106)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f73cedee9c5d7106)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f73cedee9c5d7106)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f73cedee9c5d7106)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f73cedee9c5d7106)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f73cedee9c5d7106)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f73cedee9c5d7106)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f73cedee9c5d7106)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f73cedee9c5d7106)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f73cedee9c5d7106)]
    fn reference_f73cedee9c5d7106(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f73cedee9c5d7106"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_459e9b27bfa2593a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_459E9B27BFA2593A, GROUP_NAME, "count_rust_s_a_z_459e9b27bfa2593a")]
    #[bench::empty(args = (0usize), setup = setup_rust_459e9b27bfa2593a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_459e9b27bfa2593a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_459e9b27bfa2593a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_459e9b27bfa2593a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_459e9b27bfa2593a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_459e9b27bfa2593a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_459e9b27bfa2593a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_459e9b27bfa2593a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_459e9b27bfa2593a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_459e9b27bfa2593a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_459e9b27bfa2593a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_459e9b27bfa2593a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_459e9b27bfa2593a)]
    fn rust_459e9b27bfa2593a(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_459e9b27bfa2593a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_459e9b27bfa2593a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_459E9B27BFA2593A,
        GROUP_NAME,
        "count_rust_s_a_z_459e9b27bfa2593a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_459e9b27bfa2593a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_459e9b27bfa2593a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_459e9b27bfa2593a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_459e9b27bfa2593a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_459e9b27bfa2593a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_459e9b27bfa2593a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_459e9b27bfa2593a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_459e9b27bfa2593a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_459e9b27bfa2593a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_459e9b27bfa2593a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_459e9b27bfa2593a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_459e9b27bfa2593a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_459e9b27bfa2593a)]
    fn reference_459e9b27bfa2593a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_459e9b27bfa2593a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6fa9def42969e78d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6FA9DEF42969E78D,
        GROUP_NAME,
        "count_rust_http_d_s_2_6fa9def42969e78d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6fa9def42969e78d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6fa9def42969e78d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6fa9def42969e78d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6fa9def42969e78d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6fa9def42969e78d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6fa9def42969e78d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6fa9def42969e78d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6fa9def42969e78d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6fa9def42969e78d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6fa9def42969e78d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6fa9def42969e78d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6fa9def42969e78d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6fa9def42969e78d)]
    fn rust_6fa9def42969e78d(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6fa9def42969e78d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6fa9def42969e78d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6FA9DEF42969E78D,
        GROUP_NAME,
        "count_rust_http_d_s_2_6fa9def42969e78d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6fa9def42969e78d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6fa9def42969e78d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6fa9def42969e78d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6fa9def42969e78d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6fa9def42969e78d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6fa9def42969e78d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6fa9def42969e78d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6fa9def42969e78d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6fa9def42969e78d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6fa9def42969e78d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6fa9def42969e78d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6fa9def42969e78d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6fa9def42969e78d)]
    fn reference_6fa9def42969e78d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6fa9def42969e78d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_746f9813e643a9f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_746F9813E643A9F6,
        GROUP_NAME,
        "count_rust_request_passed_into_w_746f9813e643a9f6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_746f9813e643a9f6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_746f9813e643a9f6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_746f9813e643a9f6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_746f9813e643a9f6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_746f9813e643a9f6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_746f9813e643a9f6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_746f9813e643a9f6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_746f9813e643a9f6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_746f9813e643a9f6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_746f9813e643a9f6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_746f9813e643a9f6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_746f9813e643a9f6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_746f9813e643a9f6)]
    fn rust_746f9813e643a9f6(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_746f9813e643a9f6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_746f9813e643a9f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_746F9813E643A9F6,
        GROUP_NAME,
        "count_rust_request_passed_into_w_746f9813e643a9f6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_746f9813e643a9f6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_746f9813e643a9f6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_746f9813e643a9f6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_746f9813e643a9f6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_746f9813e643a9f6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_746f9813e643a9f6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_746f9813e643a9f6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_746f9813e643a9f6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_746f9813e643a9f6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_746f9813e643a9f6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_746f9813e643a9f6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_746f9813e643a9f6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_746f9813e643a9f6)]
    fn reference_746f9813e643a9f6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_746f9813e643a9f6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b54df7f1c63765b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B54DF7F1C63765B7, GROUP_NAME, "count_rust_s_b54df7f1c63765b7")]
    #[bench::empty(args = (0usize), setup = setup_rust_b54df7f1c63765b7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b54df7f1c63765b7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b54df7f1c63765b7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b54df7f1c63765b7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b54df7f1c63765b7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b54df7f1c63765b7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b54df7f1c63765b7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b54df7f1c63765b7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b54df7f1c63765b7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b54df7f1c63765b7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b54df7f1c63765b7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b54df7f1c63765b7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b54df7f1c63765b7)]
    fn rust_b54df7f1c63765b7(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b54df7f1c63765b7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b54df7f1c63765b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B54DF7F1C63765B7,
        GROUP_NAME,
        "count_rust_s_b54df7f1c63765b7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b54df7f1c63765b7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b54df7f1c63765b7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b54df7f1c63765b7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b54df7f1c63765b7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b54df7f1c63765b7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b54df7f1c63765b7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b54df7f1c63765b7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b54df7f1c63765b7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b54df7f1c63765b7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b54df7f1c63765b7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b54df7f1c63765b7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b54df7f1c63765b7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b54df7f1c63765b7)]
    fn reference_b54df7f1c63765b7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b54df7f1c63765b7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0fd75fd4731f475c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0FD75FD4731F475C,
        GROUP_NAME,
        "count_rust_sys_mounts_auth_tune_0fd75fd4731f475c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0fd75fd4731f475c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0fd75fd4731f475c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0fd75fd4731f475c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0fd75fd4731f475c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0fd75fd4731f475c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0fd75fd4731f475c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0fd75fd4731f475c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0fd75fd4731f475c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0fd75fd4731f475c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0fd75fd4731f475c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0fd75fd4731f475c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0fd75fd4731f475c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0fd75fd4731f475c)]
    fn rust_0fd75fd4731f475c(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0fd75fd4731f475c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0fd75fd4731f475c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0FD75FD4731F475C,
        GROUP_NAME,
        "count_rust_sys_mounts_auth_tune_0fd75fd4731f475c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0fd75fd4731f475c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0fd75fd4731f475c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0fd75fd4731f475c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0fd75fd4731f475c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0fd75fd4731f475c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0fd75fd4731f475c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0fd75fd4731f475c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0fd75fd4731f475c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0fd75fd4731f475c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0fd75fd4731f475c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0fd75fd4731f475c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0fd75fd4731f475c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0fd75fd4731f475c)]
    fn reference_0fd75fd4731f475c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0fd75fd4731f475c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_469be9c9e7274c31(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_469BE9C9E7274C31,
        GROUP_NAME,
        "count_rust_sys_auth_tune_469be9c9e7274c31"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_469be9c9e7274c31)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_469be9c9e7274c31)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_469be9c9e7274c31)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_469be9c9e7274c31)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_469be9c9e7274c31)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_469be9c9e7274c31)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_469be9c9e7274c31)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_469be9c9e7274c31)]
    #[bench::space_run(args = (8usize), setup = setup_rust_469be9c9e7274c31)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_469be9c9e7274c31)]
    #[bench::alternating(args = (10usize), setup = setup_rust_469be9c9e7274c31)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_469be9c9e7274c31)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_469be9c9e7274c31)]
    fn rust_469be9c9e7274c31(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_469be9c9e7274c31"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_469be9c9e7274c31(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_469BE9C9E7274C31,
        GROUP_NAME,
        "count_rust_sys_auth_tune_469be9c9e7274c31"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_469be9c9e7274c31)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_469be9c9e7274c31)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_469be9c9e7274c31)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_469be9c9e7274c31)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_469be9c9e7274c31)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_469be9c9e7274c31)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_469be9c9e7274c31)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_469be9c9e7274c31)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_469be9c9e7274c31)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_469be9c9e7274c31)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_469be9c9e7274c31)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_469be9c9e7274c31)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_469be9c9e7274c31)]
    fn reference_469be9c9e7274c31(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_469be9c9e7274c31"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7b959d4dcaf312bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7B959D4DCAF312BF,
        GROUP_NAME,
        "count_rust_gistfile_d_txt_7b959d4dcaf312bf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7b959d4dcaf312bf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7b959d4dcaf312bf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7b959d4dcaf312bf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7b959d4dcaf312bf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7b959d4dcaf312bf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7b959d4dcaf312bf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7b959d4dcaf312bf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7b959d4dcaf312bf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7b959d4dcaf312bf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7b959d4dcaf312bf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7b959d4dcaf312bf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7b959d4dcaf312bf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7b959d4dcaf312bf)]
    fn rust_7b959d4dcaf312bf(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7b959d4dcaf312bf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7b959d4dcaf312bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7B959D4DCAF312BF,
        GROUP_NAME,
        "count_rust_gistfile_d_txt_7b959d4dcaf312bf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7b959d4dcaf312bf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7b959d4dcaf312bf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7b959d4dcaf312bf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7b959d4dcaf312bf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7b959d4dcaf312bf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7b959d4dcaf312bf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7b959d4dcaf312bf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7b959d4dcaf312bf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7b959d4dcaf312bf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7b959d4dcaf312bf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7b959d4dcaf312bf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7b959d4dcaf312bf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7b959d4dcaf312bf)]
    fn reference_7b959d4dcaf312bf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7b959d4dcaf312bf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7d8bfd8e888e3e08(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7D8BFD8E888E3E08,
        GROUP_NAME,
        "count_rust_pattern_7d8bfd8e888e3e08"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7d8bfd8e888e3e08)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7d8bfd8e888e3e08)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7d8bfd8e888e3e08)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7d8bfd8e888e3e08)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7d8bfd8e888e3e08)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7d8bfd8e888e3e08)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7d8bfd8e888e3e08)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7d8bfd8e888e3e08)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7d8bfd8e888e3e08)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7d8bfd8e888e3e08)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7d8bfd8e888e3e08)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7d8bfd8e888e3e08)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7d8bfd8e888e3e08)]
    fn rust_7d8bfd8e888e3e08(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7d8bfd8e888e3e08"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7d8bfd8e888e3e08(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7D8BFD8E888E3E08,
        GROUP_NAME,
        "count_rust_pattern_7d8bfd8e888e3e08"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7d8bfd8e888e3e08)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7d8bfd8e888e3e08)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7d8bfd8e888e3e08)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7d8bfd8e888e3e08)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7d8bfd8e888e3e08)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7d8bfd8e888e3e08)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7d8bfd8e888e3e08)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7d8bfd8e888e3e08)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7d8bfd8e888e3e08)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7d8bfd8e888e3e08)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7d8bfd8e888e3e08)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7d8bfd8e888e3e08)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7d8bfd8e888e3e08)]
    fn reference_7d8bfd8e888e3e08(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7d8bfd8e888e3e08"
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
                criterion::BenchmarkId::new(RUST_61B164660F211193.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_61b164660f211193(regime);
                    bencher.iter(|| rust_61b164660f211193(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_61B164660F211193.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_61b164660f211193(regime);
                    bencher.iter(|| reference_61b164660f211193(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_915D79E5E4BBA7FB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_915d79e5e4bba7fb(regime);
                    bencher.iter(|| rust_915d79e5e4bba7fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_915D79E5E4BBA7FB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_915d79e5e4bba7fb(regime);
                    bencher.iter(|| reference_915d79e5e4bba7fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_860F96C66EF1FA72.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_860f96c66ef1fa72(regime);
                    bencher.iter(|| rust_860f96c66ef1fa72(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_860F96C66EF1FA72.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_860f96c66ef1fa72(regime);
                    bencher.iter(|| reference_860f96c66ef1fa72(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1D34FA23F6542175.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1d34fa23f6542175(regime);
                    bencher.iter(|| rust_1d34fa23f6542175(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1D34FA23F6542175.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1d34fa23f6542175(regime);
                    bencher.iter(|| reference_1d34fa23f6542175(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6DED566DC652FBC5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6ded566dc652fbc5(regime);
                    bencher.iter(|| rust_6ded566dc652fbc5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6DED566DC652FBC5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6ded566dc652fbc5(regime);
                    bencher.iter(|| reference_6ded566dc652fbc5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_737CA133B83DC4AD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_737ca133b83dc4ad(regime);
                    bencher.iter(|| rust_737ca133b83dc4ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_737CA133B83DC4AD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_737ca133b83dc4ad(regime);
                    bencher.iter(|| reference_737ca133b83dc4ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7A6641CA722A2A80.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7a6641ca722a2a80(regime);
                    bencher.iter(|| rust_7a6641ca722a2a80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7A6641CA722A2A80.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7a6641ca722a2a80(regime);
                    bencher.iter(|| reference_7a6641ca722a2a80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_02DC7738D18AE50C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_02dc7738d18ae50c(regime);
                    bencher.iter(|| rust_02dc7738d18ae50c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_02DC7738D18AE50C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_02dc7738d18ae50c(regime);
                    bencher.iter(|| reference_02dc7738d18ae50c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_03D9AB9679F943B8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_03d9ab9679f943b8(regime);
                    bencher.iter(|| rust_03d9ab9679f943b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_03D9AB9679F943B8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_03d9ab9679f943b8(regime);
                    bencher.iter(|| reference_03d9ab9679f943b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2E69DE5800BBD0F7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2e69de5800bbd0f7(regime);
                    bencher.iter(|| rust_2e69de5800bbd0f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2E69DE5800BBD0F7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2e69de5800bbd0f7(regime);
                    bencher.iter(|| reference_2e69de5800bbd0f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_44C3A49B0A3EFE8D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_44c3a49b0a3efe8d(regime);
                    bencher.iter(|| rust_44c3a49b0a3efe8d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_44C3A49B0A3EFE8D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_44c3a49b0a3efe8d(regime);
                    bencher.iter(|| reference_44c3a49b0a3efe8d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_49A85855B548CC2E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_49a85855b548cc2e(regime);
                    bencher.iter(|| rust_49a85855b548cc2e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_49A85855B548CC2E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_49a85855b548cc2e(regime);
                    bencher.iter(|| reference_49a85855b548cc2e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_67D850F109EF0BC8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_67d850f109ef0bc8(regime);
                    bencher.iter(|| rust_67d850f109ef0bc8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_67D850F109EF0BC8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_67d850f109ef0bc8(regime);
                    bencher.iter(|| reference_67d850f109ef0bc8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_69C379154F70F31B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_69c379154f70f31b(regime);
                    bencher.iter(|| rust_69c379154f70f31b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_69C379154F70F31B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_69c379154f70f31b(regime);
                    bencher.iter(|| reference_69c379154f70f31b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8335FBC052CC3145.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8335fbc052cc3145(regime);
                    bencher.iter(|| rust_8335fbc052cc3145(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8335FBC052CC3145.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8335fbc052cc3145(regime);
                    bencher.iter(|| reference_8335fbc052cc3145(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9DE342FA9F94C376.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9de342fa9f94c376(regime);
                    bencher.iter(|| rust_9de342fa9f94c376(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9DE342FA9F94C376.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9de342fa9f94c376(regime);
                    bencher.iter(|| reference_9de342fa9f94c376(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9FC539ECBD76DD86.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9fc539ecbd76dd86(regime);
                    bencher.iter(|| rust_9fc539ecbd76dd86(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9FC539ECBD76DD86.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9fc539ecbd76dd86(regime);
                    bencher.iter(|| reference_9fc539ecbd76dd86(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A7348B5107280A2A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a7348b5107280a2a(regime);
                    bencher.iter(|| rust_a7348b5107280a2a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A7348B5107280A2A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a7348b5107280a2a(regime);
                    bencher.iter(|| reference_a7348b5107280a2a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AE1B9820412890CC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ae1b9820412890cc(regime);
                    bencher.iter(|| rust_ae1b9820412890cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AE1B9820412890CC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ae1b9820412890cc(regime);
                    bencher.iter(|| reference_ae1b9820412890cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AE58429FCDFB768F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ae58429fcdfb768f(regime);
                    bencher.iter(|| rust_ae58429fcdfb768f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AE58429FCDFB768F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ae58429fcdfb768f(regime);
                    bencher.iter(|| reference_ae58429fcdfb768f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BA8B50ACA50EA582.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ba8b50aca50ea582(regime);
                    bencher.iter(|| rust_ba8b50aca50ea582(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BA8B50ACA50EA582.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ba8b50aca50ea582(regime);
                    bencher.iter(|| reference_ba8b50aca50ea582(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C2E60DB0093C4369.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c2e60db0093c4369(regime);
                    bencher.iter(|| rust_c2e60db0093c4369(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C2E60DB0093C4369.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c2e60db0093c4369(regime);
                    bencher.iter(|| reference_c2e60db0093c4369(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EB63CCB905900B80.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eb63ccb905900b80(regime);
                    bencher.iter(|| rust_eb63ccb905900b80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EB63CCB905900B80.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eb63ccb905900b80(regime);
                    bencher.iter(|| reference_eb63ccb905900b80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F73CEDEE9C5D7106.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f73cedee9c5d7106(regime);
                    bencher.iter(|| rust_f73cedee9c5d7106(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F73CEDEE9C5D7106.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f73cedee9c5d7106(regime);
                    bencher.iter(|| reference_f73cedee9c5d7106(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_459E9B27BFA2593A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_459e9b27bfa2593a(regime);
                    bencher.iter(|| rust_459e9b27bfa2593a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_459E9B27BFA2593A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_459e9b27bfa2593a(regime);
                    bencher.iter(|| reference_459e9b27bfa2593a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6FA9DEF42969E78D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6fa9def42969e78d(regime);
                    bencher.iter(|| rust_6fa9def42969e78d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6FA9DEF42969E78D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6fa9def42969e78d(regime);
                    bencher.iter(|| reference_6fa9def42969e78d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_746F9813E643A9F6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_746f9813e643a9f6(regime);
                    bencher.iter(|| rust_746f9813e643a9f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_746F9813E643A9F6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_746f9813e643a9f6(regime);
                    bencher.iter(|| reference_746f9813e643a9f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B54DF7F1C63765B7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b54df7f1c63765b7(regime);
                    bencher.iter(|| rust_b54df7f1c63765b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B54DF7F1C63765B7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b54df7f1c63765b7(regime);
                    bencher.iter(|| reference_b54df7f1c63765b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0FD75FD4731F475C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0fd75fd4731f475c(regime);
                    bencher.iter(|| rust_0fd75fd4731f475c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0FD75FD4731F475C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0fd75fd4731f475c(regime);
                    bencher.iter(|| reference_0fd75fd4731f475c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_469BE9C9E7274C31.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_469be9c9e7274c31(regime);
                    bencher.iter(|| rust_469be9c9e7274c31(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_469BE9C9E7274C31.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_469be9c9e7274c31(regime);
                    bencher.iter(|| reference_469be9c9e7274c31(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7B959D4DCAF312BF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7b959d4dcaf312bf(regime);
                    bencher.iter(|| rust_7b959d4dcaf312bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7B959D4DCAF312BF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7b959d4dcaf312bf(regime);
                    bencher.iter(|| reference_7b959d4dcaf312bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7D8BFD8E888E3E08.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7d8bfd8e888e3e08(regime);
                    bencher.iter(|| rust_7d8bfd8e888e3e08(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7D8BFD8E888E3E08.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7d8bfd8e888e3e08(regime);
                    bencher.iter(|| reference_7d8bfd8e888e3e08(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_61B164660F211193 , REFERENCE_61B164660F211193 , RUST_915D79E5E4BBA7FB , REFERENCE_915D79E5E4BBA7FB , RUST_860F96C66EF1FA72 , REFERENCE_860F96C66EF1FA72 , RUST_1D34FA23F6542175 , REFERENCE_1D34FA23F6542175 , RUST_6DED566DC652FBC5 , REFERENCE_6DED566DC652FBC5 , RUST_737CA133B83DC4AD , REFERENCE_737CA133B83DC4AD , RUST_7A6641CA722A2A80 , REFERENCE_7A6641CA722A2A80 , RUST_02DC7738D18AE50C , REFERENCE_02DC7738D18AE50C , RUST_03D9AB9679F943B8 , REFERENCE_03D9AB9679F943B8 , RUST_2E69DE5800BBD0F7 , REFERENCE_2E69DE5800BBD0F7 , RUST_44C3A49B0A3EFE8D , REFERENCE_44C3A49B0A3EFE8D , RUST_49A85855B548CC2E , REFERENCE_49A85855B548CC2E , RUST_67D850F109EF0BC8 , REFERENCE_67D850F109EF0BC8 , RUST_69C379154F70F31B , REFERENCE_69C379154F70F31B , RUST_8335FBC052CC3145 , REFERENCE_8335FBC052CC3145 , RUST_9DE342FA9F94C376 , REFERENCE_9DE342FA9F94C376 , RUST_9FC539ECBD76DD86 , REFERENCE_9FC539ECBD76DD86 , RUST_A7348B5107280A2A , REFERENCE_A7348B5107280A2A , RUST_AE1B9820412890CC , REFERENCE_AE1B9820412890CC , RUST_AE58429FCDFB768F , REFERENCE_AE58429FCDFB768F , RUST_BA8B50ACA50EA582 , REFERENCE_BA8B50ACA50EA582 , RUST_C2E60DB0093C4369 , REFERENCE_C2E60DB0093C4369 , RUST_EB63CCB905900B80 , REFERENCE_EB63CCB905900B80 , RUST_F73CEDEE9C5D7106 , REFERENCE_F73CEDEE9C5D7106 , RUST_459E9B27BFA2593A , REFERENCE_459E9B27BFA2593A , RUST_6FA9DEF42969E78D , REFERENCE_6FA9DEF42969E78D , RUST_746F9813E643A9F6 , REFERENCE_746F9813E643A9F6 , RUST_B54DF7F1C63765B7 , REFERENCE_B54DF7F1C63765B7 , RUST_0FD75FD4731F475C , REFERENCE_0FD75FD4731F475C , RUST_469BE9C9E7274C31 , REFERENCE_469BE9C9E7274C31 , RUST_7B959D4DCAF312BF , REFERENCE_7B959D4DCAF312BF , RUST_7D8BFD8E888E3E08 , REFERENCE_7D8BFD8E888E3E08] , } , } ,);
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
